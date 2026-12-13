//! "New books": files first seen after the user last cleared the list, and the folders of the last
//! scan (so a watcher can repeat it without asking again).

use std::path::PathBuf;

use crate::service::{ErrorDto, Service, sqlite_err};
use crate::settings::{kv_get, kv_set};
use crate::store::{Result as StoreResult, Store};

const REVIEWED: &str = "reviewed_run";
const ROOTS: &str = "last_scan_roots";
const EXCLUDES: &str = "last_scan_excludes";

/// Files whose `first_run` is greater than this are new. A library that was never scanned reports
/// `i64::MAX` so nothing counts as new before the first scan finishes.
pub(crate) fn reviewed_run(store: &Store) -> i64 {
    kv_get(store, REVIEWED).and_then(|v| v.parse().ok()).unwrap_or(i64::MAX)
}

/// Called after every completed scan: remember the folders, and make the very first scan the
/// baseline so a whole existing library is not shown as "new".
pub(crate) fn after_scan(store: &Store, roots: &[PathBuf], excludes: &[String]) -> StoreResult<()> {
    let list: Vec<String> = roots.iter().map(|r| r.to_string_lossy().into_owned()).collect();
    kv_set(store, ROOTS, &serde_json::to_string(&list).expect("roots serialise"))?;
    kv_set(
        store,
        EXCLUDES,
        &serde_json::to_string(excludes).expect("excludes serialise"),
    )?;
    if kv_get(store, REVIEWED).is_none() {
        let last: i64 = store
            .conn()
            .query_row("SELECT COALESCE(MAX(id), 0) FROM scan_runs", [], |r| r.get(0))?;
        kv_set(store, REVIEWED, &last.to_string())?;
    }
    Ok(())
}

impl Service {
    /// The folders of the last completed scan (empty before the first).
    pub fn last_scan_roots(&self) -> std::result::Result<Vec<String>, ErrorDto> {
        let store = self.store()?;
        Ok(kv_get(&store, ROOTS)
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default())
    }

    /// The exclusion patterns of the last completed scan.
    pub fn last_scan_excludes(&self) -> std::result::Result<Vec<String>, ErrorDto> {
        let store = self.store()?;
        Ok(kv_get(&store, EXCLUDES)
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default())
    }

    /// Clears the "new books" list: everything seen so far counts as reviewed.
    pub fn mark_new_reviewed(&self) -> std::result::Result<(), ErrorDto> {
        let store = self.store()?;
        let last: i64 = store
            .conn()
            .query_row("SELECT COALESCE(MAX(id), 0) FROM scan_runs", [], |r| r.get(0))
            .map_err(sqlite_err)?;
        kv_set(&store, REVIEWED, &last.to_string()).map_err(crate::service::store_err)
    }
}
