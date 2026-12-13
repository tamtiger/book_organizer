// In-memory backend used when the page runs in a plain browser (npm run dev) so the UI can be
// looked at without the Tauri shell. It is never used inside the desktop app.

import type { Api, ScanHandlers } from "./api";
import type { BatchDto, GroupDto, PlanDto, SelectionDto } from "./types";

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

export function createMockApi(): Api {
  const groups = sampleGroups();
  const batches: BatchDto[] = [];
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
          handlers?.onFinished({ status: "completed", filesSeen: seen, errors: 0, reparse: 0, cloudOnly: 0, headTailHashed: 12, fullHashed: 5 });
        }
      }, 300);
    },
    async scanCancel() {
      if (timer === undefined) return false;
      window.clearInterval(timer);
      timer = undefined;
      handlers?.onFinished({ status: "cancelled", filesSeen: 0, errors: 0, reparse: 0, cloudOnly: 0, headTailHashed: 0, fullHashed: 0 });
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
      batches.unshift({ id, createdAtSecs: Math.floor(Date.now() / 1000), status: "done", total: n, counts: { done: n } });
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
    async pickFolder() {
      return "D:\\Sach";
    },
  };
}
