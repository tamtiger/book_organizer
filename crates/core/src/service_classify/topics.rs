//! Topic CRUD and assignment (`impl Service`).
use super::*;
use unicode_normalization::UnicodeNormalization;

type PendingFile = (
    i64,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

impl Service {
    pub fn topics(&self) -> Result<Vec<TopicDto>, ErrorDto> {
        let store = self.store()?;
        topics_of(&store)
    }

    /// Creates the missing starter topics (general categories + story genres under their parent)
    /// and assigns still-unclassified matching files: one primary topic and secondary tags for
    /// direct title/subject matches. Only the database changes; files on disk are untouched.
    pub fn apply_template(&self) -> Result<TemplateApplyDto, ErrorDto> {
        let store = self.store()?;
        let fold = |s: &str| s.nfc().collect::<String>().to_lowercase();
        let mut created_topics = 0u64;
        {
            let tx = store.conn().unchecked_transaction().map_err(sqlite_err)?;
            let mut top: HashMap<String, i64> = {
                let mut st = tx
                    .prepare("SELECT id, name FROM topics WHERE parent_id IS NULL")
                    .map_err(sqlite_err)?;
                st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
                    .map_err(sqlite_err)?
                    .filter_map(Result::ok)
                    .map(|(id, name)| (fold(&name), id))
                    .collect()
            };
            let mut pos: i64 = tx
                .query_row(
                    "SELECT COALESCE(MAX(position), -1) + 1 FROM topics WHERE parent_id IS NULL",
                    [],
                    |r| r.get(0),
                )
                .map_err(sqlite_err)?;
            for (name, kws) in TEMPLATE_VI {
                if top.contains_key(&fold(name)) {
                    continue;
                }
                tx.execute(
                    "INSERT INTO topics (name, parent_id, keywords, position) VALUES (?1, NULL, ?2, ?3)",
                    params![name, kws.join(","), pos],
                )
                .map_err(sqlite_err)?;
                top.insert(fold(name), tx.last_insert_rowid());
                pos += 1;
                created_topics += 1;
            }
            let parent_id = match top.get(&fold(FICTION_GROUP_NAME)) {
                Some(&id) => id,
                None => {
                    tx.execute(
                        "INSERT INTO topics (name, parent_id, keywords, position) VALUES (?1, NULL, '', ?2)",
                        params![FICTION_GROUP_NAME, pos],
                    )
                    .map_err(sqlite_err)?;
                    let id = tx.last_insert_rowid();
                    created_topics += 1;
                    id
                }
            };
            let mut children: HashMap<String, i64> = {
                let mut st = tx
                    .prepare("SELECT id, name FROM topics WHERE parent_id = ?1")
                    .map_err(sqlite_err)?;
                st.query_map([parent_id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
                    .map_err(sqlite_err)?
                    .filter_map(Result::ok)
                    .map(|(id, name)| (fold(&name), id))
                    .collect()
            };
            let mut child_pos: i64 = tx
                .query_row(
                    "SELECT COALESCE(MAX(position), -1) + 1 FROM topics WHERE parent_id = ?1",
                    [parent_id],
                    |r| r.get(0),
                )
                .map_err(sqlite_err)?;
            for (name, kws) in TEMPLATE_FICTION_VI {
                if children.contains_key(&fold(name)) {
                    continue;
                }
                tx.execute(
                    "INSERT INTO topics (name, parent_id, keywords, position) VALUES (?1, ?2, ?3, ?4)",
                    params![name, parent_id, kws.join(","), child_pos],
                )
                .map_err(sqlite_err)?;
                children.insert(fold(name), tx.last_insert_rowid());
                child_pos += 1;
                created_topics += 1;
            }
            // New starter keywords reach existing template topics too, without removing or
            // overwriting keywords the user added.
            created_topics += ensure_template_children(&tx).map_err(sqlite_err)?;
            refresh_template_keywords(&tx).map_err(sqlite_err)?;
            tx.commit().map_err(sqlite_err)?;
        }
        let topics = topics_of(&store)?;
        let defs: Vec<TopicDef> = topics
            .iter()
            .map(|t| TopicDef {
                id: t.id,
                name: t.name.clone(),
                parent_id: t.parent_id,
                keywords: t.keywords.clone(),
            })
            .collect();
        let prepared = PreparedTopics::new(&defs);
        let parent_of: HashMap<i64, i64> = defs.iter().filter_map(|d| d.parent_id.map(|p| (d.id, p))).collect();
        let parent_ids: std::collections::HashSet<i64> = parent_of.values().copied().collect();
        let exclusions = load_exclusion_rules(&store)?;
        let files: Vec<PendingFile> = {
            let mut st = store
                .conn()
                .prepare(
                    "SELECT f.id, f.path, b.title, b.author, b.subject, b.folder_hint
                     FROM files f LEFT JOIN book_meta b ON b.file_id = f.id
                     LEFT JOIN assignments a ON a.file_id = f.id
                     WHERE f.status = 'ok' AND f.size > 0 AND a.topic_id IS NULL
                     ORDER BY f.path",
                )
                .map_err(sqlite_err)?;
            let rows = st
                .query_map([], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?))
                })
                .map_err(sqlite_err)?;
            rows.collect::<Result<Vec<_>, _>>().map_err(sqlite_err)?
        };
        let tx = store.conn().unchecked_transaction().map_err(sqlite_err)?;
        let mut assigned = 0u64;
        let mut tagged = 0u64;
        for (file_id, path, title, author, subject, folder) in files {
            if is_excluded_path(&path, &exclusions) {
                continue;
            }
            let facts = Facts {
                title: effective_title(title.as_deref(), &path),
                author,
                subject,
                folder,
                is_scan: false,
                semantic: Vec::new(),
            };
            let thresholds = Thresholds::default();
            let matches = suggest_matches_prepared(&facts, &prepared, &[], &thresholds);
            let Some(primary) = matches
                .iter()
                .find(|m| m.confidence >= thresholds.low)
                .and_then(|m| m.topic_id)
            else {
                continue;
            };
            let inserted = tx
                .execute(
                    "INSERT OR IGNORE INTO assignments (file_id, topic_id, created_at, source)
                     VALUES (?1, ?2, strftime('%s','now'), 'template')",
                    params![file_id, primary],
                )
                .map_err(sqlite_err)?;
            if inserted > 0 {
                assigned += 1;
            }
            for m in &matches {
                let Some(topic_id) = m.topic_id else { continue };
                if topic_id == primary {
                    continue;
                }
                if parent_ids.contains(&topic_id) || is_descendant(&parent_of, topic_id, primary) {
                    continue;
                }
                if !m.reasons.iter().any(|r| r.signal == "title") {
                    continue;
                }
                let n = tx
                    .execute(
                        "INSERT OR IGNORE INTO file_tags (file_id, topic_id, created_at)
                         VALUES (?1, ?2, strftime('%s','now'))",
                        params![file_id, topic_id],
                    )
                    .map_err(sqlite_err)?;
                if n > 0 {
                    tagged += 1;
                }
            }
        }
        tx.commit().map_err(sqlite_err)?;
        Ok(TemplateApplyDto {
            topics,
            created_topics,
            assigned,
            tagged,
        })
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
        let tx = store.conn().unchecked_transaction().map_err(sqlite_err)?;
        tx.execute(
            "DELETE FROM file_tags WHERE file_id IN (SELECT file_id FROM assignments WHERE topic_id = ?1)",
            [id],
        )
        .map_err(sqlite_err)?;
        tx.execute("DELETE FROM topics WHERE id = ?1", [id])
            .map_err(sqlite_err)?;
        tx.commit().map_err(sqlite_err)?;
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
                Some(t) => {
                    tx.execute(
                        "INSERT INTO assignments (file_id, topic_id, created_at, source) VALUES (?1, ?2, strftime('%s','now'), 'manual')
                         ON CONFLICT(file_id) DO UPDATE SET topic_id = excluded.topic_id, source = 'manual'",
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

fn merge_template_keywords(
    conn: &rusqlite::Connection,
    id: i64,
    kws: &[&str],
    fold: &impl Fn(&str) -> String,
) -> Result<(), rusqlite::Error> {
    let current: String = conn.query_row("SELECT keywords FROM topics WHERE id = ?1", [id], |r| r.get(0))?;
    let mut list: Vec<String> = current
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let mut have: std::collections::HashSet<String> = list.iter().map(|k| fold(k)).collect();
    let mut changed = false;
    for k in kws {
        if have.insert(fold(k)) {
            list.push((*k).to_string());
            changed = true;
        }
    }
    if changed {
        conn.execute(
            "UPDATE topics SET keywords = ?1 WHERE id = ?2",
            params![list.join(","), id],
        )?;
    }
    Ok(())
}

/// Creates missing child topics of the starter template under existing top-level parents and
/// merges their keywords (without touching custom keywords). Returns how many were created.
pub(crate) fn ensure_template_children(conn: &rusqlite::Connection) -> Result<u64, rusqlite::Error> {
    use unicode_normalization::UnicodeNormalization;
    let fold = |s: &str| s.nfc().collect::<String>().to_lowercase();
    let mut top: HashMap<String, i64> = HashMap::new();
    {
        let mut st = conn.prepare("SELECT id, name FROM topics WHERE parent_id IS NULL")?;
        let rows = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        for row in rows {
            let (id, name) = row?;
            top.insert(fold(&name), id);
        }
    }
    let mut created = 0u64;
    for (parent_name, children) in TEMPLATE_CHILDREN_VI {
        let Some(&parent_id) = top.get(&fold(parent_name)) else {
            continue;
        };
        let mut existing: HashMap<String, i64> = HashMap::new();
        {
            let mut st = conn.prepare("SELECT id, name FROM topics WHERE parent_id = ?1")?;
            let rows = st.query_map([parent_id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
            for row in rows {
                let (id, name) = row?;
                existing.insert(fold(&name), id);
            }
        }
        for (name, kws) in *children {
            if let Some(&id) = existing.get(&fold(name)) {
                merge_template_keywords(conn, id, kws, &fold)?;
                continue;
            }
            let pos: i64 = conn.query_row(
                "SELECT COALESCE(MAX(position), -1) + 1 FROM topics WHERE parent_id = ?1",
                [parent_id],
                |r| r.get(0),
            )?;
            conn.execute(
                "INSERT INTO topics (name, parent_id, keywords, position) VALUES (?1, ?2, ?3, ?4)",
                params![name, parent_id, kws.join(","), pos],
            )?;
            let id = conn.last_insert_rowid();
            existing.insert(fold(name), id);
            created += 1;
        }
    }
    Ok(created)
}

/// Adds the current starter keywords to existing built-in topics (matched by name, and by parent
/// for story genres and child topics) without removing or overwriting custom keywords. Used by the
/// schema v11/v12 migrations so an existing library gets the improved keyword set on the next open.
pub(crate) fn refresh_template_keywords(conn: &rusqlite::Connection) -> Result<(), rusqlite::Error> {
    use unicode_normalization::UnicodeNormalization;
    let fold = |s: &str| s.nfc().collect::<String>().to_lowercase();
    let mut top: HashMap<String, i64> = HashMap::new();
    {
        let mut st = conn.prepare("SELECT id, name FROM topics WHERE parent_id IS NULL")?;
        let rows = st.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
        for row in rows {
            let (id, name) = row?;
            top.insert(fold(&name), id);
        }
    }
    let matched = TEMPLATE_VI
        .iter()
        .filter(|(name, _)| top.contains_key(&fold(name)))
        .count();
    // A library that never applied the starter template may have a custom topic with the same
    // name; leave it alone unless the template shape is clearly present.
    if matched < 5 {
        return Ok(());
    }
    for (name, kws) in TEMPLATE_VI {
        if let Some(&id) = top.get(&fold(name)) {
            merge_template_keywords(conn, id, kws, &fold)?;
        }
    }
    if let Some(&parent_id) = top.get(&fold(FICTION_GROUP_NAME)) {
        let mut children: HashMap<String, i64> = HashMap::new();
        {
            let mut st = conn.prepare("SELECT id, name FROM topics WHERE parent_id = ?1")?;
            let rows = st.query_map([parent_id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
            for row in rows {
                let (id, name) = row?;
                children.insert(fold(&name), id);
            }
        }
        for (name, kws) in TEMPLATE_FICTION_VI {
            if let Some(&id) = children.get(&fold(name)) {
                merge_template_keywords(conn, id, kws, &fold)?;
            }
        }
    }
    for (parent_name, children) in TEMPLATE_CHILDREN_VI {
        let Some(&parent_id) = top.get(&fold(parent_name)) else {
            continue;
        };
        let mut existing: HashMap<String, i64> = HashMap::new();
        {
            let mut st = conn.prepare("SELECT id, name FROM topics WHERE parent_id = ?1")?;
            let rows = st.query_map([parent_id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?;
            for row in rows {
                let (id, name) = row?;
                existing.insert(fold(&name), id);
            }
        }
        for (name, kws) in *children {
            if let Some(&id) = existing.get(&fold(name)) {
                merge_template_keywords(conn, id, kws, &fold)?;
            }
        }
    }
    Ok(())
}

/// Schema v12: add `assignments.source`, create child topics and merge keywords, then reclassify
/// legacy assignments the old template would have produced. Assignments the old template could
/// not have produced are preserved as `manual`; files on disk are never touched.
pub(crate) fn migrate_v12(conn: &rusqlite::Connection) -> Result<(), rusqlite::Error> {
    let has_source = {
        let mut st = conn.prepare("PRAGMA table_info(assignments)")?;
        let rows = st.query_map([], |r| r.get::<_, String>(1))?;
        let mut found = false;
        for r in rows {
            if r? == "source" {
                found = true;
            }
        }
        found
    };
    if !has_source {
        conn.execute_batch("ALTER TABLE assignments ADD COLUMN source TEXT NOT NULL DEFAULT 'legacy';")?;
    }
    ensure_template_children(conn)?;
    refresh_template_keywords(conn)?;
    reclassify_source(conn, true)
}

/// Schema v13: merge new starter keywords (for example detective authors) into existing topics
/// and re-run the classifier on `template` assignments; manual assignments are never touched.
pub(crate) fn migrate_v13(conn: &rusqlite::Connection) -> Result<(), rusqlite::Error> {
    refresh_template_keywords(conn)?;
    reclassify_source(conn, false)
}

fn reclassify_source(conn: &rusqlite::Connection, legacy: bool) -> Result<(), rusqlite::Error> {
    let topics: Vec<TopicDef> = {
        let mut st = conn.prepare("SELECT id, name, parent_id, keywords FROM topics ORDER BY id")?;
        let rows = st.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<i64>>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, name, parent_id, raw) = row?;
            let keywords = raw
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            out.push(TopicDef {
                id,
                name,
                parent_id,
                keywords,
            });
        }
        out
    };
    let rules: Vec<Rule> = {
        let mut st = conn.prepare("SELECT kind, pattern, topic_id FROM topic_rules")?;
        let rows = st.query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (kind, pattern, topic_id) = row?;
            if let Some(kind) = RuleKind::parse(&kind) {
                out.push(Rule {
                    kind,
                    pattern,
                    topic_id,
                });
            }
        }
        out
    };
    let prepared = PreparedTopics::new(&topics);
    let parent_of: HashMap<i64, i64> = topics.iter().filter_map(|d| d.parent_id.map(|p| (d.id, p))).collect();
    let parent_ids: std::collections::HashSet<i64> = parent_of.values().copied().collect();
    let thresholds = Thresholds::default();
    let source = if legacy { "legacy" } else { "template" };
    let rows: Vec<(
        i64,
        i64,
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    )> = {
        let mut st = conn.prepare(
            "SELECT a.file_id, a.topic_id, f.path, b.title, b.author, b.subject, b.folder_hint
             FROM assignments a JOIN files f ON f.id = a.file_id
             LEFT JOIN book_meta b ON b.file_id = f.id
             WHERE a.source = ?1
             ORDER BY a.file_id",
        )?;
        let mapped = st.query_map([source], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, Option<String>>(5)?,
                r.get::<_, Option<String>>(6)?,
            ))
        })?;
        mapped.collect::<Result<Vec<_>, _>>()?
    };
    for (file_id, assigned, path, title, author, subject, folder) in rows {
        let facts = Facts {
            title: effective_title(title.as_deref(), &path),
            author,
            subject,
            folder,
            is_scan: false,
            semantic: Vec::new(),
        };
        if legacy && !legacy_template_matched(&facts, &topics, assigned) {
            conn.execute("UPDATE assignments SET source = 'manual' WHERE file_id = ?1", [file_id])?;
            continue;
        }
        let matches = suggest_matches_prepared(&facts, &prepared, &rules, &thresholds);
        let primary = matches
            .iter()
            .find(|m| m.confidence >= thresholds.low)
            .and_then(|m| m.topic_id);
        match primary {
            None => {
                conn.execute("DELETE FROM assignments WHERE file_id = ?1", [file_id])?;
                conn.execute("DELETE FROM file_tags WHERE file_id = ?1", [file_id])?;
            }
            Some(t) if t == assigned => {
                if legacy {
                    conn.execute(
                        "UPDATE assignments SET source = 'template' WHERE file_id = ?1",
                        [file_id],
                    )?;
                }
            }
            Some(t) => {
                conn.execute(
                    "UPDATE assignments SET topic_id = ?1, source = 'template' WHERE file_id = ?2",
                    params![t, file_id],
                )?;
                conn.execute("DELETE FROM file_tags WHERE file_id = ?1", [file_id])?;
                for m in &matches {
                    let Some(tid) = m.topic_id else { continue };
                    if tid == t || parent_ids.contains(&tid) || is_descendant(&parent_of, tid, t) {
                        continue;
                    }
                    if !m.reasons.iter().any(|r| r.signal == "title") {
                        continue;
                    }
                    conn.execute(
                        "INSERT OR IGNORE INTO file_tags (file_id, topic_id, created_at)
                         VALUES (?1, ?2, strftime('%s','now'))",
                        params![file_id, tid],
                    )?;
                }
            }
        }
    }
    Ok(())
}

/// Schema v14: secondary tags are generated only from title matches now, so remove old template
/// tags that were generated only from metadata subject and keep tags that were not part of the old
/// auto-generated set (manual or unrelated tags).
pub(crate) fn migrate_v14(conn: &rusqlite::Connection) -> Result<(), rusqlite::Error> {
    let topics: Vec<TopicDef> = {
        let mut st = conn.prepare("SELECT id, name, parent_id, keywords FROM topics ORDER BY id")?;
        let rows = st.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<i64>>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, name, parent_id, raw) = row?;
            let keywords = raw
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            out.push(TopicDef {
                id,
                name,
                parent_id,
                keywords,
            });
        }
        out
    };
    let prepared = PreparedTopics::new(&topics);
    let parent_of: HashMap<i64, i64> = topics.iter().filter_map(|d| d.parent_id.map(|p| (d.id, p))).collect();
    let parent_ids: std::collections::HashSet<i64> = parent_of.values().copied().collect();
    let thresholds = Thresholds::default();
    let rows: Vec<(
        i64,
        i64,
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    )> = {
        let mut st = conn.prepare(
            "SELECT a.file_id, a.topic_id, f.path, b.title, b.author, b.subject, b.folder_hint
             FROM assignments a JOIN files f ON f.id = a.file_id
             LEFT JOIN book_meta b ON b.file_id = f.id
             WHERE a.source = 'template'
             ORDER BY a.file_id",
        )?;
        let mapped = st.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, Option<String>>(5)?,
                r.get::<_, Option<String>>(6)?,
            ))
        })?;
        mapped.collect::<Result<Vec<_>, _>>()?
    };
    for (file_id, primary, path, title, author, subject, folder) in rows {
        let facts = Facts {
            title: effective_title(title.as_deref(), &path),
            author,
            subject,
            folder,
            is_scan: false,
            semantic: Vec::new(),
        };
        let matches = suggest_matches_prepared(&facts, &prepared, &[], &thresholds);
        let mut old_auto = std::collections::HashSet::new();
        let mut new_auto = std::collections::HashSet::new();
        for m in &matches {
            let Some(tid) = m.topic_id else { continue };
            if tid == primary || parent_ids.contains(&tid) || is_descendant(&parent_of, tid, primary) {
                continue;
            }
            if m.reasons.iter().any(|r| r.signal == "title" || r.signal == "subject") {
                old_auto.insert(tid);
            }
            if m.reasons.iter().any(|r| r.signal == "title") {
                new_auto.insert(tid);
            }
        }
        let existing: Vec<i64> = {
            let mut st = conn.prepare("SELECT topic_id FROM file_tags WHERE file_id = ?1")?;
            let mapped = st.query_map([file_id], |r| r.get::<_, i64>(0))?;
            mapped.collect::<Result<Vec<_>, _>>()?
        };
        for tid in existing {
            if old_auto.contains(&tid) && !new_auto.contains(&tid) {
                conn.execute(
                    "DELETE FROM file_tags WHERE file_id = ?1 AND topic_id = ?2",
                    params![file_id, tid],
                )?;
            }
        }
        for tid in new_auto {
            conn.execute(
                "INSERT OR IGNORE INTO file_tags (file_id, topic_id, created_at)
                 VALUES (?1, ?2, strftime('%s','now'))",
                params![file_id, tid],
            )?;
        }
    }
    Ok(())
}

fn is_descendant(parent_of: &HashMap<i64, i64>, ancestor: i64, topic: i64) -> bool {
    let mut cur = topic;
    for _ in 0..64 {
        let Some(&p) = parent_of.get(&cur) else {
            return false;
        };
        if p == ancestor {
            return true;
        }
        cur = p;
    }
    false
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
