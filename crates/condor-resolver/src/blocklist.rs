use std::sync::{Mutex, MutexGuard, PoisonError, RwLock};

use condor_engine::{
    Clock, SignalBuffer, SignalSink, SinkError, ThreatList, Verdict, check_domain, flush_signals,
    record_block,
};

/// Enough for a week of heavy blocking offline; the oldest signal goes first.
const SIGNAL_CAPACITY: usize = 1_024;

/// The list in use and the signals its blocks leave. The service replaces the list and sends
/// the signals while the resolver asks.
pub struct Blocklist<C> {
    list: RwLock<Option<ThreatList>>,
    signals: Mutex<SignalBuffer>,
    clock: C,
}

impl<C: Clock> Blocklist<C> {
    /// Blocks nothing until it gets a list.
    pub fn new(clock: C) -> Self {
        Self {
            list: RwLock::new(None),
            signals: Mutex::new(SignalBuffer::new(SIGNAL_CAPACITY)),
            clock,
        }
    }

    pub fn replace(&self, list: ThreatList) {
        *self.list.write().unwrap_or_else(PoisonError::into_inner) = Some(list);
    }

    /// `true` when `name` is listed; the block is recorded as `{ hash, hour }`.
    pub(crate) fn blocks(&self, name: &str) -> bool {
        let verdict = self
            .list
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .map_or(Verdict::Allow, |list| check_domain(list, name));
        let Verdict::Block { listed } = verdict else {
            return false;
        };
        record_block(&mut self.signals(), &self.clock, listed);
        true
    }

    pub fn flush(&self, sink: &mut impl SignalSink) -> Result<(), SinkError> {
        flush_signals(&mut self.signals(), sink)
    }

    pub(crate) fn now(&self) -> u64 {
        self.clock.unix_seconds()
    }

    fn signals(&self) -> MutexGuard<'_, SignalBuffer> {
        self.signals.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
