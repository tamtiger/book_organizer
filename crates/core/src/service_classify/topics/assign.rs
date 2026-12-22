//! Manual assignment and tags.
use super::*;

impl Service {
    pub fn assign(&self, a: &AssignDto) -> Result<AssignResultDto, ErrorDto> {
        let store = self.store()?;
        if let Some(t) = a.topic_id {
            exists(&store, t)?;
        }
        let remember = match a.remember.as_deref() {
            None => None,
            Some(s) => Some(
                RuleKind::parse(s).ok_or_else(|| err("bad_remember", "Kiểu ghi nhớ phải là author hoặc folder."))?,
            ),
        };
        let tx = store.conn().unchecked_transaction().map_err(sqlite_err)?;
        let mut assigned = 0u64;
        let mut rules_added = 0u64;
        for (i, &fid) in a.file_ids.iter().enumerate() {
            let known: i64 = tx
                .query_row("SELECT COUNT(*) FROM files WHERE id = ?1", [fid], |r| r.get(0))
                .map_err(sqlite_err)?;
            if known == 0 {
                continue;
            }
            match a.topic_id {
                Some(t) => {
                    tx.execute(
                        "INSERT INTO assignments (file_id, topic_id, created_at, source) VALUES (?1, ?2, strftime('%s','now'), 'manual')
                         ON CONFLICT(file_id) DO UPDATE SET topic_id = excluded.topic_id, source = 'manual', batch = NULL",
                        params![fid, t],
                    )
                    .map_err(sqlite_err)?;
                    tx.execute(
                        "DELETE FROM file_tags WHERE file_id = ?1 AND topic_id = ?2",
                        params![fid, t],
                    )
                    .map_err(sqlite_err)?;
                }
                None => {
                    tx.execute("DELETE FROM assignments WHERE file_id = ?1", [fid])
                        .map_err(sqlite_err)?;
                    tx.execute("DELETE FROM file_tags WHERE file_id = ?1", [fid])
                        .map_err(sqlite_err)?;
                }
            }
            assigned += 1;
            if let (Some(kind), Some(t), 0) = (remember, a.topic_id, i) {
                let col = if kind == RuleKind::Author {
                    "author"
                } else {
                    "folder_hint"
                };
                let value: Option<String> = tx
                    .query_row(&format!("SELECT {col} FROM book_meta WHERE file_id = ?1"), [fid], |r| {
                        r.get(0)
                    })
                    .optional()
                    .map_err(sqlite_err)?
                    .flatten();
                let key = value.as_deref().map(rule_key).unwrap_or_default();
                if !key.is_empty() {
                    tx.execute(
                        "INSERT INTO topic_rules (kind, pattern, topic_id) VALUES (?1, ?2, ?3)
                         ON CONFLICT(kind, pattern) DO UPDATE SET topic_id = excluded.topic_id",
                        params![kind.as_str(), key, t],
                    )
                    .map_err(sqlite_err)?;
                    rules_added += 1;
                }
            }
        }
        tx.commit().map_err(sqlite_err)?;
        Ok(AssignResultDto { assigned, rules_added })
    }

    /// Adds or removes a secondary topic tag for files that already have a primary topic.
    pub fn tag_files(&self, t: &TagDto) -> Result<TagResultDto, ErrorDto> {
        let store = self.store()?;
        exists(&store, t.topic_id)?;
        let tx = store.conn().unchecked_transaction().map_err(sqlite_err)?;
        let mut updated = 0u64;
        for &fid in &t.file_ids {
            let known: i64 = tx
                .query_row("SELECT COUNT(*) FROM files WHERE id = ?1", [fid], |r| r.get(0))
                .map_err(sqlite_err)?;
            if known == 0 {
                continue;
            }
            let primary: Option<i64> = tx
                .query_row("SELECT topic_id FROM assignments WHERE file_id = ?1", [fid], |r| {
                    r.get(0)
                })
                .optional()
                .map_err(sqlite_err)?;
            let Some(primary) = primary else {
                return Err(err("no_assignment", "Hãy gán chủ đề chính trước khi gắn thẻ thể loại."));
            };
            if t.add {
                if primary == t.topic_id {
                    continue;
                }
                let n = tx
                    .execute(
                        "INSERT OR IGNORE INTO file_tags (file_id, topic_id, created_at)
                         VALUES (?1, ?2, strftime('%s','now'))",
                        params![fid, t.topic_id],
                    )
                    .map_err(sqlite_err)?;
                if n > 0 {
                    updated += 1;
                } else {
                    // the user now chose this tag too: it no longer goes with the bulk step that added it
                    tx.execute(
                        "UPDATE file_tags SET batch = NULL WHERE file_id = ?1 AND topic_id = ?2",
                        params![fid, t.topic_id],
                    )
                    .map_err(sqlite_err)?;
                }
            } else {
                let n = tx
                    .execute(
                        "DELETE FROM file_tags WHERE file_id = ?1 AND topic_id = ?2",
                        params![fid, t.topic_id],
                    )
                    .map_err(sqlite_err)?;
                if n > 0 {
                    updated += 1;
                }
            }
        }
        tx.commit().map_err(sqlite_err)?;
        Ok(TagResultDto { updated })
    }

    /// Assigns every file that sits directly in the same folder as `file_id`.
    pub fn assign_folder(&self, file_id: i64, topic_id: Option<i64>) -> Result<AssignResultDto, ErrorDto> {
        let (ids, _) = {
            let store = self.store()?;
            let path: String = store
                .conn()
                .query_row("SELECT path FROM files WHERE id = ?1", [file_id], |r| r.get(0))
                .optional()
                .map_err(sqlite_err)?
                .ok_or_else(|| err("unknown_file", "File không còn trong danh sách đã quét."))?;
            let parent = Path::new(&path).parent().map(Path::to_path_buf);
            let mut st = store
                .conn()
                .prepare("SELECT id, path FROM files WHERE status = 'ok'")
                .map_err(sqlite_err)?;
            let rows = st
                .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
                .map_err(sqlite_err)?
                .collect::<Result<Vec<_>, _>>()
                .map_err(sqlite_err)?;
            let ids: Vec<i64> = rows
                .into_iter()
                .filter(|(_, p)| Path::new(p).parent().map(Path::to_path_buf) == parent)
                .map(|(i, _)| i)
                .collect();
            (ids, ())
        };
        self.assign(&AssignDto {
            file_ids: ids,
            topic_id,
            remember: None,
        })
    }
}
