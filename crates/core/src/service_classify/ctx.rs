//! Embedding cache, classification context and the base64 helper.
use super::*;
use std::collections::BTreeMap;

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
    /// The assignment was accepted from a suggestion in bulk, not chosen book by book.
    pub auto: bool,
    /// Secondary topic tags, ordered by topic id.
    pub tags: Vec<i64>,
    /// First seen after the user last cleared the "new" list.
    pub is_new: bool,
    /// Position of this file in the semantic index when it is assigned to an eligible topic.
    pub semantic_doc: Option<u32>,
    /// Content word count of the embedded text (short titles need stronger semantic evidence).
    pub words: usize,
}

impl FileRow {
    /// The topic the user chose for this book: the only thing suggestions learn and are measured from.
    pub fn taught(&self) -> Option<i64> {
        self.assigned.filter(|_| !self.auto)
    }
}

pub(crate) struct SemanticTopic {
    pub id: i64,
    pub count: usize,
}

/// Inverted index over the assigned books' vectors: per-topic scores are the mean of the closest
/// `SEM_TOP_K` assigned titles. This avoids the size bias of a raw centroid (big topics used to
/// accumulate many small word overlaps while a single exact match in a big topic was diluted).
pub(crate) struct SemanticIndex {
    pub topics: Vec<SemanticTopic>,
    postings: HashMap<u32, Vec<(u32, f32)>>,
    doc_topic: Vec<u32>,
}

pub(crate) struct SemanticScratch {
    scores: Vec<f32>,
    touched: Vec<u32>,
    top: Vec<[f32; SEM_TOP_K]>,
}

impl SemanticIndex {
    pub fn scratch(&self) -> SemanticScratch {
        SemanticScratch {
            scores: vec![0.0; self.doc_topic.len()],
            touched: Vec::new(),
            top: vec![[0.0; SEM_TOP_K]; self.topics.len()],
        }
    }

    fn candidates(&self, scratch: &mut SemanticScratch, v: &SparseVec, skip: Option<u32>) -> Vec<Semantic> {
        scratch.touched.clear();
        scratch.top.fill([0.0; SEM_TOP_K]);
        let mut matched_norm_sq = 0.0f32;
        for (&idx, &qval) in v.idx.iter().zip(&v.val) {
            let Some(list) = self.postings.get(&idx) else {
                continue;
            };
            let mut matched = false;
            for &(doc, dval) in list {
                if Some(doc) == skip {
                    continue;
                }
                matched = true;
                let slot = &mut scratch.scores[doc as usize];
                if *slot == 0.0 {
                    scratch.touched.push(doc);
                }
                *slot += qval * dval;
            }
            if matched {
                matched_norm_sq += qval * qval;
            }
        }
        // Words that never occur in any assigned title must not dilute the comparison.
        let scale = if matched_norm_sq > 0.0 {
            1.0 / matched_norm_sq.sqrt()
        } else {
            return Vec::new();
        };
        for doc in scratch.touched.drain(..) {
            let s = std::mem::take(&mut scratch.scores[doc as usize]) * scale;
            if s <= 0.0 {
                continue;
            }
            let ti = self.doc_topic[doc as usize] as usize;
            let top = &mut scratch.top[ti];
            if s > top[0] {
                top[2] = top[1];
                top[1] = top[0];
                top[0] = s;
            } else if s > top[1] {
                top[2] = top[1];
                top[1] = s;
            } else if s > top[2] {
                top[2] = s;
            }
        }
        let skip_topic = skip.map(|d| self.doc_topic[d as usize]);
        let mut out = Vec::new();
        for (ti, tp) in self.topics.iter().enumerate() {
            let eff = tp.count - usize::from(skip_topic == Some(ti as u32));
            if eff < SEM_MIN_EXAMPLES {
                continue;
            }
            let sum: f32 = scratch.top[ti].iter().sum();
            let denom = SEM_TOP_K.min(eff) as f32;
            let similarity = if denom > 0.0 { f64::from(sum / denom) } else { 0.0 };
            if similarity > 0.0 {
                out.push(Semantic {
                    topic_id: tp.id,
                    similarity,
                    examples: eff,
                });
            }
        }
        out
    }
}

/// Everything classification needs, loaded once per request.
pub(crate) struct Ctx {
    pub thr: Thresholds,
    pub defs: Vec<TopicDef>,
    pub rules: Vec<Rule>,
    /// Every healthy file with its IDF-weighted content vector, in path order.
    pub rows: Vec<(FileRow, Arc<SparseVec>)>,
    /// Semantic neighbour index built from the assigned files.
    pub semantic: SemanticIndex,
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
            parent_id: t.parent_id,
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
                tags: Vec::new(),
                is_new: r.get::<_, Option<i64>>(9)?.is_some_and(|run| run > reviewed),
                semantic_doc: None,
                words: 0,
                auto: r.get::<_, Option<String>>(10)?.as_deref() == Some("template"),
            })
        })
        .map_err(sqlite_err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(sqlite_err)?;
    let mut tags_by_file: HashMap<i64, Vec<i64>> = HashMap::new();
    {
        let mut ts = store
            .conn()
            .prepare("SELECT file_id, topic_id FROM file_tags ORDER BY file_id, topic_id")
            .map_err(sqlite_err)?;
        let tag_rows = ts
            .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))
            .map_err(sqlite_err)?;
        for row in tag_rows {
            let (file_id, topic_id) = row.map_err(sqlite_err)?;
            tags_by_file.entry(file_id).or_default().push(topic_id);
        }
    }
    let exclusions = load_exclusion_rules(store)?;
    let mut rows = Vec::with_capacity(files.len());
    // Take the remembered vectors out while loading (no lock is held during the work); a request
    // running at the same time just starts from an empty map and recomputes.
    let mut old = std::mem::take(&mut *cache.map.lock().unwrap_or_else(std::sync::PoisonError::into_inner));
    let mut used: HashMap<String, Arc<SparseVec>> = HashMap::with_capacity(files.len());
    for mut f in files {
        if is_excluded_path(&f.path, &exclusions) {
            continue;
        }
        f.tags = tags_by_file.remove(&f.id).unwrap_or_default();
        let stem = Path::new(&f.path)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        f.title = effective_title(f.title.as_deref(), &f.path);
        let text = text_of(f.title.as_deref(), f.subject.as_deref(), &stem);
        f.words = crate::embed::content_word_count(&text);
        let v = match used.get(&text).cloned().or_else(|| old.remove(&text)) {
            Some(v) => v,
            None => {
                cache.computed.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Arc::new(embed_classify(&text))
            }
        };
        used.entry(text).or_insert_with(|| v.clone());
        rows.push((f, v));
    }
    *cache.map.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = used;

    // IDF over the whole library: common title words stop dominating the similarity.
    let n = rows.len() as f32;
    let mut df: HashMap<u32, u32> = HashMap::new();
    for (_, v) in &rows {
        for &idx in &v.idx {
            *df.entry(idx).or_insert(0) += 1;
        }
    }
    let idf: HashMap<u32, f32> = df
        .into_iter()
        .map(|(idx, d)| (idx, ((n + 1.0) / (d as f32 + 1.0)).ln() + 1.0))
        .collect();
    for (_, v) in &mut rows {
        if v.is_empty() {
            continue;
        }
        let vals: Vec<f32> = v
            .idx
            .iter()
            .zip(&v.val)
            .map(|(i, x)| x * idf.get(i).copied().unwrap_or(1.0))
            .collect();
        let norm = vals.iter().map(|x| x * x).sum::<f32>().sqrt();
        let val = if norm == 0.0 {
            vec![0.0; vals.len()]
        } else {
            vals.into_iter().map(|x| x / norm).collect()
        };
        let weighted = SparseVec {
            idx: v.idx.clone(),
            val,
        };
        *v = Arc::new(weighted);
    }

    // Only assignments backed by the improved keyword matching (or to a topic without keywords,
    // such as one the user created) are trusted as semantic neighbours. Old folder-only or
    // diacritic-collision assignments stay in the database, but must not teach the model wrong
    // titles.
    let prepared = PreparedTopics::new(&defs);
    let defs_by_id: HashMap<i64, &TopicDef> = defs.iter().map(|d| (d.id, d)).collect();
    let mut trusted = vec![false; rows.len()];
    for (i, (f, _)) in rows.iter().enumerate() {
        let Some(t) = f.taught() else { continue };
        let has_keywords = defs_by_id.get(&t).is_some_and(|d| !d.keywords.is_empty());
        trusted[i] = if !has_keywords {
            true
        } else {
            let facts = Facts {
                title: f.title.clone(),
                subject: f.subject.clone(),
                folder: f.folder.clone(),
                ..Default::default()
            };
            crate::classify::assignment_supported(&prepared, &facts, t, 3)
        };
    }

    // Group assigned files by topic; only topics with enough examples take part.
    let mut counts: BTreeMap<i64, usize> = BTreeMap::new();
    for (i, (f, _)) in rows.iter().enumerate() {
        if !trusted[i] {
            continue;
        }
        if let Some(t) = f.taught() {
            *counts.entry(t).or_default() += 1;
        }
    }
    let mut topic_pos: BTreeMap<i64, u32> = BTreeMap::new();
    let mut topics = Vec::new();
    for (id, count) in counts {
        if count >= SEM_MIN_EXAMPLES {
            topic_pos.insert(id, topics.len() as u32);
            topics.push(SemanticTopic { id, count });
        }
    }
    let mut postings: HashMap<u32, Vec<(u32, f32)>> = HashMap::new();
    let mut doc_topic: Vec<u32> = Vec::new();
    for (i, (f, v)) in rows.iter_mut().enumerate() {
        if !trusted[i] {
            continue;
        }
        let Some(t) = f.taught() else { continue };
        let Some(&ti) = topic_pos.get(&t) else { continue };
        let doc = doc_topic.len() as u32;
        f.semantic_doc = Some(doc);
        doc_topic.push(ti);
        for (&idx, &val) in v.idx.iter().zip(&v.val) {
            postings.entry(idx).or_default().push((doc, val));
        }
    }
    Ok(Ctx {
        thr,
        defs,
        rules,
        rows,
        semantic: SemanticIndex {
            topics,
            postings,
            doc_topic,
        },
    })
}

/// Semantic candidates for `v`: at most one discriminative topic (see [`choose_semantic`]);
/// `skip` removes the file's own contribution from the topic for leave-one-out evaluation.
pub(crate) fn semantic_for(
    index: &SemanticIndex,
    scratch: &mut SemanticScratch,
    v: &SparseVec,
    skip: Option<u32>,
    words: usize,
) -> Vec<Semantic> {
    if v.is_empty() {
        return Vec::new();
    }
    let cands = index.candidates(scratch, v, skip);
    choose_semantic(cands, words)
}

pub(super) const FACTS_SQL: &str = "SELECT f.id, f.path, b.title, b.author, b.year, b.subject, b.folder_hint,
        COALESCE(b.is_scan, 0), a.topic_id, f.first_run, a.source
    FROM files f LEFT JOIN book_meta b ON b.file_id = f.id LEFT JOIN assignments a ON a.file_id = f.id
    WHERE f.status = 'ok' AND f.size > 0 ORDER BY f.path";
