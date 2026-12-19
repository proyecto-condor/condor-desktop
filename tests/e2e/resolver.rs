//! The resolver as the computer sees it: real sockets on loopback, a fake original DNS.
#![allow(clippy::unwrap_used)]

use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use condor_adapters::local_signal_sink::LocalSignalSink;
use condor_adapters::system_clock::SystemClock;
use condor_engine::{Domain, DomainHash, ThreatList};
use condor_resolver::socket_upstream::SocketUpstream;
use condor_resolver::{Answerer, BlockPage, Blocklist, ResolverError, Server};

const A: u16 = 1;
const AAAA: u16 = 28;
const HTTPS: u16 = 65;
const UPSTREAM_ADDRESS: [u8; 4] = [192, 0, 2, 7];

fn query(name: &str, qtype: u16) -> Vec<u8> {
    let mut bytes = vec![0x12, 0x34, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    for label in name.split('.') {
        bytes.push(u8::try_from(label.len()).unwrap());
        bytes.extend_from_slice(label.as_bytes());
    }
    bytes.push(0);
    bytes.extend_from_slice(&qtype.to_be_bytes());
    bytes.extend_from_slice(&[0, 1]);
    bytes
}

/// One A record for whatever was asked.
fn upstream_answer(query: &[u8]) -> Vec<u8> {
    let mut answer = query.to_vec();
    answer[2] |= 0x80;
    answer[7] = 1;
    answer.extend_from_slice(&[0xC0, 12, 0, 1, 0, 1, 0, 0, 1, 44, 0, 4]);
    answer.extend_from_slice(&UPSTREAM_ADDRESS);
    answer
}

/// The system's original DNS, counting what reaches it.
struct FakeDns {
    address: SocketAddr,
    asked: Arc<AtomicUsize>,
}

impl FakeDns {
    fn start() -> Self {
        let udp = UdpSocket::bind("127.0.0.1:0").unwrap();
        let address = udp.local_addr().unwrap();
        let tcp = TcpListener::bind(address).unwrap();
        let asked = Arc::new(AtomicUsize::new(0));
        let count = asked.clone();
        thread::spawn(move || {
            let mut buffer = [0; 4096];
            while let Ok((length, client)) = udp.recv_from(&mut buffer) {
                count.fetch_add(1, Ordering::SeqCst);
                udp.send_to(&upstream_answer(&buffer[..length]), client)
                    .unwrap();
            }
        });
        let count = asked.clone();
        thread::spawn(move || {
            for stream in tcp.incoming() {
                let mut stream = stream.unwrap();
                let query = read_framed(&mut stream);
                count.fetch_add(1, Ordering::SeqCst);
                write_framed(&mut stream, &upstream_answer(&query));
            }
        });
        Self { address, asked }
    }

    fn asked(&self) -> usize {
        self.asked.load(Ordering::SeqCst)
    }
}

fn read_framed(stream: &mut TcpStream) -> Vec<u8> {
    let mut length = [0; 2];
    stream.read_exact(&mut length).unwrap();
    let mut message = vec![0; usize::from(u16::from_be_bytes(length))];
    stream.read_exact(&mut message).unwrap();
    message
}

fn write_framed(stream: &mut TcpStream, message: &[u8]) {
    let length = u16::try_from(message.len()).unwrap().to_be_bytes();
    stream.write_all(&[&length, message].concat()).unwrap();
}

fn start(upstream: SocketAddr, listen: &str) -> (Server, Arc<Blocklist<SystemClock>>) {
    let blocklist = Arc::new(Blocklist::new(SystemClock));
    let listed = DomainHash::from(&Domain::parse("pagos-banco.test").unwrap());
    blocklist.replace(ThreatList::new(vec![listed], vec![]));
    let answerer = Answerer::new(
        blocklist.clone(),
        SocketUpstream::new(vec![upstream]),
        BlockPage::default(),
    );
    let server = Server::start(&[listen.parse().unwrap()], answerer).unwrap();
    (server, blocklist)
}

fn client(server: &Server) -> UdpSocket {
    let address = server.addresses()[0];
    let socket = UdpSocket::bind((address.ip(), 0)).unwrap();
    socket.connect(address).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    socket
}

fn ask(client: &UdpSocket, query: &[u8]) -> Vec<u8> {
    client.send(query).unwrap();
    let mut answer = [0; 4096];
    let length = client.recv(&mut answer).unwrap();
    answer[..length].to_vec()
}

fn address_of(answer: &[u8], query: &[u8]) -> Option<IpAddr> {
    let data = answer.get(query.len() + 12..)?;
    <[u8; 4]>::try_from(data)
        .map(IpAddr::from)
        .or_else(|_| <[u8; 16]>::try_from(data).map(IpAddr::from))
        .ok()
}

fn kept_signals(blocklist: &Blocklist<SystemClock>) -> u64 {
    let mut sink = LocalSignalSink::default();
    blocklist.flush(&mut sink).unwrap();
    sink.kept()
}

#[test]
fn sends_a_listed_name_and_its_subdomains_to_the_block_page() {
    let dns = FakeDns::start();
    let (server, blocklist) = start(dns.address, "127.0.0.1:0");
    let client = client(&server);

    let v4 = query("login.PAGOS-banco.test", A);
    assert_eq!(
        address_of(&ask(&client, &v4), &v4),
        Some(IpAddr::V4(Ipv4Addr::LOCALHOST))
    );
    let v6 = query("pagos-banco.test", AAAA);
    assert_eq!(
        address_of(&ask(&client, &v6), &v6),
        Some(IpAddr::V6(Ipv6Addr::LOCALHOST))
    );
    let https = query("pagos-banco.test", HTTPS);
    assert_eq!(address_of(&ask(&client, &https), &https), None);

    assert_eq!(dns.asked(), 0);
    assert_eq!(kept_signals(&blocklist), 3);
}

#[test]
fn forwards_the_rest_once_and_answers_it_again_from_the_cache() {
    let dns = FakeDns::start();
    let (server, blocklist) = start(dns.address, "127.0.0.1:0");
    let client = client(&server);
    let asked = query("example.com", A);

    for _ in 0..2 {
        assert_eq!(
            address_of(&ask(&client, &asked), &asked),
            Some(IpAddr::from(UPSTREAM_ADDRESS))
        );
    }
    assert_eq!(dns.asked(), 1);
    assert_eq!(kept_signals(&blocklist), 0);
}

#[test]
fn answers_over_tcp_too() {
    let dns = FakeDns::start();
    let (server, _) = start(dns.address, "127.0.0.1:0");
    let mut stream = TcpStream::connect(server.addresses()[0]).unwrap();

    for (name, expected) in [
        ("pagos-banco.test", IpAddr::V4(Ipv4Addr::LOCALHOST)),
        ("example.com", IpAddr::from(UPSTREAM_ADDRESS)),
    ] {
        let asked = query(name, A);
        write_framed(&mut stream, &asked);
        assert_eq!(
            address_of(&read_framed(&mut stream), &asked),
            Some(expected)
        );
    }
    assert_eq!(dns.asked(), 1);
}

#[test]
fn keeps_blocking_when_the_original_dns_is_gone() {
    // Nothing listens on port 9 of loopback.
    let (server, _) = start("127.0.0.1:9".parse().unwrap(), "127.0.0.1:0");
    let client = client(&server);
    client.send(&query("example.com", A)).unwrap();
    let asked = query("pagos-banco.test", A);
    assert_eq!(
        address_of(&ask(&client, &asked), &asked),
        Some(IpAddr::V4(Ipv4Addr::LOCALHOST))
    );
}

#[test]
fn says_the_firefox_canary_does_not_exist() {
    let dns = FakeDns::start();
    let (server, _) = start(dns.address, "127.0.0.1:0");
    let answer = ask(&client(&server), &query("use-application-dns.net", A));
    assert_eq!(answer[3] & 0x0F, 3, "NXDOMAIN");
    assert_eq!(dns.asked(), 0);
}

#[test]
fn listens_on_ipv6() {
    let dns = FakeDns::start();
    let (server, _) = start(dns.address, "[::1]:0");
    let asked = query("example.com", A);
    assert_eq!(
        address_of(&ask(&client(&server), &asked), &asked),
        Some(IpAddr::from(UPSTREAM_ADDRESS))
    );
}

#[test]
fn does_not_start_when_an_address_is_taken() {
    let taken = UdpSocket::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    let _holder = UdpSocket::bind(taken).unwrap();
    let answerer = Answerer::new(
        Arc::new(Blocklist::new(SystemClock)),
        SocketUpstream::new(vec![]),
        BlockPage::default(),
    );
    let started = Server::start(&["127.0.0.1:0".parse().unwrap(), taken], answerer);
    assert!(matches!(started, Err(ResolverError::Listen { address, .. }) if address == taken));
}

#[test]
fn frees_its_ports_when_dropped() {
    let dns = FakeDns::start();
    let (server, _) = start(dns.address, "127.0.0.1:0");
    let address = server.addresses()[0];
    drop(server);
    UdpSocket::bind(address).unwrap();
    TcpListener::bind(address).unwrap();
}
