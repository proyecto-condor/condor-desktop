//! How long an answer may be kept, read from its records' TTLs (RFC 1035 §4).

const HEADER_LEN: usize = 12;
const TYPE_OPT: u16 = 41;
const TRUNCATED: u8 = 0x02;

/// Where the TTLs of a cacheable answer are, and the shortest of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Ttls {
    pub(crate) offsets: Vec<usize>,
    pub(crate) shortest: u32,
}

/// `None` when the answer must not be kept: an error, a truncated or empty one, or bytes that
/// cannot be read.
pub(crate) fn cacheable(answer: &[u8]) -> Option<Ttls> {
    let header: &[u8; HEADER_LEN] = answer.first_chunk()?;
    let [_, _, flags, codes, q0, q1, a0, a1, n0, n1, x0, x1] = *header;
    let count = |high, low| usize::from(u16::from_be_bytes([high, low]));
    if flags & TRUNCATED != 0 || codes & 0x0F != 0 || count(a0, a1) == 0 {
        return None;
    }

    let mut at = HEADER_LEN;
    for _ in 0..count(q0, q1) {
        at = after_name(answer, at)? + 4;
    }
    let mut offsets = Vec::new();
    let mut shortest = u32::MAX;
    for _ in 0..count(a0, a1) + count(n0, n1) + count(x0, x1) {
        at = after_name(answer, at)?;
        let fixed: &[u8; 10] = answer.get(at..)?.first_chunk()?;
        let [t0, t1, _, _, l0, l1, l2, l3, d0, d1] = *fixed;
        // An OPT record keeps flags where others keep the TTL.
        if u16::from_be_bytes([t0, t1]) != TYPE_OPT {
            offsets.push(at + 4);
            shortest = shortest.min(u32::from_be_bytes([l0, l1, l2, l3]));
        }
        at += fixed.len() + count(d0, d1);
    }
    (at <= answer.len() && shortest > 0 && !offsets.is_empty())
        .then_some(Ttls { offsets, shortest })
}

/// The position after the name that starts at `at`; a compression pointer ends it.
fn after_name(answer: &[u8], mut at: usize) -> Option<usize> {
    loop {
        match *answer.get(at)? {
            0 => return Some(at + 1),
            length if length >= 0xC0 => return Some(at + 2),
            length if length > 63 => return None,
            length => at += 1 + usize::from(length),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    /// An answer to `a.test` A with one record per TTL, after an OPT record.
    pub(crate) fn answer(flags: u8, code: u8, ttls: &[u32]) -> Vec<u8> {
        let records = u8::try_from(ttls.len()).unwrap();
        let mut bytes = vec![
            0,
            7,
            0x81 | flags,
            0x80 | code,
            0,
            1,
            0,
            records,
            0,
            0,
            0,
            1,
        ];
        bytes.extend_from_slice(b"\x01a\x04test\0\0\x01\0\x01");
        for ttl in ttls {
            bytes.extend_from_slice(&[0xC0, 12, 0, 1, 0, 1]);
            bytes.extend_from_slice(&ttl.to_be_bytes());
            bytes.extend_from_slice(&[0, 4, 192, 0, 2, 1]);
        }
        bytes.extend_from_slice(&[0, 0, 41, 0x10, 0, 0, 0, 0, 0, 0, 0]);
        bytes
    }

    #[test]
    fn takes_the_shortest_ttl_and_ignores_the_opt_record() {
        let ttls = cacheable(&answer(0, 0, &[300, 60])).unwrap();
        assert_eq!(ttls.shortest, 60);
        assert_eq!(ttls.offsets.len(), 2);
    }

    #[test]
    fn keeps_no_error_truncated_empty_or_expired_answer() {
        for bytes in [
            answer(0, 2, &[300]),
            answer(0, 3, &[300]),
            answer(TRUNCATED, 0, &[300]),
            answer(0, 0, &[]),
            answer(0, 0, &[0]),
        ] {
            assert_eq!(cacheable(&bytes), None);
        }
    }

    #[test]
    fn keeps_nothing_it_cannot_read_to_the_end() {
        let whole = answer(0, 0, &[300]);
        for length in 0..whole.len() {
            assert_eq!(cacheable(&whole[..length]), None, "{length}");
        }
    }
}
