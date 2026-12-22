import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { App } from "../src/App";
import type { Api, ScanHandlers } from "../src/api";
import type { BatchDto, GroupDto, PlanDto, SelectionDto } from "../src/types";

const mkGroup = (id: string, name: string, size: number, ids: number[]): GroupDto => ({
  id,
  size,
  members: ids.map((i) => ({ id: i, path: `D:\\Sach\\${i}\\${name}`, size, mtimeSecs: 1_600_000_000, volumeId: "V", ext: "pdf" })),
  keepIndex: 0, nameWarning: false,
  keepReason: "giữ bản có ngày sửa cũ nhất",
  keepDetails: ids.map((i, rank) => ({
    memberId: i,
    rank,
    factors: rank === 0 ? ["Thư mục đã phân loại"] : [],
    summary: rank === 0 ? "Được đề xuất giữ" : "Ngày sửa mới hơn",
  })),
  reclaimableByVolume: { V: size * (ids.length - 1) },
  reclaimableBytes: size * (ids.length - 1),
});

const GROUPS = [mkGroup("g1", "a.pdf", 2048, [1, 2, 3]), mkGroup("g2", "b.pdf", 1024, [4, 5])];

function planFor(sels: SelectionDto[], groups = GROUPS, blockedIds: number[] = []): PlanDto {
  const ops = sels.flatMap((s) =>
    s.deleteIds.map((id) => {
      const m = groups.flatMap((g) => g.members).find((x) => x.id === id)!;
      const blocked = blockedIds.includes(id);
      return {
        id,
        path: m.path,
        size: m.size,
        groupId: s.groupId,
        status: blocked ? ("blocked" as const) : ("planned" as const),
        blockReason: blocked ? "no_recycle_bin" : null,
      };
    }),
  );
  const planned = ops.filter((o) => o.status === "planned");
  return { ops, plannedCount: planned.length, blockedCount: ops.length - planned.length, reclaimableBytes: planned.reduce((n, o) => n + o.size, 0) };
}

interface Fake extends Api {
  handlers: ScanHandlers | null;
  calls: Record<string, unknown[][]>;
}

function fakeApi(
  data: { groups?: GroupDto[]; history?: BatchDto[]; blockedIds?: number[] } = {},
  over: Partial<Api> = {},
): Fake {
  const calls: Record<string, unknown[][]> = {};
  const rec = (name: string, ...args: unknown[]) => {
    (calls[name] ??= []).push(args);
  };
  const groups = data.groups ?? GROUPS;
  const api: Fake = {
    handlers: null,
    calls,
    scanStart: async (...a) => void rec("scanStart", ...a),
    scanCancel: async () => (rec("scanCancel"), true),
    batchCancel: async () => (rec("batchCancel"), true),
    scanErrors: async () => [],
    listRoots: async () => [],
    lastScan: async () => ({ roots: [], excludes: [] }),
    forgetRoot: async () => {},
    onScan: async (h) => {
      api.handlers = h;
      return () => {};
    },
    groups: async () => groups,
    preview: async (s) => (rec("preview", s), planFor(s, groups, data.blockedIds)),
    apply: async (s) => (rec("apply", s), { batchId: 7, done: s.reduce((n, x) => n + x.deleteIds.length, 0), skipped: 0, failed: 0, blocked: 0, cancelled: false }),
    history: async () => ({ batches: data.history ?? [] }),
    undo: async (id) => (rec("undo", id), { batchId: id, restored: 3, skipped: 0 }),
    pickSaveFile: async () => "E:\\out.csv",
    exportCsv: async () => ({ rows: 0 }),
    markNewReviewed: async () => {},
    restoreSimilar: async () => {},
    batchFiles: async () => [],
    checkRoot: async () => {},
    pickFolder: async () => "E:\\Kho sach",
    similarGroups: async () => ({ groups: [], dismissed: [], comparisons: 0, skippedBlocks: 0, skippedFiles: 0 }),
    dismissSimilar: async () => {},
    settings: async () => ({ preferredRoots: [], formatOrder: ["epub", "pdf", "mobi"], nameThreshold: 0.85, sizePct: 2, maxBlock: 300, thresholdHigh: 0.8, thresholdLow: 0.5, destRoot: "", watchMinutes: 0, scanExtensions: ["pdf"], uncategorizedFolders: [], preferScanNames: true, skipProjectFolders: true, projectFolders: [] }),
    saveSettings: async (s) => s,
    reveal: async (...a) => void rec("reveal", ...a),
    openFile: async (...a) => void rec("openFile", ...a),
    topics: async () => [],
    applyTemplate: async () => ({ topics: [], createdTopics: 0 }),
    applySuggestions: async () => ({ batchId: 1, assigned: 0, tagged: 0 }),
    undoSuggestions: async () => 0,
    addTopic: async (name, parentId) => ({ id: 1, name, parentId, keywords: [], position: 0 }),
    renameTopic: async () => {},
    deleteTopic: async () => {},
    assign: async (r) => ({ assigned: r.fileIds.length, rulesAdded: 0 }),
    assignFolder: async () => ({ assigned: 0, rulesAdded: 0 }),
    tagFiles: async (r) => ({ updated: r.fileIds.length }),
    classificationExclusions: async () => [],
    excludeFile: async () => ({ id: 1, path: "", kind: "file" as const, added: true, hiddenFiles: 1 }),
    excludeFolder: async () => ({ id: 1, path: "", kind: "folder" as const, added: true, hiddenFiles: 1 }),
    restoreClassificationExclusion: async () => {},
    suggestionIds: async () => [],
    suggestions: async () => ({ total: 0, counts: { high: 0, medium: 0, low: 0, assigned: 0 }, topicCounts: {}, newCount: 0, items: [] }),
    thumbnail: async () => "data:image/png;base64,AA==",
    previewMove: async () => ({ ops: [], plannedCount: 0, blockedCount: 0, renamedCount: 0, crossVolumeCount: 0, totalBytes: 0 }),
    clusters: async () => ({ clusters: [], considered: 0, skipped: 0 }),
    classificationReport: async () => ({ labelled: 0, topicsWithExamples: 0, predicted: 0, correct: 0, accuracy: null, coverage: null, byLevel: {} }),
    applyMove: async () => ({ batchId: 1, done: 0, skipped: 0, failed: 0, blocked: 0, cancelled: false }),
    renamePreview: async () => ({ rows: [], changedCount: 0, unchangedCount: 0, missingCount: 0, blockedCount: 0, suffixedCount: 0 }),
    applyRename: async () => ({ batchId: 1, done: 0, skipped: 0, failed: 0, blocked: 0, cancelled: false }),
    rulesets: async () => [],
    saveRuleset: async (name, rules) => ({ id: 1, name, rules }),
    deleteRuleset: async () => {},
    ...over,
  };
  return api;
}

async function startScan(user: ReturnType<typeof userEvent.setup>, api: Fake) {
  await user.type(screen.getByPlaceholderText(/Dán đường dẫn/), "D:\\Sach{Enter}");
  await user.click(screen.getByRole("button", { name: "Bắt đầu quét" }));
  await waitFor(() => expect(api.handlers).not.toBeNull());
}

async function finishScan(api: Fake) {
  api.handlers!.onFinished({ status: "completed", filesSeen: 10, errors: 0, reparse: 0, cloudOnly: 0, headTailHashed: 1, fullHashed: 1, metadataRead: 0, scanPdfs: 0, offlineRoots: [], skippedProjectDirs: 0 });
}

/** The duplicate views live behind one "Trùng lặp" entry. */
const goto = async (user: ReturnType<typeof userEvent.setup>, name: string) => {
  const view = ({ "Nhóm trùng": "Giống hệt", "Nghi trùng": "Nghi trùng", "Kế hoạch": "Kế hoạch" } as Record<string, string>)[name];
  if (view) await user.click(screen.getByRole("button", { name: "Trùng lặp" }));
  await user.click(screen.getByRole("button", { name: view ?? name }));
};

describe("scan screen", () => {
  it("adds roots, starts a scan, shows progress and can cancel", async () => {
    const api = fakeApi();
    const user = userEvent.setup();
    render(<App api={api} />);
    expect(screen.getByRole("button", { name: "Bắt đầu quét" })).toBeDisabled(); // no root yet
    await startScan(user, api);
    expect(api.calls.scanStart?.[0]?.[0]).toEqual(["D:\\Sach"]);
    api.handlers!.onProgress({ phase: "hashing", filesSeen: 1234, filesHashed: 56, errors: 2, done: 0, total: 0 });
    expect(await screen.findByText("Đang tính hash")).toBeInTheDocument();
    expect(screen.getByText("1.234")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Hủy quét" }));
    expect(api.calls.scanCancel).toHaveLength(1);
    api.handlers!.onFinished({ status: "cancelled", filesSeen: 5, errors: 0, reparse: 0, cloudOnly: 0, headTailHashed: 0, fullHashed: 0, metadataRead: 0, scanPdfs: 0, offlineRoots: [], skippedProjectDirs: 0 });
    expect(await screen.findByText(/Quét đã bị hủy/)).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Xem nhóm trùng" })).toBeNull();
  });

  it("lets the user pick a folder with the system dialog", async () => {
    const api = fakeApi();
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Chọn thư mục…" }));
    expect(await screen.findByText("E:\\Kho sach")).toBeInTheDocument();
  });

  it("shows a friendly alert when the backend refuses and keeps working", async () => {
    const api = fakeApi({}, { scanStart: async () => Promise.reject({ code: "scan_running", message: "Đang có một lần quét chạy, hãy đợi hoặc hủy nó." }) });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.type(screen.getByPlaceholderText(/Dán đường dẫn/), "D:\\Sach{Enter}");
    await user.click(screen.getByRole("button", { name: "Bắt đầu quét" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Đang có một lần quét chạy");
    expect(screen.getByRole("button", { name: "Bắt đầu quét" })).toBeEnabled();
    await user.click(screen.getByRole("button", { name: "Đóng" }));
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("unknown errors get a generic Vietnamese message, never a crash", async () => {
    const api = fakeApi({}, { scanStart: async () => Promise.reject(new Error("boom with C:\\secret")) });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.type(screen.getByPlaceholderText(/Dán đường dẫn/), "D:\\Sach{Enter}");
    await user.click(screen.getByRole("button", { name: "Bắt đầu quét" }));
    const alert = await screen.findByRole("alert");
    expect(alert).toHaveTextContent("Có lỗi xảy ra");
    expect(alert).not.toHaveTextContent("secret");
  });
});

describe("groups screen", () => {
  async function toGroups(api: Fake) {
    const user = userEvent.setup();
    render(<App api={api} />);
    await startScan(user, api);
    await finishScan(api);
    await user.click(await screen.findByRole("button", { name: "Xem nhóm trùng" }));
    return user;
  }

  it("lists groups with the suggested keeper and has no delete or move button", async () => {
    const api = fakeApi();
    await toGroups(api);
    expect(await screen.findByText("3 bản")).toBeInTheDocument();
    expect(screen.getAllByText("Giữ")).toHaveLength(2);
    expect(screen.queryByRole("button", { name: /xóa|di chuyển|delete|move/i })).toBeNull();
    expect(screen.getByText(/Chưa có gì bị thay đổi/)).toBeInTheDocument();
  });

  it("marks all but the keeper by default and blocks marking the last remaining copy", async () => {
    const api = fakeApi();
    const user = await toGroups(api);
    const boxes = await screen.findAllByRole("checkbox");
    // group g1: keeper unchecked + disabled; others checked
    expect(boxes[0]).not.toBeChecked();
    expect(boxes[0]).toBeDisabled();
    expect(boxes[1]).toBeChecked();
    expect(boxes[2]).toBeChecked();
    await user.click(boxes[2]!); // unmark one copy
    expect(boxes[2]).not.toBeChecked();
    expect(boxes[0]).toBeEnabled(); // now another copy remains, so the keeper may be marked
    await user.click(boxes[0]!);
    expect(boxes[0]).toBeChecked();
    expect(boxes[2]).toBeDisabled(); // it is the last copy of g1 now
    expect(screen.getAllByText(/^Phải giữ lại ít nhất một bản/).length).toBeGreaterThan(0);
  });

  it("shows a short keep explanation badge for every member with full factors in the tooltip", async () => {
    const api = fakeApi();
    await toGroups(api);
    const kept = await screen.findAllByText("Được đề xuất giữ");
    expect(kept).toHaveLength(2);
    expect(kept[0]).toHaveAttribute("title", "Được đề xuất giữ · Thư mục đã phân loại");
    expect(kept[0]).toHaveClass("badge", "keep-detail");
    expect(screen.getAllByText("Ngày sửa mới hơn")).toHaveLength(3);
  });

  it("filters groups by path and keeps totals and selection independent of the filter", async () => {
    const api = fakeApi();
    const user = await toGroups(api);
    expect(screen.getByText(/2 nhóm · 5 bản · có thể thu hồi/)).toBeInTheDocument();
    const search = screen.getByLabelText("Tìm theo tên file hoặc đường dẫn");
    await user.type(search, "b.pdf");
    expect(screen.queryByText("D:\\Sach\\1\\a.pdf")).not.toBeInTheDocument();
    expect(screen.getByText("D:\\Sach\\4\\b.pdf")).toBeInTheDocument();
    expect(screen.getByText(/Hiển thị 1-1 \/ 1 nhóm khớp \(tổng 2 nhóm\)/)).toBeInTheDocument();
    expect(screen.getByText(/3 file được chọn bỏ/)).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Xóa lọc" }));
    expect(screen.getByText("D:\\Sach\\1\\a.pdf")).toBeInTheDocument();
  });

  it("shows 25 groups per page and navigates pages", async () => {
    const many = Array.from({ length: 27 }, (_, i) => mkGroup(`g${i + 1}`, `x${i + 1}.pdf`, 100, [i * 2 + 1, i * 2 + 2]));
    const api = fakeApi({ groups: many });
    const user = await toGroups(api);
    expect(await screen.findByText(/Hiển thị 1-25 \/ 27 nhóm/)).toBeInTheDocument();
    expect(screen.getByText("Trang 1/2")).toBeInTheDocument();
    expect(screen.getByText("D:\\Sach\\1\\x1.pdf")).toBeInTheDocument();
    expect(screen.queryByText("D:\\Sach\\51\\x26.pdf")).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Trang trước" })).toBeDisabled();
    await user.click(screen.getByRole("button", { name: "Trang sau" }));
    expect(await screen.findByText("Trang 2/2")).toBeInTheDocument();
    expect(screen.getByText(/Hiển thị 26-27 \/ 27 nhóm/)).toBeInTheDocument();
    expect(screen.getByText("D:\\Sach\\53\\x27.pdf")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Trang sau" })).toBeDisabled();
    await user.click(screen.getByRole("button", { name: "Trang trước" }));
    expect(await screen.findByText("Trang 1/2")).toBeInTheDocument();
  });

  it("applies only the selected files of the current page after preview and confirmation", async () => {
    const scrollTo = vi.spyOn(window, "scrollTo").mockImplementation(() => {});
    const many = Array.from({ length: 27 }, (_, i) => mkGroup(`g${i + 1}`, `x${i + 1}.pdf`, 100, [i * 2 + 1, i * 2 + 2]));
    const api = fakeApi({ groups: many });
    const user = await toGroups(api);
    scrollTo.mockClear();
    expect(await screen.findByText("Trang 1/2")).toBeInTheDocument();
    const applyPage = screen.getByRole("button", { name: "Áp dụng trang này (25 file)" });
    await user.click(applyPage);
    const dialog = await screen.findByRole("dialog");
    expect(within(dialog).getByText(/Chuyển 25 file đã chọn trong trang này/)).toBeInTheDocument();
    expect(api.calls.preview).toHaveLength(1);
    expect((api.calls.preview![0]![0] as SelectionDto[]).length).toBe(25);
    await user.click(within(dialog).getByRole("button", { name: "Xác nhận áp dụng trang" }));
    await waitFor(() => expect(api.calls.apply).toHaveLength(1));
    const applied = api.calls.apply![0]![0] as SelectionDto[];
    expect(applied.length).toBe(25);
    expect(applied.map((s) => s.groupId)).not.toContain("g26");
    expect(await screen.findByText(/Đã áp dụng trang: xong 25/)).toBeInTheDocument();
    expect(scrollTo).toHaveBeenCalledWith({ top: 0, behavior: "smooth" });
    expect(await screen.findByText("D:\\Sach\\51\\x26.pdf")).toBeInTheDocument();
    expect(screen.getByText("D:\\Sach\\53\\x27.pdf")).toBeInTheDocument();
    expect(screen.getByText("Trang 1/1")).toBeInTheDocument();
    expect(screen.queryByText("D:\\Sach\\1\\x1.pdf")).not.toBeInTheDocument();
    scrollTo.mockRestore();
  });

  it("keeps the page and asks to rescan when a page apply is incomplete", async () => {
    const scrollTo = vi.spyOn(window, "scrollTo").mockImplementation(() => {});
    const api = fakeApi(
      { groups: [mkGroup("g1", "a.pdf", 2048, [1, 2, 3])] },
      { apply: async () => ({ batchId: 1, done: 1, skipped: 1, failed: 0, blocked: 0, cancelled: false }) },
    );
    const user = await toGroups(api);
    await user.click(screen.getByRole("button", { name: "Áp dụng trang này (2 file)" }));
    const dialog = await screen.findByRole("dialog");
    await user.click(within(dialog).getByRole("button", { name: "Xác nhận áp dụng trang" }));
    expect(await screen.findByText(/Đã áp dụng trang: xong 1, bỏ qua 1/)).toBeInTheDocument();
    expect(await screen.findByText(/Danh sách đã cũ/)).toBeInTheDocument();
    expect(screen.getByText("D:\\Sach\\1\\a.pdf")).toBeInTheDocument();
    scrollTo.mockRestore();
  });

  it("collapses a group and shows a shortened long path with the full path in title", async () => {
    const longPath = "D:\\ProjectAcer\\Other\\Kinh doanh\\Jason-Barron-MBA-Bang-Hinh-The-Visual-MBA.pdf";
    const g = mkGroup("g-long", "x.pdf", 2048, [101, 102]);
    g.members[0]!.path = longPath;
    const api = fakeApi({ groups: [g] });
    const user = await toGroups(api);
    const code = screen.getByTitle(longPath);
    expect(code.textContent).not.toBe(longPath);
    expect(code.textContent).toContain("…");
    await user.click(screen.getByRole("button", { name: "Thu gọn nhóm" }));
    expect(screen.queryByTitle(longPath)).not.toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Mở rộng nhóm" }));
    expect(screen.getByTitle(longPath)).toBeInTheDocument();
  });

  it("never cuts the file name when shortening a very long path", async () => {
    const fileName = "1742455082014-Radical Remission - Surviving Cancer Against All Odds - Kelly A Turner - 9780062268747 - Anna's Archive.epub";
    const longPath = `D:\\ProjectAcer\\MyProject\\dual-read\\be\\uploads\\${fileName}`;
    const g = mkGroup("g-very-long", "x.pdf", 2048, [201, 202]);
    g.members[0]!.path = longPath;
    const api = fakeApi({ groups: [g] });
    await toGroups(api);
    const code = screen.getByTitle(longPath);
    expect(code.textContent).toBe(fileName);
    expect(code.textContent).not.toContain("…");
  });

  it("opens a file or reveals its folder from a member row", async () => {
    const api = fakeApi();
    const user = await toGroups(api);
    const path = "D:\\Sach\\1\\a.pdf";
    await user.click(screen.getByRole("button", { name: `Mở file: ${path}` }));
    await waitFor(() => expect(api.calls.openFile).toEqual([[path]]));
    await user.click(screen.getByRole("button", { name: `Mở thư mục: ${path}` }));
    await waitFor(() => expect(api.calls.reveal).toEqual([[path]]));
  });

  it("reserves the same action slot for kept rows so open buttons line up", async () => {
    const api = fakeApi();
    await toGroups(api);
    const keptRow = screen.getByText("D:\\Sach\\1\\a.pdf").closest("li") as HTMLElement;
    expect(keptRow.querySelector(".member-actions .action-placeholder")).not.toBeNull();
    expect(within(keptRow).getByRole("button", { name: /^Mở file:/ })).toBeInTheDocument();
    expect(within(keptRow).getByRole("button", { name: /^Mở thư mục:/ })).toBeInTheDocument();
  });

  it("shows the error banner when opening a file fails", async () => {
    const api = fakeApi({}, { openFile: async () => Promise.reject({ code: "open_failed", message: "Không mở được file." }) });
    const user = await toGroups(api);
    await user.click(screen.getByRole("button", { name: "Mở file: D:\\Sach\\1\\a.pdf" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Không mở được file.");
  });

  it("shows a positive message when nothing is duplicated", async () => {
    const api = fakeApi({ groups: [] });
    await toGroups(api);
    expect(await screen.findByText(/Không tìm thấy file trùng/)).toBeInTheDocument();
  });

  it("asks to scan first when there are no results yet", async () => {
    const api = fakeApi();
    const user = userEvent.setup();
    render(<App api={api} />);
    await goto(user, "Nhóm trùng");
    expect(screen.getByText(/Hãy quét thư mục trước/)).toBeInTheDocument();
  });
});

describe("plan screen", () => {
  async function toPlan(api: Fake) {
    const user = userEvent.setup();
    render(<App api={api} />);
    await startScan(user, api);
    await finishScan(api);
    await user.click(await screen.findByRole("button", { name: "Xem nhóm trùng" }));
    await screen.findByText("3 bản");
    await user.click(screen.getByRole("button", { name: "Xem kế hoạch" }));
    return user;
  }

  it("previews the plan with totals and says delete means Windows Recycle Bin", async () => {
    const api = fakeApi();
    await toPlan(api);
    expect(await screen.findByText(/3 thao tác, thu hồi khoảng/)).toBeInTheDocument();
    expect(screen.getByText(/Thùng rác Windows, không xóa vĩnh viễn/)).toBeInTheDocument();
    expect(api.calls.preview?.at(-1)?.[0]).toEqual([
      { groupId: "g1", deleteIds: [2, 3] },
      { groupId: "g2", deleteIds: [5] },
    ]);
  });

  it("keeps Apply disabled until the preview arrives", async () => {
    let release!: (p: PlanDto) => void;
    const api = fakeApi({}, { preview: () => new Promise<PlanDto>((r) => (release = r)) });
    await toPlan(api);
    const apply = screen.getByRole("button", { name: "Áp dụng" });
    expect(apply).toBeDisabled();
    release(planFor([{ groupId: "g1", deleteIds: [2] }]));
    await waitFor(() => expect(apply).toBeEnabled());
  });

  it("asks for confirmation with the exact count, and cancelling applies nothing", async () => {
    const api = fakeApi();
    const user = await toPlan(api);
    await screen.findByText(/3 thao tác/);
    await user.click(screen.getByRole("button", { name: "Áp dụng" }));
    const dialog = screen.getByRole("dialog");
    expect(within(dialog).getByText("Chuyển 3 file vào Thùng rác?")).toBeInTheDocument();
    await user.click(within(dialog).getByRole("button", { name: "Hủy" }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(api.calls.apply).toBeUndefined();
  });

  it("applies once after confirmation, shows the result and offers undo", async () => {
    const api = fakeApi();
    const user = await toPlan(api);
    await screen.findByText(/3 thao tác/);
    await user.click(screen.getByRole("button", { name: "Áp dụng" }));
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Xác nhận áp dụng" }));
    expect(await screen.findByText("Đã chuyển 3, bỏ qua 0, lỗi 0, bị chặn 0.")).toBeInTheDocument();
    expect(api.calls.apply).toHaveLength(1);
    await user.click(screen.getByRole("button", { name: "Hoàn tác lô này" }));
    expect(api.calls.undo?.[0]?.[0]).toBe(7);
    expect(await screen.findByText("Đã khôi phục 3, bỏ qua 0.")).toBeInTheDocument();
    expect(screen.getByText(/chỉ thực hiện được khi Thùng rác chưa bị dọn/)).toBeInTheDocument();
  });

  it("lists blocked operations with a reason and does not count them", async () => {
    const api = fakeApi({ blockedIds: [3] });
    await toPlan(api);
    expect(await screen.findByText(/2 thao tác, thu hồi khoảng/)).toBeInTheDocument();
    expect(screen.getByText("Bị chặn (sẽ không được thực hiện)")).toBeInTheDocument();
    expect(screen.getByText(/Ổ này không có Thùng rác/)).toBeInTheDocument();
    await userEvent.setup().click(screen.getByRole("button", { name: "Áp dụng" }));
    expect(screen.getByText("Chuyển 2 file vào Thùng rác?")).toBeInTheDocument();
  });

  it("shows an alert when the plan is rejected", async () => {
    const api = fakeApi({}, { preview: async () => Promise.reject({ code: "would_delete_all_copies", message: "Không được xóa mọi bản của một nhóm: phải giữ lại ít nhất một bản." }) });
    await toPlan(api);
    expect(await screen.findByRole("alert")).toHaveTextContent("phải giữ lại ít nhất một bản");
    expect(screen.getByRole("button", { name: "Áp dụng" })).toBeDisabled();
  });

  it("has nothing to apply when no file is marked", async () => {
    const api = fakeApi({ groups: [] });
    const user = userEvent.setup();
    render(<App api={api} />);
    await goto(user, "Kế hoạch");
    expect(screen.getByText(/Chưa chọn file nào để bỏ/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Áp dụng" })).toBeDisabled();
  });
});

describe("history screen", () => {
  const batches: BatchDto[] = [
    { id: 3, createdAtSecs: 1_700_000_000, status: "interrupted", kind: "delete", total: 4, counts: { done: 2, pending: 2 } },
    { id: 2, createdAtSecs: 1_699_000_000, status: "done", kind: "delete", total: 2, counts: { done: 2 } },
    { id: 1, createdAtSecs: 1_698_000_000, status: "undone", kind: "delete", total: 2, counts: { undone: 2 } },
  ];

  it("labels a cancelled batch, allows undo and shows the unfinished warning only for interrupted", async () => {
    const cancelled: BatchDto = { id: 4, createdAtSecs: 1_700_100_000, status: "cancelled", kind: "delete", total: 4, counts: { done: 2, pending: 2 } };
    const api = fakeApi({ history: [cancelled] });
    const user = userEvent.setup();
    render(<App api={api} />);
    await goto(user, "Lịch sử");
    expect(await screen.findByText("Đã hủy giữa chừng")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Hoàn tác Lô #4" })).toBeInTheDocument();
    expect(screen.queryByText(/Lô dở dang/)).toBeNull();
  });

  it("labels done_with_issues and nothing_done and allows undo only for the first", async () => {
    const issues: BatchDto = { id: 6, createdAtSecs: 1_700_200_000, status: "done_with_issues", kind: "move", total: 4, counts: { done: 2, failed: 1, blocked: 1 } };
    const nothing: BatchDto = { id: 5, createdAtSecs: 1_700_150_000, status: "nothing_done", kind: "delete", total: 2, counts: { skipped: 2 } };
    const api = fakeApi({ history: [issues, nothing] });
    const user = userEvent.setup();
    render(<App api={api} />);
    await goto(user, "Lịch sử");
    expect(await screen.findByText("Xong, có vấn đề")).toBeInTheDocument();
    expect(screen.getByText("Không làm được gì")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Hoàn tác Lô #6" })).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Hoàn tác Lô #5" })).toBeNull();
  });

  it("lists batches, flags an unfinished one and warns about an emptied bin", async () => {
    const api = fakeApi({ history: batches });
    const user = userEvent.setup();
    render(<App api={api} />);
    await goto(user, "Lịch sử");
    expect(await screen.findByText("Lô #3")).toBeInTheDocument();
    expect(screen.getByText(/Lô dở dang/)).toBeInTheDocument();
    expect(screen.getByText(/chỉ thực hiện được khi Thùng rác chưa bị dọn/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Hoàn tác Lô #2" })).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Hoàn tác Lô #1" })).toBeNull(); // already undone
  });

  it("undoes a batch and reports the result", async () => {
    const api = fakeApi({ history: batches });
    const user = userEvent.setup();
    render(<App api={api} />);
    await goto(user, "Lịch sử");
    await user.click(await screen.findByRole("button", { name: "Hoàn tác Lô #2" }));
    await user.click(within(await screen.findByRole("dialog")).getByRole("button", { name: "Hoàn tác" }));
    expect(api.calls.undo?.[0]?.[0]).toBe(2);
    expect(await screen.findByText("Đã khôi phục 3, bỏ qua 0.")).toBeInTheDocument();
  });

  it("shows the empty state", async () => {
    const api = fakeApi({ history: [] });
    const user = userEvent.setup();
    render(<App api={api} />);
    await goto(user, "Lịch sử");
    expect(await screen.findByText("Chưa có lô nào được áp dụng.")).toBeInTheDocument();
  });

  it("surfaces a backend error instead of breaking the screen", async () => {
    const api = fakeApi({}, { history: async () => Promise.reject({ code: "store_error", message: "Không đọc hoặc ghi được cơ sở dữ liệu." }) });
    const user = userEvent.setup();
    render(<App api={api} />);
    await goto(user, "Lịch sử");
    expect(await screen.findByRole("alert")).toHaveTextContent("cơ sở dữ liệu");
  });
});

vi.setConfig({ testTimeout: 15000 });

describe("robustness", () => {
  it("keeps receiving scan events while another screen is open", async () => {
    const api = fakeApi();
    const user = userEvent.setup();
    render(<App api={api} />);
    await startScan(user, api);
    await goto(user, "Lịch sử");
    await finishScan(api); // scan ends while the user is elsewhere
    await goto(user, "Nhóm trùng");
    expect(await screen.findByText("3 bản")).toBeInTheDocument(); // groups were loaded
  });

  it("does not undo twice when the button is clicked twice", async () => {
    let release!: () => void;
    const api = fakeApi(
      { history: [{ id: 2, createdAtSecs: 1_699_000_000, status: "done", kind: "delete", total: 2, counts: { done: 2 } }] },
      { undo: () => new Promise((r) => (release = () => r({ batchId: 2, restored: 2, skipped: 0 }))) },
    );
    const user = userEvent.setup();
    render(<App api={api} />);
    await goto(user, "Lịch sử");
    const btn = await screen.findByRole("button", { name: "Hoàn tác Lô #2" });
    await user.click(btn);
    await user.click(within(await screen.findByRole("dialog")).getByRole("button", { name: "Hoàn tác" }));
    await user.click(btn); // disabled while the undo runs
    expect(btn).toBeDisabled();
    release();
    await waitFor(() => expect(btn).toBeEnabled());
  });

  it("marks the list stale when apply fails, since files may already have moved", async () => {
    const api = fakeApi({}, { apply: async () => Promise.reject({ code: "store_error", message: "Không đọc hoặc ghi được cơ sở dữ liệu." }) });
    const user = userEvent.setup();
    render(<App api={api} />);
    await startScan(user, api);
    await finishScan(api);
    await user.click(await screen.findByRole("button", { name: "Xem nhóm trùng" }));
    await screen.findByText("3 bản");
    await user.click(screen.getByRole("button", { name: "Xem kế hoạch" }));
    await screen.findByText(/3 thao tác/);
    await user.click(screen.getByRole("button", { name: "Áp dụng" }));
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Xác nhận áp dụng" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("cơ sở dữ liệu");
    await goto(user, "Nhóm trùng");
    expect(screen.getByText(/Hãy quét lại để cập nhật/)).toBeInTheDocument();
  });
});

describe("Trùng lặp: tên khác số phần", () => {
  it("warns, marks nothing and does not claim the user chose", async () => {
    const warned = { ...GROUPS[0]!, nameWarning: true };
    const user = userEvent.setup();
    render(<App api={fakeApi({ groups: [warned] }, { lastScan: async () => ({ roots: ["D:\\Sach"], excludes: [] }) })} />);
    await user.click(screen.getByRole("button", { name: "Trùng lặp" }));
    expect(await screen.findByText(/tên ghi khác số tập hoặc phần/)).toBeInTheDocument();
    for (const box of screen.getAllByRole("checkbox", { name: /Bỏ bản này/ })) expect(box).not.toBeChecked();
    expect(screen.queryByText("Bạn đã chọn giữ bản này")).not.toBeInTheDocument();
  });
});

describe("Lịch sử, tiến độ và thư mục sai", () => {
  const batch: BatchDto = { id: 4, createdAtSecs: 1, status: "done", kind: "rename", total: 1, counts: { done: 1 } };

  it("shows the files of a batch and asks before undoing it", async () => {
    const api = fakeApi({ history: [batch] }, { batchFiles: async () => [{ from: "D:\\Sach\\cu.pdf", to: "D:\\Sach\\moi.pdf", state: "done" }] });
    const user = userEvent.setup();
    render(<App api={api} />);
    await goto(user, "Lịch sử");
    expect(await screen.findByText("Đổi tên", { selector: ".badge" })).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Xem file của Lô #4" }));
    expect(await screen.findByText("D:\\Sach\\cu.pdf")).toBeInTheDocument();
    expect(screen.getByText("D:\\Sach\\moi.pdf")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Hoàn tác Lô #4" }));
    expect(api.calls.undo).toBeUndefined();
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Hoàn tác" }));
    expect(api.calls.undo).toEqual([[4]]);
  });

  it("shows how far the current phase is", async () => {
    const api = fakeApi();
    const user = userEvent.setup();
    render(<App api={api} />);
    await startScan(user, api);
    act(() => api.handlers!.onProgress({ phase: "reading", filesSeen: 200, filesHashed: 0, errors: 0, done: 50, total: 200 }));
    expect(screen.getByText("50 / 200 (25%)")).toBeInTheDocument();
  });

  it("refuses a folder that does not exist as soon as it is added", async () => {
    const api = fakeApi({}, { checkRoot: async () => Promise.reject({ code: "root_missing", message: "Không tìm thấy thư mục này." }) });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.type(screen.getByPlaceholderText(/Dán đường dẫn/), "D:\\Khong co{Enter}");
    expect(await screen.findByRole("alert")).toHaveTextContent("Không tìm thấy thư mục này.");
    expect(screen.getByRole("button", { name: "Bắt đầu quét" })).toBeDisabled();
  });
});

describe("Ô thư mục khi đang kiểm đường dẫn", () => {
  it("keeps what was typed while the previous folder was being checked", async () => {
    let done!: () => void;
    const api = fakeApi({}, { checkRoot: () => new Promise<void>((r) => (done = r)) });
    const user = userEvent.setup();
    render(<App api={api} />);
    const box = screen.getByPlaceholderText(/Dán đường dẫn/);
    await user.type(box, "D:\\A{Enter}");
    await user.clear(box);
    await user.type(box, "D:\\B");
    await act(async () => done());
    expect(await screen.findByText("D:\\A")).toBeInTheDocument();
    expect(box).toHaveValue("D:\\B");
  });
});
