use crate::original_dns::{OriginalDnsError, OriginalDnsStore, Originals};

#[derive(Debug, Default)]
pub struct MemoryOriginalDns(pub Originals);

impl OriginalDnsStore for MemoryOriginalDns {
    fn load(&self) -> Result<Originals, OriginalDnsError> {
        Ok(self.0.clone())
    }

    fn save(&mut self, originals: &Originals) -> Result<(), OriginalDnsError> {
        self.0 = originals.clone();
        Ok(())
    }
}
