//! Data migrations of the classification tables, run by the store.
use super::*;

/// (file id, topic id, path, title, author, subject, folder hint) of one assignment.
type AssignedRow = (
    i64,
    i64,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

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
    let rows: Vec<AssignedRow> = {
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
    let rows: Vec<AssignedRow> = {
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
