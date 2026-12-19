use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use condor_engine::Clock;

use crate::{Answerer, Transport, Upstream};

const IDLE: Duration = Duration::from_secs(5);
/// Only answers too big for UDP come this way, so a few at a time are plenty.
const CONNECTIONS: usize = 32;

pub(super) fn serve<C, U>(
    listener: &TcpListener,
    answerer: &Arc<Answerer<C, U>>,
    stopping: &AtomicBool,
) where
    C: Clock + Send + Sync + 'static,
    U: Upstream + Send + Sync + 'static,
{
    // Each connection holds a clone: the count is the connections open.
    let open = Arc::new(());
    for stream in listener.incoming() {
        if stopping.load(Ordering::SeqCst) {
            return;
        }
        let Ok(stream) = stream else { continue };
        if Arc::strong_count(&open) > CONNECTIONS {
            continue;
        }
        let (answerer, open) = (answerer.clone(), open.clone());
        thread::spawn(move || {
            // The client closing or going quiet is how every connection ends.
            let _closed = converse(stream, &answerer);
            drop(open);
        });
    }
}

/// Answers the queries of one connection, each prefixed by its length (RFC 1035 §4.2.2).
fn converse<C: Clock, U: Upstream>(
    mut stream: TcpStream,
    answerer: &Answerer<C, U>,
) -> io::Result<()> {
    stream.set_read_timeout(Some(IDLE))?;
    stream.set_write_timeout(Some(IDLE))?;
    loop {
        let mut length = [0; 2];
        stream.read_exact(&mut length)?;
        let mut query = vec![0; usize::from(u16::from_be_bytes(length))];
        stream.read_exact(&mut query)?;
        let Some(answer) = answerer
            .locally(&query, Transport::Tcp)
            .or_else(|| answerer.ask_upstream(&query, Transport::Tcp))
        else {
            return Ok(());
        };
        let length = u16::try_from(answer.len()).map_err(|_| io::ErrorKind::InvalidData)?;
        stream.write_all(&[&length.to_be_bytes(), answer.as_slice()].concat())?;
    }
}
