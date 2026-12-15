use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use condor_dns::Query;
use condor_engine::Clock;

use crate::answer_cache::AnswerCache;
use crate::block_answer::{self, BlockPage, is_doh_canary};
use crate::blocklist::Blocklist;

/// The largest answer `condor-dns` writes.
const ANSWER_CAPACITY: usize = 512;

/// How the query arrived, and so how it goes on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Transport {
    Udp,
    Tcp,
}

/// The DNS the system had before Cóndor.
pub trait Upstream {
    /// `None` when no server answers, as with any lost DNS packet.
    fn ask(&self, query: &[u8], transport: Transport) -> Option<Vec<u8>>;
}

/// So that whoever changes the servers can keep a hold of the upstream in use.
impl<U: Upstream + ?Sized> Upstream for Arc<U> {
    fn ask(&self, query: &[u8], transport: Transport) -> Option<Vec<u8>> {
        (**self).ask(query, transport)
    }
}

/// Answers one query, in two steps so that only the second one waits for the network.
pub struct Answerer<C, U> {
    blocklist: Arc<Blocklist<C>>,
    cache: Mutex<AnswerCache>,
    upstream: U,
    block_page: BlockPage,
}

impl<C: Clock, U: Upstream> Answerer<C, U> {
    pub fn new(blocklist: Arc<Blocklist<C>>, upstream: U, block_page: BlockPage) -> Self {
        Self {
            blocklist,
            cache: Mutex::default(),
            upstream,
            block_page,
        }
    }

    /// The answer that needs no network: a block or a kept one. What cannot be read is left
    /// for the upstream to answer (CO-6).
    pub(crate) fn locally(&self, query: &[u8], transport: Transport) -> Option<Vec<u8>> {
        if let Ok(parsed) = Query::parse(query) {
            let mut answer = [0; ANSWER_CAPACITY];
            let written = if is_doh_canary(parsed.name()) {
                Some(parsed.write_nxdomain(&mut answer))
            } else if self.blocklist.blocks(parsed.name()) {
                Some(block_answer::blocked(&parsed, self.block_page, &mut answer))
            } else {
                None
            };
            if let Some(written) = written {
                return answer.get(..written.ok()?).map(<[u8]>::to_vec);
            }
        }
        self.cache().get(transport, query, self.blocklist.now())
    }

    pub(crate) fn ask_upstream(&self, query: &[u8], transport: Transport) -> Option<Vec<u8>> {
        let answer = self.upstream.ask(query, transport)?;
        self.cache()
            .keep(transport, query, &answer, self.blocklist.now());
        Some(answer)
    }

    fn cache(&self) -> MutexGuard<'_, AnswerCache> {
        self.cache.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;
    use crate::record_ttls::tests::answer;
    use crate::socket_upstream::fake::FixedUpstream;

    struct ManualClock(Arc<AtomicU64>);

    impl Clock for ManualClock {
        fn unix_seconds(&self) -> u64 {
            self.0.load(Ordering::SeqCst)
        }
    }

    fn answerer(reply: Option<Vec<u8>>) -> (Answerer<ManualClock, FixedUpstream>, Arc<AtomicU64>) {
        let time = Arc::new(AtomicU64::new(1_000));
        let blocklist = Arc::new(Blocklist::new(ManualClock(time.clone())));
        let answerer = Answerer::new(blocklist, FixedUpstream(reply), BlockPage::default());
        (answerer, time)
    }

    /// `a.test` A, the question `answer` replies to.
    const QUERY: &[u8] = b"\0\x07\x01\0\0\x01\0\0\0\0\0\0\x01a\x04test\0\0\x01\0\x01";

    #[test]
    fn keeps_an_upstream_answer_for_its_ttl() {
        let (answerer, time) = answerer(Some(answer(0, 0, &[60])));
        assert_eq!(answerer.locally(QUERY, Transport::Udp), None);
        assert!(answerer.ask_upstream(QUERY, Transport::Udp).is_some());

        time.store(1_059, Ordering::SeqCst);
        assert!(answerer.locally(QUERY, Transport::Udp).is_some());

        time.store(1_060, Ordering::SeqCst);
        assert_eq!(answerer.locally(QUERY, Transport::Udp), None);
    }

    #[test]
    fn keeps_nothing_when_the_upstream_is_silent() {
        let (answerer, _) = answerer(None);
        assert_eq!(answerer.ask_upstream(QUERY, Transport::Udp), None);
        assert_eq!(answerer.locally(QUERY, Transport::Udp), None);
    }
}
