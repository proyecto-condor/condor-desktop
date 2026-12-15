//! The computer's DNS (DE-2): blocks what the core lists and hands the rest to the DNS the
//! system had before. No queried name is logged or leaves this process except to that DNS.

mod answer_cache;
mod answer_query;
mod block_answer;
mod blocklist;
mod error;
mod record_ttls;
mod server;
pub mod socket_upstream;

pub use answer_query::{Answerer, Transport, Upstream};
pub use block_answer::BlockPage;
pub use blocklist::Blocklist;
pub use error::ResolverError;
pub use server::Server;
