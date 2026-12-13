// In-memory backend used when the page runs in a plain browser (npm run dev) so the UI can be
// looked at without the Tauri shell. It is never used inside the desktop app.

import type { Api, ScanHandlers } from "./api";
import type { BatchDto, GroupDto, PlanDto, SelectionDto, SettingsDto, RulesetDto, SimilarGroupDto, SuggestionDto, TopicDto } from "./types";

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
    keepIndex: 0,
    keepReason: "giữ bản có ngày sửa cũ nhất",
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
  let settings: SettingsDto = { preferredRoots: [], formatOrder: ["epub", "pdf", "mobi"], nameThreshold: 0.85, sizePct: 2, maxBlock: 300, thresholdHigh: 0.8, thresholdLow: 0.5, destRoot: "", watchMinutes: 0 };
  const batches: BatchDto[] = [];
  let topics: TopicDto[] = [];
  let rulesets: RulesetDto[] = [];
  let nextTopic = 1;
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
    confidence: level === "high" ? 0.9 : level === "medium" ? 0.65 : 0,
    level: level as SuggestionDto["level"],
    assigned: false,
    reasons: level === "low" ? [] : [{ signal: "title", text: `tiêu đề chứa “${topic}”` }],
  }));
  let handlers: ScanHandlers | null = null;
  let timer: number | undefined;
  return {
    async scanStart() {
      let seen = 0;
      timer = window.setInterval(() => {
        seen += 250;
        handlers?.onProgress({ phase: seen < 1000 ? "scanning" : "hashing", filesSeen: seen, filesHashed: Math.max(0, seen - 1000), errors: 0 });
        if (seen >= 1500) {
          window.clearInterval(timer);
          handlers?.onFinished({ status: "completed", filesSeen: seen, errors: 0, reparse: 0, cloudOnly: 0, headTailHashed: 12, fullHashed: 5, metadataRead: 0, scanPdfs: 0 });
        }
      }, 300);
    },
    async scanCancel() {
      if (timer === undefined) return false;
      window.clearInterval(timer);
      timer = undefined;
      handlers?.onFinished({ status: "cancelled", filesSeen: 0, errors: 0, reparse: 0, cloudOnly: 0, headTailHashed: 0, fullHashed: 0, metadataRead: 0, scanPdfs: 0 });
      return true;
    },
    async onScan(h) {
      handlers = h;
      return () => {
        handlers = null;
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
      const id = batches.length + 1;
      batches.unshift({ id, createdAtSecs: Math.floor(Date.now() / 1000), status: "done", kind: "delete", total: n, counts: { done: n } });
      return { batchId: id, done: n, skipped: 0, failed: 0, blocked: 0, cancelled: false };
    },
    async history() {
      return { batches };
    },
    async undo(batchId) {
      const b = batches.find((x) => x.id === batchId);
      if (b) {
        b.status = "undone";
        b.counts = { undone: b.total };
      }
      return { batchId, restored: b?.total ?? 0, skipped: 0 };
    },
    async pickSaveFile(name) {
      return `E:\\${name}`;
    },
    async exportCsv() {
      return { rows: 0 };
    },
    async markNewReviewed() {},
    async pickFolder() {
      return "D:\\Sach";
    },
    async similarGroups() {
      return { groups: similar, comparisons: 12, skippedBlocks: 0, skippedFiles: 0 };
    },
    async dismissSimilar(id) {
      similar = similar.filter((g) => g.id !== id);
    },
    async settings() {
      return settings;
    },
    async saveSettings(s) {
      settings = s;
      return s;
    },
    async reveal() {},
    async topics() {
      return topics;
    },
    async applyTemplate() {
      if (topics.length === 0) {
        topics = ["Lập trình", "Kinh tế", "Văn học", "Kỹ năng sống", "Khác"].map((name, position) => ({ id: nextTopic++, name, parentId: null, keywords: [], position }));
      }
      return topics;
    },
    async addTopic(name, parentId) {
      const t = { id: nextTopic++, name, parentId, keywords: [], position: topics.length };
      topics = [...topics, t];
      return t;
    },
    async renameTopic(id, name) {
      topics = topics.map((t) => (t.id === id ? { ...t, name } : t));
    },
    async deleteTopic(id) {
      topics = topics.filter((t) => t.id !== id);
    },
    async assign(r) {
      for (const f of files) {
        if (r.fileIds.includes(f.fileId)) Object.assign(f, r.topicId === null ? { topicId: null, assigned: false, level: "low", confidence: 0 } : { topicId: r.topicId, assigned: true, level: "assigned", confidence: 1 });
      }
      return { assigned: r.fileIds.length, rulesAdded: 0 };
    },
    async assignFolder(fileId, topicId) {
      return this.assign({ fileIds: [fileId], topicId });
    },
    async suggestions(f) {
      const limit = f.limit ?? 100;
      const base = files.filter((x) => (!f.onlyScans || x.isScan) && (f.topicId == null || x.topicId === f.topicId));
      const shown = base.filter((x) => !f.level || x.level === f.level);
      const count = (l: string) => base.filter((x) => x.level === l).length;
      const topicCounts: Record<string, number> = {};
      for (const x of files) if (x.topicId !== null) topicCounts[x.topicId] = (topicCounts[x.topicId] ?? 0) + 1;
      return {
        total: shown.length,
        counts: { high: count("high"), medium: count("medium"), low: count("low"), assigned: count("assigned") },
        topicCounts,
        newCount: 0,
        items: shown.slice(f.offset ?? 0, (f.offset ?? 0) + limit),
      };
    },
    async thumbnail() {
      return "data:image/png;base64,iVBORw0KGgo=";
    },
    async previewMove(destRoot, items) {
      const ops = items.map((i) => {
        const f = files.find((x) => x.fileId === i.fileId);
        const name = f ? f.path.slice(f.path.lastIndexOf("\\") + 1) : "";
        return { fileId: i.fileId, from: f?.path ?? "", to: `${destRoot}\\${topics.find((t) => t.id === i.topicId)?.name ?? ""}\\${name}`, size: 1024, renamed: false, crossVolume: false, status: "planned" as const, reason: null };
      });
      return { ops, plannedCount: ops.length, blockedCount: 0, renamedCount: 0, crossVolumeCount: 0, totalBytes: ops.length * 1024 };
    },
    async renamePreview(r) {
      const rows = r.fileIds.map((id) => {
        const f = files.find((x) => x.fileId === id);
        const old = f ? f.path.slice(f.path.lastIndexOf("\\") + 1) : "";
        return { fileId: id, path: f?.path ?? "", oldName: old, newName: old.toUpperCase(), status: "changed" as const, reason: null, suffixed: false };
      });
      return { rows, changedCount: rows.length, unchangedCount: 0, missingCount: 0, blockedCount: 0, suffixedCount: 0 };
    },
    async applyRename(r) {
      const id = batches.length + 1;
      batches.unshift({ id, createdAtSecs: Math.floor(Date.now() / 1000), status: "done", kind: "move", total: r.fileIds.length, counts: { done: r.fileIds.length } });
      return { batchId: id, done: r.fileIds.length, skipped: 0, failed: 0, blocked: 0, cancelled: false };
    },
    async rulesets() {
      return rulesets;
    },
    async saveRuleset(name, rules) {
      const s = { id: rulesets.length + 1, name, rules };
      rulesets = [...rulesets, s];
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
    async applyMove(_destRoot, items) {
      const id = batches.length + 1;
      batches.unshift({ id, createdAtSecs: Math.floor(Date.now() / 1000), status: "done", kind: "move", total: items.length, counts: { done: items.length } });
      return { batchId: id, done: items.length, skipped: 0, failed: 0, blocked: 0, cancelled: false };
    },
  };
}
