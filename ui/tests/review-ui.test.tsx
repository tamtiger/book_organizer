// Review fixes for the UI: R4 (apply errors), R5 (stale instead of remount), R7 (undo with nothing done).
import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { App } from "../src/App";
import type { Api, ScanHandlers } from "../src/api";
import type { ApplyResultDto, GroupDto, MovePlanDto, PlanDto, SuggestionDto } from "../src/types";
import { makeApi, SIMILAR } from "./fakes";

const DONE_SCAN = { status: "completed" as const, filesSeen: 1, errors: 0, reparse: 0, cloudOnly: 0, headTailHashed: 0, fullHashed: 0, metadataRead: 0, scanPdfs: 0, offlineRoots: [], skippedProjectDirs: 0 };
const result = (over: Partial<ApplyResultDto> = {}): ApplyResultDto => ({ batchId: 5, done: 1, skipped: 0, failed: 0, blocked: 0, cancelled: false, ...over });

function deferred<T>() {
  let resolve!: (v: T) => void;
  const promise = new Promise<T>((res) => {
    resolve = res;
  });
  return { promise, resolve };
}

const mkGroup = (id: string, ids: number[]): GroupDto => ({
  id,
  size: 100,
  members: ids.map((i) => ({ id: i, path: `D:\\Sach\\${i}\\a.pdf`, size: 100, mtimeSecs: 1_600_000_000, volumeId: "V", ext: "pdf" })),
  keepIndex: 0, nameWarning: false,
  keepReason: "giữ bản cũ nhất",
  keepDetails: ids.map((i, rank) => ({
    memberId: i,
    rank,
    factors: rank === 0 ? ["Thư mục đã phân loại"] : [],
    summary: rank === 0 ? "Được đề xuất giữ" : "Ngày sửa mới hơn",
  })),
  reclaimableByVolume: { V: 100 * (ids.length - 1) },
  reclaimableBytes: 100 * (ids.length - 1),
});

const PLAN: PlanDto = {
  ops: [{ id: 1, groupId: "g1", path: "D:\\Sach\\2\\a.pdf", size: 100, status: "planned", blockReason: null }],
  plannedCount: 1,
  blockedCount: 0,
  reclaimableBytes: 100,
};

const boxName = (i: number) => `Bỏ bản này: D:\\Sach\\${i}\\a.pdf`;
const nav = (name: string) => screen.getByRole("button", { name });

async function boot(over: Partial<Api> = {}) {
  let handlers: ScanHandlers | null = null;
  const api = makeApi({
    groups: async () => [mkGroup("g1", [1, 2])],
    preview: async () => PLAN,
    onScan: async (h) => {
      handlers = h;
      return () => {};
    },
    ...over,
  });
  const user = userEvent.setup();
  render(<App api={api} />);
  await waitFor(() => expect(handlers).not.toBeNull());
  act(() => handlers!.onFinished(DONE_SCAN));
  return { api, user, handlers: () => handlers! };
}

async function applyFromPlan(user: ReturnType<typeof userEvent.setup>) {
  await user.click(nav("Trùng lặp"));
  await user.click(nav("Giống hệt"));
  await user.click(await screen.findByRole("button", { name: "Xem kế hoạch" }));
  const apply = await screen.findByRole("button", { name: "Áp dụng" });
  await waitFor(() => expect(apply).toBeEnabled());
  await user.click(apply);
  await user.click(await screen.findByRole("button", { name: "Xác nhận áp dụng" }));
}

async function saveSettings(user: ReturnType<typeof userEvent.setup>) {
  await user.click(nav("Cài đặt"));
  await user.click(await screen.findByRole("button", { name: "Lưu" }));
  await screen.findByText("Đã lưu");
}

afterEach(() => {
  vi.useRealTimers();
});

// ------------------------------------------------------------------ R4

describe("R4: lỗi áp dụng bị từ chối trước khi chạy", () => {
  it.each(["scan_running", "busy", "bad_selection"])("does not lock the list after %s", async (code) => {
    const { user } = await boot({
      apply: async () => {
        throw { code, message: "bị từ chối" };
      },
    });
    await applyFromPlan(user);
    expect(await screen.findByRole("alert")).toHaveTextContent("bị từ chối");
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Giống hệt"));
    expect(screen.getByRole("checkbox", { name: boxName(2) })).toBeEnabled();
    expect(screen.getByRole("checkbox", { name: boxName(2) })).toBeChecked();
    expect(screen.getByRole("checkbox", { name: boxName(1) })).not.toBeChecked();
    expect(screen.queryByText(/Hãy quét lại để cập nhật/)).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Xem kế hoạch" })).toBeEnabled();
  });

  it("still locks the list for an error that may have changed files", async () => {
    const { user } = await boot({
      apply: async () => {
        throw { code: "io", message: "lỗi đĩa" };
      },
    });
    await applyFromPlan(user);
    await screen.findByRole("alert");
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Giống hệt"));
    expect(screen.getByRole("checkbox", { name: boxName(2) })).toBeDisabled();
    expect(screen.getByText(/Hãy quét lại để cập nhật/)).toBeInTheDocument();
  });

  it("locks for an error that is not an ErrorDto", async () => {
    const { user } = await boot({
      apply: async () => {
        throw new Error("boom");
      },
    });
    await applyFromPlan(user);
    await screen.findByRole("alert");
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Giống hệt"));
    expect(screen.getByRole("checkbox", { name: boxName(2) })).toBeDisabled();
  });
});

// ------------------------------------------------------------------ R5

const file = (id: number, name: string): SuggestionDto => ({
  fileId: id,
  path: `D:\\Sach\\${name}`,
  title: name,
  author: null,
  year: null,
  isScan: false,
  isNew: false,
  topicId: 1,
  tagIds: [],
  confidence: 0.9,
  level: "high",
  assigned: false, source: null,
  reasons: [],
});
const FILES = [file(1, "Clean Code.pdf"), file(2, "Mat biec.pdf")];
const page = () => ({ total: 2, counts: { high: 2, medium: 0, low: 0, assigned: 0 }, topicCounts: { "1": 2 }, newCount: 0, items: FILES });
const TOPICS = [{ id: 1, name: "Lập trình", parentId: null, keywords: [], position: 0 }];

describe("R5: dữ liệu cũ không làm mất trạng thái màn đang chạy", () => {
  it("keeps the running move (result, Undo) in Phân loại while settings are saved", async () => {
    const gate = deferred<ApplyResultDto>();
    const MOVE: MovePlanDto = {
      ops: [{ fileId: 1, from: "D:\\Sach\\Clean Code.pdf", to: "E:\\Kho\\Clean Code.pdf", size: 10, renamed: false, crossVolume: false, status: "planned", reason: null }],
      plannedCount: 1,
      blockedCount: 0,
      renamedCount: 0,
      crossVolumeCount: 0,
      totalBytes: 10,
    };
    const api = makeApi({
      topics: async () => TOPICS,
      suggestions: async () => page(),
      settings: async () => ({ preferredRoots: [], formatOrder: ["epub"], nameThreshold: 0.85, sizePct: 2, maxBlock: 300, thresholdHigh: 0.8, thresholdLow: 0.5, destRoot: "E:\\Kho", watchMinutes: 0, scanExtensions: ["pdf"], uncategorizedFolders: [], preferScanNames: true, skipProjectFolders: true, projectFolders: [] }),
      previewMove: async () => MOVE,
      applyMove: () => gate.promise,
    });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(nav("Phân loại"));
    await screen.findAllByText("Clean Code.pdf");
    await user.click(screen.getByRole("checkbox", { name: "Chọn Clean Code.pdf" }));
    await user.click(screen.getByRole("button", { name: "Xem trước di chuyển" }));
    await user.click(await screen.findByRole("button", { name: "Áp dụng di chuyển" }));
    await user.click(screen.getByRole("button", { name: "Xác nhận di chuyển" }));
    await screen.findByRole("button", { name: "Hủy lô đang chạy" });
    await saveSettings(user);
    await act(async () => gate.resolve(result()));
    await user.click(nav("Phân loại"));
    expect(await screen.findByText(/Đã chuyển 1/)).toBeVisible();
    expect(screen.getByRole("button", { name: "Hoàn tác lô này" })).toBeVisible();
  });

  it("keeps the running rename (Cancel while busy, then result and Undo) while settings are saved", async () => {
    const gate = deferred<ApplyResultDto>();
    const api = makeApi({
      suggestions: async () => page(),
      renamePreview: async () => ({
        rows: [{ fileId: 1, path: "D:\\Sach\\Clean Code.pdf", oldName: "Clean Code.pdf", newName: "X.pdf", status: "changed", reason: null, suffixed: false, truncated: false, doubt: null }],
        changedCount: 1,
        unchangedCount: 0,
        missingCount: 0,
        blockedCount: 0,
        suffixedCount: 0,
      }),
      applyRename: () => gate.promise,
    });
    const user = userEvent.setup({ delay: null });
    render(<App api={api} />);
    await user.click(nav("Đổi tên"));
    await screen.findByText("D:\\Sach\\Clean Code.pdf");
    await user.click(screen.getByRole("checkbox", { name: "Chọn D:\\Sach\\Clean Code.pdf" }));
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    fireEvent.click(screen.getByRole("button", { name: "+ Hoa/thường" }));
    await act(async () => void (await vi.advanceTimersByTimeAsync(300)));
    vi.useRealTimers();
    await screen.findByText("X.pdf");
    await user.click(screen.getByRole("button", { name: "Áp dụng đổi tên" }));
    await user.click(screen.getByRole("button", { name: "Xác nhận đổi tên" }));
    await screen.findByRole("button", { name: "Hủy lô đang chạy" });
    await saveSettings(user);
    await user.click(nav("Đổi tên"));
    expect(screen.getByRole("button", { name: "Hủy lô đang chạy" })).toBeVisible();
    await act(async () => gate.resolve(result({ batchId: 9 })));
    expect(await screen.findByText(/Đã đổi tên 1/)).toBeVisible();
    expect(screen.getByRole("button", { name: "Hoàn tác lô này" })).toBeVisible();
  });

  it("keeps the plan result and Undo when a scan finishes while the result is on screen", async () => {
    const groups = vi.fn(async () => [mkGroup("g1", [1, 2])]);
    const { user, handlers } = await boot({ apply: async () => result(), groups });
    await applyFromPlan(user);
    await screen.findByText(/Đã chuyển 1/);
    const before = groups.mock.calls.length;
    act(() => handlers().onFinished(DONE_SCAN));
    await waitFor(() => expect(groups.mock.calls.length).toBe(before + 1));
    expect(screen.getByText(/Đã chuyển 1/)).toBeVisible();
    expect(screen.getByRole("button", { name: "Hoàn tác lô này" })).toBeVisible();
  });

  it("lets the user leave the result with 'Kế hoạch mới' and plan again", async () => {
    const groups = vi.fn(async () => [mkGroup("g1", [1, 2])]);
    const { user, handlers } = await boot({ apply: async () => result(), groups });
    await applyFromPlan(user);
    await screen.findByText(/Đã chuyển 1/);
    act(() => handlers().onFinished(DONE_SCAN));
    await user.click(await screen.findByRole("button", { name: "Kế hoạch mới" }));
    expect(screen.queryByText(/Đã chuyển 1/)).toBeNull();
    expect(screen.queryByRole("button", { name: "Hoàn tác lô này" })).toBeNull();
  });

  it("never loads Nghi trùng for a screen that was not opened", async () => {
    const similarGroups = vi.fn(async () => ({ groups: SIMILAR, dismissed: [], comparisons: 5, skippedBlocks: 0, skippedFiles: 0 }));
    const { user, handlers } = await boot({ apply: async () => result(), similarGroups });
    await saveSettings(user);
    await applyFromPlan(user);
    await screen.findByText(/Đã chuyển 1/);
    await user.click(await screen.findByRole("button", { name: "Hoàn tác lô này" }));
    await screen.findByText(/Đã khôi phục/);
    act(() => handlers().onFinished(DONE_SCAN));
    expect(similarGroups).not.toHaveBeenCalled();
  });

  it("reloads a hidden Nghi trùng only when it is opened again", async () => {
    const similarGroups = vi.fn(async () => ({ groups: SIMILAR, dismissed: [], comparisons: 5, skippedBlocks: 0, skippedFiles: 0 }));
    const { user } = await boot({ similarGroups });
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Nghi trùng"));
    await screen.findByText("Dune.epub");
    expect(similarGroups).toHaveBeenCalledTimes(1);
    await saveSettings(user);
    expect(similarGroups).toHaveBeenCalledTimes(1);
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Nghi trùng"));
    await waitFor(() => expect(similarGroups).toHaveBeenCalledTimes(2));
    // opening it again without a new change does not reload
    await user.click(nav("Cài đặt"));
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Nghi trùng"));
    expect(similarGroups).toHaveBeenCalledTimes(2);
  });
});

// ------------------------------------------------------------------ R7

describe("R7: không có gì để hoàn tác", () => {
  it("PlanScreen hides Undo when done is 0 and shows it when done > 0", async () => {
    const a = await boot({ apply: async () => result({ done: 0, failed: 1 }) });
    await applyFromPlan(a.user);
    await screen.findByText(/Đã chuyển 0/);
    expect(screen.queryByRole("button", { name: "Hoàn tác lô này" })).not.toBeInTheDocument();
    expect(screen.getAllByRole("button", { name: "Lịch sử" })).toHaveLength(2); // nav + the result shortcut
  });

  it("PlanScreen keeps Undo when done > 0", async () => {
    const a = await boot({ apply: async () => result({ done: 2 }) });
    await applyFromPlan(a.user);
    expect(await screen.findByRole("button", { name: "Hoàn tác lô này" })).toBeInTheDocument();
  });

  const MOVE: MovePlanDto = {
    ops: [{ fileId: 1, from: "D:\\Sach\\Clean Code.pdf", to: "E:\\Kho\\Clean Code.pdf", size: 10, renamed: false, crossVolume: false, status: "planned", reason: null }],
    plannedCount: 1,
    blockedCount: 0,
    renamedCount: 0,
    crossVolumeCount: 0,
    totalBytes: 10,
  };
  async function move(done: number) {
    const api = makeApi({
      topics: async () => TOPICS,
      suggestions: async () => page(),
      settings: async () => ({ preferredRoots: [], formatOrder: ["epub"], nameThreshold: 0.85, sizePct: 2, maxBlock: 300, thresholdHigh: 0.8, thresholdLow: 0.5, destRoot: "E:\\Kho", watchMinutes: 0, scanExtensions: ["pdf"], uncategorizedFolders: [], preferScanNames: true, skipProjectFolders: true, projectFolders: [] }),
      previewMove: async () => MOVE,
      applyMove: async () => result({ done, failed: done === 0 ? 1 : 0 }),
    });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(nav("Phân loại"));
    await screen.findAllByText("Clean Code.pdf");
    await user.click(screen.getByRole("checkbox", { name: "Chọn Clean Code.pdf" }));
    await user.click(screen.getByRole("button", { name: "Xem trước di chuyển" }));
    await user.click(await screen.findByRole("button", { name: "Áp dụng di chuyển" }));
    await user.click(screen.getByRole("button", { name: "Xác nhận di chuyển" }));
    await screen.findByText(/Đã chuyển/);
  }

  it("MovePanel hides Undo when done is 0", async () => {
    await move(0);
    expect(screen.queryByRole("button", { name: "Hoàn tác lô này" })).not.toBeInTheDocument();
  });
  it("MovePanel keeps Undo when done > 0", async () => {
    await move(1);
    expect(screen.getByRole("button", { name: "Hoàn tác lô này" })).toBeInTheDocument();
  });

  async function rename(done: number) {
    const api = makeApi({
      suggestions: async () => page(),
      renamePreview: async () => ({
        rows: [{ fileId: 1, path: "D:\\Sach\\Clean Code.pdf", oldName: "Clean Code.pdf", newName: "X.pdf", status: "changed", reason: null, suffixed: false, truncated: false, doubt: null }],
        changedCount: 1,
        unchangedCount: 0,
        missingCount: 0,
        blockedCount: 0,
        suffixedCount: 0,
      }),
      applyRename: async () => result({ done, failed: done === 0 ? 1 : 0 }),
    });
    const user = userEvent.setup({ delay: null });
    render(<App api={api} />);
    await user.click(nav("Đổi tên"));
    await screen.findByText("D:\\Sach\\Clean Code.pdf");
    await user.click(screen.getByRole("checkbox", { name: "Chọn D:\\Sach\\Clean Code.pdf" }));
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    fireEvent.click(screen.getByRole("button", { name: "+ Hoa/thường" }));
    await act(async () => void (await vi.advanceTimersByTimeAsync(300)));
    vi.useRealTimers();
    await screen.findByText("X.pdf");
    await user.click(screen.getByRole("button", { name: "Áp dụng đổi tên" }));
    await user.click(screen.getByRole("button", { name: "Xác nhận đổi tên" }));
    await screen.findByText(/Đã đổi tên/);
  }

  it("RenameScreen hides Undo when done is 0", async () => {
    await rename(0);
    expect(screen.queryByRole("button", { name: "Hoàn tác lô này" })).not.toBeInTheDocument();
  });
  it("RenameScreen keeps Undo when done > 0", async () => {
    await rename(1);
    expect(screen.getByRole("button", { name: "Hoàn tác lô này" })).toBeInTheDocument();
  });
});
