pub mod fake;

use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{PoisonError, RwLock};
use std::time::Duration;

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

/// Same id, and a response: anything else on the socket is not ours.
fn answers(query: &[u8], answer: &[u8]) -> bool {
    answer.get(..2) == query.get(..2) && answer.get(2).is_some_and(|flags| flags & 0x80 != 0)
}

fn over_udp(server: SocketAddr, query: &[u8]) -> io::Result<Vec<u8>> {
    let any: SocketAddr = match server {
        SocketAddr::V4(_) => (Ipv4Addr::UNSPECIFIED, 0).into(),
        SocketAddr::V6(_) => (Ipv6Addr::UNSPECIFIED, 0).into(),
    };
    let socket = UdpSocket::bind(any)?;
    // Connected, so only this server's datagrams arrive.
    socket.connect(server)?;
    socket.set_read_timeout(Some(TIMEOUT))?;
    socket.send(query)?;
    let mut answer = vec![0; UDP_CAPACITY];
    let length = socket.recv(&mut answer)?;
    answer.truncate(length);
    Ok(answer)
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
}
