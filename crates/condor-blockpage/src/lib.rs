//! The local page a blocked site shows over HTTP (DE-5). On HTTPS the browser shows its own
//! error: Cóndor installs no certificate to get around it (ADR 0004).

mod page;
mod server;
mod strings;

pub use server::{BlockPageError, BlockPageServer};
