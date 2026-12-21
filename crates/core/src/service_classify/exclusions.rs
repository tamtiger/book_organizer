//! Paths hidden from classification only (the files stay in the library and dedupe).

use super::*;
use crate::scanner_roots::{path_key, under_any};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ExclusionRule {
    pub path: String,
    pub is_folder: bool,
}

pub(crate) fn is_excluded_path(path: &str, rules: &[ExclusionRule]) -> bool {
    let key = path_key(path);
    rules.iter().any(|r| {
        if r.is_folder {
            under_any(path, std::slice::from_ref(&r.path))
        } else {
            path_key(&r.path) == key
        }
    })
}

pub(crate) fn load_exclusion_rules(store: &crate::store::Store) -> Result<Vec<ExclusionRule>, ErrorDto> {
    let mut st = store
        .conn()
        .prepare("SELECT path, is_folder FROM classification_exclusions ORDER BY id")
        .map_err(sqlite_err)?;
    let rows = st
        .query_map([], |r| {
            Ok(ExclusionRule {
                path: r.get(0)?,
                is_folder: r.get::<_, i64>(1)? != 0,
            })
        })
        .map_err(sqlite_err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(sqlite_err)
}

fn kind_of(is_folder: bool) -> &'static str {
    if is_folder { "folder" } else { "file" }
}

fn hidden_count(store: &crate::store::Store, path: &str, is_folder: bool) -> Result<u64, ErrorDto> {
    let rule = ExclusionRule {
        path: path.to_string(),
        is_folder,
    };
    let mut st = store.conn().prepare("SELECT path FROM files").map_err(sqlite_err)?;
    let paths = st
        .query_map([], |r| r.get::<_, String>(0))
        .map_err(sqlite_err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(sqlite_err)?;
    Ok(paths
        .iter()
        .filter(|p| is_excluded_path(p, std::slice::from_ref(&rule)))
        .count() as u64)
}

impl Service {
    pub fn classification_exclusions(&self) -> Result<Vec<ClassificationExclusionDto>, ErrorDto> {
        let store = self.store()?;
        let mut st = store
            .conn()
            .prepare("SELECT id, path, is_folder, created_at FROM classification_exclusions ORDER BY id")
            .map_err(sqlite_err)?;
        let rows = st
            .query_map([], |r| {
                let is_folder = r.get::<_, i64>(2)? != 0;
                Ok(ClassificationExclusionDto {
                    id: r.get(0)?,
                    path: r.get(1)?,
                    kind: kind_of(is_folder).to_string(),
                    created_at: r.get(3)?,
                })
            })
            .map_err(sqlite_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(sqlite_err)
    }

    fn exclude_path(&self, path: &str, is_folder: bool) -> Result<ExclusionChangeDto, ErrorDto> {
        let store = self.store()?;
        let key = path_key(path);
        let tx = store.conn().unchecked_transaction().map_err(sqlite_err)?;
        let existing: Option<i64> = tx
            .query_row(
                "SELECT id FROM classification_exclusions WHERE path_key = ?1",
                [&key],
                |r| r.get(0),
            )
            .optional()
            .map_err(sqlite_err)?;
        let (id, added) = match existing {
            Some(id) => (id, false),
            None => {
                tx.execute(
                    "INSERT INTO classification_exclusions (path, path_key, is_folder, created_at)
                     VALUES (?1, ?2, ?3, strftime('%s','now'))",
                    params![path, key, i64::from(is_folder)],
                )
                .map_err(sqlite_err)?;
                (tx.last_insert_rowid(), true)
            }
        };
        tx.commit().map_err(sqlite_err)?;
        let hidden_files = hidden_count(&store, path, is_folder)?;
        Ok(ExclusionChangeDto {
            id,
            path: path.to_string(),
            kind: kind_of(is_folder).to_string(),
            added,
            hidden_files,
        })
    }

    pub fn exclude_file(&self, file_id: i64) -> Result<ExclusionChangeDto, ErrorDto> {
        let store = self.store()?;
        let path: String = store
            .conn()
            .query_row("SELECT path FROM files WHERE id = ?1", [file_id], |r| r.get(0))
            .optional()
            .map_err(sqlite_err)?
            .ok_or_else(|| err("unknown_file", "File không còn trong danh sách đã quét."))?;
        self.exclude_path(&path, false)
    }

    pub fn exclude_folder(&self, file_id: i64) -> Result<ExclusionChangeDto, ErrorDto> {
        let store = self.store()?;
        let path: String = store
            .conn()
            .query_row("SELECT path FROM files WHERE id = ?1", [file_id], |r| r.get(0))
            .optional()
            .map_err(sqlite_err)?
            .ok_or_else(|| err("unknown_file", "File không còn trong danh sách đã quét."))?;
        let parent = Path::new(&path)
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| p.to_string_lossy().into_owned())
            .ok_or_else(|| err("bad_path", "Không xác định được thư mục cha của file."))?;
        self.exclude_path(&parent, true)
    }

    pub fn restore_classification_exclusion(&self, id: i64) -> Result<(), ErrorDto> {
        let store = self.store()?;
        let n = store
            .conn()
            .execute("DELETE FROM classification_exclusions WHERE id = ?1", [id])
            .map_err(sqlite_err)?;
        if n == 0 {
            return Err(err("unknown_exclusion", "Mục loại trừ này không còn tồn tại."));
        }
        Ok(())
    }
}
