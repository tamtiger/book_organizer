import type { Api } from "../src/api";
import type { MemberDto, SettingsDto, SimilarGroupDto, SuggestionFilterDto } from "../src/types";

export const DEFAULT_SETTINGS: SettingsDto = {
  preferredRoots: [],
  formatOrder: ["epub", "pdf", "mobi"],
  nameThreshold: 0.85,
  sizePct: 2,
  maxBlock: 300,
  thresholdHigh: 0.8,
  thresholdLow: 0.5,
  destRoot: "",
  watchMinutes: 0,
  scanExtensions: ["pdf", "epub", "mobi", "azw3", "djvu", "chm"],
  uncategorizedFolders: ["other", "downloads", "inbox", "chưa phân loại", "tải về"],
  preferScanNames: true,
  skipProjectFolders: true,
  projectFolders: [],
};

export const member = (id: number, name: string, ext: string, size: number): MemberDto => ({
  id,
  path: `D:\\Sach\\${name}.${ext}`,
  size,
  mtimeSecs: 1_650_000_000,
  volumeId: "V",
  ext,
});

export const SIMILAR: SimilarGroupDto[] = [
  {
    id: "s:fmt",
    kind: "format",
    score: 1,
    reason: "Cùng tên, khác định dạng (EPUB, PDF): mặc định giữ cả hai",
    members: [member(1, "Dune", "epub", 1024 * 1024), member(2, "Dune", "pdf", 9 * 1024 * 1024)],
    keepIndex: 0,
    keepReason: "giữ bản có định dạng ưu tiên (EPUB)",
    keepAll: true,
  },
  {
    id: "s:nm",
    kind: "name",
    score: 0.9,
    reason: "Tên gần giống nhau nhưng nội dung khác: cần duyệt tay",
    members: [member(3, "Atlas", "pdf", 5000), member(4, "atlas (1)", "pdf", 6000)],
    keepIndex: 1,
    keepReason: "cùng định dạng: giữ bản có dung lượng lớn hơn",
    keepAll: false,
  },
];

/** An Api where every call is recorded and everything has a harmless default. */
export function makeApi(over: Partial<Api> = {}): Api & { calls: Record<string, unknown[][]> } {
  const calls: Record<string, unknown[][]> = {};
  const rec =
    <A extends unknown[], R>(name: string, f: (...a: A) => R) =>
    (...a: A): R => {
      (calls[name] ??= []).push(a);
      return f(...a);
    };
  const base: Api = {
    scanStart: rec("scanStart", async () => {}),
    scanCancel: rec("scanCancel", async () => true),
    batchCancel: rec("batchCancel", async () => true),
    onScan: async () => () => {},
    groups: rec("groups", async () => []),
    preview: rec("preview", async () => ({ ops: [], plannedCount: 0, blockedCount: 0, reclaimableBytes: 0 })),
    apply: rec("apply", async () => ({ batchId: 1, done: 0, skipped: 0, failed: 0, blocked: 0, cancelled: false })),
    history: rec("history", async () => ({ batches: [] })),
    scanErrors: rec("scanErrors", async () => []),
    listRoots: rec("listRoots", async () => []),
    lastScan: rec("lastScan", async () => ({ roots: [], excludes: [] })),
    forgetRoot: rec("forgetRoot", async () => {}),
    undo: rec("undo", async (id: number) => ({ batchId: id, restored: 0, skipped: 0 })),
    pickSaveFile: rec("pickSaveFile", async () => "E:\\out.csv"),
    exportCsv: rec("exportCsv", async () => ({ rows: 0 })),
    markNewReviewed: rec("markNewReviewed", async () => {}),
    pickFolder: rec("pickFolder", async () => "E:\\Kho sach"),
    similarGroups: rec("similarGroups", async () => ({ groups: SIMILAR, dismissed: [], comparisons: 5, skippedBlocks: 0, skippedFiles: 0 })),
    dismissSimilar: rec("dismissSimilar", async () => {}),
    restoreSimilar: rec("restoreSimilar", async () => {}),
    batchFiles: rec("batchFiles", async () => []),
    checkRoot: rec("checkRoot", async () => {}),
    settings: rec("settings", async () => DEFAULT_SETTINGS),
    saveSettings: rec("saveSettings", async (s: SettingsDto) => s),
    reveal: rec("reveal", async () => {}),
    openFile: rec("openFile", async () => {}),
    topics: rec("topics", async () => []),
    applyTemplate: rec("applyTemplate", async () => ({ topics: [], createdTopics: 0 })),
    applySuggestions: rec("applySuggestions", async () => ({ batchId: 1, assigned: 0, tagged: 0 })),
    undoSuggestions: rec("undoSuggestions", async () => 0),
    addTopic: rec("addTopic", async (name: string, parentId: number | null) => ({ id: 99, name, parentId, keywords: [], position: 0 })),
    renameTopic: rec("renameTopic", async () => {}),
    deleteTopic: rec("deleteTopic", async () => {}),
    assign: rec("assign", async (r: { fileIds: number[] }) => ({ assigned: r.fileIds.length, rulesAdded: 0 })),
    assignFolder: rec("assignFolder", async () => ({ assigned: 0, rulesAdded: 0 })),
    tagFiles: rec("tagFiles", async (r: { fileIds: number[] }) => ({ updated: r.fileIds.length })),
    classificationExclusions: rec("classificationExclusions", async () => []),
    excludeFile: rec("excludeFile", async (_fileId: number) => ({ id: 1, path: "", kind: "file" as const, added: true, hiddenFiles: 1 })),
    excludeFolder: rec("excludeFolder", async (_fileId: number) => ({ id: 1, path: "", kind: "folder" as const, added: true, hiddenFiles: 1 })),
    restoreClassificationExclusion: rec("restoreClassificationExclusion", async () => {}),
    suggestionIds: rec("suggestionIds", async () => []),
    suggestions: rec("suggestions", async () => ({ total: 0, counts: { high: 0, medium: 0, low: 0, assigned: 0 }, topicCounts: {}, newCount: 0, items: [] })),
    thumbnail: rec("thumbnail", async () => "data:image/png;base64,AA=="),
    previewMove: rec("previewMove", async () => ({ ops: [], plannedCount: 0, blockedCount: 0, renamedCount: 0, crossVolumeCount: 0, totalBytes: 0 })),
    renamePreview: rec("renamePreview", async () => ({ rows: [], changedCount: 0, unchangedCount: 0, missingCount: 0, blockedCount: 0, suffixedCount: 0 })),
    applyRename: rec("applyRename", async () => ({ batchId: 1, done: 0, skipped: 0, failed: 0, blocked: 0, cancelled: false })),
    rulesets: rec("rulesets", async () => []),
    saveRuleset: rec("saveRuleset", async (name: string, rules: unknown[]) => ({ id: 1, name, rules: rules as never })),
    deleteRuleset: rec("deleteRuleset", async () => {}),
    clusters: rec("clusters", async () => ({ clusters: [], considered: 0, skipped: 0 })),
    classificationReport: rec("classificationReport", async () => ({
      labelled: 0,
      topicsWithExamples: 0,
      predicted: 0,
      correct: 0,
      accuracy: null,
      coverage: null,
      byLevel: {},
    })),
    applyMove: rec("applyMove", async () => ({ batchId: 1, done: 0, skipped: 0, failed: 0, blocked: 0, cancelled: false })),
  };
  const api = Object.assign(base, over, { calls });
  // unless a test says otherwise, "select all" sees what the list sees
  if (!over.suggestionIds)
    api.suggestionIds = rec("suggestionIds", async (f: SuggestionFilterDto) => (await api.suggestions({ ...f, offset: 0, limit: 500 })).items.map((i) => ({ fileId: i.fileId, topicId: i.topicId })));
  return api;
}
