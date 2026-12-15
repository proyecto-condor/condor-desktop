use crate::{Transport, Upstream};

/// Answers every query with the same record, or never.
#[derive(Debug, Clone)]
pub struct FixedUpstream(pub Option<Vec<u8>>);

impl Upstream for FixedUpstream {
    fn ask(&self, query: &[u8], _: Transport) -> Option<Vec<u8>> {
        let mut answer = self.0.clone()?;
        answer.get_mut(..2)?.copy_from_slice(query.get(..2)?);
        Some(answer)
    }
}
