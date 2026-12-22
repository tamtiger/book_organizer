// Luồng giao diện: U01, U02, U03, U11, U17, U25, U26 (task ui-flow-fixes).
import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { App } from "../src/App";
import type { Api, ScanHandlers } from "../src/api";
import { defaultSelection, isMarked, keepOnly } from "../src/selection";
import type { ApplyResultDto, GroupDto, PlanDto } from "../src/types";
import { makeApi } from "./fakes";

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

// ------------------------------------------------------------------ ac-1 (U01)

describe("U01: bộ lọc Nghi trùng", () => {
  it("returns to Tất cả when the filtered kind has no groups left", async () => {
    const api = makeApi();
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Nghi trùng"));
    await user.click(await screen.findByRole("button", { name: "Tên gần giống" }));
    expect(screen.getByRole("button", { name: "Tên gần giống" })).toHaveAttribute("aria-pressed", "true");
    const card = screen.getByText("Atlas.pdf").closest("li.group") as HTMLElement;
    await user.click(within(card).getByRole("button", { name: "Không phải trùng" }));
    await waitFor(() => expect(screen.queryByText("Atlas.pdf")).not.toBeInTheDocument());
    expect(screen.getByRole("button", { name: "Tất cả" })).toHaveAttribute("aria-pressed", "true");
    expect(screen.getByText("Dune.epub")).toBeInTheDocument();
  });
});

// ------------------------------------------------------------------ ac-2 (U02)

describe("U02: selection.keepOnly", () => {
  const g = mkGroup("g1", [1, 2, 3]);
  it("keeps exactly the chosen member and marks the others", () => {
    const sel = keepOnly(defaultSelection([g]), g, 2);
    expect(sel.g1!.sort()).toEqual([1, 3]);
    expect(isMarked(sel, g, 2)).toBe(false);
  });
  it("is a no-op for an unknown member", () => {
    const sel = defaultSelection([g]);
    expect(keepOnly(sel, g, 99)).toBe(sel);
  });
});

describe("U02: Giữ bản này", () => {
  it("swaps the kept copy in one click and updates label and reason", async () => {
    const { user } = await boot();
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Giống hệt"));
    expect(await screen.findByText("giữ bản cũ nhất")).toBeInTheDocument();
    expect(screen.queryByText("Bạn đã chọn giữ bản này")).not.toBeInTheDocument();
    expect(screen.getAllByRole("button", { name: /^Giữ bản này/ })).toHaveLength(1);
    await user.click(screen.getByRole("button", { name: /^Giữ bản này/ }));
    expect(screen.getByRole("checkbox", { name: boxName(1) })).toBeChecked();
    expect(screen.getByRole("checkbox", { name: boxName(2) })).not.toBeChecked();
    const row2 = screen.getByText("D:\\Sach\\2\\a.pdf").closest("li") as HTMLElement;
    expect(within(row2).getByText("Giữ", { selector: ".badge" })).toBeInTheDocument();
    const row1 = screen.getByText("D:\\Sach\\1\\a.pdf").closest("li") as HTMLElement;
    expect(within(row1).queryByText("Giữ", { selector: ".badge" })).not.toBeInTheDocument();
    expect(screen.queryByText("giữ bản cũ nhất")).not.toBeInTheDocument();
    expect(screen.getByText("Bạn đã chọn giữ bản này")).toBeInTheDocument();
  });

  it("explains the locked checkbox", async () => {
    const { user } = await boot();
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Giống hệt"));
    expect(await screen.findByText(/Dùng “Giữ bản này” ở bản khác để đổi/)).toBeInTheDocument();
  });
});

// ------------------------------------------------------------------ ac-3 (U03)

describe("U03: khóa danh sách sau áp dụng và hoàn tác", () => {
  it("locks marks and Xem kế hoạch after apply, with a way to the scan screen", async () => {
    const { user, handlers } = await boot({ apply: async () => result() });
    await applyFromPlan(user);
    await screen.findByText(/Đã chuyển 1/);
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Giống hệt"));
    expect(screen.getByRole("checkbox", { name: boxName(1) })).toBeDisabled();
    expect(screen.getByRole("checkbox", { name: boxName(2) })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Xem kế hoạch" })).toBeDisabled();
    await user.click(screen.getByRole("button", { name: "Đến màn Quét" }));
    expect(screen.getByRole("heading", { name: "Chọn thư mục để quét" })).toBeVisible();
    // a finished scan unlocks the list again
    act(() => handlers().onFinished(DONE_SCAN));
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Giống hệt"));
    await waitFor(() => expect(screen.getByRole("button", { name: "Xem kế hoạch" })).toBeEnabled());
    expect(screen.getByRole("checkbox", { name: boxName(2) })).toBeEnabled();
  });

  it("locks the list after an undo from the plan result", async () => {
    const { user } = await boot({ apply: async () => result() });
    await applyFromPlan(user);
    await user.click(await screen.findByRole("button", { name: "Hoàn tác lô này" }));
    await screen.findByText(/Đã khôi phục/);
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Giống hệt"));
    expect(screen.getByRole("button", { name: "Xem kế hoạch" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Đến màn Quét" })).toBeInTheDocument();
  });

  it("locks the list after an undo from the history", async () => {
    const batch = { id: 7, kind: "delete", status: "done", createdAtSecs: 1_700_000_000, counts: { done: 1 } };
    const { user } = await boot({ history: async () => ({ batches: [batch] }) as never });
    await user.click(nav("Lịch sử"));
    await user.click(await screen.findByRole("button", { name: /Hoàn tác/ }));
    await user.click(within(await screen.findByRole("dialog")).getByRole("button", { name: "Hoàn tác" }));
    await waitFor(() => expect(screen.getByText(/Đã khôi phục/)).toBeInTheDocument());
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Giống hệt"));
    expect(screen.getByRole("button", { name: "Xem kế hoạch" })).toBeDisabled();
  });
});

// ------------------------------------------------------------------ ac-4 (U25)

describe("U25: áp dụng lỗi giữ lựa chọn", () => {
  it("keeps the marks, re-enables Apply and still asks for a rescan", async () => {
    const { user } = await boot({
      apply: async () => {
        throw { code: "x", message: "Không áp dụng được." };
      },
    });
    await applyFromPlan(user);
    expect(await screen.findByRole("alert")).toHaveTextContent("Không áp dụng được.");
    await waitFor(() => expect(screen.getByRole("button", { name: "Áp dụng" })).toBeEnabled());
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Giống hệt"));
    expect(screen.getByRole("checkbox", { name: boxName(2) })).toBeChecked();
    expect(screen.getByRole("checkbox", { name: boxName(1) })).not.toBeChecked();
    expect(screen.getByRole("button", { name: "Đến màn Quét" })).toBeInTheDocument();
  });
});

// ------------------------------------------------------------------ ac-5 (U11)

describe("U11: bấm quét hai lần liên tiếp", () => {
  it("calls scanStart once and keeps the running state", async () => {
    let calls = 0;
    const api = makeApi({
      scanStart: async () => {
        calls += 1;
        if (calls > 1) throw { code: "busy", message: "Đang quét: hãy đợi." };
      },
    });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.type(screen.getByPlaceholderText(/Dán đường dẫn/), "D:\\Sach{Enter}");
    const start = screen.getByRole("button", { name: "Bắt đầu quét" });
    act(() => {
      start.click();
      start.click();
    });
    await waitFor(() => expect(calls).toBe(1));
    await act(async () => {});
    expect(calls).toBe(1);
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Đang quét…" })).toBeDisabled();
  });
});

// ------------------------------------------------------------------ ac-6 (U17, U26)

describe("U17: màn giữ trạng thái khi chuyển màn", () => {
  it("keeps what was typed in Phân loại after visiting another screen", async () => {
    const api = makeApi();
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(nav("Phân loại"));
    await user.type(await screen.findByLabelText("Tên chủ đề mới"), "Khoa học");
    await user.click(nav("Cài đặt"));
    await user.click(nav("Phân loại"));
    expect(screen.getByLabelText("Tên chủ đề mới")).toHaveValue("Khoa học");
  });

  it("does not refetch the screen data when only switching back and forth", async () => {
    const api = makeApi();
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Nghi trùng"));
    await screen.findByText("Dune.epub");
    await user.click(nav("Cài đặt"));
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Nghi trùng"));
    expect(api.calls.similarGroups).toHaveLength(1);
  });

  it("rebuilds the screens with new data after a scan", async () => {
    const { api, user, handlers } = await boot();
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Nghi trùng"));
    await screen.findByText("Dune.epub");
    expect(api.calls.similarGroups).toHaveLength(1);
    act(() => handlers().onFinished(DONE_SCAN));
    await waitFor(() => expect(api.calls.similarGroups).toHaveLength(2));
  });
});

describe("U26: Kế hoạch sống khi rời màn", () => {
  it("keeps the applying state and the result while on another screen", async () => {
    const d = deferred<ApplyResultDto>();
    let applies = 0;
    const { user } = await boot({
      apply: () => {
        applies += 1;
        return d.promise;
      },
    });
    await applyFromPlan(user);
    expect(await screen.findByRole("button", { name: "Đang áp dụng…" })).toBeDisabled();
    await user.click(nav("Cài đặt"));
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Kế hoạch"));
    expect(screen.getByRole("button", { name: "Đang áp dụng…" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Hủy lô đang chạy" })).toBeInTheDocument();
    await user.click(nav("Cài đặt"));
    await act(async () => d.resolve(result()));
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Kế hoạch"));
    expect(screen.getByText(/Đã chuyển 1/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Hoàn tác lô này" })).toBeInTheDocument();
    expect(applies).toBe(1);
  });

  it("does not call preview while the plan screen is hidden", async () => {
    const { api, user } = await boot();
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Giống hệt"));
    await user.click(await screen.findByRole("button", { name: "Xem kế hoạch" }));
    await screen.findByText(/1 thao tác/);
    const before = api.calls.preview?.length ?? 0;
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Giống hệt"));
    await user.click(await screen.findByRole("button", { name: /^Giữ bản này/ }));
    await user.click(nav("Cài đặt"));
    await user.click(nav("Trùng lặp"));
    await user.click(nav("Giống hệt"));
    await act(async () => {});
    expect(api.calls.preview?.length ?? 0).toBe(before);
  });
});
