//! What the resolver adds to a query on loopback (DE-9: under 1 ms): `cargo bench`.
#![allow(clippy::unwrap_used)]

use std::net::{SocketAddr, UdpSocket};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use condor_adapters::system_clock::SystemClock;
use condor_engine::{DomainHash, ThreatList};
use condor_resolver::socket_upstream::SocketUpstream;
use condor_resolver::{Answerer, BlockPage, Blocklist, Server};

const QUERIES: usize = 5_000;
/// A list far larger than today's, to measure the search too.
const LISTED: u64 = 200_000;

fn main() {
    let dns = fake_dns();
    let blocklist = Arc::new(Blocklist::new(SystemClock));
    let listed = (0..LISTED).map(|n| DomainHash(n.wrapping_mul(0x9E37_79B9_7F4A_7C15)));
    blocklist.replace(ThreatList::new(listed.collect(), vec![]));
    let answerer = Answerer::new(
        blocklist,
        SocketUpstream::new(vec![dns]),
        BlockPage::default(),
    );
    let server = Server::start(&["127.0.0.1:0".parse().unwrap()], answerer).unwrap();

    let direct = median(dns);
    let through = median(server.addresses()[0]);
    println!("direct   {direct:?}");
    println!("through  {through:?}");
    println!("added    {:?}", through.saturating_sub(direct));
}

fn fake_dns() -> SocketAddr {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let address = socket.local_addr().unwrap();
    thread::spawn(move || {
        let mut buffer = [0; 512];
        while let Ok((length, client)) = socket.recv_from(&mut buffer) {
            buffer[2] |= 0x80;
            socket.send_to(&buffer[..length], client).unwrap();
        }
    });
    address
}

/// The middle round trip of queries for names that are all different, so none is cached.
fn median(server: SocketAddr) -> Duration {
    let client = UdpSocket::bind("127.0.0.1:0").unwrap();
    client.connect(server).unwrap();
    let mut answer = [0; 512];
    let mut times: Vec<Duration> = (0..QUERIES)
        .map(|n| {
            let name = format!("n{n}");
            let mut query = vec![0, 1, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0];
            query.push(u8::try_from(name.len()).unwrap());
            query.extend_from_slice(name.as_bytes());
            query.extend_from_slice(b"\x04test\0\0\x01\0\x01");
            let sent = Instant::now();
            client.send(&query).unwrap();
            client.recv(&mut answer).unwrap();
            sent.elapsed()
        })
        .collect();
    times.sort_unstable();
    times[QUERIES / 2]
}
