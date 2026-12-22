// Regression tests for the v1 review fixes of the UI (B2, M6, M8, m8, m10 and the batch cancel button).
import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { App } from "../src/App";
import type { Api, ScanHandlers } from "../src/api";
import type { ApplyResultDto, GroupDto, MovePlanDto, RenamePlanDto, RenameRowDto, SuggestionDto, SuggestionPageDto, TopicDto } from "../src/types";
import { makeApi } from "./fakes";

type User = ReturnType<typeof userEvent.setup>;

function deferred<T>() {
  let resolve!: (v: T) => void;
  let reject!: (e: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

const DONE_SCAN = { status: "completed" as const, filesSeen: 1, errors: 0, reparse: 0, cloudOnly: 0, headTailHashed: 0, fullHashed: 0, metadataRead: 0, scanPdfs: 0, offlineRoots: [], skippedProjectDirs: 0 };
const result = (over: Partial<ApplyResultDto> = {}): ApplyResultDto => ({ batchId: 5, done: 1, skipped: 0, failed: 0, blocked: 0, cancelled: false, ...over });

// ------------------------------------------------------------------ data

const mkGroup = (id: string, name: string, ids: number[]): GroupDto => ({
  id,
  size: 100,
  members: ids.map((i) => ({ id: i, path: `D:\\Sach\\${i}\\${name}`, size: 100, mtimeSecs: 1_600_000_000, volumeId: "V", ext: "pdf" })),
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

const TOPICS: TopicDto[] = [
  { id: 1, name: "Lập trình", parentId: null, keywords: [], position: 0 },
  { id: 2, name: "Văn học", parentId: null, keywords: [], position: 1 },
];

const sug = (id: number, title: string, over: Partial<SuggestionDto> = {}): SuggestionDto => ({
  fileId: id,
  path: `D:\\Sach\\${title}.pdf`,
  title,
  author: "Tác giả",
  year: 2008,
  isScan: false,
  isNew: false,
  topicId: 1,
  tagIds: [],
  confidence: 0.9,
  level: "high",
  assigned: false, source: null,
  reasons: [],
  ...over,
});

const ITEMS = [sug(1, "Clean Code"), sug(2, "Mắt biếc", { topicId: 2 }), sug(3, "scan_01", { topicId: null, confidence: 0, level: "low" })];

function page(items = ITEMS, total = items.length): SuggestionPageDto {
  return { total, counts: { high: items.length, medium: 0, low: 0, assigned: 0 }, topicCounts: { "1": 1, "2": 1 }, newCount: 0, items };
}

async function openOrganize(over: Partial<Api> = {}, first = "Clean Code") {
  const api = makeApi({ topics: async () => TOPICS, suggestions: async () => page(), ...over });
  const user = userEvent.setup();
  render(<App api={api} />);
  await user.click(screen.getByRole("button", { name: "Phân loại" }));
  await screen.findAllByText(first);
  return { api, user };
}

const row = (id: number, name: string, over: Partial<RenameRowDto> = {}): RenameRowDto => ({
  fileId: id,
  path: `D:\\Sach\\${name}`,
  oldName: name,
  newName: name.toUpperCase(),
  status: "changed",
  reason: null,
  suffixed: false,
  truncated: false,
  doubt: null,
  ...over,
});
const renamePlan = (rows: RenameRowDto[]): RenamePlanDto => ({
  rows,
  changedCount: rows.filter((r) => r.status === "changed").length,
  unchangedCount: 0,
  missingCount: 0,
  blockedCount: 0,
  suffixedCount: 0,
});

const RENAME_FILES = [1, 2, 3].map((i) => sug(i, `f${i}`, { topicId: null }));

async function openRename(over: Partial<Api> = {}) {
  const api = makeApi({ suggestions: async () => page(RENAME_FILES), ...over });
  const user = userEvent.setup();
  render(<App api={api} />);
  await user.click(screen.getByRole("button", { name: "Đổi tên" }));
  await screen.findByText("D:\\Sach\\f1.pdf");
  return { api, user };
}

async function previewRename(user: User) {
  await user.click(screen.getByRole("checkbox", { name: "Chọn D:\\Sach\\f1.pdf" }));
  await user.click(screen.getByRole("button", { name: "Mẫu chuẩn: Tên sách - Tác giả (năm)" }));
}

const MOVE_PLAN = (n: number): MovePlanDto => ({
  ops: Array.from({ length: n }, (_, i) => ({ fileId: i + 1, from: `D:\\Sach\\b${i}.pdf`, to: `E:\\Kho\\b${i}.pdf`, size: 1, renamed: false, crossVolume: false, status: "planned" as const, reason: null })),
  plannedCount: n,
  blockedCount: 0,
  renamedCount: 0,
  crossVolumeCount: 0,
  totalBytes: n,
});
const DEST = async () => ({ preferredRoots: [], formatOrder: ["epub"], nameThreshold: 0.85, sizePct: 2, maxBlock: 300, thresholdHigh: 0.8, thresholdLow: 0.5, destRoot: "E:\\Kho", watchMinutes: 0, scanExtensions: ["pdf"], uncategorizedFolders: [], preferScanNames: true, skipProjectFolders: true, projectFolders: [] });

async function previewMove(user: User, names: string[] = ["Clean Code.pdf"]) {
  for (const n of names) await user.click(screen.getByRole("checkbox", { name: `Chọn ${n}` }));
  await user.click(screen.getByRole("button", { name: "Xem trước di chuyển" }));
  await screen.findByText(/sẽ được chuyển/);
}

// ------------------------------------------------------------------ ac-1 (B2)

describe("B2: quét xong không đặt lại lựa chọn của người dùng", () => {
  it("keeps the user's marks when a scan finishes again and defaults only new groups", async () => {
    let handlers: ScanHandlers | null = null;
    let groups = [mkGroup("g1", "a.pdf", [1, 2, 3])];
    const api = makeApi({
      groups: async () => groups,
      onScan: async (h) => {
        handlers = h;
        return () => {};
      },
    });
    const user = userEvent.setup();
    render(<App api={api} />);
    await waitFor(() => expect(handlers).not.toBeNull());
    act(() => handlers!.onFinished(DONE_SCAN));
    await user.click(screen.getByRole("button", { name: "Trùng lặp" }));
    await user.click(screen.getByRole("button", { name: "Giống hệt" }));
    const box = (i: number) => screen.findByRole("checkbox", { name: `Bỏ bản này: D:\\Sach\\${i}\\a.pdf` });
    expect(await box(2)).toBeChecked();
    await user.click(await box(2)); // the user keeps copy 2
    expect(await box(2)).not.toBeChecked();

    groups = [mkGroup("g1", "a.pdf", [1, 2, 3]), mkGroup("g3", "c.pdf", [8, 9])];
    act(() => handlers!.onFinished(DONE_SCAN)); // e.g. the folder watcher
    expect(await screen.findByRole("checkbox", { name: "Bỏ bản này: D:\\Sach\\9\\c.pdf" })).toBeChecked();
    expect(await box(2)).not.toBeChecked();
    expect(await box(3)).toBeChecked();
  });
});

// ------------------------------------------------------------------ F7

describe("F7: chỉ quét do watcher mới giữ dấu chọn", () => {
  const boxName = (i: number) => `Bỏ bản này: D:\\Sach\\${i}\\a.pdf`;

  async function setup() {
    let handlers: ScanHandlers | null = null;
    const api = makeApi({
      groups: async () => [mkGroup("g1", "a.pdf", [1, 2, 3])],
      onScan: async (h) => {
        handlers = h;
        return () => {};
      },
    });
    const user = userEvent.setup();
    render(<App api={api} />);
    await waitFor(() => expect(handlers).not.toBeNull());
    act(() => handlers!.onFinished(DONE_SCAN)); // first load: watcher-style
    await user.click(screen.getByRole("button", { name: "Trùng lặp" }));
    await user.click(screen.getByRole("button", { name: "Giống hệt" }));
    const box = (i: number) => screen.findByRole("checkbox", { name: boxName(i) });
    await user.click(await box(2)); // the user keeps copy 2
    expect(await box(2)).not.toBeChecked();
    return { api, user, box, finish: () => act(() => handlers!.onFinished(DONE_SCAN)) };
  }

  it("a scan the user started re-applies the default marks", async () => {
    const { user, box, finish } = await setup();
    await user.click(screen.getByRole("button", { name: "Thư mục và quét" }));
    await user.type(screen.getByPlaceholderText(/Dán đường dẫn/), "D:\\Sach{Enter}");
    await user.click(screen.getByRole("button", { name: "Bắt đầu quét" }));
    finish();
    await user.click(screen.getByRole("button", { name: "Trùng lặp" }));
    await user.click(screen.getByRole("button", { name: "Giống hệt" }));
    expect(await box(2)).toBeChecked();
  });

  it("a watcher scan after a manual one keeps the marks again", async () => {
    const { user, box, finish } = await setup();
    await user.click(screen.getByRole("button", { name: "Thư mục và quét" }));
    await user.type(screen.getByPlaceholderText(/Dán đường dẫn/), "D:\\Sach{Enter}");
    await user.click(screen.getByRole("button", { name: "Bắt đầu quét" }));
    finish();
    await user.click(screen.getByRole("button", { name: "Trùng lặp" }));
    await user.click(screen.getByRole("button", { name: "Giống hệt" }));
    await user.click(await box(2));
    expect(await box(2)).not.toBeChecked();
    finish(); // the watcher
    expect(await box(2)).not.toBeChecked();
  });

  it("saving changed keep rules re-applies the default marks", async () => {
    const { api, user, box } = await setup();
    await user.click(screen.getByRole("button", { name: "Cài đặt" }));
    await user.click(await screen.findByRole("button", { name: "Đưa xuống: epub" }));
    await user.click(screen.getByRole("button", { name: "Lưu" }));
    expect(await screen.findByText("Đã lưu")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Trùng lặp" }));
    await user.click(screen.getByRole("button", { name: "Giống hệt" }));
    expect(await box(2)).toBeChecked();
    expect(api).toBeDefined();
  });

  it("saving settings that do not touch the keep rules keeps the marks", async () => {
    const { user, box } = await setup();
    await user.click(screen.getByRole("button", { name: "Cài đặt" }));
    const input = await screen.findByLabelText(/Tự quét lại sau mỗi/);
    await user.clear(input);
    await user.type(input, "30");
    await user.click(screen.getByRole("button", { name: "Lưu" }));
    expect(await screen.findByText("Đã lưu")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Trùng lặp" }));
    await user.click(screen.getByRole("button", { name: "Giống hệt" }));
    expect(await box(2)).not.toBeChecked();
  });
});

// ------------------------------------------------------------------ ac-2 (M6, M8)

describe("M6: kế hoạch di chuyển không bị cũ", () => {
  it("drops the plan and disables Apply when the selection changes", async () => {
    const { user } = await openOrganize({ settings: DEST, previewMove: async () => MOVE_PLAN(1) });
    await previewMove(user);
    expect(screen.getByRole("button", { name: "Áp dụng di chuyển" })).toBeEnabled();
    await user.click(screen.getByRole("checkbox", { name: "Chọn Mắt biếc.pdf" }));
    expect(screen.queryByRole("button", { name: "Áp dụng di chuyển" })).not.toBeInTheDocument();
    expect(screen.queryByText(/sẽ được chuyển/)).not.toBeInTheDocument();
  });

  it("counts only the files that really move and says how many are skipped", async () => {
    const { user } = await openOrganize({ settings: DEST });
    await user.click(screen.getByRole("checkbox", { name: "Chọn Clean Code.pdf" }));
    await user.click(screen.getByRole("checkbox", { name: "Chọn scan_01.pdf" }));
    expect(screen.getByText(/Xem trước cho 1 file/)).toBeInTheDocument();
    expect(screen.getByText("1 file chưa có chủ đề sẽ không được di chuyển.")).toBeInTheDocument();
  });

  it("pages the preview and says how many rows there are", async () => {
    const { user } = await openOrganize({ settings: DEST, previewMove: async () => MOVE_PLAN(250) });
    await previewMove(user);
    expect(screen.getByText("Trang 1/3 (250 dòng)")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Trang sau" }));
    expect(screen.getByText("Trang 2/3 (250 dòng)")).toBeInTheDocument();
  });
});

describe("M8: Đổi tên áp dụng cả dòng ở trang khác", () => {
  it("states how many rows exist, applies them all, and keeps ticks across pages", async () => {
    const rows = Array.from({ length: 150 }, (_, i) => row(i + 1, `x${i}.pdf`));
    const { user } = await openRename({ renamePreview: async () => renamePlan(rows) });
    await previewRename(user);
    await screen.findByText("X0.PDF");
    expect(screen.getByText("Trang 1/2 (150 dòng)")).toBeInTheDocument();
    await user.click(screen.getByRole("checkbox", { name: "Dùng x0.pdf" }));
    await user.click(screen.getByRole("button", { name: "Trang sau" }));
    await user.click(screen.getByRole("button", { name: "Trang trước" }));
    expect(screen.getByRole("checkbox", { name: "Dùng x0.pdf" })).not.toBeChecked();
    await user.click(screen.getByRole("button", { name: "Áp dụng đổi tên" }));
    expect(screen.getByRole("dialog")).toHaveTextContent("Đổi tên thật 149 file?");
  });
});

// ------------------------------------------------------------------ ac-3 (m8)

describe("m8: Cài đặt", () => {
  it("refuses an empty number instead of sending null", async () => {
    const saveSettings = vi.fn(async (s) => s);
    const api = makeApi({ saveSettings });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Cài đặt" }));
    await user.clear(await screen.findByLabelText("Ngưỡng giống tên (0,5 đến 1)"));
    await user.click(screen.getByRole("button", { name: "Lưu" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("nhập số");
    expect(saveSettings).not.toHaveBeenCalled();
  });

  it("shows an alert when the folder dialog fails", async () => {
    const api = makeApi({ pickFolder: async () => Promise.reject({ code: "dialog", message: "Không mở được hộp thoại" }) });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Cài đặt" }));
    await user.click(await screen.findByRole("button", { name: "Thêm thư mục…" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Không mở được hộp thoại");
  });
});

describe("m8: lỗi không bị nuốt", () => {
  it("shows an alert when listening to scan events fails", async () => {
    const api = makeApi({ onScan: async () => Promise.reject(new Error("listen failed")) });
    render(<App api={api} />);
    expect(await screen.findByRole("alert")).toHaveTextContent("Không theo dõi được tiến trình quét");
  });

  it("still reloads the topics when assigning a cluster fails after the topic was created", async () => {
    const topics = vi.fn(async () => TOPICS);
    const cluster = { id: 0, keywords: ["nấu"], size: 3, samples: ["Nấu ăn"], fileIds: [1, 2, 3] };
    const { user } = await openOrganize({
      topics,
      clusters: async () => ({ clusters: [cluster], considered: 3, skipped: 0 }),
      assign: async () => Promise.reject({ code: "unknown_file", message: "File không còn trong danh sách đã quét." }),
    });
    await user.click(screen.getByRole("button", { name: "Nhóm tự động" }));
    await user.click(await screen.findByRole("button", { name: "Tạo chủ đề và gán 1" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("File không còn");
    await waitFor(() => expect(topics.mock.calls.length).toBeGreaterThanOrEqual(2)); // initial load + onChanged
  });

  it("has no aria-label on a paragraph (the report keeps its text)", async () => {
    const { user } = await openOrganize({
      clusters: async () => ({ clusters: [], considered: 0, skipped: 0 }),
      classificationReport: async () => ({ labelled: 20, topicsWithExamples: 3, predicted: 10, correct: 9, accuracy: 0.9, coverage: 0.5, byLevel: {} }),
    });
    await user.click(screen.getByRole("button", { name: "Nhóm tự động" }));
    await screen.findByText(/Thử trên 20 sách/);
    expect(document.querySelectorAll("p[aria-label]")).toHaveLength(0);
  });
});

describe("m8: thứ tự phản hồi", () => {
  it("Đổi tên: a late answer for an old query does not replace the list", async () => {
    const pending: { q: string | null | undefined; d: ReturnType<typeof deferred<SuggestionPageDto>> }[] = [];
    const suggestions = vi.fn((f: { query?: string | null }) => {
      const d = deferred<SuggestionPageDto>();
      pending.push({ q: f.query, d });
      return d.promise;
    });
    const api = makeApi({ suggestions });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Đổi tên" }));
    await waitFor(() => expect(pending).toHaveLength(1));
    await user.type(screen.getByLabelText("Tìm theo đường dẫn hoặc tên"), "x");
    await waitFor(() => expect(pending).toHaveLength(2));
    await act(async () => pending[1]!.d.resolve(page([sug(7, "moi", { topicId: null })])));
    await screen.findByText("D:\\Sach\\moi.pdf");
    await act(async () => pending[0]!.d.resolve(page([sug(8, "cu", { topicId: null })])));
    expect(screen.queryByText("D:\\Sach\\cu.pdf")).not.toBeInTheDocument();
    expect(screen.getByText("D:\\Sach\\moi.pdf")).toBeInTheDocument();
  });

  it("Phân loại: a late answer for an old filter does not replace the list", async () => {
    const pending: { level: string | null | undefined; d: ReturnType<typeof deferred<SuggestionPageDto>> }[] = [];
    const api = makeApi({
      topics: async () => TOPICS,
      suggestions: vi.fn((f: { level?: string | null }) => {
        const d = deferred<SuggestionPageDto>();
        pending.push({ level: f.level, d });
        return d.promise;
      }),
    });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Phân loại" }));
    await waitFor(() => expect(pending).toHaveLength(1));
    await user.click(screen.getByRole("button", { name: /^Cao/ }));
    await waitFor(() => expect(pending).toHaveLength(2));
    await act(async () => pending[1]!.d.resolve(page([sug(1, "Moi")])));
    await screen.findAllByText("Moi");
    await act(async () => pending[0]!.d.resolve(page([sug(2, "Cu")])));
    expect(screen.queryByText("Cu")).not.toBeInTheDocument();
    expect(screen.getAllByText("Moi").length).toBeGreaterThan(0);
  });
});

describe("m8: Gán gợi ý", () => {
  it("respects the topic filter", async () => {
    const applySuggestions = vi.fn(async () => ({ batchId: 1, assigned: 1, tagged: 0 }));
    const { user } = await openOrganize({ applySuggestions, suggestions: async () => page() });
    await user.click(screen.getByRole("button", { name: /^Lập trình/ }));
    await user.click(screen.getByRole("button", { name: /^Gán gợi ý cho/ }));
    await user.click(screen.getByRole("button", { name: "Gán gợi ý" }));
    await waitFor(() => expect(applySuggestions).toHaveBeenCalledWith(expect.objectContaining({ topicId: 1 })));
  });

  it("reports a failure and keeps no undo button", async () => {
    const applySuggestions = vi.fn().mockRejectedValue({ code: "store_error", message: "Không ghi được cơ sở dữ liệu." });
    const { user } = await openOrganize({ applySuggestions, suggestions: async () => page() });
    await user.click(screen.getByRole("button", { name: /^Gán gợi ý cho/ }));
    await user.click(screen.getByRole("button", { name: "Gán gợi ý" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("cơ sở dữ liệu");
    expect(screen.queryByRole("button", { name: "Hoàn tác lần gán này" })).not.toBeInTheDocument();
  });
});

describe("m8: Hoàn tác bấm đúp", () => {
  it("Di chuyển: undoes once and hides the button afterwards", async () => {
    const d = deferred<{ batchId: number; restored: number; skipped: number }>();
    const undo = vi.fn(() => d.promise);
    const { user } = await openOrganize({ settings: DEST, previewMove: async () => MOVE_PLAN(1), applyMove: async () => result(), undo });
    await previewMove(user);
    await user.click(screen.getByRole("button", { name: "Áp dụng di chuyển" }));
    await user.click(screen.getByRole("button", { name: "Xác nhận di chuyển" }));
    const btn = await screen.findByRole("button", { name: "Hoàn tác lô này" });
    await user.click(btn);
    await user.click(btn);
    expect(undo).toHaveBeenCalledTimes(1);
    await act(async () => d.resolve({ batchId: 5, restored: 1, skipped: 0 }));
    expect(await screen.findByText("Đã đưa về 1 file, bỏ qua 0.")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Hoàn tác lô này" })).not.toBeInTheDocument();
  });

  it("Đổi tên: undoes once and hides the button afterwards", async () => {
    const d = deferred<{ batchId: number; restored: number; skipped: number }>();
    const undo = vi.fn(() => d.promise);
    const { user } = await openRename({ renamePreview: async () => renamePlan([row(1, "f1.pdf")]), applyRename: async () => result(), undo });
    await previewRename(user);
    await user.click(await screen.findByRole("button", { name: "Áp dụng đổi tên" }));
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Xác nhận đổi tên" }));
    const btn = await screen.findByRole("button", { name: "Hoàn tác lô này" });
    await user.click(btn);
    await user.click(btn);
    expect(undo).toHaveBeenCalledTimes(1);
    await act(async () => d.resolve({ batchId: 5, restored: 1, skipped: 0 }));
    expect(await screen.findByText("Đã trả tên cũ cho 1 file, bỏ qua 0.")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Hoàn tác lô này" })).not.toBeInTheDocument();
  });
});

// ------------------------------------------------------------------ ac-4 (batch cancel)

describe("Nút Hủy lô", () => {
  const cancelBtn = () => screen.queryByRole("button", { name: "Hủy lô đang chạy" });

  it("Di chuyển: visible only while running, calls batch_cancel and reports a partial result", async () => {
    const d = deferred<ApplyResultDto>();
    const batchCancel = vi.fn(async () => true);
    const { user } = await openOrganize({ settings: DEST, previewMove: async () => MOVE_PLAN(2), applyMove: () => d.promise, batchCancel });
    await previewMove(user);
    expect(cancelBtn()).not.toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Áp dụng di chuyển" }));
    await user.click(screen.getByRole("button", { name: "Xác nhận di chuyển" }));
    await user.click(await screen.findByRole("button", { name: "Hủy lô đang chạy" }));
    expect(batchCancel).toHaveBeenCalledTimes(1);
    await act(async () => d.resolve(result({ done: 1, skipped: 1, cancelled: true })));
    expect(await screen.findByText(/Đã hủy giữa chừng/)).toBeInTheDocument();
    expect(screen.getByText("Đã chuyển 1, bỏ qua 1, lỗi 0, bị chặn 0.")).toBeInTheDocument();
    expect(cancelBtn()).not.toBeInTheDocument();
  });

  it("Đổi tên: cancel button while renaming and a partial result afterwards", async () => {
    const d = deferred<ApplyResultDto>();
    const batchCancel = vi.fn(async () => true);
    const { user } = await openRename({ renamePreview: async () => renamePlan([row(1, "f1.pdf")]), applyRename: () => d.promise, batchCancel });
    await previewRename(user);
    expect(cancelBtn()).not.toBeInTheDocument();
    await user.click(await screen.findByRole("button", { name: "Áp dụng đổi tên" }));
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Xác nhận đổi tên" }));
    await user.click(await screen.findByRole("button", { name: "Hủy lô đang chạy" }));
    expect(batchCancel).toHaveBeenCalledTimes(1);
    await act(async () => d.resolve(result({ cancelled: true })));
    expect(await screen.findByText(/Đã hủy giữa chừng/)).toBeInTheDocument();
    expect(cancelBtn()).not.toBeInTheDocument();
  });

  it("Kế hoạch: cancel button while applying and a partial result afterwards", async () => {
    let handlers: ScanHandlers | null = null;
    const d = deferred<ApplyResultDto>();
    const batchCancel = vi.fn(async () => true);
    const api = makeApi({
      groups: async () => [mkGroup("g1", "a.pdf", [1, 2, 3])],
      preview: async (s) => ({ ops: s.flatMap((x) => x.deleteIds.map((id) => ({ id, path: `p${id}`, size: 100, groupId: x.groupId, status: "planned" as const, blockReason: null }))), plannedCount: 2, blockedCount: 0, reclaimableBytes: 200 }),
      apply: () => d.promise,
      batchCancel,
      onScan: async (h) => {
        handlers = h;
        return () => {};
      },
    });
    const user = userEvent.setup();
    render(<App api={api} />);
    await waitFor(() => expect(handlers).not.toBeNull());
    act(() => handlers!.onFinished(DONE_SCAN));
    await user.click(screen.getByRole("button", { name: "Trùng lặp" }));
    await user.click(screen.getByRole("button", { name: "Kế hoạch" }));
    await screen.findByText(/2 thao tác/);
    expect(cancelBtn()).not.toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Áp dụng" }));
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Xác nhận áp dụng" }));
    await user.click(await screen.findByRole("button", { name: "Hủy lô đang chạy" }));
    expect(batchCancel).toHaveBeenCalledTimes(1);
    await act(async () => d.resolve(result({ done: 1, skipped: 1, cancelled: true })));
    expect(await screen.findByText(/Đã hủy giữa chừng/)).toBeInTheDocument();
    expect(cancelBtn()).not.toBeInTheDocument();
  });

  it("Lịch sử: cancel button while an undo runs", async () => {
    const d = deferred<{ batchId: number; restored: number; skipped: number }>();
    const batchCancel = vi.fn(async () => true);
    const api = makeApi({
      history: async () => ({ batches: [{ id: 2, createdAtSecs: 1_699_000_000, status: "done", kind: "delete", total: 2, counts: { done: 2 } }] }),
      undo: () => d.promise,
      batchCancel,
    });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Lịch sử" }));
    expect(cancelBtn()).not.toBeInTheDocument();
    await user.click(await screen.findByRole("button", { name: "Hoàn tác Lô #2" }));
    await user.click(within(await screen.findByRole("dialog")).getByRole("button", { name: "Hoàn tác" }));
    await user.click(await screen.findByRole("button", { name: "Hủy lô đang chạy" }));
    expect(batchCancel).toHaveBeenCalledTimes(1);
    expect(await screen.findByText(/Đã gửi yêu cầu hủy/)).toBeInTheDocument();
    await act(async () => d.resolve({ batchId: 2, restored: 1, skipped: 1 }));
    await waitFor(() => expect(cancelBtn()).not.toBeInTheDocument());
  });
});

// ------------------------------------------------------------------ ac-5 (m10)

describe("Hộp thoại xác nhận: focus, Tab, Escape", () => {
  async function planDialog() {
    let handlers: ScanHandlers | null = null;
    const api = makeApi({
      groups: async () => [mkGroup("g1", "a.pdf", [1, 2])],
      preview: async () => ({ ops: [{ id: 2, path: "p", size: 1, groupId: "g1", status: "planned", blockReason: null }], plannedCount: 1, blockedCount: 0, reclaimableBytes: 1 }),
      onScan: async (h) => {
        handlers = h;
        return () => {};
      },
    });
    const user = userEvent.setup();
    render(<App api={api} />);
    await waitFor(() => expect(handlers).not.toBeNull());
    act(() => handlers!.onFinished(DONE_SCAN));
    await user.click(screen.getByRole("button", { name: "Trùng lặp" }));
    await user.click(screen.getByRole("button", { name: "Kế hoạch" }));
    await screen.findByText(/1 thao tác/);
    const opener = screen.getByRole("button", { name: "Áp dụng" });
    await user.click(opener);
    return { user, opener };
  }
  async function moveDialog() {
    const { user } = await openOrganize({ settings: DEST, previewMove: async () => MOVE_PLAN(1) });
    await previewMove(user);
    const opener = screen.getByRole("button", { name: "Áp dụng di chuyển" });
    await user.click(opener);
    return { user, opener };
  }
  async function renameDialog() {
    const { user } = await openRename({ renamePreview: async () => renamePlan([row(1, "f1.pdf")]) });
    await previewRename(user);
    const opener = await screen.findByRole("button", { name: "Áp dụng đổi tên" });
    await user.click(opener);
    return { user, opener };
  }

  for (const [name, open] of [
    ["Kế hoạch", planDialog],
    ["Di chuyển", moveDialog],
    ["Đổi tên", renameDialog],
  ] as const) {
    it(`${name}: moves focus in, traps Tab, closes on Escape and restores focus`, async () => {
      const { user, opener } = await open();
      const dialog = screen.getByRole("dialog");
      expect(dialog).toContainElement(document.activeElement as HTMLElement);
      const buttons = within(dialog).getAllByRole("button");
      const first = buttons[0]!;
      const last = buttons[buttons.length - 1]!;
      last.focus();
      await user.tab();
      expect(document.activeElement).toBe(first);
      await user.tab({ shift: true });
      expect(document.activeElement).toBe(last);
      await user.keyboard("{Escape}");
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
      expect(document.activeElement).toBe(opener);
    });
  }
});

describe("Tên accessible và trạng thái lỗi", () => {
  it("gives every duplicate checkbox a distinct name with the file path", async () => {
    let handlers: ScanHandlers | null = null;
    const api = makeApi({
      groups: async () => [mkGroup("g1", "a.pdf", [1, 2, 3])],
      onScan: async (h) => {
        handlers = h;
        return () => {};
      },
    });
    const user = userEvent.setup();
    render(<App api={api} />);
    await waitFor(() => expect(handlers).not.toBeNull());
    act(() => handlers!.onFinished(DONE_SCAN));
    await user.click(screen.getByRole("button", { name: "Trùng lặp" }));
    await user.click(screen.getByRole("button", { name: "Giống hệt" }));
    await screen.findByText("3 bản");
    const names = screen.getAllByRole("checkbox").map((c) => c.getAttribute("aria-label"));
    expect(new Set(names).size).toBe(3);
    expect(names.every((n) => n?.includes("a.pdf"))).toBe(true);
  });

  it("Nghi trùng: shows an error with a retry instead of loading for ever", async () => {
    const similarGroups = vi
      .fn()
      .mockRejectedValueOnce({ code: "store_error", message: "Lỗi cơ sở dữ liệu." })
      .mockResolvedValueOnce({ groups: [], dismissed: [], comparisons: 0, skippedBlocks: 0, skippedFiles: 0 });
    const api = makeApi({ similarGroups });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Trùng lặp" }));
    await user.click(screen.getByRole("button", { name: "Nghi trùng" }));
    expect(await screen.findByText("Không tải được danh sách nghi trùng.")).toBeInTheDocument();
    expect(screen.queryByText("Đang tải…")).not.toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Thử lại" }));
    expect(await screen.findByText("Không có nhóm nghi trùng nào cần xem.")).toBeInTheDocument();
  });

  it("Lịch sử: shows an error with a retry instead of staying blank", async () => {
    const history = vi
      .fn()
      .mockRejectedValueOnce({ code: "store_error", message: "Lỗi cơ sở dữ liệu." })
      .mockResolvedValueOnce({ batches: [] });
    const api = makeApi({ history });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Lịch sử" }));
    expect(await screen.findByText("Không tải được lịch sử.")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Thử lại" }));
    expect(await screen.findByText("Chưa có lô nào được áp dụng.")).toBeInTheDocument();
  });

  it("Lịch sử: names the counts in Vietnamese", async () => {
    const api = makeApi({
      history: async () => ({ batches: [{ id: 1, createdAtSecs: 1_699_000_000, status: "done", kind: "move", total: 3, counts: { done: 2, failed: 1 } }] }),
    });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Lịch sử" }));
    expect(await screen.findByText("Xong: 2 · Lỗi: 1")).toBeInTheDocument();
  });
});

// ------------------------------------------------------------------ boot

describe("main.tsx boot", () => {
  it("shows a Vietnamese error instead of a blank window when the backend cannot start", async () => {
    const { bootApp } = await import("../src/boot");
    const el = document.createElement("div");
    await bootApp(el, async () => Promise.reject(new Error("no tauri")));
    expect(el.textContent).toContain("Không khởi động được ứng dụng");
  });
});
