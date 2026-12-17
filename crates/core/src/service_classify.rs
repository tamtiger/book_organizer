//! Topics, suggestions, assignments and thumbnails for the UI (docs/05). Part of `Service`.

use std::path::Path;

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

use std::collections::HashMap;
use std::sync::Arc;

use crate::classify::{
    Facts, Rule, RuleKind, SEM_FLOOR, SEM_MIN_EXAMPLES, Semantic, TEMPLATE_VI, Thresholds, TopicDef, rule_key, suggest,
};
use crate::embed::{Centroid, SparseVec, embed, text_of};
use crate::metadata::pdf_thumbnail;
use crate::service::{ErrorDto, Service, sqlite_err, store_err};
use crate::settings::Settings;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TopicDto {
    pub id: i64,
    pub name: String,
    pub parent_id: Option<i64>,
    pub keywords: Vec<String>,
    pub position: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReasonDto {
    pub signal: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SuggestionDto {
    pub file_id: i64,
    pub path: String,
    pub title: Option<String>,
    pub author: Option<String>,
    pub year: Option<i32>,
    pub is_scan: bool,
    /// Added to the library since the "new books" list was last cleared.
    pub is_new: bool,
    pub topic_id: Option<i64>,
    pub confidence: f64,
    /// `assigned` (the user chose it), `high`, `medium` or `low`.
    pub level: String,
    pub assigned: bool,
    pub reasons: Vec<ReasonDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SuggestionFilterDto {
    pub level: Option<String>,
    pub topic_id: Option<i64>,
    pub only_scans: bool,
    /// Only books added since the "new books" list was last cleared.
    pub only_new: bool,
    /// Case-insensitive text the file path must contain.
    pub query: Option<String>,
    pub limit: usize,
    pub offset: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LevelCountsDto {
    pub high: u64,
    pub medium: u64,
    pub low: u64,
    pub assigned: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SuggestionPageDto {
    pub total: u64,
    /// Per level, over the topic and scan filters but ignoring the level filter (for the tabs).
    pub counts: LevelCountsDto,
    /// Effective topic (assigned or suggested) -> number of files, over the scan filter only.
    pub topic_counts: std::collections::BTreeMap<i64, u64>,
    /// Books added since the "new books" list was last cleared, over the scan filter and the text only.
    pub new_count: u64,
    pub items: Vec<SuggestionDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssignDto {
    pub file_ids: Vec<i64>,
    /// `None` clears the assignment.
    pub topic_id: Option<i64>,
    /// `author` or `folder`: also remember the rule for future files.
    pub remember: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssignResultDto {
    pub assigned: u64,
    pub rules_added: u64,
}

fn err(code: &str, msg: &str) -> ErrorDto {
    ErrorDto::new(code, msg)
}

fn unknown_topic() -> ErrorDto {
    err("unknown_topic", "Chủ đề không tồn tại.")
}

fn clean_name(name: &str) -> Result<String, ErrorDto> {
    let n = name.trim();
    if n.is_empty() || n.chars().count() > 80 {
        return Err(err("bad_topic", "Tên chủ đề không được để trống và tối đa 80 ký tự."));
    }
    Ok(n.to_string())
}

fn split_keywords(s: &str) -> Vec<String> {
    s.split(',')
        .map(|k| k.trim().to_string())
        .filter(|k| !k.is_empty())
        .collect()
}

fn base64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n =
            (u32::from(c[0]) << 16) | (u32::from(*c.get(1).unwrap_or(&0)) << 8) | u32::from(*c.get(2).unwrap_or(&0));
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 {
            T[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

pub(crate) struct FileRow {
    pub id: i64,
    pub path: String,
    pub title: Option<String>,
    pub author: Option<String>,
    pub year: Option<i32>,
    pub subject: Option<String>,
    pub folder: Option<String>,
    pub is_scan: bool,
    pub assigned: Option<i64>,
    /// First seen after the user last cleared the "new" list.
    pub is_new: bool,
}

/// Everything classification needs, loaded once per request.
pub(crate) struct Ctx {
    pub thr: Thresholds,
    pub defs: Vec<TopicDef>,
    pub rules: Vec<Rule>,
    /// Every healthy file with its content vector, in path order.
    pub rows: Vec<(FileRow, Arc<SparseVec>)>,
    /// Content centroid of each topic, from the files assigned to it.
    pub centroids: HashMap<i64, Centroid>,
}

/// Content vectors remembered between requests, keyed by the exact text they were embedded from.
/// A change to a title, subject, file name, file move or anything else only changes the key of
/// that one book, so a hit is always the vector `embed` would compute now: there is nothing to
/// invalidate by hand. Entries not used by the latest load are dropped, so it never outgrows the
/// library.
#[derive(Default)]
pub(crate) struct EmbedCache {
    map: std::sync::Mutex<HashMap<String, Arc<SparseVec>>>,
    computed: std::sync::atomic::AtomicU64,
}

impl EmbedCache {
    /// How many vectors were computed (cache misses) so far.
    pub(crate) fn computed(&self) -> u64 {
        self.computed.load(std::sync::atomic::Ordering::SeqCst)
    }
}

pub(crate) fn load_ctx(store: &crate::store::Store, cache: &EmbedCache) -> Result<Ctx, ErrorDto> {
    let settings = Settings::load(store).map_err(store_err)?;
    let thr = Thresholds {
        high: settings.threshold_high,
        low: settings.threshold_low,
    };
    let defs: Vec<TopicDef> = topics_of(store)?
        .into_iter()
        .map(|t| TopicDef {
            id: t.id,
            name: t.name,
            keywords: t.keywords,
        })
        .collect();
    let mut rs = store
        .conn()
        .prepare("SELECT kind, pattern, topic_id FROM topic_rules")
        .map_err(sqlite_err)?;
    let rules: Vec<Rule> = rs
        .query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?))
        })
        .map_err(sqlite_err)?
        .filter_map(Result::ok)
        .filter_map(|(k, pattern, topic_id)| {
            RuleKind::parse(&k).map(|kind| Rule {
                kind,
                pattern,
                topic_id,
            })
        })
        .collect();
    let reviewed = crate::service_new::reviewed_run(store);
    let mut st = store.conn().prepare(FACTS_SQL).map_err(sqlite_err)?;
    let files = st
        .query_map([], |r| {
            Ok(FileRow {
                id: r.get(0)?,
                path: r.get(1)?,
                title: r.get(2)?,
                author: r.get(3)?,
                year: r.get(4)?,
                subject: r.get(5)?,
                folder: r.get(6)?,
                is_scan: r.get::<_, i64>(7)? != 0,
                assigned: r.get(8)?,
                is_new: r.get::<_, Option<i64>>(9)?.is_some_and(|run| run > reviewed),
            })
        })
        .map_err(sqlite_err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(sqlite_err)?;
    let mut centroids: HashMap<i64, Centroid> = HashMap::new();
    let mut rows = Vec::with_capacity(files.len());
    // Take the remembered vectors out while loading (no lock is held during the work); a request
    // running at the same time just starts from an empty map and recomputes.
    let mut old = std::mem::take(&mut *cache.map.lock().unwrap_or_else(std::sync::PoisonError::into_inner));
    let mut used: HashMap<String, Arc<SparseVec>> = HashMap::with_capacity(files.len());
    for f in files {
        let stem = Path::new(&f.path)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let text = text_of(f.title.as_deref(), f.subject.as_deref(), &stem);
        let v = match used.get(&text).cloned().or_else(|| old.remove(&text)) {
            Some(v) => v,
            None => {
                cache.computed.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Arc::new(embed(&text))
            }
        };
        used.entry(text).or_insert_with(|| v.clone());
        if let Some(t) = f.assigned {
            centroids.entry(t).or_default().add(&v);
        }
        rows.push((f, v));
    }
    *cache.map.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = used;
    Ok(Ctx {
        thr,
        defs,
        rules,
        rows,
        centroids,
    })
}

/// Content similarity of `v` to every topic with enough examples; `skip_own` removes the file's own
/// contribution from that topic (leave-one-out).
pub(crate) fn semantic_for(centroids: &HashMap<i64, Centroid>, v: &SparseVec, skip_own: Option<i64>) -> Vec<Semantic> {
    if v.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<Semantic> = centroids
        .iter()
        .map(|(t, c)| {
            let (sim, n) = if skip_own == Some(*t) {
                c.similarity_without(v)
            } else {
                (c.similarity(v), c.n)
            };
            Semantic {
                topic_id: *t,
                similarity: f64::from(sim),
                examples: n,
            }
        })
        .filter(|s| s.examples >= SEM_MIN_EXAMPLES && s.similarity > SEM_FLOOR)
        .collect();
    out.sort_by_key(|s| s.topic_id);
    out
}

const FACTS_SQL: &str = "SELECT f.id, f.path, b.title, b.author, b.year, b.subject, b.folder_hint,
        COALESCE(b.is_scan, 0), a.topic_id, f.first_run
    FROM files f LEFT JOIN book_meta b ON b.file_id = f.id LEFT JOIN assignments a ON a.file_id = f.id
    WHERE f.status = 'ok' AND f.size > 0 ORDER BY f.path";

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

    pub fn suggestions(&self, filter: &SuggestionFilterDto) -> Result<SuggestionPageDto, ErrorDto> {
        self.suggestions_capped(filter, 500)
    }

    /// `suggestions` with another page-size cap (the CSV export reads everything in one pass).
    pub(crate) fn suggestions_capped(
        &self,
        filter: &SuggestionFilterDto,
        max_limit: usize,
    ) -> Result<SuggestionPageDto, ErrorDto> {
        let store = self.store()?;
        let ctx = load_ctx(&store, &self.embed_cache)?;
        let (thr, defs, rules) = (ctx.thr, &ctx.defs, &ctx.rules);
        let limit = if filter.limit == 0 {
            100
        } else {
            filter.limit.min(max_limit)
        };
        let query = filter
            .query
            .as_ref()
            .map(|q| q.trim().to_lowercase())
            .filter(|q| !q.is_empty());
        let mut counts = LevelCountsDto::default();
        let mut topic_counts = std::collections::BTreeMap::new();
        let mut total = 0u64;
        let mut new_count = 0u64;
        let mut items = Vec::new();
        for (f, vec) in ctx.rows {
            let dto = match f.assigned {
                Some(t) => SuggestionDto {
                    file_id: f.id,
                    path: f.path,
                    title: f.title,
                    author: f.author,
                    year: f.year,
                    is_scan: f.is_scan,
                    is_new: f.is_new,
                    topic_id: Some(t),
                    confidence: 1.0,
                    level: "assigned".into(),
                    assigned: true,
                    reasons: vec![ReasonDto {
                        signal: "manual".into(),
                        text: "bạn đã chọn chủ đề này".into(),
                    }],
                },
                None => {
                    let facts = Facts {
                        title: f.title.clone(),
                        author: f.author.clone(),
                        subject: f.subject,
                        folder: f.folder,
                        is_scan: f.is_scan,
                        semantic: semantic_for(&ctx.centroids, &vec, None),
                    };
                    let s = suggest(&facts, defs, rules, &thr);
                    SuggestionDto {
                        file_id: f.id,
                        path: f.path,
                        title: f.title,
                        author: f.author,
                        year: f.year,
                        is_scan: f.is_scan,
                        is_new: f.is_new,
                        topic_id: s.topic_id,
                        confidence: s.confidence,
                        level: s.level.as_str().to_string(),
                        assigned: false,
                        reasons: s
                            .reasons
                            .into_iter()
                            .map(|r| ReasonDto {
                                signal: r.signal.to_string(),
                                text: r.text,
                            })
                            .collect(),
                    }
                }
            };
            if filter.only_scans && !dto.is_scan {
                continue;
            }
            if query.as_ref().is_some_and(|q| !dto.path.to_lowercase().contains(q)) {
                continue;
            }
            new_count += u64::from(dto.is_new);
            if filter.only_new && !dto.is_new {
                continue;
            }
            if let Some(t) = dto.topic_id {
                *topic_counts.entry(t).or_default() += 1;
            }
            if filter.topic_id.is_some() && dto.topic_id != filter.topic_id {
                continue;
            }
            match dto.level.as_str() {
                "assigned" => counts.assigned += 1,
                "high" => counts.high += 1,
                "medium" => counts.medium += 1,
                _ => counts.low += 1,
            }
            if filter.level.as_deref().is_some_and(|l| l != dto.level) {
                continue;
            }
            if total >= filter.offset as u64 && items.len() < limit {
                items.push(dto);
            }
            total += 1;
        }
        Ok(SuggestionPageDto {
            total,
            counts,
            topic_counts,
            new_count,
            items,
        })
    }

    /// First-page image of a scanned PDF as a `data:image/png;base64,...` URL, cached beside the DB.
    pub fn thumbnail(&self, file_id: i64) -> Result<String, ErrorDto> {
        let store = self.store()?;
        let row: Option<(String, i64, Option<i64>)> = store
            .conn()
            .query_row(
                "SELECT f.path, f.mtime, b.is_scan FROM files f LEFT JOIN book_meta b ON b.file_id = f.id WHERE f.id = ?1",
                [file_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .map_err(sqlite_err)?;
        let (path, mtime, is_scan) =
            row.ok_or_else(|| err("unknown_file", "File không còn trong danh sách đã quét."))?;
        let none = || err("no_thumbnail", "Không tạo được ảnh bìa cho file này.");
        if is_scan != Some(1) {
            return Err(none());
        }
        let dir = self.db.parent().map(|p| p.join("thumbs")).unwrap_or_default();
        let cache = dir.join(format!("{file_id}_{mtime}.png"));
        let png = match std::fs::read(&cache) {
            Ok(b) => b,
            Err(_) => {
                let b = pdf_thumbnail(&crate::scanner::long_path(Path::new(&path)), 200).map_err(|_| none())?;
                if std::fs::create_dir_all(&dir).is_ok() {
                    let _ = std::fs::write(&cache, &b);
                }
                b
            }
        };
        Ok(format!("data:image/png;base64,{}", base64(&png)))
    }
}

fn exists(store: &crate::store::Store, id: i64) -> Result<(), ErrorDto> {
    let n: i64 = store
        .conn()
        .query_row("SELECT COUNT(*) FROM topics WHERE id = ?1", [id], |r| r.get(0))
        .map_err(sqlite_err)?;
    if n == 0 { Err(unknown_topic()) } else { Ok(()) }
}

fn check_unique(
    store: &crate::store::Store,
    name: &str,
    parent: Option<i64>,
    except: Option<i64>,
) -> Result<(), ErrorDto> {
    let n: i64 = store
        .conn()
        .query_row(
            "SELECT COUNT(*) FROM topics WHERE COALESCE(parent_id, 0) = COALESCE(?1, 0) AND name = ?2 COLLATE NOCASE AND id != COALESCE(?3, -1)",
            params![parent, name, except],
            |r| r.get(0),
        )
        .map_err(sqlite_err)?;
    if n > 0 {
        Err(err("topic_exists", "Đã có chủ đề cùng tên ở cấp này."))
    } else {
        Ok(())
    }
}

fn topics_of(store: &crate::store::Store) -> Result<Vec<TopicDto>, ErrorDto> {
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
