//! Answers any request with the block page. One thread per connection, since browsers open
//! some that they never use and those must not make the others wait.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use thiserror::Error;

use crate::page;

const CONNECTIONS: usize = 16;
const PATIENCE: Duration = Duration::from_secs(5);
const LONGEST_REQUEST: u64 = 8 * 1_024;

#[derive(Debug, Error)]
pub enum BlockPageError {
    #[error("cannot listen on {address}")]
    Listen {
        address: SocketAddr,
        source: io::Error,
    },
}

/// Serves until dropped.
pub struct BlockPageServer {
    addresses: Vec<SocketAddr>,
    stopping: Arc<AtomicBool>,
    threads: Vec<JoinHandle<()>>,
}

impl BlockPageServer {
    /// Listens on all the addresses or on none.
    pub fn start(addresses: &[SocketAddr]) -> Result<Self, BlockPageError> {
        let listeners = addresses
            .iter()
            .map(|&address| {
                TcpListener::bind(address)
                    .and_then(|listener| Ok((listener.local_addr()?, listener)))
                    .map_err(|source| BlockPageError::Listen { address, source })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let stopping = Arc::new(AtomicBool::new(false));
        let (addresses, threads) = listeners
            .into_iter()
            .map(|(address, listener)| {
                let stopping = stopping.clone();
                (address, thread::spawn(move || accept(&listener, &stopping)))
            })
            .unzip();
        Ok(Self {
            addresses,
            stopping,
            threads,
        })
    }

    pub fn addresses(&self) -> &[SocketAddr] {
        &self.addresses
    }
}

impl Drop for BlockPageServer {
    fn drop(&mut self) {
        self.stopping.store(true, Ordering::SeqCst);
        for &address in &self.addresses {
            // Wakes the thread waiting in `accept`.
            let _woken = TcpStream::connect_timeout(&address, PATIENCE);
        }
        for thread in self.threads.drain(..) {
            // One that panicked has already stopped.
            let _ = thread.join();
        }
    }
}

fn accept(listener: &TcpListener, stopping: &AtomicBool) {
    let open = Arc::new(());
    for stream in listener.incoming() {
        if stopping.load(Ordering::SeqCst) {
            return;
        }
        let Ok(stream) = stream else {
            continue;
        };
        if Arc::strong_count(&open) > CONNECTIONS {
            continue;
        }
        let open = open.clone();
        thread::spawn(move || {
            // A browser that left does not need the page.
            let _gone = answer(stream);
            drop(open);
        });
    }
}

fn answer(mut stream: TcpStream) -> io::Result<()> {
    stream.set_read_timeout(Some(PATIENCE))?;
    stream.set_write_timeout(Some(PATIENCE))?;
    let host = host_of(BufReader::new((&stream).take(LONGEST_REQUEST)))?;
    let body = page::render(&host);
    // Never kept, so a site that wins an appeal shows itself again.
    write!(
        stream,
        "HTTP/1.1 403 Forbidden\r\n\
         Content-Type: text/html; charset=utf-8\r\n\
         Content-Length: {}\r\n\
         Cache-Control: no-store\r\n\
         Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'\r\n\
         Connection: close\r\n\r\n\
         {body}",
        body.len()
    )
}

/// The `Host` header, after reading the whole head: closing with bytes unread would reset the
/// connection before the browser reads the page.
fn host_of(request: impl BufRead) -> io::Result<String> {
    let mut host = String::new();
    for line in request.lines() {
        let line = line?;
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("host")
        {
            host = value.trim().to_string();
        }
    }
    Ok(host)
}
