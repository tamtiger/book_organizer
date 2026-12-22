//! Suggestions and thumbnails (`impl Service`).
use super::topics::is_descendant;
use super::*;

impl Service {
    pub fn suggestions(&self, filter: &SuggestionFilterDto) -> Result<SuggestionPageDto, ErrorDto> {
        self.suggestions_capped(filter, 500)
    }

    /// Every book the filter lists, whatever its page, with the topic it has or is offered: what
    /// "select all" needs, classified once.
    pub fn suggestion_ids(&self, filter: &SuggestionFilterDto) -> Result<Vec<BookPickDto>, ErrorDto> {
        let every = SuggestionFilterDto {
            offset: 0,
            limit: usize::MAX,
            ..filter.clone()
        };
        let page = self.suggestions_capped(&every, usize::MAX)?;
        Ok(page
            .items
            .into_iter()
            .map(|i| BookPickDto {
                file_id: i.file_id,
                topic_id: i.topic_id,
            })
            .collect())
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
        let prepared = PreparedTopics::new(defs);
        let parent_of: HashMap<i64, i64> = defs.iter().filter_map(|d| d.parent_id.map(|p| (d.id, p))).collect();
        let mut ancestors: HashMap<i64, Vec<i64>> = HashMap::new();
        for d in defs {
            let mut chain = vec![d.id];
            let mut cur = d.id;
            for _ in 0..64 {
                let Some(&p) = parent_of.get(&cur) else { break };
                if chain.contains(&p) {
                    break;
                }
                chain.push(p);
                cur = p;
            }
            ancestors.insert(d.id, chain);
        }
        let mut scratch = ctx.semantic.scratch();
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
            let tags = f.tags;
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
                    tag_ids: tags,
                    confidence: 1.0,
                    level: "assigned".into(),
                    assigned: true,
                    source: Some(if f.auto { "auto" } else { "manual" }.into()),
                    reasons: vec![if f.auto {
                        ReasonDto {
                            signal: "auto".into(),
                            text: "tự gán theo gợi ý của ứng dụng".into(),
                        }
                    } else {
                        ReasonDto {
                            signal: "manual".into(),
                            text: "bạn đã chọn chủ đề này".into(),
                        }
                    }],
                },
                None => {
                    let facts = Facts {
                        title: f.title.clone(),
                        author: f.author.clone(),
                        subject: f.subject,
                        folder: f.folder,
                        is_scan: f.is_scan,
                        semantic: semantic_for(&ctx.semantic, &mut scratch, &vec, None, f.words),
                    };
                    let s = suggest_prepared(&facts, &prepared, rules, &thr);
                    SuggestionDto {
                        file_id: f.id,
                        path: f.path,
                        title: f.title,
                        author: f.author,
                        year: f.year,
                        is_scan: f.is_scan,
                        is_new: f.is_new,
                        topic_id: s.topic_id,
                        tag_ids: tags,
                        confidence: s.confidence,
                        level: s.level.as_str().to_string(),
                        assigned: false,
                        source: None,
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
            let counted_topics: std::collections::HashSet<i64> = [dto.topic_id]
                .into_iter()
                .flatten()
                .chain(dto.tag_ids.iter().copied().filter(|t| Some(*t) != dto.topic_id))
                .flat_map(|t| ancestors.get(&t).cloned().unwrap_or_else(|| vec![t]))
                .collect();
            for t in counted_topics {
                *topic_counts.entry(t).or_default() += 1;
            }
            if let Some(want) = filter.topic_id {
                let hit = [dto.topic_id]
                    .into_iter()
                    .flatten()
                    .chain(dto.tag_ids.iter().copied().filter(|t| Some(*t) != dto.topic_id))
                    .any(|t| ancestors.get(&t).is_some_and(|a| a.contains(&want)) || t == want);
                if !hit {
                    continue;
                }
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

    /// Assigns every book of the filtered list that has a high or medium suggestion (only high on
    /// the "high" tab). These count as automatic, and `undo_suggestions` takes them back.
    pub fn apply_suggestions(&self, filter: &SuggestionFilterDto) -> Result<SuggestionApplyDto, ErrorDto> {
        let every = SuggestionFilterDto {
            level: None,
            offset: 0,
            limit: usize::MAX,
            ..filter.clone()
        };
        let items = self.suggestions_capped(&every, usize::MAX)?.items;
        let wanted: &[&str] = match filter.level.as_deref() {
            None => &["high", "medium"],
            Some("high") => &["high"],
            Some("medium") => &["medium"],
            Some(_) => &[],
        };
        let store = self.store()?;
        let ctx_defs = load_ctx(&store, &self.embed_cache)?.defs;
        let prepared = PreparedTopics::new(&ctx_defs);
        let parent_of: HashMap<i64, i64> = ctx_defs.iter().filter_map(|d| d.parent_id.map(|p| (d.id, p))).collect();
        let parent_ids: std::collections::HashSet<i64> = parent_of.values().copied().collect();
        let thresholds = Thresholds::default();
        let tx = store.conn().unchecked_transaction().map_err(sqlite_err)?;
        let batch_id: i64 = tx
            .query_row(
                "SELECT 1 + MAX(COALESCE((SELECT MAX(batch) FROM assignments), 0),
                                COALESCE((SELECT MAX(batch) FROM file_tags), 0))",
                [],
                |r| r.get(0),
            )
            .map_err(sqlite_err)?;
        let mut assigned = 0u64;
        let mut tagged = 0u64;
        for item in items
            .iter()
            .filter(|i| !i.assigned && wanted.contains(&i.level.as_str()))
        {
            let Some(primary) = item.topic_id else { continue };
            assigned += tx
                .execute(
                    "INSERT OR IGNORE INTO assignments (file_id, topic_id, created_at, source, batch)
                     VALUES (?1, ?2, strftime('%s','now'), 'template', ?3)",
                    params![item.file_id, primary, batch_id],
                )
                .map_err(sqlite_err)? as u64;
            let facts = Facts {
                title: item.title.clone(),
                author: None,
                subject: None,
                folder: None,
                is_scan: false,
                semantic: Vec::new(),
            };
            for m in suggest_matches_prepared(&facts, &prepared, &[], &thresholds) {
                let Some(topic_id) = m.topic_id else { continue };
                if topic_id == primary || parent_ids.contains(&topic_id) || is_descendant(&parent_of, topic_id, primary)
                {
                    continue;
                }
                if !m.reasons.iter().any(|r| r.signal == "title") {
                    continue;
                }
                tagged += tx
                    .execute(
                        "INSERT OR IGNORE INTO file_tags (file_id, topic_id, created_at, batch)
                         VALUES (?1, ?2, strftime('%s','now'), ?3)",
                        params![item.file_id, topic_id, batch_id],
                    )
                    .map_err(sqlite_err)? as u64;
            }
        }
        tx.commit().map_err(sqlite_err)?;
        Ok(SuggestionApplyDto {
            batch_id,
            assigned,
            tagged,
        })
    }

    /// Unassigns the books of one bulk acceptance, except those the user has chosen by hand since.
    /// Returns how many.
    pub fn undo_suggestions(&self, batch_id: i64) -> Result<u64, ErrorDto> {
        let store = self.store()?;
        let tx = store.conn().unchecked_transaction().map_err(sqlite_err)?;
        tx.execute("DELETE FROM file_tags WHERE batch = ?1", [batch_id])
            .map_err(sqlite_err)?;
        let removed = tx
            .execute(
                "DELETE FROM assignments WHERE batch = ?1 AND source = 'template'",
                [batch_id],
            )
            .map_err(sqlite_err)?;
        tx.commit().map_err(sqlite_err)?;
        Ok(removed as u64)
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
