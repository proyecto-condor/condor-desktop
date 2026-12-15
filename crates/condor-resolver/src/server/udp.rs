use std::net::{SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, sync_channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use condor_engine::Clock;

use crate::{Answerer, Transport, Upstream};

const QUERY_CAPACITY: usize = 4_096;
/// Few threads and a short queue: a dropped query is asked again by whoever sent it.
const FORWARDERS: usize = 8;
const QUEUE: usize = 128;

type Waiting = (Vec<u8>, SocketAddr);

/// Answers here what needs no network; the rest waits for a forwarder.
pub(super) fn serve<C, U>(socket: UdpSocket, answerer: &Arc<Answerer<C, U>>, stopping: &AtomicBool)
where
    C: Clock + Send + Sync + 'static,
    U: Upstream + Send + Sync + 'static,
{
    let socket = Arc::new(socket);
    let (queue, waiting) = sync_channel::<Waiting>(QUEUE);
    let waiting = Arc::new(Mutex::new(waiting));
    let forwarders: Vec<_> = (0..FORWARDERS)
        .map(|_| {
            let (socket, waiting, answerer) = (socket.clone(), waiting.clone(), answerer.clone());
            thread::spawn(move || forward(&socket, &waiting, &answerer))
        })
        .collect();
    let mut buffer = [0; QUERY_CAPACITY];
    while !stopping.load(Ordering::SeqCst) {
        // Windows reports here that an earlier client had gone: the next query still counts.
        let Ok((length, client)) = socket.recv_from(&mut buffer) else {
            continue;
        };
        let Some(query) = buffer.get(..length) else {
            continue;
        };
        match answerer.locally(query, Transport::Udp) {
            Some(answer) => reply(&socket, &answer, client),
            None => {
                let _full = queue.try_send((query.to_vec(), client));
            }
        }
    }
    // The forwarders hold the port too: wait for them so it is free once the server is gone.
    drop(queue);
    for forwarder in forwarders {
        // One that panicked has already stopped.
        let _ = forwarder.join();
    }
}

fn forward<C: Clock, U: Upstream>(
    socket: &UdpSocket,
    waiting: &Mutex<Receiver<Waiting>>,
    answerer: &Answerer<C, U>,
) {
    loop {
        let next = waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .recv();
        let Ok((query, client)) = next else {
            return;
        };
        if let Some(answer) = answerer.ask_upstream(&query, Transport::Udp) {
            reply(socket, &answer, client);
        }
    }
}

/// A reply that cannot be sent is a lost packet: the client asks again.
fn reply(socket: &UdpSocket, answer: &[u8], client: SocketAddr) {
    let _lost = socket.send_to(answer, client);
}
