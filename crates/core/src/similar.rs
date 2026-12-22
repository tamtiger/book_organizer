//! Suspected duplicates by name and size (docs/04 tiers 4-6). Never deletes anything: these
//! groups are for review only, because their contents differ.
//!
//! Names are normalised (`normalize`), put into *blocks* by their rarest tokens (prefix filtering) and only
//! compared inside a block, so 50,000 names never cost 1.25 billion comparisons. Names closer
//! than the threshold (Dice coefficient on token sets) are joined with union-find.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::bookmeta::META_SCORE_SQL;
use crate::dedupe::Member;
use crate::keep::KeepRules;
use crate::normalize::{Normalized, normalize_name, volumes_conflict};
use crate::store::{Result, Store};

#[derive(Debug, Clone, PartialEq)]
pub struct Params {
    /// Minimum Dice similarity of base-token sets, 0.5..=1.0.
    pub name_threshold: f64,
    /// Sizes within this percent of the largest count as "close".
    pub size_pct: f64,
    /// Blocks larger than this are skipped (and counted).
    pub max_block: usize,
}

impl Default for Params {
    fn default() -> Self {
        Params {
            name_threshold: 0.85,
            size_pct: 2.0,
            max_block: 300,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Same name, different edition/year/volume. Default: keep all.
    Version,
    /// Same name, different format. Default: keep all.
    Format,
    /// Similar names and nearly the same size.
    Size,
    /// Similar names, different content.
    Name,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Version => "version",
            Kind::Format => "format",
            Kind::Size => "size",
            Kind::Name => "name",
        }
    }
}

/// One file to compare. `identity` is one key per physical file (hardlinks share it).
#[derive(Debug, Clone)]
pub struct Candidate {
    pub id: i64,
    pub identity: String,
    pub ext: String,
    pub size: i64,
    pub hash: Option<Vec<u8>>,
    pub name: Normalized,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RawCluster {
    /// Indexes into the candidate slice, ascending.
    pub members: Vec<usize>,
    pub kind: Kind,
    /// Lowest pairwise similarity that joined the cluster (1.0 = identical names).
    pub score: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stats {
    pub comparisons: u64,
    pub skipped_blocks: u64,
    pub skipped_files: u64,
}

fn dice(a: &[&str], b: &[&str]) -> f64 {
    // both sorted and unique
    let (mut i, mut j, mut common) = (0, 0, 0usize);
    while i < a.len() && j < b.len() {
        match a[i].cmp(b[j]) {
            std::cmp::Ordering::Equal => {
                common += 1;
                i += 1;
                j += 1;
            }
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
        }
    }
    2.0 * common as f64 / (a.len() + b.len()) as f64
}

/// Numbers are judged as volumes, and a language tag marks a translation of the same book: neither
/// is a word that tells two names apart.
fn is_word(t: &str) -> bool {
    !t.bytes().all(|c| c.is_ascii_digit()) && !matches!(t, "eng" | "vie" | "en" | "vi")
}

/// One word traded for another ("... Viết" against "... Đọc") names a different book, however long
/// the rest is. Both sets are sorted and unique.
fn swapped_word(a: &[&str], b: &[&str]) -> bool {
    let only = |x: &[&str], y: &[&str]| -> Vec<bool> {
        x.iter()
            .filter(|t| y.binary_search(t).is_err())
            .map(|t| is_word(t))
            .collect()
    };
    only(a, b) == [true] && only(b, a) == [true]
}

/// Whether two words are one, typed differently: a letter off in a word long enough for that to be
/// a typo.
fn one_typo(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    if short.len() < 4 || long.len() - short.len() > 1 {
        return false;
    }
    let start = short.iter().zip(&long).take_while(|(x, y)| x == y).count();
    let skip = usize::from(short.len() == long.len());
    start == short.len() || short[start + skip..] == long[start + 1..]
}

/// So does the same frame around another subject ("Care guide for red roses - Ann" against "Care guide
/// for wild orchids - Ann"): a shared start and end, and words of its own on each side in between.
/// Takes the tokens in name order.
fn other_subject(a: &[String], b: &[String]) -> bool {
    let start = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let end = a[start..]
        .iter()
        .rev()
        .zip(b[start..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    let (mid_a, mid_b) = (&a[start..a.len() - end], &b[start..b.len() - end]);
    // the last word of a name cut short is the start of the whole word
    let cut = |short: &[String], long: &[String]| {
        short
            .last()
            .zip(long.last())
            .is_some_and(|(s, l)| l.starts_with(s.as_str()))
    };
    let cut_off = cut(mid_a, mid_b) || cut(mid_b, mid_a);
    let own = |x: &[String], y: &[String], all: &[String]| {
        x.iter().enumerate().any(|(i, t)| {
            is_word(t) && !all.contains(t) && !y.iter().any(|u| one_typo(t, u)) && !(cut_off && i + 1 == x.len())
        })
    };
    start > 0 && end > 0 && own(mid_a, mid_b, b) && own(mid_b, mid_a, a)
}

/// Prefix filtering: two token sets with Dice >= `t` must share a token among the first
/// `prefix_len` tokens of each (ordered rarest first), so blocking on those tokens finds every
/// pair above the threshold while comparing only a few.
fn prefix_len(n: usize, t: f64) -> usize {
    let nf = n as f64;
    let m_min = (t * nf / (2.0 - t) - 1e-9).ceil().max(1.0);
    let alpha = (t * (nf + m_min) / 2.0 - 1e-9).ceil().max(1.0);
    (n as isize - alpha as isize + 1).clamp(1, n as isize) as usize
}

struct Dsu(Vec<usize>);

impl Dsu {
    fn find(&mut self, x: usize) -> usize {
        let mut r = x;
        while self.0[r] != r {
            r = self.0[r];
        }
        let mut c = x;
        while self.0[c] != r {
            let n = self.0[c];
            self.0[c] = r;
            c = n;
        }
        r
    }
    fn union(&mut self, a: usize, b: usize) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra != rb {
            self.0[ra.max(rb)] = ra.min(rb);
        }
    }
}

/// Pure clustering over candidates (one per physical file, non-empty, readable).
pub fn cluster(cands: &[Candidate], params: &Params) -> (Vec<RawCluster>, Stats) {
    let mut stats = Stats::default();
    let sets: Vec<Vec<&str>> = cands
        .iter()
        .map(|c| {
            let mut t: Vec<&str> = c.name.tokens.iter().map(String::as_str).collect();
            t.sort_unstable();
            t.dedup();
            t
        })
        .collect();
    let mut df: HashMap<&str, usize> = HashMap::new();
    for s in &sets {
        for t in s {
            *df.entry(t).or_default() += 1;
        }
    }
    let mut blocks: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, s) in sets.iter().enumerate() {
        if s.is_empty() || cands[i].name.key.len() < 3 {
            continue;
        }
        let mut by_rarity: Vec<&str> = s.clone();
        by_rarity.sort_by_key(|t| (df[t], *t));
        for t in by_rarity.iter().take(prefix_len(s.len(), params.name_threshold)) {
            blocks.entry((*t).to_string()).or_default().push(i);
        }
    }
    let mut dsu = Dsu((0..cands.len()).collect());
    let mut min_edge: HashMap<usize, f64> = HashMap::new();
    let mut edges: Vec<(usize, usize, f64)> = Vec::new();
    let mut seen: HashSet<(usize, usize)> = HashSet::new();
    for members in blocks.values() {
        if members.len() < 2 {
            continue;
        }
        if members.len() > params.max_block {
            stats.skipped_blocks += 1;
            stats.skipped_files += members.len() as u64;
            continue;
        }
        for (a, &i) in members.iter().enumerate() {
            for &j in &members[a + 1..] {
                if !seen.insert((i.min(j), i.max(j))) {
                    continue;
                }
                stats.comparisons += 1;
                let d = dice(&sets[i], &sets[j]);
                if d >= params.name_threshold
                    && !swapped_word(&sets[i], &sets[j])
                    && !other_subject(&cands[i].name.tokens, &cands[j].name.tokens)
                {
                    edges.push((i, j, d));
                }
            }
        }
    }
    // a joined set keeps the numbers of all its members, so an unnumbered name cannot chain two
    // volumes into one group
    let mut joined: Vec<Normalized> = cands.iter().map(|c| c.name.clone()).collect();
    edges.retain(|&(i, j, _)| {
        let (a, b) = (dsu.find(i), dsu.find(j));
        if volumes_conflict(&joined[a], &joined[b].parts, &joined[b].volumes) {
            return false;
        }
        if a != b {
            dsu.union(a, b);
            // without a conflict one list holds the other: keep the longer, never both
            let mut merged = joined[a].clone();
            if joined[b].parts.len() > merged.parts.len() {
                merged.parts = joined[b].parts.clone();
            }
            if merged.volumes.is_empty() {
                merged.volumes = joined[b].volumes.clone();
            }
            joined[a.min(b)] = merged;
        }
        true
    });
    for &(i, _, d) in &edges {
        let r = dsu.find(i);
        let e = min_edge.entry(r).or_insert(1.0);
        *e = e.min(d);
    }
    let mut by_root: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..cands.len() {
        let r = dsu.find(i);
        by_root.entry(r).or_default().push(i);
    }
    let mut out = Vec::new();
    for (root, members) in by_root {
        if members.len() < 2 {
            continue;
        }
        // all hashes equal: an exact duplicate group, not a suspicion
        let first = &cands[members[0]].hash;
        if first.is_some() && members.iter().all(|&m| &cands[m].hash == first) {
            continue;
        }
        let kind = kind_of(cands, &members, params);
        out.push(RawCluster {
            members,
            kind,
            score: *min_edge.get(&root).unwrap_or(&1.0),
        });
    }
    (out, stats)
}

fn kind_of(cands: &[Candidate], members: &[usize], params: &Params) -> Kind {
    let versions: HashSet<&Vec<String>> = members.iter().map(|&m| &cands[m].name.version_tokens).collect();
    if versions.len() > 1 {
        return Kind::Version;
    }
    let keys: HashSet<&str> = members.iter().map(|&m| cands[m].name.key.as_str()).collect();
    let exts: HashSet<&str> = members.iter().map(|&m| cands[m].ext.as_str()).collect();
    if keys.len() == 1 && exts.len() > 1 {
        return Kind::Format;
    }
    let sizes = members.iter().map(|&m| cands[m].size);
    let (min, max) = (sizes.clone().min().unwrap_or(0), sizes.max().unwrap_or(0));
    if min > 0 && (max - min) as f64 * 100.0 <= params.size_pct * max as f64 {
        return Kind::Size;
    }
    Kind::Name
}

#[derive(Debug, Clone, PartialEq)]
pub struct SimilarGroup {
    pub id: String,
    pub kind: Kind,
    pub score: f64,
    pub reason: String,
    /// Ordered by keep preference; `members[0]` is the suggested copy to keep.
    pub members: Vec<Member>,
    pub keep_reason: String,
    /// For `Version` and `Format` the default is to keep every member.
    pub keep_all: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SimilarReport {
    pub groups: Vec<SimilarGroup>,
    pub stats: Stats,
}

fn reason(kind: Kind, members: &[Member], params: &Params) -> String {
    match kind {
        Kind::Version => "Cùng tên sách nhưng khác năm, lần xuất bản hoặc tập: mặc định giữ cả hai".to_string(),
        Kind::Format => {
            let mut e: Vec<String> = members.iter().map(|m| m.ext.to_uppercase()).collect();
            e.sort();
            e.dedup();
            format!("Cùng tên, khác định dạng ({}): mặc định giữ cả hai", e.join(", "))
        }
        Kind::Size => format!(
            "Tên giống nhau và dung lượng chênh dưới {}%: cần duyệt tay",
            params.size_pct
        ),
        Kind::Name => "Tên gần giống nhau nhưng nội dung khác: cần duyệt tay".to_string(),
    }
}

fn sql() -> String {
    format!(
        "SELECT id, path, name_nfc, size, mtime, volume_id, file_id, flags, hash_full, ext, ctime, COALESCE({META_SCORE_SQL}, 0) FROM files
         WHERE status = 'ok' AND size > 0 AND link_count >= 1 ORDER BY path"
    )
}

pub fn similar_groups(
    store: &Store,
    params: &Params,
    rules: &KeepRules,
    dismissed: &HashSet<String>,
) -> Result<SimilarReport> {
    let mut stmt = store.conn().prepare(&sql())?;
    let rows = stmt.query_map([], |r| {
        let m = Member {
            file_row_id: r.get(0)?,
            path: r.get(1)?,
            size: r.get(3)?,
            mtime: r.get(4)?,
            volume_id: r.get(5)?,
            file_id: r.get(6)?,
            flags: r.get(7)?,
            ext: r.get(9)?,
            ctime: r.get(10)?,
            meta_score: r.get(11)?,
        };
        Ok((m, r.get::<_, String>(2)?, r.get::<_, Option<Vec<u8>>>(8)?))
    })?;
    let mut members: Vec<Member> = Vec::new();
    let mut cands: Vec<Candidate> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for row in rows {
        let (m, name, hash) = row?;
        if !seen.insert(m.identity()) {
            continue; // hardlink twin: one physical file
        }
        cands.push(Candidate {
            id: m.file_row_id,
            identity: m.identity(),
            ext: m.ext.clone(),
            size: m.size,
            hash,
            name: normalize_name(&name),
        });
        members.push(m);
    }
    let (clusters, stats) = cluster(&cands, params);
    let mut groups = Vec::new();
    for c in clusters {
        let mut ms: Vec<Member> = c.members.iter().map(|&i| members[i].clone()).collect();
        let mut idents: Vec<String> = c.members.iter().map(|&i| cands[i].identity.clone()).collect();
        idents.sort();
        let id = format!("s:{}", &blake3::hash(idents.join("|").as_bytes()).to_hex()[..24]);
        if dismissed.contains(&id) {
            continue;
        }
        let keep_reason = crate::dedupe::order_members(&mut ms, rules);
        groups.push(SimilarGroup {
            id,
            kind: c.kind,
            score: c.score,
            reason: reason(c.kind, &ms, params),
            keep_all: matches!(c.kind, Kind::Version | Kind::Format),
            members: ms,
            keep_reason,
        });
    }
    Ok(SimilarReport { groups, stats })
}
