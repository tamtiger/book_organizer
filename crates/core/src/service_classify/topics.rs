//! Topic CRUD and assignment (`impl Service`).
use super::*;
use unicode_normalization::UnicodeNormalization;

impl Service {
    pub fn topics(&self) -> Result<Vec<TopicDto>, ErrorDto> {
        let store = self.store()?;
        topics_of(&store)
    }

    /// Creates the starter Vietnamese topics, only when there are none yet.
    pub fn apply_template(&self) -> Result<Vec<TopicDto>, ErrorDto> {
        let store = self.store()?;
        let n: i64 = store
            .conn()
            .query_row("SELECT COUNT(*) FROM topics", [], |r| r.get(0))
            .map_err(sqlite_err)?;
        if n == 0 {
            let tx = store.conn().unchecked_transaction().map_err(sqlite_err)?;
            for (i, (name, kws)) in TEMPLATE_VI.iter().enumerate() {
                tx.execute(
                    "INSERT INTO topics (name, keywords, position) VALUES (?1, ?2, ?3)",
                    params![name, kws.join(","), i as i64],
                )
                .map_err(sqlite_err)?;
            }
            tx.commit().map_err(sqlite_err)?;
        }
        topics_of(&store)
    }

    pub fn add_topic(&self, name: &str, parent_id: Option<i64>, keywords: &[String]) -> Result<TopicDto, ErrorDto> {
        let name = clean_name(name)?;
        let store = self.store()?;
        if let Some(p) = parent_id {
            exists(&store, p)?;
        }
        check_unique(&store, &name, parent_id, None)?;
        let pos: i64 = store
            .conn()
            .query_row(
                "SELECT COALESCE(MAX(position), -1) + 1 FROM topics WHERE COALESCE(parent_id, 0) = COALESCE(?1, 0)",
                [parent_id],
                |r| r.get(0),
            )
            .map_err(sqlite_err)?;
        store
            .conn()
            .execute(
                "INSERT INTO topics (name, parent_id, keywords, position) VALUES (?1, ?2, ?3, ?4)",
                params![name, parent_id, keywords.join(","), pos],
            )
            .map_err(sqlite_err)?;
        let id = store.conn().last_insert_rowid();
        topics_of(&store)?
            .into_iter()
            .find(|t| t.id == id)
            .ok_or_else(unknown_topic)
    }

    pub fn rename_topic(&self, id: i64, name: &str) -> Result<(), ErrorDto> {
        let name = clean_name(name)?;
        let store = self.store()?;
        let parent: Option<i64> = store
            .conn()
            .query_row("SELECT parent_id FROM topics WHERE id = ?1", [id], |r| r.get(0))
            .optional()
            .map_err(sqlite_err)?
            .ok_or_else(unknown_topic)?;
        check_unique(&store, &name, parent, Some(id))?;
        store
            .conn()
            .execute("UPDATE topics SET name = ?1 WHERE id = ?2", params![name, id])
            .map_err(sqlite_err)?;
        Ok(())
    }

    pub fn set_topic_keywords(&self, id: i64, keywords: &[String]) -> Result<(), ErrorDto> {
        let store = self.store()?;
        exists(&store, id)?;
        let kws: Vec<String> = keywords
            .iter()
            .map(|k| k.replace(',', " ").split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|k| !k.is_empty())
            .collect();
        store
            .conn()
            .execute(
                "UPDATE topics SET keywords = ?1 WHERE id = ?2",
                params![kws.join(","), id],
            )
            .map_err(sqlite_err)?;
        Ok(())
    }

    /// Deletes a topic with its assignments and learned rules; refused while it has sub-topics.
    pub fn delete_topic(&self, id: i64) -> Result<(), ErrorDto> {
        let store = self.store()?;
        exists(&store, id)?;
        let kids: i64 = store
            .conn()
            .query_row("SELECT COUNT(*) FROM topics WHERE parent_id = ?1", [id], |r| r.get(0))
            .map_err(sqlite_err)?;
        if kids > 0 {
            return Err(err(
                "topic_has_children",
                "Chủ đề còn chủ đề con: hãy xóa hoặc chuyển chủ đề con trước.",
            ));
        }
        store
            .conn()
            .execute("DELETE FROM topics WHERE id = ?1", [id])
            .map_err(sqlite_err)?;
        Ok(())
    }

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
                Some(t) => tx.execute(
                    "INSERT INTO assignments (file_id, topic_id, created_at) VALUES (?1, ?2, strftime('%s','now'))
                     ON CONFLICT(file_id) DO UPDATE SET topic_id = excluded.topic_id",
                    params![fid, t],
                ),
                None => tx.execute("DELETE FROM assignments WHERE file_id = ?1", [fid]),
            }
            .map_err(sqlite_err)?;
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

pub(super) fn exists(store: &crate::store::Store, id: i64) -> Result<(), ErrorDto> {
    let n: i64 = store
        .conn()
        .query_row("SELECT COUNT(*) FROM topics WHERE id = ?1", [id], |r| r.get(0))
        .map_err(sqlite_err)?;
    if n == 0 { Err(unknown_topic()) } else { Ok(()) }
}

pub(super) fn check_unique(
    store: &crate::store::Store,
    name: &str,
    parent: Option<i64>,
    except: Option<i64>,
) -> Result<(), ErrorDto> {
    // SQLite's NOCASE folds ASCII only, so compare here: NFC and Unicode lowercase.
    let fold = |s: &str| s.nfc().collect::<String>().to_lowercase();
    let want = fold(name);
    let mut st = store
        .conn()
        .prepare("SELECT name FROM topics WHERE COALESCE(parent_id, 0) = COALESCE(?1, 0) AND id != COALESCE(?2, -1)")
        .map_err(sqlite_err)?;
    let names = st
        .query_map(params![parent, except], |r| r.get::<_, String>(0))
        .map_err(sqlite_err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(sqlite_err)?;
    let n = names.iter().filter(|x| fold(x) == want).count();
    if n > 0 {
        Err(err("topic_exists", "Đã có chủ đề cùng tên ở cấp này."))
    } else {
        Ok(())
    }
}

pub(super) fn topics_of(store: &crate::store::Store) -> Result<Vec<TopicDto>, ErrorDto> {
    let mut st = store
        .conn()
        .prepare(
            "SELECT id, name, parent_id, keywords, position FROM topics ORDER BY COALESCE(parent_id, 0), position, id",
        )
        .map_err(sqlite_err)?;
    let rows = st
        .query_map([], |r| {
            Ok(TopicDto {
                id: r.get(0)?,
                name: r.get(1)?,
                parent_id: r.get(2)?,
                keywords: split_keywords(&r.get::<_, String>(3)?),
                position: r.get(4)?,
            })
        })
        .map_err(sqlite_err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(sqlite_err)?;
    Ok(rows)
}
