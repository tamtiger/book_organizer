//! The scan roots as the user sees them: which are online, and forgetting one that is gone.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::scanner_roots::{fold_case, mark_offline};
use crate::service::{ErrorDto, Service, sqlite_err, store_err};
use crate::settings::{kv_get, kv_set};

/// A scan folder known to the index.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RootDto {
    pub id: i64,
    pub path: String,
    /// False when the folder could not be reached at the last check.
    pub online: bool,
}

impl Service {
    /// Every folder the index knows, by path.
    pub fn roots(&self) -> Result<Vec<RootDto>, ErrorDto> {
        let store = self.store()?;
        let mut st = store
            .conn()
            .prepare("SELECT id, path, online FROM roots ORDER BY path")
            .map_err(sqlite_err)?;
        let rows = st
            .query_map([], |r| {
                Ok(RootDto {
                    id: r.get(0)?,
                    path: r.get(1)?,
                    online: r.get::<_, i64>(2)? != 0,
                })
            })
            .map_err(sqlite_err)?
            .collect::<Result<_, _>>()
            .map_err(sqlite_err)?;
        Ok(rows)
    }

    /// Records that these folders could not be reached (known ones only; their rows are kept).
    pub fn mark_roots_offline(&self, roots: &[PathBuf]) -> Result<(), ErrorDto> {
        let store = self.store()?;
        mark_offline(store.conn(), roots).map_err(sqlite_err)
    }

    /// Forgets a folder that is no longer reachable: its rows (and the topics and notes attached
    /// to them) leave the index. Nothing on disk is touched. Only for roots marked offline.
    pub fn forget_root(&self, root_id: i64) -> Result<(), ErrorDto> {
        let store = self.store()?;
        let conn = store.conn();
        let row: Option<(String, i64)> = conn
            .query_row("SELECT path, online FROM roots WHERE id = ?1", [root_id], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .ok();
        let Some((path, online)) = row else {
            return Err(ErrorDto::new("unknown_root", "Thư mục này không có trong danh sách."));
        };
        if online != 0 {
            return Err(ErrorDto::new(
                "root_online",
                "Thư mục này đang truy cập được, chỉ có thể quên thư mục đang ngoại tuyến.",
            ));
        }
        conn.execute_batch("BEGIN").map_err(sqlite_err)?;
        let done = (|| -> rusqlite::Result<()> {
            conn.execute("DELETE FROM files WHERE root_id = ?1", [root_id])?;
            conn.execute("DELETE FROM roots WHERE id = ?1", [root_id])?;
            Ok(())
        })();
        match done {
            Ok(()) => conn.execute_batch("COMMIT").map_err(sqlite_err)?,
            Err(e) => {
                let _ = conn.execute_batch("ROLLBACK");
                return Err(sqlite_err(e));
            }
        }
        // The watcher repeats the remembered folders: drop this one from them too.
        if let Some(json) = kv_get(&store, crate::service_new::ROOTS).map_err(store_err)?
            && let Ok(list) = serde_json::from_str::<Vec<String>>(&json)
        {
            let key = fold_case(&path);
            let kept: Vec<&String> = list.iter().filter(|p| fold_case(p) != key).collect();
            if kept.len() != list.len() {
                kv_set(
                    &store,
                    crate::service_new::ROOTS,
                    &serde_json::to_string(&kept).expect("roots serialise"),
                )
                .map_err(store_err)?;
            }
        }
        Ok(())
    }
}
