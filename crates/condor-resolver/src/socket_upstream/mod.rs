pub mod fake;

use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{PoisonError, RwLock};
use std::time::{Duration, Instant};

use crate::{Transport, Upstream};

const TIMEOUT: Duration = Duration::from_secs(2);
/// The largest UDP payload a resolver is asked for in practice (EDNS).
const UDP_CAPACITY: usize = 4_096;

/// Asks the original DNS servers until one answers, starting with the last that did, so a
/// dead server is waited for once and not on every query.
pub struct SocketUpstream {
    servers: RwLock<Vec<SocketAddr>>,
    preferred: AtomicUsize,
}

impl SocketUpstream {
    pub fn new(servers: Vec<SocketAddr>) -> Self {
        Self {
            servers: RwLock::new(servers),
            preferred: AtomicUsize::new(0),
        }
    }

    /// The computer moved to another network.
    pub fn use_servers(&self, servers: Vec<SocketAddr>) {
        *self.servers.write().unwrap_or_else(PoisonError::into_inner) = servers;
        self.preferred.store(0, Ordering::Relaxed);
    }
}

impl Upstream for SocketUpstream {
    fn ask(&self, query: &[u8], transport: Transport) -> Option<Vec<u8>> {
        // A copy, so a change of network never waits for a server that is not answering.
        let servers = self
            .servers
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let count = servers.len();
        let first = self.preferred.load(Ordering::Relaxed);
        (0..count).find_map(|step| {
            let index = (first + step) % count;
            let &server = servers.get(index)?;
            let answer = match transport {
                Transport::Udp => over_udp(server, query),
                Transport::Tcp => over_tcp(server, query),
            };
            let answer = answer.ok().filter(|answer| answers(query, answer))?;
            self.preferred.store(index, Ordering::Relaxed);
            Some(answer)
        })
    }
}

const HEADER_LEN: usize = 12;

/// A response with the query's id and the query's question (RFC 5452): anything else is not
/// the answer to it, and must not be kept for the next person to ask.
fn answers(query: &[u8], answer: &[u8]) -> bool {
    let is_response = answer.get(2).is_some_and(|flags| flags & 0x80 != 0);
    is_response && answer.get(..2) == query.get(..2) && question(answer) == question(query)
}

/// The name, then the type and class, when the packet asks exactly one question. The name
/// is compared without telling capitals apart, since resolvers may change them.
fn question(packet: &[u8]) -> Option<(Vec<u8>, &[u8])> {
    if packet.get(4..6)? != [0, 1] {
        return None;
    }
    let mut at = HEADER_LEN;
    loop {
        match usize::from(*packet.get(at)?) {
            0 => break,
            // A pointer cannot start a question.
            length if length > 63 => return None,
            length => at += 1 + length,
        }
    }
    let name = packet.get(HEADER_LEN..=at)?.to_ascii_lowercase();
    Some((name, packet.get(at + 1..at + 5)?))
}

fn over_udp(server: SocketAddr, query: &[u8]) -> io::Result<Vec<u8>> {
    let any: SocketAddr = match server {
        SocketAddr::V4(_) => (Ipv4Addr::UNSPECIFIED, 0).into(),
        SocketAddr::V6(_) => (Ipv6Addr::UNSPECIFIED, 0).into(),
    };
    let socket = UdpSocket::bind(any)?;
    // Connected, so only this server's datagrams arrive.
    socket.connect(server)?;
    socket.send(query)?;
    let deadline = Instant::now() + TIMEOUT;
    let mut answer = vec![0; UDP_CAPACITY];
    // What does not answer this query is skipped: the real answer may still arrive.
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        socket.set_read_timeout(Some(left.max(Duration::from_millis(1))))?;
        let length = socket.recv(&mut answer)?;
        if answers(query, answer.get(..length).unwrap_or_default()) {
            answer.truncate(length);
            return Ok(answer);
        }
    }
}

fn over_tcp(server: SocketAddr, query: &[u8]) -> io::Result<Vec<u8>> {
    let mut stream = TcpStream::connect_timeout(&server, TIMEOUT)?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    let length = u16::try_from(query.len()).map_err(|_| io::ErrorKind::InvalidInput)?;
    stream.write_all(&[&length.to_be_bytes(), query].concat())?;
    let mut length = [0; 2];
    stream.read_exact(&mut length)?;
    let mut answer = vec![0; usize::from(u16::from_be_bytes(length))];
    stream.read_exact(&mut answer)?;
    Ok(answer)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use std::thread;

    use super::*;

    #[test]
    fn waits_for_a_silent_server_only_once() {
        let silent = UdpSocket::bind("127.0.0.1:0").unwrap();
        let alive = UdpSocket::bind("127.0.0.1:0").unwrap();
        let servers = vec![silent.local_addr().unwrap(), alive.local_addr().unwrap()];
        thread::spawn(move || {
            let mut buffer = [0; 64];
            while let Ok((length, client)) = alive.recv_from(&mut buffer) {
                buffer[2] |= 0x80;
                alive.send_to(&buffer[..length], client).unwrap();
            }
        });
        let upstream = SocketUpstream::new(servers);
        let query = [0, 7, 1, 0];

        assert!(upstream.ask(&query, Transport::Udp).is_some());
        assert!(upstream.ask(&query, Transport::Udp).is_some());

        silent.set_nonblocking(true).unwrap();
        let mut buffer = [0; 64];
        assert!(silent.recv(&mut buffer).is_ok());
        assert!(silent.recv(&mut buffer).is_err());
    }

    fn packet(response: bool, name: &[u8], kind: u8) -> Vec<u8> {
        let mut bytes = vec![
            0,
            7,
            if response { 0x81 } else { 1 },
            0,
            0,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
        ];
        bytes.extend_from_slice(name);
        bytes.extend_from_slice(&[0, 0, kind, 0, 1]);
        bytes
    }

    #[test]
    fn accepts_the_answer_to_its_own_question_in_any_case() {
        let query = packet(false, b"\x01a\x04test", 1);
        assert!(answers(&query, &packet(true, b"\x01A\x04TEST", 1)));
    }

    #[test]
    fn refuses_an_answer_to_another_question() {
        let query = packet(false, b"\x01a\x04test", 1);
        assert!(!answers(&query, &packet(true, b"\x01b\x04test", 1)));
        assert!(!answers(&query, &packet(true, b"\x01a\x04test", 28)));
    }

    #[test]
    fn goes_on_waiting_after_an_answer_that_is_not_its_own() {
        let server = UdpSocket::bind("127.0.0.1:0").unwrap();
        let address = server.local_addr().unwrap();
        thread::spawn(move || {
            let mut buffer = [0; 512];
            let (_, client) = server.recv_from(&mut buffer).unwrap();
            server
                .send_to(&packet(true, b"\x05other\x04test", 1), client)
                .unwrap();
            server
                .send_to(&packet(true, b"\x01a\x04test", 1), client)
                .unwrap();
        });
        let query = packet(false, b"\x01a\x04test", 1);
        let answer = SocketUpstream::new(vec![address]).ask(&query, Transport::Udp);
        assert_eq!(answer, Some(packet(true, b"\x01a\x04test", 1)));
    }
}
