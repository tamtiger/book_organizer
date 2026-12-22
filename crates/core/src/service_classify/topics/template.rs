//! The starter topic set and its keywords.
use super::*;
use unicode_normalization::UnicodeNormalization;

impl Service {
    /// Creates the missing starter topics (general categories + story genres under their parent).
    /// No book is assigned: that is the user's call (`apply_suggestions`).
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
        Ok(TemplateApplyDto {
            topics: topics_of(&store)?,
            created_topics,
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
