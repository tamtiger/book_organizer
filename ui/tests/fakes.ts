import type { Api } from "../src/api";
import type { MemberDto, SettingsDto, SimilarGroupDto } from "../src/types";

export const DEFAULT_SETTINGS: SettingsDto = {
  preferredRoots: [],
  formatOrder: ["epub", "pdf", "mobi"],
  nameThreshold: 0.85,
  sizePct: 2,
  maxBlock: 300,
  thresholdHigh: 0.8,
  thresholdLow: 0.5,
  destRoot: "",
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
    onScan: async () => () => {},
    groups: rec("groups", async () => []),
    preview: rec("preview", async () => ({ ops: [], plannedCount: 0, blockedCount: 0, reclaimableBytes: 0 })),
    apply: rec("apply", async () => ({ batchId: 1, done: 0, skipped: 0, failed: 0, blocked: 0, cancelled: false })),
    history: rec("history", async () => ({ batches: [] })),
    undo: rec("undo", async (id: number) => ({ batchId: id, restored: 0, skipped: 0 })),
    pickFolder: rec("pickFolder", async () => "E:\\Kho sach"),
    similarGroups: rec("similarGroups", async () => ({ groups: SIMILAR, comparisons: 5, skippedBlocks: 0, skippedFiles: 0 })),
    dismissSimilar: rec("dismissSimilar", async () => {}),
    settings: rec("settings", async () => DEFAULT_SETTINGS),
    saveSettings: rec("saveSettings", async (s: SettingsDto) => s),
    reveal: rec("reveal", async () => {}),
  };
  return Object.assign(base, over, { calls });
}
