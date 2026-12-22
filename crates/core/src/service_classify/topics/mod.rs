//! Topics, split by job: `crud`, `assign`, `template`, `migrations`.
use super::*;
use unicode_normalization::UnicodeNormalization;

mod assign;
mod crud;
mod migrations;
mod template;

pub(crate) use migrations::{migrate_v12, migrate_v13, migrate_v14};
pub(crate) use template::ensure_template_children;
pub(crate) use template::refresh_template_keywords;

pub(super) fn is_descendant(parent_of: &HashMap<i64, i64>, ancestor: i64, topic: i64) -> bool {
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
