use std::collections::HashMap;

use crate::Transport;
use crate::record_ttls::{Ttls, cacheable};

/// A desktop asks for a few hundred names in an hour.
const CAPACITY: usize = 1_024;
/// Caps how long a moved site can be answered with its old address.
const LONGEST_SECONDS: u32 = 3_600;

struct Entry {
    answer: Vec<u8>,
    ttls: Ttls,
    stored_at: u64,
    lifetime: u64,
}

/// Answers kept while their TTL lasts. The key is the query without its id, and the transport:
/// an answer that only fits TCP must not be served over UDP.
#[derive(Default)]
pub(crate) struct AnswerCache {
    entries: HashMap<(Transport, Vec<u8>), Entry>,
}

impl AnswerCache {
    pub(crate) fn keep(&mut self, transport: Transport, query: &[u8], answer: &[u8], now: u64) {
        let (Some(body), Some(ttls)) = (query.get(2..), cacheable(answer)) else {
            return;
        };
        if self.entries.len() >= CAPACITY {
            self.entries
                .retain(|_, entry| now < entry.stored_at + entry.lifetime);
            if self.entries.len() >= CAPACITY {
                self.entries.clear();
            }
        }
        let lifetime = u64::from(ttls.shortest.min(LONGEST_SECONDS));
        let entry = Entry {
            answer: answer.to_vec(),
            ttls,
            stored_at: now,
            lifetime,
        };
        self.entries.insert((transport, body.to_vec()), entry);
    }

    /// The kept answer with the query's id and the TTLs that are left.
    pub(crate) fn get(&self, transport: Transport, query: &[u8], now: u64) -> Option<Vec<u8>> {
        let (id, body) = query.split_first_chunk::<2>()?;
        let entry = self.entries.get(&(transport, body.to_vec()))?;
        let age = now.saturating_sub(entry.stored_at);
        if age >= entry.lifetime {
            return None;
        }
        let mut answer = entry.answer.clone();
        answer.get_mut(..2)?.copy_from_slice(id);
        // Smaller than the lifetime, which fits in a u32.
        let age = age as u32;
        for &offset in &entry.ttls.offsets {
            let ttl: &mut [u8; 4] = answer.get_mut(offset..)?.first_chunk_mut()?;
            *ttl = u32::from_be_bytes(*ttl).saturating_sub(age).to_be_bytes();
        }
        Some(answer)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use crate::record_ttls::tests::answer;

    const QUERY: &[u8] = b"\x00\x09a.test";

    fn ttl_of(answer: &[u8]) -> u32 {
        let at = cacheable(answer).unwrap().offsets[0];
        u32::from_be_bytes(answer[at..at + 4].try_into().unwrap())
    }

    #[test]
    fn serves_with_the_new_id_and_the_time_that_is_left() {
        let mut cache = AnswerCache::default();
        cache.keep(Transport::Udp, QUERY, &answer(0, 0, &[300]), 1_000);
        let served = cache.get(Transport::Udp, b"\x00\x2aa.test", 1_100).unwrap();
        assert_eq!(served[..2], [0, 0x2a]);
        assert_eq!(ttl_of(&served), 200);
    }

    #[test]
    fn forgets_when_the_ttl_runs_out_or_an_hour_passes() {
        let mut cache = AnswerCache::default();
        cache.keep(Transport::Udp, QUERY, &answer(0, 0, &[300]), 1_000);
        assert_eq!(cache.get(Transport::Udp, QUERY, 1_300), None);
        cache.keep(Transport::Udp, QUERY, &answer(0, 0, &[86_400]), 1_000);
        assert_eq!(cache.get(Transport::Udp, QUERY, 4_600), None);
    }

    #[test]
    fn keeps_each_transport_apart() {
        let mut cache = AnswerCache::default();
        cache.keep(Transport::Tcp, QUERY, &answer(0, 0, &[300]), 1_000);
        assert_eq!(cache.get(Transport::Udp, QUERY, 1_000), None);
    }

    #[test]
    fn stays_bounded() {
        let mut cache = AnswerCache::default();
        for name in 0..3 * CAPACITY {
            let query = format!("\0\0{name}").into_bytes();
            cache.keep(Transport::Udp, &query, &answer(0, 0, &[300]), 1_000);
            assert!(cache.entries.len() <= CAPACITY);
        }
    }
}
