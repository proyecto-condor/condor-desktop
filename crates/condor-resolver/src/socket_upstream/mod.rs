pub mod fake;

use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream, UdpSocket};
use std::time::Duration;

use crate::{Transport, Upstream};

const TIMEOUT: Duration = Duration::from_secs(3);
/// The largest UDP payload a resolver is asked for in practice (EDNS).
const UDP_CAPACITY: usize = 4_096;

/// Asks the original DNS servers, in order, until one answers.
pub struct SocketUpstream {
    servers: Vec<SocketAddr>,
}

impl SocketUpstream {
    pub fn new(servers: Vec<SocketAddr>) -> Self {
        Self { servers }
    }
}

impl Upstream for SocketUpstream {
    fn ask(&self, query: &[u8], transport: Transport) -> Option<Vec<u8>> {
        self.servers.iter().find_map(|&server| {
            let answer = match transport {
                Transport::Udp => over_udp(server, query),
                Transport::Tcp => over_tcp(server, query),
            };
            answer.ok().filter(|answer| answers(query, answer))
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
