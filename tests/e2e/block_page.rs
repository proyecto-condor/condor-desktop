//! The block page as a browser gets it: real sockets on loopback.
#![allow(clippy::unwrap_used)]

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};

use condor_blockpage::{BlockPageError, BlockPageServer};

fn get(address: SocketAddr) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    stream
        .write_all(b"GET /login HTTP/1.1\r\nHost: pagos-banco.test\r\nAccept: */*\r\n\r\n")
        .unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    answer
}

fn start() -> BlockPageServer {
    BlockPageServer::start(&["127.0.0.1:0".parse().unwrap()]).unwrap()
}

#[test]
fn answers_any_path_with_the_page_and_nothing_from_outside() {
    let server = start();
    let answer = get(server.addresses()[0]);
    assert!(answer.starts_with("HTTP/1.1 403"));
    assert!(answer.contains("Cache-Control: no-store"));
    assert!(answer.contains("Sitio bloqueado"));
    assert!(answer.contains("pagos-banco[.]test"));
    assert!(!answer.contains("src=") && !answer.contains("<link"));
}

#[test]
fn a_connection_that_says_nothing_does_not_hold_the_others() {
    let server = start();
    let _idle = TcpStream::connect(server.addresses()[0]).unwrap();
    assert!(get(server.addresses()[0]).contains("Sitio bloqueado"));
}

#[test]
fn frees_its_port_when_dropped() {
    let server = start();
    let address = server.addresses()[0];
    assert!(matches!(
        BlockPageServer::start(&[address]),
        Err(BlockPageError::Listen { .. })
    ));
    drop(server);
    assert!(BlockPageServer::start(&[address]).is_ok());
}
