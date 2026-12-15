mod tcp;
mod udp;

use std::net::{SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};

use condor_engine::Clock;

use crate::{Answerer, ResolverError, Upstream};

/// The resolver listening, over UDP and TCP, until it is dropped.
pub struct Server {
    stopping: Arc<AtomicBool>,
    addresses: Vec<SocketAddr>,
    listeners: Vec<JoinHandle<()>>,
}

impl Server {
    /// Listens on every address or on none, so the caller never points the system at a
    /// resolver that only half started.
    pub fn start<C, U>(
        listen: &[SocketAddr],
        answerer: Answerer<C, U>,
    ) -> Result<Self, ResolverError>
    where
        C: Clock + Send + Sync + 'static,
        U: Upstream + Send + Sync + 'static,
    {
        let sockets = listen
            .iter()
            .map(|&address| bind(address))
            .collect::<Result<Vec<_>, _>>()?;
        let answerer = Arc::new(answerer);
        let mut server = Self {
            stopping: Arc::default(),
            addresses: Vec::new(),
            listeners: Vec::new(),
        };
        for (address, udp, tcp) in sockets {
            server.addresses.push(address);
            let (answering, stopping) = (Arc::clone(&answerer), Arc::clone(&server.stopping));
            server.listeners.push(thread::spawn(move || {
                udp::serve(udp, &answering, &stopping);
            }));
            let (answering, stopping) = (Arc::clone(&answerer), Arc::clone(&server.stopping));
            server.listeners.push(thread::spawn(move || {
                tcp::serve(&tcp, &answering, &stopping);
            }));
        }
        Ok(server)
    }

    /// Where it listens, with the ports the system chose.
    pub fn addresses(&self) -> &[SocketAddr] {
        &self.addresses
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stopping.store(true, Ordering::SeqCst);
        // Both loops block on their socket: one empty datagram and one connection wake them.
        for &address in &self.addresses {
            let woken = UdpSocket::bind((address.ip(), 0))
                .and_then(|socket| socket.send_to(&[], address))
                .and_then(|_| TcpStream::connect(address));
            if woken.is_err() {
                // Joining a loop nothing can wake would hang the service's shutdown.
                return;
            }
        }
        for listener in self.listeners.drain(..) {
            // A listener that panicked has already stopped.
            let _ = listener.join();
        }
    }
}

fn bind(address: SocketAddr) -> Result<(SocketAddr, UdpSocket, TcpListener), ResolverError> {
    let bound = || {
        let udp = UdpSocket::bind(address)?;
        let address = udp.local_addr()?;
        Ok((address, udp, TcpListener::bind(address)?))
    };
    bound().map_err(|source| ResolverError::Listen { address, source })
}
