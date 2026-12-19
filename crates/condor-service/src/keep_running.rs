//! When the service does what: on each change of the network, and on the clock.

use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use condor_platform::Signal;

/// Sleeps until the network changes or `every` passes, and returns when told to stop.
/// Changes that piled up are handled once.
pub fn keep_running(
    signals: &Receiver<Signal>,
    every: Duration,
    mut on_network_change: impl FnMut(),
    mut on_time: impl FnMut(),
) {
    on_time();
    let mut due = Instant::now() + every;
    loop {
        match signals.recv_timeout(due.saturating_duration_since(Instant::now())) {
            Ok(Signal::NetworkChanged) => {
                let stop = signals.try_iter().any(|signal| signal == Signal::Stop);
                if stop {
                    return;
                }
                on_network_change();
            }
            Err(RecvTimeoutError::Timeout) => {
                on_time();
                due = Instant::now() + every;
            }
            Ok(Signal::Stop) | Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use std::sync::mpsc::channel;

    use super::*;

    fn changes_seen(signals: &[Signal]) -> usize {
        let (sender, receiver) = channel();
        for &signal in signals {
            sender.send(signal).unwrap();
        }
        drop(sender);
        let mut seen = 0;
        keep_running(&receiver, Duration::from_secs(60), || seen += 1, || {});
        seen
    }

    #[test]
    fn handles_piled_up_changes_once() {
        let changed = Signal::NetworkChanged;
        assert_eq!(changes_seen(&[changed, changed, changed]), 1);
    }

    #[test]
    fn stops_without_touching_the_dns_again() {
        assert_eq!(changes_seen(&[Signal::NetworkChanged, Signal::Stop]), 0);
    }
}
