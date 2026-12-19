//! Composition root: the only place that names concrete adapters.

mod keep_running;
mod log;
mod original_dns;
mod original_dns_file;
mod protect_dns;
mod refresh_list;
mod restore_dns;

use std::env;
use std::fs;
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender};
use std::time::Duration;

use condor_adapters::file_list_source::FileListSource;
use condor_adapters::file_list_store::FileListStore;
use condor_adapters::local_signal_sink::LocalSignalSink;
use condor_adapters::system_clock::SystemClock;
use condor_blockpage::BlockPageServer;
use condor_platform::{CurrentPlatform, Family, Signal, data_folder, host, watch_network};
use condor_resolver::socket_upstream::SocketUpstream;
use condor_resolver::{Answerer, BlockPage, Blocklist, Server};

use crate::keep_running::keep_running;
use crate::log::Log;
use crate::original_dns_file::OriginalDnsFile;
use crate::protect_dns::{Forwarding, protect_dns};
use crate::refresh_list::{refresh_list, use_kept_list};
use crate::restore_dns::restore_dns;

const NAME: &str = "condor-desktop";
const DNS_PORT: u16 = 53;
const HTTP_PORT: u16 = 80;
const SYNC_EVERY: Duration = Duration::from_secs(6 * 60 * 60);
/// The list shipped beside the program. `condor-backend` does not distribute signed lists yet.
const SHIPPED_LIST: &str = "threat-list";

impl Forwarding for SocketUpstream {
    fn forward_to(&self, servers: &[IpAddr]) {
        self.use_servers(
            servers
                .iter()
                .map(|&server| SocketAddr::new(server, DNS_PORT))
                .collect(),
        );
    }
}

/// With no argument it is the service; `restore-dns` is what uninstalling runs.
fn main() -> ExitCode {
    let done = match env::args().nth(1).as_deref() {
        None => host(NAME, serve).is_ok(),
        Some("restore-dns") => restore(),
        Some(_) => false,
    };
    if done {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn saved_dns(folder: &Path) -> OriginalDnsFile {
    OriginalDnsFile::new(folder.join("original-dns"))
}

fn restore() -> bool {
    data_folder()
        .is_ok_and(|folder| restore_dns(&CurrentPlatform, &mut saved_dns(&folder)) == Ok(0))
}

fn loopback(port: u16) -> [SocketAddr; 2] {
    [Family::V4, Family::V6].map(|family| (family.loopback(), port).into())
}

fn shipped_list() -> PathBuf {
    let program = env::current_exe().unwrap_or_default();
    program.with_file_name(SHIPPED_LIST)
}

fn serve(signals: Sender<Signal>, received: Receiver<Signal>) {
    let Ok(folder) = data_folder() else {
        return;
    };
    let created = fs::create_dir_all(&folder);
    let log = Log::open(folder.join("condor-desktop.log"));
    if let Err(error) = created {
        log.note(format_args!("the data folder cannot be created: {error}"));
        return;
    }
    let platform = CurrentPlatform;
    let mut originals = saved_dns(&folder);
    let restore = |originals: &mut OriginalDnsFile| match restore_dns(&platform, originals) {
        Ok(0) => {}
        Ok(left) => log.note(format_args!("{left} DNS settings could not be restored")),
        Err(error) => log.note(error),
    };

    let blocklist = Arc::new(Blocklist::new(SystemClock));
    let upstream = Arc::new(SocketUpstream::new(vec![]));
    // Blocking does not depend on the page: with port 80 taken, the site just does not open.
    let page = BlockPageServer::start(&loopback(HTTP_PORT));
    let page = page.map_err(|error| log.note(error)).ok();
    let blocked_to = page
        .as_ref()
        .map_or(BlockPage::NOWHERE, |_| BlockPage::default());
    let answerer = Answerer::new(blocklist.clone(), upstream.clone(), blocked_to);
    // Without the resolver the computer must not be left pointing at it.
    let server = match Server::start(&loopback(DNS_PORT), answerer) {
        Ok(server) => server,
        Err(error) => {
            log.note(error);
            restore(&mut originals);
            return;
        }
    };
    let watch = match watch_network(signals) {
        Ok(watch) => watch,
        Err(error) => {
            log.note(error);
            restore(&mut originals);
            return;
        }
    };

    let mut source = FileListSource::new(shipped_list());
    let mut lists = FileListStore::new(folder.join("list"));
    let mut sink = LocalSignalSink::default();
    let mut version = use_kept_list(&lists, &blocklist).unwrap_or_else(|error| {
        log.note(error);
        None
    });
    keep_running(
        &received,
        SYNC_EVERY,
        // The watch reports once when it starts: that first report protects the computer.
        || match protect_dns(&platform, &mut originals, upstream.as_ref()) {
            Ok(0) => {}
            Ok(refused) => log.note(format_args!("{refused} adapters refused the DNS")),
            Err(error) => {
                log.note(error);
                restore(&mut originals);
            }
        },
        || {
            if let Err(error) = refresh_list(&mut version, &mut source, &mut lists, &blocklist) {
                log.note(error);
            }
            if let Err(error) = blocklist.flush(&mut sink) {
                log.note(error);
            }
        },
    );

    restore(&mut originals);
    drop(watch);
    drop(server);
    drop(page);
}
