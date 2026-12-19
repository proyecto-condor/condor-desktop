//! Keeps the threat list up to date (DE-7).

use condor_engine::{Clock, ListSource, ListStore, StoreError, SyncError, sync_list};
use condor_resolver::Blocklist;

/// Starts with the list kept from the last run. Returns its version.
pub fn use_kept_list(
    store: &impl ListStore,
    blocklist: &Blocklist<impl Clock>,
) -> Result<Option<u64>, StoreError> {
    Ok(store.load()?.map(|kept| {
        blocklist.replace(kept.list);
        kept.version
    }))
}

/// Takes a newer list when there is one. On any error the current one stays (CO-4).
pub fn refresh_list(
    version: &mut Option<u64>,
    source: &mut impl ListSource,
    store: &mut impl ListStore,
    blocklist: &Blocklist<impl Clock>,
) -> Result<(), SyncError> {
    if let Some(newer) = sync_list(*version, source, store)? {
        *version = Some(newer.version);
        blocklist.replace(newer.list);
    }
    Ok(())
}
