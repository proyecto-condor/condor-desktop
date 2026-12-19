//! What went wrong, in a small file. A queried name never gets here.

use std::fmt::Display;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

use condor_adapters::system_clock::SystemClock;
use condor_engine::Clock;

const LARGEST_BYTES: u64 = 256 * 1_024;

pub struct Log {
    path: PathBuf,
}

impl Log {
    /// Starts over once the file is large.
    pub fn open(path: PathBuf) -> Self {
        if fs::metadata(&path).is_ok_and(|file| file.len() > LARGEST_BYTES) {
            let _still_large = fs::remove_file(&path);
        }
        Self { path }
    }

    pub fn note(&self, message: impl Display) {
        // With nowhere to write there is nowhere to report that either.
        let _lost = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .and_then(|mut file| writeln!(file, "{} {message}", SystemClock.unix_seconds()));
    }
}
