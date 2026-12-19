use std::sync::mpsc::Sender;

use netwatcher::{WatchHandle, watch_interfaces_with_callback};

use crate::{PlatformError, Signal};

/// Watches while it is kept.
pub struct NetworkWatch {
    _handle: WatchHandle,
}

/// Sends `NetworkChanged` when an adapter or an address appears or goes, and once at the start.
/// The system calls, so nothing polls.
pub fn watch_network(signals: Sender<Signal>) -> Result<NetworkWatch, PlatformError> {
    watch_interfaces_with_callback(move |_| {
        // Nobody listening means the service is stopping.
        let _stopping = signals.send(Signal::NetworkChanged);
    })
    .map(|handle| NetworkWatch { _handle: handle })
    .map_err(|_| PlatformError::Watch)
}
