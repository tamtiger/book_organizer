import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { App } from "../src/App";
import type { Api } from "../src/api";
import type { MovePlanDto, SuggestionDto, TopicDto } from "../src/types";
import { makeApi } from "./fakes";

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
  confidence: 0.9,
  level: "high",
  assigned: false,
  reasons: [{ signal: "title", text: "tiêu đề chứa “lập trình”" }],
  ...over,
});

const ITEMS = [sug(1, "Clean Code"), sug(2, "Mắt biếc", { topicId: 2, confidence: 0.6, level: "medium" }), sug(3, "scan_01", { topicId: null, confidence: 0, level: "low", isScan: true, reasons: [] })];

function page(items = ITEMS, total = items.length) {
  return { total, counts: { high: 1, medium: 1, low: 1, assigned: 0 }, topicCounts: { "1": 1, "2": 1 }, newCount: 0, items };
}

async function open(over: Partial<Api> = {}, firstTitle = "Clean Code") {
  const api = makeApi({ topics: async () => TOPICS, suggestions: async () => page(), ...over });
  const user = userEvent.setup();
  render(<App api={api} />);
  await user.click(screen.getByRole("button", { name: "Phân loại" }));
  await screen.findByText(firstTitle);
  return { api, user };
}

describe("Phân loại", () => {
  it("shows topics with counts and suggestions with confidence and reasons", async () => {
    await open();
    expect(screen.getByRole("button", { name: "Lập trình (1)" })).toBeInTheDocument();
    expect(screen.getByText("Lập trình · 90%")).toBeInTheDocument();
    expect(screen.getByText("Văn học · 60%")).toBeInTheDocument();
    expect(screen.getAllByText("tiêu đề chứa “lập trình”").length).toBeGreaterThan(0);
    expect(screen.getByRole("button", { name: "Cao (1)" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Cần xem (1)" })).toBeInTheDocument();
    expect(screen.getByText("PDF scan")).toBeInTheDocument();
  });

  it("offers the starter template when there are no topics", async () => {
    const applyTemplate = vi.fn(async () => TOPICS);
    const api = makeApi({ topics: async () => [], applyTemplate, suggestions: async () => page([]) });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Phân loại" }));
    await user.click(await screen.findByRole("button", { name: "Tạo chủ đề mẫu" }));
    expect(applyTemplate).toHaveBeenCalled();
    expect(await screen.findByRole("button", { name: "Lập trình (1)" })).toBeInTheDocument();
  });

  it("adds a topic and reports a duplicate in Vietnamese", async () => {
    const addTopic = vi.fn(async () => {
      throw { code: "topic_exists", message: "Đã có chủ đề cùng tên ở cấp này." };
    });
    const { user } = await open({ addTopic });
    await user.type(screen.getByLabelText("Tên chủ đề mới"), "Văn học");
    await user.click(screen.getByRole("button", { name: "Thêm chủ đề" }));
    expect(addTopic).toHaveBeenCalledWith("Văn học", null);
    expect(await screen.findByRole("alert")).toHaveTextContent("Đã có chủ đề cùng tên");
  });

  it("deletes a topic only after confirmation", async () => {
    const deleteTopic = vi.fn(async () => {});
    const { user } = await open({ deleteTopic });
    const confirm = vi.spyOn(window, "confirm").mockReturnValueOnce(false).mockReturnValueOnce(true);
    await user.click(screen.getByRole("button", { name: "Xóa Văn học" }));
    expect(deleteTopic).not.toHaveBeenCalled();
    await user.click(screen.getByRole("button", { name: "Xóa Văn học" }));
    await waitFor(() => expect(deleteTopic).toHaveBeenCalledWith(2));
    confirm.mockRestore();
  });

  it("filters by level through the API", async () => {
    const suggestions = vi.fn(async () => page());
    const { user } = await open({ suggestions });
    await user.click(screen.getByRole("button", { name: "Cần xem (1)" }));
    await waitFor(() => expect(suggestions).toHaveBeenLastCalledWith(expect.objectContaining({ level: "low", offset: 0 })));
    await user.click(screen.getByLabelText("Chỉ PDF scan"));
    await waitFor(() => expect(suggestions).toHaveBeenLastCalledWith(expect.objectContaining({ onlyScans: true })));
  });

  it("loads more pages on demand", async () => {
    const suggestions = vi.fn(async (f: { offset?: number }) => (f.offset ? page([sug(9, "Trang hai")], 2) : page([sug(1, "Clean Code")], 2)));
    const { user } = await open({ suggestions });
    await user.click(await screen.findByRole("button", { name: "Tải thêm" }));
    expect(await screen.findByText("Trang hai")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Tải thêm" })).not.toBeInTheDocument();
  });

  it("loads a cover only when asked", async () => {
    const thumbnail = vi.fn(async () => "data:image/png;base64,AA==");
    const { user } = await open({ thumbnail });
    expect(thumbnail).not.toHaveBeenCalled();
    await user.click(screen.getByRole("button", { name: "Xem bìa" }));
    expect(await screen.findByAltText("Bìa scan_01.pdf")).toBeInTheDocument();
    expect(thumbnail).toHaveBeenCalledWith(3);
  });

  it("assigns the selected rows with the chosen topic and remember option", async () => {
    const assign = vi.fn(async () => ({ assigned: 2, rulesAdded: 1 }));
    const { user } = await open({ assign });
    await user.click(screen.getByRole("checkbox", { name: "Chọn Clean Code.pdf" }));
    await user.click(screen.getByRole("checkbox", { name: "Chọn Mắt biếc.pdf" }));
    await user.selectOptions(screen.getByLabelText("Gán vào chủ đề"), "Văn học");
    await user.selectOptions(screen.getByLabelText("Ghi nhớ"), "author");
    await user.click(screen.getByRole("button", { name: "Gán" }));
    expect(assign).toHaveBeenCalledWith({ fileIds: [1, 2], topicId: 2, remember: "author" });
    expect(await screen.findByText("Đã gán 2 file, ghi nhớ 1 quy tắc.")).toBeInTheDocument();
  });

  it("clears an assignment with topic null", async () => {
    const assign = vi.fn(async () => ({ assigned: 1, rulesAdded: 0 }));
    const { user } = await open({ assign });
    await user.click(screen.getByRole("checkbox", { name: "Chọn Clean Code.pdf" }));
    await user.click(screen.getByRole("button", { name: "Gỡ gán" }));
    expect(assign).toHaveBeenCalledWith({ fileIds: [1], topicId: null, remember: null });
  });

  it("accepts every high-confidence suggestion across all pages, grouped by topic", async () => {
    const assign = vi.fn(async (r: { fileIds: number[] }) => ({ assigned: r.fileIds.length, rulesAdded: 0 }));
    const highs = [sug(1, "A"), sug(2, "B", { topicId: 2 }), sug(3, "C")];
    const suggestions = vi.fn(async (f: { level?: string | null; offset?: number }) =>
      f.level === "high" ? { ...page(highs, 3), items: highs.slice(f.offset ?? 0) } : page(),
    );
    const { user } = await open({ assign, suggestions });
    await user.click(screen.getByRole("button", { name: "Chấp nhận mọi đề xuất mức cao trong bộ lọc" }));
    await waitFor(() => expect(assign).toHaveBeenCalledTimes(2));
    expect(assign).toHaveBeenCalledWith({ fileIds: [1, 3], topicId: 1 });
    expect(assign).toHaveBeenCalledWith({ fileIds: [2], topicId: 2 });
  });

  it("selects everything in the filter, including pages that are not loaded", async () => {
    const all = [1, 2, 3, 4].map((i) => sug(i, `Sach ${i}`));
    const suggestions = vi.fn(async (f: { offset?: number; limit?: number }) => ({ ...page(all, 4), items: all.slice(f.offset ?? 0, (f.offset ?? 0) + (f.limit ?? 100)).slice(0, f.limit === 500 ? 2 : 1) }));
    const { user } = await open({ suggestions }, "Sach 1");
    await user.click(screen.getByRole("button", { name: "Chọn tất cả 4 file trong bộ lọc" }));
    expect(await screen.findByText("Đã chọn 4 file")).toBeInTheDocument();
  });
});

describe("Di chuyển", () => {
  const plan: MovePlanDto = {
    ops: [
      { fileId: 1, from: "D:\\Sach\\Clean Code.pdf", to: "E:\\Kho\\Lập trình\\Clean Code.pdf", size: 2048, renamed: true, crossVolume: true, status: "planned", reason: null },
      { fileId: 2, from: "D:\\Sach\\Mắt biếc.pdf", to: "E:\\Kho\\x", size: 0, renamed: false, crossVolume: false, status: "blocked", reason: "path_too_long" },
    ],
    plannedCount: 1,
    blockedCount: 1,
    renamedCount: 1,
    crossVolumeCount: 1,
    totalBytes: 2048,
  };

  async function toPreview(over: Partial<Api> = {}) {
    const ctx = await open({ settings: async () => ({ preferredRoots: [], formatOrder: ["epub"], nameThreshold: 0.85, sizePct: 2, maxBlock: 300, thresholdHigh: 0.8, thresholdLow: 0.5, destRoot: "E:\\Kho", watchMinutes: 0, scanExtensions: ["pdf"], uncategorizedFolders: [], preferScanNames: true, skipProjectFolders: true, projectFolders: [] }), previewMove: async () => plan, ...over });
    await ctx.user.click(screen.getByRole("checkbox", { name: "Chọn Clean Code.pdf" }));
    await ctx.user.click(screen.getByRole("checkbox", { name: "Chọn Mắt biếc.pdf" }));
    await ctx.user.click(screen.getByRole("button", { name: "Xem trước di chuyển" }));
    await screen.findByText(/sẽ được chuyển/);
    return ctx;
  }

  it("previews counts, renames, cross-volume and blocked reasons without moving anything", async () => {
    const applyMove = vi.fn();
    const previewMove = vi.fn(async () => plan);
    await toPreview({ applyMove, previewMove });
    expect(previewMove).toHaveBeenCalledWith("E:\\Kho", [{ fileId: 1, topicId: 1 }, { fileId: 2, topicId: 2 }]);
    expect(screen.getByText(/1 file sẽ được chuyển \(2 KB\); 1 bị chặn; 1 đổi tên vì trùng; 1 chuyển sang ổ khác/)).toBeInTheDocument();
    expect(screen.getByText(/sao chép, kiểm tra nội dung/)).toBeInTheDocument();
    expect(screen.getByText("E:\\Kho\\Lập trình\\Clean Code.pdf")).toBeInTheDocument();
    expect(screen.getByText(/Đường dẫn dài quá 259 ký tự/)).toBeInTheDocument();
    expect(applyMove).not.toHaveBeenCalled();
  });

  it("moves only after the confirmation dialog, then reports and offers undo", async () => {
    const applyMove = vi.fn(async () => ({ batchId: 5, done: 1, skipped: 0, failed: 0, blocked: 1, cancelled: false }));
    const undo = vi.fn(async (id: number) => ({ batchId: id, restored: 1, skipped: 0 }));
    const { user } = await toPreview({ applyMove, undo });
    await user.click(screen.getByRole("button", { name: "Áp dụng di chuyển" }));
    expect(applyMove).not.toHaveBeenCalled();
    const dialog = screen.getByRole("dialog");
    expect(dialog).toHaveTextContent("Di chuyển thật 1 file?");
    await user.click(screen.getByRole("button", { name: "Hủy" }));
    expect(applyMove).not.toHaveBeenCalled();
    await user.click(screen.getByRole("button", { name: "Áp dụng di chuyển" }));
    await user.click(screen.getByRole("button", { name: "Xác nhận di chuyển" }));
    expect(applyMove).toHaveBeenCalledWith("E:\\Kho", [{ fileId: 1, topicId: 1 }, { fileId: 2, topicId: 2 }]);
    expect(await screen.findByText("Đã chuyển 1, bỏ qua 0, lỗi 0, bị chặn 1.")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Hoàn tác lô này" }));
    expect(undo).toHaveBeenCalledWith(5);
    expect(await screen.findByText("Đã đưa về 1 file, bỏ qua 0.")).toBeInTheDocument();
  });

  it("remembers the chosen destination folder in the settings", async () => {
    const saveSettings = vi.fn(async (s) => s);
    const { user } = await open({ saveSettings });
    await user.click(screen.getByRole("button", { name: "Chọn thư mục…" }));
    await waitFor(() => expect(saveSettings).toHaveBeenCalledWith(expect.objectContaining({ destRoot: "E:\\Kho sach", watchMinutes: 0 })));
  });

  it("asks for a destination before previewing", async () => {
    const previewMove = vi.fn();
    const { user } = await open({ previewMove });
    await user.click(screen.getByRole("checkbox", { name: "Chọn Clean Code.pdf" }));
    await user.click(screen.getByRole("button", { name: "Xem trước di chuyển" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Chưa chọn thư mục đích");
    expect(previewMove).not.toHaveBeenCalled();
  });
});

describe("Lịch sử lô di chuyển", () => {
  it("labels the kind of each batch", async () => {
    const api = makeApi({
      history: async () => ({
        batches: [
          { id: 2, createdAtSecs: 1_700_000_000, status: "done", kind: "move", total: 3, counts: { done: 3 } },
          { id: 1, createdAtSecs: 1_699_000_000, status: "done", kind: "delete", total: 1, counts: { done: 1 } },
        ],
      }),
    });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Lịch sử" }));
    expect(await screen.findByText("Di chuyển", { selector: ".badge" })).toBeInTheDocument();
    expect(screen.getByText("Xóa trùng", { selector: ".badge" })).toBeInTheDocument();
    expect(screen.getByText(/Hoàn tác di chuyển đưa file về chỗ cũ/)).toBeInTheDocument();
  });
});
