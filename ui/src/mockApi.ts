// In-memory backend used when the page runs in a plain browser (npm run dev) so the UI can be
// looked at without the Tauri shell. It is never used inside the desktop app.

import type { Api, ScanHandlers } from "./api";
import type {
  BatchDto,
  ErrorDto,
  RootDto,
  GroupDto,
  MoveOpDto,
  PlanDto,
  RenameRowDto,
  RenameRule,
  RulesetDto,
  SelectionDto,
  SettingsDto,
  SimilarGroupDto,
  SuggestionDto,
  SuggestionFilterDto,
  TopicDto,
} from "./types";

const fail = (code: string, message: string): Promise<never> => Promise.reject({ code, message } satisfies ErrorDto);
const baseOf = (p: string) => p.slice(p.lastIndexOf("\\") + 1);
const dirOf = (p: string) => p.slice(0, p.lastIndexOf("\\"));
const stemOf = (n: string) => (n.includes(".") ? n.slice(0, n.lastIndexOf(".")) : n);
const extOf = (n: string) => (n.includes(".") ? n.slice(n.lastIndexOf(".") + 1) : "");
const ABSOLUTE = /^[A-Za-z]:[\\/]/;

/** Mirrors `rename.rs`: the rules are checked first, then applied to the file stem in order. */
function ruleError(rules: RenameRule[]): string | null {
  if (rules.length === 0) return "Cần ít nhất một quy tắc.";
  for (const [i, r] of rules.entries()) {
    const at = (m: string) => `Quy tắc ${i + 1}: ${m}`;
    if (r.type === "find_replace") {
      if (r.find === "") return at("Ô “Tìm” không được để trống.");
      if (r.regex) {
        try {
          new RegExp(r.find);
        } catch {
          return at("Biểu thức chính quy không hợp lệ.");
        }
      }
    } else if (r.type === "numbering") {
      if (r.step === 0 || r.step > 1_000_000 || r.start > 1_000_000_000 || r.width > 12) return at("Đánh số: bước từ 1 đến 1.000.000, độ rộng tối đa 12, bắt đầu tối đa 1.000.000.000.");
    } else if (r.type === "template") {
      const unknown = [...r.pattern.matchAll(/\{(\w*)\}/g)].find((m) => !["title", "author", "year", "isbn", "topic", "name"].includes(m[1] as string));
      if (unknown) return at(`Trường {${unknown[1]}} không tồn tại.`);
    }
  }
  return null;
}

function checkSettings(s: SettingsDto): string | null {
  if (!(s.nameThreshold >= 0.5 && s.nameThreshold <= 1)) return "Ngưỡng giống tên phải từ 0,5 đến 1.";
  if (!(s.sizePct >= 0 && s.sizePct <= 50)) return "Ngưỡng chênh dung lượng phải từ 0 đến 50%.";
  if (!(Number.isInteger(s.maxBlock) && s.maxBlock >= 10 && s.maxBlock <= 5000)) return "Giới hạn khối phải từ 10 đến 5000.";
  const ok = (v: number) => v > 0 && v <= 1;
  if (!(ok(s.thresholdHigh) && ok(s.thresholdLow) && s.thresholdLow <= s.thresholdHigh)) return "Ngưỡng tin cậy phải trong khoảng (0; 1] và ngưỡng thấp không lớn hơn ngưỡng cao.";
  if (s.watchMinutes !== 0 && !(Number.isInteger(s.watchMinutes) && s.watchMinutes >= 5 && s.watchMinutes <= 1440)) return "Chu kỳ theo dõi phải là 0 (tắt) hoặc từ 5 đến 1440 phút.";
  if (s.scanExtensions.length === 0 || s.scanExtensions.length > 30 || s.scanExtensions.some((e) => !/^[A-Za-z0-9]{1,8}$/.test(e))) return "Danh sách định dạng cần quét không được để trống, tối đa 30 mục, mỗi mục chỉ gồm chữ và số (tối đa 8 ký tự).";
  if (s.uncategorizedFolders.length > 100 || s.uncategorizedFolders.some((f) => { const t = f.trim(); return !t || [...t].length > 80 || /[\\/]/.test(t); })) return "Danh sách thư mục chưa phân loại tối đa 100 mục, mỗi mục là tên thư mục (1-80 ký tự, không chứa \\ hoặc /).";
  if (s.projectFolders.length > 100 || s.projectFolders.some((f) => { const t = f.trim(); return !t || [...t].length > 80 || /[\\/]/.test(t); })) return "Danh sách thư mục dự án tối đa 100 mục, mỗi mục là tên thư mục (1-80 ký tự, không chứa \\ hoặc /).";
  if (s.destRoot.trim() !== "" && !ABSOLUTE.test(s.destRoot.trim())) return "Thư mục đích phải là đường dẫn đầy đủ (ví dụ D:\\Sách).";
  return null;
}


const MB = 1024 * 1024;

function sampleGroups(): GroupDto[] {
  const mk = (id: string, name: string, size: number, copies: string[]): GroupDto => ({
    id,
    size,
    members: copies.map((p, i) => ({
      id: Number(id.slice(0, 2)) * 10 + i,
      path: `D:\\Sach\\${p}\\${name}`,
      size,
      mtimeSecs: 1_600_000_000 + i * 86_400,
      volumeId: "1A2B3C4D",
      ext: "pdf",
    })),
    keepIndex: 0, nameWarning: false,
    keepReason: "giữ bản có ngày sửa cũ nhất",
    keepDetails: copies.map((_, i) => ({
      memberId: Number(id.slice(0, 2)) * 10 + i,
      rank: i,
      factors: i === 0 ? ["Thư mục đã phân loại"] : [],
      summary: i === 0 ? "Được đề xuất giữ" : "Ngày sửa mới hơn",
    })),
    reclaimableByVolume: { "1A2B3C4D": size * (copies.length - 1) },
    reclaimableBytes: size * (copies.length - 1),
  });
  return [
    mk("11".repeat(32), "Clean Code.pdf", 24 * MB, ["Programming", "Downloads", "Backup"]),
    mk("22".repeat(32), "Sách giáo khoa Toán 12.pdf", 61 * MB, ["Hoc tap", "Tai ve"]),
  ];
}

function sampleSimilar(): SimilarGroupDto[] {
  const m = (id: number, name: string, ext: string, size: number) => ({
    id,
    path: `D:\\Sach\\${name}.${ext}`,
    size,
    mtimeSecs: 1_650_000_000 + id * 86_400,
    volumeId: "1A2B3C4D",
    ext,
  });
  return [
    {
      id: "s:format1",
      kind: "format",
      score: 1,
      reason: "Cùng tên, khác định dạng (EPUB, PDF): mặc định giữ cả hai",
      members: [m(901, "Dune", "epub", 1 * MB), m(902, "Dune", "pdf", 9 * MB)],
      keepIndex: 0,
      keepReason: "giữ bản có định dạng ưu tiên (EPUB)",
      keepAll: true,
    },
    {
      id: "s:name1",
      kind: "name",
      score: 0.9,
      reason: "Tên gần giống nhau nhưng nội dung khác: cần duyệt tay",
      members: [m(903, "Atlas of Anatomy", "pdf", 50 * MB), m(904, "atlas_of_anatomy (1)", "pdf", 52 * MB)],
      keepIndex: 0,
      keepReason: "cùng định dạng: giữ bản có dung lượng lớn hơn",
      keepAll: false,
    },
  ];
}

export function createMockApi(): Api {
  const groups = sampleGroups();
  let similar = sampleSimilar();
  let dismissed: typeof similar = [];
  const ghostRoots: RootDto[] = [];
  let settings: SettingsDto = { preferredRoots: [], formatOrder: ["epub", "pdf", "mobi"], nameThreshold: 0.85, sizePct: 2, maxBlock: 300, thresholdHigh: 0.8, thresholdLow: 0.5, destRoot: "", watchMinutes: 0, scanExtensions: ["pdf", "epub", "mobi", "azw3", "djvu", "chm"], uncategorizedFolders: ["other", "others", "khac", "chưa phân loại", "unsorted", "inbox", "download", "downloads", "tải về", "new", "temp", "tmp"], preferScanNames: true, skipProjectFolders: true, projectFolders: [] };
  const batches: BatchDto[] = [];
  /** What each batch moved, so undo can put it back (delete batches have nothing to restore). */
  const moved = new Map<number, { id: number; from: string; to: string }[]>();
  let topics: TopicDto[] = [];
  let rulesets: RulesetDto[] = [];
  let nextTopic = 1;
  let exclusions: { id: number; path: string; kind: "file" | "folder"; createdAt: string }[] = [];
  let nextExclusion = 1;
  const files: SuggestionDto[] = [
    ["Clean Code", "Robert Martin", 2008, "high", "Lập trình"],
    ["Đắc nhân tâm", "Dale Carnegie", 1936, "medium", "Kỹ năng sống"],
    ["Mắt biếc", "Nguyễn Nhật Ánh", 1990, "high", "Văn học"],
    ["scan_0001", null, null, "low", ""],
  ].map(([t, a, y, level, topic], i) => ({
    fileId: i + 1,
    path: `D:\\Sach\\${t}.pdf`,
    title: t as string,
    author: a as string | null,
    year: y as number | null,
    isScan: i === 3,
    isNew: i === 2,
    topicId: null,
    tagIds: [],
    confidence: level === "high" ? 0.9 : level === "medium" ? 0.65 : 0,
    level: level as SuggestionDto["level"],
    assigned: false,
    source: null,
    reasons: level === "low" ? [] : [{ signal: "title", text: `tiêu đề chứa “${topic}”` }],
  }));
  let templateDefs: { id: number; keywords: string[] }[] = [];
  let suggestionBatch = 0;
  const bulk = new Map<number, { batchId: number; level: SuggestionDto["level"]; confidence: number }>();
  const matching = (f: SuggestionDto) => {
    const text = (f.title ?? baseOf(f.path)).toLowerCase();
    return templateDefs.filter((d) => d.keywords.some((k) => text.includes(k.toLowerCase())));
  };
  let scanned: { roots: string[]; excludes: string[] } = { roots: [], excludes: [] };
  const handlers = new Set<ScanHandlers>();
  let timer: number | undefined;
  let batchRunning = false;

  const emit = (f: (h: ScanHandlers) => void) => [...handlers].forEach(f);
  const nextBatch = (kind: BatchDto["kind"], total: number, done: number, ops: { id: number; from: string; to: string }[] = []) => {
    const id = batches.length + 1;
    batches.unshift({ id, createdAtSecs: Math.floor(Date.now() / 1000), status: "done", kind, total, counts: { done } });
    moved.set(id, ops);
    return id;
  };

  const isExcluded = (f: SuggestionDto, rules = exclusions) =>
    rules.some((e) => {
      const p = f.path.toLowerCase();
      const q = e.path.toLowerCase();
      return e.kind === "file" ? p === q : p === q || p.startsWith(`${q}\\`);
    });

  /** Same order as the backend: scans, query, new, (topic counts), topic, (level counts), level. */
  const page = (f: SuggestionFilterDto, maxLimit = 500) => {
    const q = (f.query ?? "").trim().toLowerCase();
    const limit = f.limit ? Math.min(f.limit, maxLimit) : 100;
    const counts = { high: 0, medium: 0, low: 0, assigned: 0 };
    const topicCounts: Record<string, number> = {};
    let newCount = 0;
    let total = 0;
    const items: SuggestionDto[] = [];
    for (const x of files) {
      if (isExcluded(x)) continue;
      if (f.onlyScans && !x.isScan) continue;
      if (q && !x.path.toLowerCase().includes(q)) continue;
      if (x.isNew) newCount++;
      if (f.onlyNew && !x.isNew) continue;
      if (x.topicId !== null) topicCounts[x.topicId] = (topicCounts[x.topicId] ?? 0) + 1;
      for (const t of x.tagIds) if (t !== x.topicId) topicCounts[t] = (topicCounts[t] ?? 0) + 1;
      if (f.topicId != null && x.topicId !== f.topicId && !x.tagIds.includes(f.topicId)) continue;
      counts[x.level]++;
      if (f.level && f.level !== x.level) continue;
      if (total >= (f.offset ?? 0) && items.length < limit) items.push(x);
      total++;
    }
    return { total, counts, topicCounts, newCount, items };
  };

  const cleanName = (name: string) => {
    const n = name.trim();
    return n === "" || [...n].length > 80 ? null : n;
  };
  const badTopic = () => fail("bad_topic", "Tên chủ đề không được để trống và tối đa 80 ký tự.");
  const unique = (name: string, parentId: number | null, except: number | null) =>
    topics.some((t) => t.parentId === parentId && t.id !== except && t.name.toLowerCase() === name.toLowerCase());
  const topicPath = (id: number): string => {
    const t = topics.find((x) => x.id === id);
    return t ? (t.parentId === null ? t.name : `${topicPath(t.parentId)}\\${t.name}`) : "";
  };

  /** Rules over the selected files, in path order (numbering follows it). */
  function renameRows(ids: number[], rules: RenameRule[]): Promise<RenameRowDto[]> {
    const bad = ruleError(rules);
    if (bad) return fail("bad_rule", bad);
    const picked = files.filter((f) => ids.includes(f.fileId)).sort((a, b) => a.path.toLowerCase().localeCompare(b.path.toLowerCase()));
    const seen = new Set<string>();
    const rows = picked.map((f, index): RenameRowDto => {
      const old = baseOf(f.path);
      const ext = extOf(old);
      let stem = stemOf(old);
      const missing: string[] = [];
      for (const r of rules) {
        if (r.type === "cleanup") {
          if (r.underscores_to_spaces) stem = stem.replace(/_/g, " ");
          if (r.strip_copy_markers) stem = stem.replace(/\s*\(\d+\)$/, "").replace(/\s*-\s*Copy$/i, "").replace(/^Copy of\s+/i, "");
          if (r.strip_brackets) stem = stem.replace(/\[[^\]]*\]/g, "");
          if (r.collapse_spaces) stem = stem.replace(/\s+/g, " ");
          if (r.trim) stem = stem.trim().replace(/\.+$/, "");
        } else if (r.type === "case") {
          stem = r.mode === "lower" ? stem.toLowerCase() : r.mode === "upper" ? stem.toUpperCase() : r.mode === "sentence" ? stem.charAt(0).toUpperCase() + stem.slice(1).toLowerCase() : stem.toLowerCase().replace(/(^|\s)(\S)/g, (_m, a: string, b: string) => a + b.toUpperCase());
        } else if (r.type === "find_replace") {
          stem = stem.replace(r.regex ? new RegExp(r.find, r.case_sensitive ? "g" : "gi") : new RegExp(r.find.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"), r.case_sensitive ? "g" : "gi"), r.replace);
        } else if (r.type === "template") {
          const facts: Record<string, string | null> = { title: f.title, author: f.author, year: f.year === null ? null : String(f.year), isbn: null, topic: f.topicId === null ? null : (topics.find((t) => t.id === f.topicId)?.name ?? null), name: stemOf(old) };
          const fill = (text: string, optional: boolean): string | null => {
            let ok = true;
            const out = text.replace(/\{(\w+)\}/g, (_m, k: string) => {
              const v = facts[k];
              if (v === null || v === undefined || v === "") {
                ok = false;
                if (!optional) missing.push(k);
                return "";
              }
              return v;
            });
            return ok ? out : null;
          };
          stem = r.pattern.replace(/\[([^\]]*)\]/g, (_m, inner: string) => fill(inner, true) ?? "").replace(/\{(\w+)\}|[^[\]]+/g, (m) => (m.startsWith("{") ? (fill(m, false) ?? "") : m));
        } else {
          const n = String(r.start + index * r.step).padStart(r.width, "0");
          stem = r.position === "prefix" ? `${n}${r.separator}${stem}` : `${stem}${r.separator}${n}`;
        }
      }
      const row: RenameRowDto = { fileId: f.fileId, path: f.path, oldName: old, newName: old, status: "unchanged", reason: null, suffixed: false, truncated: false, doubt: null };
      if (missing.length > 0) return { ...row, status: "missing_data", reason: [...new Set(missing)].join(", ") };
      let name = ext ? `${stem}.${ext}` : stem;
      if (name === old) return row;
      if (/[<>:"/\\|?*]/.test(name) || stem.trim() === "") return { ...row, status: "blocked", reason: "bad_name" };
      if (dirOf(f.path).length + 1 + name.length > Math.max(259, f.path.length)) return { ...row, status: "blocked", reason: "path_too_long" };
      let suffixed = false;
      for (let n = 2; seen.has(`${dirOf(f.path)}\\${name}`.toLowerCase()); n++) {
        name = `${stem} (${n})${ext ? `.${ext}` : ""}`;
        suffixed = true;
      }
      seen.add(`${dirOf(f.path)}\\${name}`.toLowerCase());
      return { ...row, newName: name, status: "changed", suffixed };
    });
    return Promise.resolve(rows);
  }
  const renamePlan = (rows: RenameRowDto[]) => ({
    rows,
    changedCount: rows.filter((r) => r.status === "changed").length,
    unchangedCount: rows.filter((r) => r.status === "unchanged").length,
    missingCount: rows.filter((r) => r.status === "missing_data").length,
    blockedCount: rows.filter((r) => r.status === "blocked").length,
    suffixedCount: rows.filter((r) => r.suffixed).length,
  });

  const movePlan = (destRoot: string, items: { fileId: number; topicId: number }[]): Promise<{ ops: MoveOpDto[]; plannedCount: number; blockedCount: number; renamedCount: number; crossVolumeCount: number; totalBytes: number }> => {
    if (!ABSOLUTE.test(destRoot.trim())) return fail("bad_dest", "Thư mục đích phải là đường dẫn đầy đủ (ví dụ D:\\Sách).");
    if (items.some((i) => !topics.some((t) => t.id === i.topicId))) return fail("unknown_topic", "Chủ đề không tồn tại.");
    const ops = items.map((i): MoveOpDto => {
      const f = files.find((x) => x.fileId === i.fileId);
      if (!f) return { fileId: i.fileId, from: "", to: "", size: 0, renamed: false, crossVolume: false, status: "blocked", reason: "unknown_file" };
      const to = `${destRoot.trim().replace(/[\\/]+$/, "")}\\${topicPath(i.topicId)}\\${baseOf(f.path)}`;
      const same = to.toLowerCase() === f.path.toLowerCase();
      return { fileId: i.fileId, from: f.path, to, size: 1024, renamed: false, crossVolume: false, status: same ? "blocked" : "planned", reason: same ? "same_location" : null };
    });
    const planned = ops.filter((o) => o.status === "planned");
    return Promise.resolve({ ops, plannedCount: planned.length, blockedCount: ops.length - planned.length, renamedCount: 0, crossVolumeCount: 0, totalBytes: planned.reduce((n, o) => n + o.size, 0) });
  };
  const runMoves = (kind: BatchDto["kind"], moves: { id: number; from: string; to: string }[], total: number) => {
    for (const m of moves) {
      const f = files.find((x) => x.fileId === m.id);
      if (f) f.path = m.to;
    }
    const id = nextBatch(kind, total, moves.length, moves);
    return { batchId: id, done: moves.length, skipped: total - moves.length, failed: 0, blocked: 0, cancelled: false };
  };

  return {
    async scanStart(roots, excludes) {
      if (timer !== undefined) return fail("scan_running", "Đang quét: hãy đợi quét xong hoặc hủy.");
      scanned = { roots, excludes };
      let seen = 0;
      timer = window.setInterval(() => {
        seen += 250;
        emit((h) => h.onProgress({ phase: seen < 1000 ? "scanning" : "hashing", filesSeen: seen, filesHashed: Math.max(0, seen - 1000), errors: 0, done: Math.min(1500, seen), total: 1500 }));
        if (seen >= 1500) {
          window.clearInterval(timer);
          timer = undefined;
          emit((h) => h.onFinished({ status: "completed", filesSeen: seen, errors: 0, reparse: 0, cloudOnly: 0, headTailHashed: 12, fullHashed: 5, metadataRead: 0, scanPdfs: 0, offlineRoots: [], skippedProjectDirs: 2 }));
        }
      }, 300);
    },
    async scanCancel() {
      if (timer === undefined) return false;
      window.clearInterval(timer);
      timer = undefined;
      emit((h) => h.onFinished({ status: "cancelled", filesSeen: 0, errors: 0, reparse: 0, cloudOnly: 0, headTailHashed: 0, fullHashed: 0, metadataRead: 0, scanPdfs: 0, offlineRoots: [], skippedProjectDirs: 0 }));
      return true;
    },
    async batchCancel() {
      return batchRunning; // the mock batches finish at once
    },
    async onScan(h) {
      handlers.add(h);
      return () => {
        handlers.delete(h); // only this listener: another one (StrictMode mounts twice) stays
      };
    },
    async groups() {
      return groups;
    },
    async preview(sels: SelectionDto[]): Promise<PlanDto> {
      const ops = sels.flatMap((s) => {
        const g = groups.find((x) => x.id === s.groupId);
        return s.deleteIds.map((id) => {
          const m = g?.members.find((x) => x.id === id);
          return { id, path: m?.path ?? "", size: m?.size ?? 0, groupId: s.groupId, status: "planned" as const, blockReason: null };
        });
      });
      return { ops, plannedCount: ops.length, blockedCount: 0, reclaimableBytes: ops.reduce((n, o) => n + o.size, 0) };
    },
    async apply(sels) {
      const n = sels.reduce((c, s) => c + s.deleteIds.length, 0);
      const id = nextBatch("delete", n, n);
      return { batchId: id, done: n, skipped: 0, failed: 0, blocked: 0, cancelled: false };
    },
    async history() {
      return { batches };
    },
    async scanErrors(limit) {
      const all = [
        { path: "D:\\Sach\\Dang mo.pdf", reason: "locked" },
        { path: "D:\\Sach\\Rieng tu.epub", reason: "access_denied" },
      ];
      return all.slice(0, Math.max(0, limit));
    },
    async lastScan() {
      return { roots: [...scanned.roots], excludes: [...scanned.excludes] };
    },
    async listRoots() {
      return [...ghostRoots];
    },
    async forgetRoot(rootId) {
      const i = ghostRoots.findIndex((r) => r.id === rootId);
      const root = ghostRoots[i];
      if (!root) return fail("unknown_root", "Thư mục này không có trong danh sách.");
      if (root.online) return fail("root_online", "Thư mục này đang truy cập được, chỉ có thể quên thư mục đang ngoại tuyến.");
      ghostRoots.splice(i, 1);
    },
    async undo(batchId) {
      const b = batches.find((x) => x.id === batchId);
      const back = moved.get(batchId) ?? [];
      for (const m of back) {
        const f = files.find((x) => x.fileId === m.id);
        if (f) f.path = m.from;
      }
      if (b) {
        b.status = "undone";
        b.counts = { undone: b.total };
      }
      return { batchId, restored: b?.total ?? 0, skipped: 0 };
    },
    async pickSaveFile(name) {
      return `E:\\${name}`;
    },
    async exportCsv(kind, dest, filter) {
      if (kind !== "books" && kind !== "duplicates") return fail("bad_export", "Loại xuất không hợp lệ (books hoặc duplicates).");
      if (!ABSOLUTE.test(dest) || !dest.toLowerCase().endsWith(".csv")) return fail("bad_export", "File xuất phải có đuôi .csv và là đường dẫn đầy đủ.");
      if (kind === "duplicates") return { rows: groups.reduce((n, g) => n + g.members.length, 0) };
      return { rows: page({ ...(filter ?? {}), offset: 0, limit: Number.MAX_SAFE_INTEGER }, Number.MAX_SAFE_INTEGER).total };
    },
    async markNewReviewed() {
      for (const f of files) f.isNew = false;
    },
    async pickFolder() {
      return "D:\\Sach";
    },
    async similarGroups() {
      return { groups: similar, dismissed, comparisons: 12, skippedBlocks: 0, skippedFiles: 0 };
    },
    async dismissSimilar(id) {
      dismissed = [...dismissed, ...similar.filter((g) => g.id === id)];
      similar = similar.filter((g) => g.id !== id);
    },
    async batchFiles() {
      return [{ from: "D:\\Sach\\cu.pdf", to: "D:\\Sach\\moi.pdf", state: "done" }];
    },
    async checkRoot() {},
    async restoreSimilar(id) {
      similar = [...similar, ...dismissed.filter((g) => g.id === id)];
      dismissed = dismissed.filter((g) => g.id !== id);
    },
    async settings() {
      return settings;
    },
    async saveSettings(s) {
      const bad = checkSettings(s);
      if (bad) return fail("bad_settings", bad);
      settings = { ...s, scanExtensions: [...new Set(s.scanExtensions.map((e) => e.trim().replace(/^\./, "").toLowerCase()))], uncategorizedFolders: s.uncategorizedFolders.map((f) => f.trim().toLowerCase()), projectFolders: s.projectFolders.map((f) => f.trim().toLowerCase()) };
      return settings;
    },
    async reveal() {},
    async openFile() {},
    async topics() {
      return topics;
    },
    async applyTemplate() {
      const general: [string, string[]][] = [
        ["Văn học", ["văn học", "mắt biếc"]],
        ["Thiếu nhi", []],
        ["Manga - Comic", []],
        ["Kinh tế - Quản trị", ["kinh tế", "kinh doanh"]],
        ["Tâm lý - Kỹ năng sống", ["tâm lý", "kỹ năng sống", "đắc nhân tâm"]],
        ["Nuôi dạy con - Gia đình", []],
        ["Giáo dục - Giáo trình", []],
        ["Ngoại ngữ - Từ điển", []],
        ["Lịch sử - Địa lý", []],
        ["Chính trị - Pháp lý - Triết học", []],
        ["Tôn giáo - Tâm linh", []],
        ["Khoa học - Toán học", []],
        ["Công nghệ thông tin - Lập trình", ["lập trình", "clean code", "python", "java", "rust"]],
        ["Kỹ thuật - Công nghệ", []],
        ["Y học - Sức khỏe", []],
        ["Nông nghiệp - Làm vườn - Thú nuôi", []],
        ["Nấu ăn - Nội trợ", []],
        ["Tiểu sử - Hồi ký", []],
        ["Văn hóa - Nghệ thuật - Du lịch", []],
        ["Thể thao - Giải trí", []],
        ["Truyền thông - Báo chí", []],
        ["Tổng hợp - Bách khoa", []],
        ["Khác", []],
      ];
      const genres = ["Kiếm hiệp", "Tiên hiệp", "Huyền huyễn", "Khoa huyễn", "Đô thị", "Dị giới", "Dị năng", "Hệ thống", "Võng du", "Xuyên không", "Trọng sinh", "Xuyên nhanh", "Linh dị - Kinh dị", "Trinh thám", "Quân sự", "Lịch sử", "Cung đấu - Cổ đại", "Quan trường", "Ngôn tình", "Đam mỹ", "Bách hợp", "Light Novel", "Mạt thế", "Điền văn", "Nữ cường", "Hài hước", "Thám hiểm - Phiêu lưu", "Vô hạn lưu"];
      let createdTopics = 0;
      for (const [name, kws] of general) {
        if (!topics.some((t) => t.parentId === null && t.name.toLowerCase() === name.toLowerCase())) {
          topics = [...topics, { id: nextTopic++, name, parentId: null, keywords: kws, position: topics.length }];
          createdTopics++;
        }
      }
      let parent = topics.find((t) => t.parentId === null && t.name === "Thể loại truyện");
      if (!parent) {
        parent = { id: nextTopic++, name: "Thể loại truyện", parentId: null, keywords: [], position: topics.length };
        topics = [...topics, parent];
        createdTopics++;
      }
      for (const name of genres) {
        if (!topics.some((t) => t.parentId === parent.id && t.name.toLowerCase() === name.toLowerCase())) {
          topics = [...topics, { id: nextTopic++, name, parentId: parent.id, keywords: [name.toLowerCase()], position: topics.length }];
          createdTopics++;
        }
      }
      templateDefs = [
        ...general.map(([name, kws]) => ({ id: topics.find((t) => t.parentId === null && t.name === name)?.id ?? -1, keywords: kws })),
        ...genres.map((name) => ({ id: topics.find((t) => t.parentId === parent.id && t.name === name)?.id ?? -1, keywords: [name.toLowerCase()] })),
      ].filter((d) => d.id >= 0 && d.keywords.length > 0);
      // like the backend: the books now have suggestions, none is assigned yet
      for (const f of files) {
        if (f.topicId !== null) continue;
        const primary = matching(f)[0]?.id;
        if (primary !== undefined) Object.assign(f, { topicId: primary, level: "high", confidence: 0.9 });
      }
      return { topics, createdTopics };
    },
    async applySuggestions(filter) {
      const batchId = ++suggestionBatch;
      let assigned = 0;
      let tagged = 0;
      for (const f of page({ ...filter, level: null, offset: 0, limit: files.length }, files.length).items) {
        const wanted = filter.level ? f.level === filter.level && f.level !== "low" : f.level === "high" || f.level === "medium";
        if (f.assigned || !wanted || f.topicId === null) continue;
        bulk.set(f.fileId, { batchId, level: f.level, confidence: f.confidence });
        const extra = matching(f).map((d) => d.id).filter((id) => id !== f.topicId && !f.tagIds.includes(id));
        f.tagIds = [...f.tagIds, ...extra];
        tagged += extra.length;
        Object.assign(f, { assigned: true, source: "auto", level: "assigned", confidence: 1 });
        assigned++;
      }
      return { batchId, assigned, tagged };
    },
    async undoSuggestions(batchId) {
      let removed = 0;
      for (const f of files) {
        const before = bulk.get(f.fileId);
        if (before?.batchId !== batchId || f.source !== "auto") continue;
        bulk.delete(f.fileId);
        Object.assign(f, { assigned: false, source: null, level: before.level, confidence: before.confidence, tagIds: [] });
        removed++;
      }
      return removed;
    },
    async addTopic(name, parentId) {
      const n = cleanName(name);
      if (n === null) return badTopic();
      if (parentId !== null && !topics.some((t) => t.id === parentId)) return fail("unknown_topic", "Chủ đề không tồn tại.");
      if (unique(n, parentId, null)) return fail("topic_exists", "Đã có chủ đề cùng tên ở cấp này.");
      const t = { id: nextTopic++, name: n, parentId, keywords: [], position: topics.length };
      topics = [...topics, t];
      return t;
    },
    async renameTopic(id, name) {
      const t = topics.find((x) => x.id === id);
      if (!t) return fail("unknown_topic", "Chủ đề không tồn tại.");
      const n = cleanName(name);
      if (n === null) return badTopic();
      if (unique(n, t.parentId, id)) return fail("topic_exists", "Đã có chủ đề cùng tên ở cấp này.");
      topics = topics.map((x) => (x.id === id ? { ...x, name: n } : x));
    },
    async deleteTopic(id) {
      if (!topics.some((t) => t.id === id)) return fail("unknown_topic", "Chủ đề không tồn tại.");
      const gone = new Set([id]);
      for (let grew = true; grew; ) {
        grew = false;
        for (const t of topics) if (t.parentId !== null && gone.has(t.parentId) && !gone.has(t.id)) (gone.add(t.id), (grew = true));
      }
      topics = topics.filter((t) => !gone.has(t.id));
      for (const f of files) {
        if (f.topicId !== null && gone.has(f.topicId)) {
          f.tagIds = [];
          Object.assign(f, { topicId: null, assigned: false, source: null, level: "low", confidence: 0 });
        } else {
          f.tagIds = f.tagIds.filter((t) => !gone.has(t));
        }
      }
    },
    async assign(r) {
      if (r.topicId !== null && !topics.some((t) => t.id === r.topicId)) return fail("unknown_topic", "Chủ đề không tồn tại.");
      if (r.fileIds.some((id) => !files.some((f) => f.fileId === id))) return fail("unknown_file", "File không còn trong danh sách đã quét.");
      for (const f of files) {
        if (!r.fileIds.includes(f.fileId)) continue;
        if (r.topicId === null) {
          f.tagIds = [];
          Object.assign(f, { topicId: null, assigned: false, source: null, level: "low", confidence: 0 });
        } else {
          f.tagIds = f.tagIds.filter((t) => t !== r.topicId);
          Object.assign(f, { topicId: r.topicId, assigned: true, source: "manual", level: "assigned", confidence: 1 });
        }
      }
      return { assigned: r.fileIds.length, rulesAdded: 0 };
    },
    async tagFiles(r) {
      if (!topics.some((t) => t.id === r.topicId)) return fail("unknown_topic", "Chủ đề không tồn tại.");
      const targets = files.filter((f) => r.fileIds.includes(f.fileId));
      if (targets.some((f) => f.topicId === null)) return fail("no_assignment", "Hãy gán chủ đề chính trước khi gắn thẻ thể loại.");
      let updated = 0;
      for (const f of targets) {
        if (r.add) {
          if (f.topicId === r.topicId || f.tagIds.includes(r.topicId)) continue;
          f.tagIds = [...f.tagIds, r.topicId];
          updated++;
        } else if (f.tagIds.includes(r.topicId)) {
          f.tagIds = f.tagIds.filter((t) => t !== r.topicId);
          updated++;
        }
      }
      return { updated };
    },
    async classificationExclusions() {
      return [...exclusions];
    },
    async excludeFile(fileId) {
      const f = files.find((x) => x.fileId === fileId);
      if (!f) return fail("unknown_file", "File không còn trong danh sách đã quét.");
      const existing = exclusions.find((e) => e.path.toLowerCase() === f.path.toLowerCase());
      if (existing) {
        return { ...existing, added: false, hiddenFiles: files.filter((x) => isExcluded(x, [existing])).length };
      }
      const item = { id: nextExclusion++, path: f.path, kind: "file" as const, createdAt: String(Math.floor(Date.now() / 1000)) };
      exclusions = [...exclusions, item];
      return { ...item, added: true, hiddenFiles: files.filter((x) => isExcluded(x, [item])).length };
    },
    async excludeFolder(fileId) {
      const f = files.find((x) => x.fileId === fileId);
      if (!f) return fail("unknown_file", "File không còn trong danh sách đã quét.");
      const path = dirOf(f.path);
      if (!path) return fail("bad_path", "Không xác định được thư mục cha của file.");
      const existing = exclusions.find((e) => e.path.toLowerCase() === path.toLowerCase());
      if (existing) {
        return { ...existing, added: false, hiddenFiles: files.filter((x) => isExcluded(x, [existing])).length };
      }
      const item = { id: nextExclusion++, path, kind: "folder" as const, createdAt: String(Math.floor(Date.now() / 1000)) };
      exclusions = [...exclusions, item];
      return { ...item, added: true, hiddenFiles: files.filter((x) => isExcluded(x, [item])).length };
    },
    async restoreClassificationExclusion(id) {
      if (!exclusions.some((e) => e.id === id)) return fail("unknown_exclusion", "Mục loại trừ này không còn tồn tại.");
      exclusions = exclusions.filter((e) => e.id !== id);
    },
    async assignFolder(fileId, topicId) {
      const f = files.find((x) => x.fileId === fileId);
      if (!f) return fail("unknown_file", "File không còn trong danh sách đã quét.");
      return this.assign({ fileIds: files.filter((x) => dirOf(x.path) === dirOf(f.path)).map((x) => x.fileId), topicId });
    },
    async suggestions(f) {
      return page(f);
    },
    async suggestionIds(f) {
      const all: { fileId: number; topicId: number | null }[] = [];
      for (;;) {
        const p = page({ ...f, offset: all.length, limit: 500 });
        all.push(...p.items.map((i) => ({ fileId: i.fileId, topicId: i.topicId })));
        if (p.items.length === 0 || all.length >= p.total) return all;
      }
    },
    async thumbnail(id) {
      if (!files.some((f) => f.fileId === id)) return fail("unknown_file", "File không còn trong danh sách đã quét.");
      return "data:image/png;base64,iVBORw0KGgo=";
    },
    async previewMove(destRoot, items) {
      return movePlan(destRoot, items);
    },
    async renamePreview(r) {
      return renamePlan(await renameRows(r.fileIds, r.rules));
    },
    async applyRename(r) {
      const rows = await renameRows(r.fileIds, r.rules);
      const todo = rows.filter((x) => x.status === "changed" && !(r.excludeIds ?? []).includes(x.fileId));
      return runMoves("move", todo.map((x) => ({ id: x.fileId, from: x.path, to: `${dirOf(x.path)}\\${x.newName}` })), todo.length);
    },
    async rulesets() {
      return rulesets;
    },
    async saveRuleset(name, rules) {
      const n = name.trim();
      if (n === "" || [...n].length > 80) return fail("bad_ruleset_name", "Tên bộ quy tắc không được để trống và tối đa 80 ký tự.");
      const bad = ruleError(rules);
      if (bad) return fail("bad_rule", bad);
      const old = rulesets.find((x) => x.name.toLowerCase() === n.toLowerCase());
      const s = { id: old?.id ?? Math.max(0, ...rulesets.map((x) => x.id)) + 1, name: n, rules };
      rulesets = old ? rulesets.map((x) => (x === old ? s : x)) : [...rulesets, s];
      return s;
    },
    async deleteRuleset(id) {
      rulesets = rulesets.filter((x) => x.id !== id);
    },
    async clusters() {
      return { clusters: [], considered: 0, skipped: 0 };
    },
    async classificationReport() {
      return { labelled: 0, topicsWithExamples: 0, predicted: 0, correct: 0, accuracy: null, coverage: null, byLevel: {} };
    },
    async applyMove(destRoot, items) {
      const plan = await movePlan(destRoot, items);
      const todo = plan.ops.filter((o) => o.status === "planned");
      return { ...runMoves("move", todo.map((o) => ({ id: o.fileId, from: o.from, to: o.to })), todo.length), blocked: plan.blockedCount };
    },
  };
}
