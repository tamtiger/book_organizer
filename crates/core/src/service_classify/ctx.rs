//! Embedding cache, classification context and the base64 helper.
use super::*;

pub(super) fn base64(bytes: &[u8]) -> String {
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

pub(super) const FACTS_SQL: &str = "SELECT f.id, f.path, b.title, b.author, b.year, b.subject, b.folder_hint,
        COALESCE(b.is_scan, 0), a.topic_id, f.first_run
    FROM files f LEFT JOIN book_meta b ON b.file_id = f.id LEFT JOIN assignments a ON a.file_id = f.id
    WHERE f.status = 'ok' AND f.size > 0 ORDER BY f.path";
