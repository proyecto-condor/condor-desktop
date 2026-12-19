#[cfg(test)]
pub mod fake;

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::PathBuf;

use crate::original_dns::{self, OriginalDnsError, OriginalDnsStore, Originals};

/// Keeps them in one file, replaced whole so a crash never leaves half of it.
pub struct OriginalDnsFile {
    path: PathBuf,
}

impl OriginalDnsFile {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    fn write_then_rename(&self, text: &str) -> io::Result<()> {
        let temporary = self.path.with_extension("tmp");
        let mut file = File::create(&temporary)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        fs::rename(&temporary, &self.path)
    }
}

impl OriginalDnsStore for OriginalDnsFile {
    fn load(&self) -> Result<Originals, OriginalDnsError> {
        match fs::read_to_string(&self.path) {
            Ok(text) => original_dns::read(&text).ok_or(OriginalDnsError::Unreadable),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Originals::new()),
            Err(_) => Err(OriginalDnsError::Unreadable),
        }
    }

    fn save(&mut self, originals: &Originals) -> Result<(), OriginalDnsError> {
        self.write_then_rename(&original_dns::write(originals))
            .map_err(|_| OriginalDnsError::Unwritable)
    }
}
