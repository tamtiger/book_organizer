import { act, render, screen, waitFor, within } from "@testing-library/react";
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
  tagIds: [],
  confidence: 0.9,
  level: "high",
  assigned: false, source: null,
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
  await screen.findAllByText(firstTitle);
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
    const applyTemplate = vi.fn(async () => ({ topics: TOPICS, createdTopics: 52 }));
    const api = makeApi({ topics: async () => [], applyTemplate, suggestions: async () => page([]) });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Phân loại" }));
    await user.click(await screen.findByRole("button", { name: "Dùng bộ chủ đề mẫu" }));
    expect(applyTemplate).toHaveBeenCalled();
    expect(await screen.findByRole("button", { name: "Lập trình (1)" })).toBeInTheDocument();
    expect(await screen.findByText("Đã tạo 52 chủ đề. Chưa sách nào được gán: hãy xem gợi ý rồi gán.")).toBeInTheDocument();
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

  it("deletes a topic only after confirmation, saying how many books lose it", async () => {
    const deleteTopic = vi.fn(async () => {});
    const { user } = await open({ deleteTopic });
    await user.click(screen.getByRole("button", { name: "Xóa Văn học" }));
    const dialog = await screen.findByRole("dialog");
    expect(dialog).toHaveTextContent("Văn học");
    expect(dialog).toHaveTextContent(/\d+ sách/);
    await user.click(within(dialog).getByRole("button", { name: "Hủy" }));
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(deleteTopic).not.toHaveBeenCalled();
    await user.click(screen.getByRole("button", { name: "Xóa Văn học" }));
    await user.click(within(await screen.findByRole("dialog")).getByRole("button", { name: "Xóa chủ đề" }));
    await waitFor(() => expect(deleteTopic).toHaveBeenCalledWith(2));
  });

  it("renames a topic in a dialog that starts with the old name; Hủy keeps it", async () => {
    const renameTopic = vi.fn(async () => {});
    const { user } = await open({ renameTopic });
    await user.click(screen.getByRole("button", { name: "Đổi tên Văn học" }));
    const box = within(await screen.findByRole("dialog")).getByRole("textbox", { name: "Tên mới" });
    expect(box).toHaveValue("Văn học");
    await user.keyboard("{Escape}");
    expect(renameTopic).not.toHaveBeenCalled();
    await user.click(screen.getByRole("button", { name: "Đổi tên Văn học" }));
    const again = within(await screen.findByRole("dialog")).getByRole("textbox", { name: "Tên mới" });
    await user.clear(again);
    await user.type(again, "Văn chương{Enter}");
    await waitFor(() => expect(renameTopic).toHaveBeenCalledWith(2, "Văn chương"));
  });

  it("filters by level through the API", async () => {
    const suggestions = vi.fn(async () => page());
    const { user } = await open({ suggestions });
    await user.click(screen.getByRole("button", { name: "Cần xem (1)" }));
    await waitFor(() => expect(suggestions).toHaveBeenLastCalledWith(expect.objectContaining({ level: "low", offset: 0 })));
    await user.click(screen.getByLabelText("Chỉ PDF scan"));
    await waitFor(() => expect(suggestions).toHaveBeenLastCalledWith(expect.objectContaining({ onlyScans: true })));
  });

  it("shows 100 books a page and keeps the ticks of other pages", async () => {
    const all = Array.from({ length: 150 }, (_, i) => sug(i + 1, `Sach ${i + 1}`));
    const suggestions = vi.fn(async (f: { offset?: number }) => ({ ...page(all.slice(f.offset ?? 0, (f.offset ?? 0) + 100), 150) }));
    const assign = vi.fn(async () => ({ assigned: 2, rulesAdded: 0 }));
    const { user } = await open({ suggestions, assign }, "Sach 1");
    await user.click(screen.getByRole("checkbox", { name: "Chọn Sach 1.pdf" }));
    await user.click(screen.getByRole("button", { name: "Trang sau" }));
    await user.click(await screen.findByRole("checkbox", { name: "Chọn Sach 101.pdf" }));
    expect(screen.getAllByRole("row")).toHaveLength(51);
    expect(suggestions).toHaveBeenLastCalledWith(expect.objectContaining({ offset: 100, limit: 100 }));
    await user.selectOptions(screen.getByLabelText("Gán vào chủ đề"), "1");
    await user.click(screen.getByRole("button", { name: "Gán" }));
    expect(assign).toHaveBeenCalledWith({ fileIds: [1, 101], topicId: 1, remember: null });
  });

  it("takes a suggestion with Đúng and moves on to the next book", async () => {
    const assign = vi.fn(async () => ({ assigned: 1, rulesAdded: 0 }));
    const { user } = await open({ assign });
    await user.click(screen.getByRole("button", { name: "Đúng: Clean Code.pdf" }));
    expect(assign).toHaveBeenCalledWith({ fileIds: [1], topicId: 1, remember: null });
    const detail = screen.getByRole("region", { name: "Chi tiết sách" });
    await waitFor(() => expect(within(detail).getByRole("heading", { name: "Mắt biếc" })).toBeInTheDocument());
    expect(screen.queryByRole("button", { name: "Đúng: scan_01.pdf" })).not.toBeInTheDocument();
  });

  it("walks the list with the arrow keys and accepts from the keyboard", async () => {
    const assign = vi.fn(async () => ({ assigned: 1, rulesAdded: 0 }));
    const { user } = await open({ assign });
    screen.getByRole("button", { name: "Clean Code" }).focus();
    await user.keyboard("{ArrowDown}");
    expect(screen.getByRole("button", { name: "Mắt biếc" })).toHaveFocus();
    await user.tab();
    expect(screen.getByRole("button", { name: "Đúng: Mắt biếc.pdf" })).toHaveFocus();
    await user.keyboard("{Enter}");
    expect(assign).toHaveBeenCalledWith({ fileIds: [2], topicId: 2, remember: null });
  });

  it("can hide and show the topic tree", async () => {
    const { user } = await open();
    const toggle = screen.getByRole("button", { name: "Chủ đề" });
    await user.click(toggle);
    expect(screen.queryByRole("button", { name: "Lập trình (1)" })).not.toBeInTheDocument();
    await user.click(toggle);
    expect(screen.getByRole("button", { name: "Lập trình (1)" })).toBeInTheDocument();
  });

  it("loads a cover only when asked", async () => {
    const thumbnail = vi.fn(async () => "data:image/png;base64,AA==");
    const { user } = await open({ thumbnail });
    expect(thumbnail).not.toHaveBeenCalled();
    await user.click(screen.getByRole("button", { name: "scan_01" }));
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
    expect(await screen.findByText("Đã gỡ gán 1 file.")).toBeInTheDocument();
  });

  it("accepts suggestions in bulk only after confirmation, and can take that back", async () => {
    const applySuggestions = vi.fn(async () => ({ batchId: 7, assigned: 2, tagged: 0 }));
    const undoSuggestions = vi.fn(async () => 2);
    const { user } = await open({ applySuggestions, undoSuggestions, suggestions: async () => page([sug(1, "Clean Code")]) });
    const button = screen.getByRole("button", { name: /^Gán gợi ý cho \d+ sách$/ });
    await user.click(button);
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Hủy" }));
    expect(applySuggestions).not.toHaveBeenCalled();
    await user.click(button);
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Gán gợi ý" }));
    expect(applySuggestions).toHaveBeenCalledWith(expect.objectContaining({ level: null }));
    expect(await screen.findByText("Đã tự gán 2 sách.")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Hoàn tác lần gán này" }));
    expect(undoSuggestions).toHaveBeenCalledWith(7);
    expect(await screen.findByText("Đã gỡ 2 sách khỏi lần tự gán.")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Hoàn tác lần gán này" })).not.toBeInTheDocument();
  });

  it("names who assigned a book instead of a percentage", async () => {
    await open({
      suggestions: async () =>
        page([
          sug(1, "May", { assigned: true, level: "assigned", source: "auto", confidence: 1 }),
          sug(2, "Toi", { assigned: true, level: "assigned", source: "manual", confidence: 1 }),
        ]),
    }, "May");
    expect(screen.getByText(/· Tự gán/)).toBeInTheDocument();
    expect(screen.getByText(/· Bạn gán/)).toBeInTheDocument();
    expect(screen.queryByText(/100%/)).not.toBeInTheDocument();
  });

  it("selects everything in the filter, including pages that are not loaded", async () => {
    const all = [1, 2, 3, 4].map((i) => sug(i, `Sach ${i}`));
    const suggestions = vi.fn(async (f: { offset?: number; limit?: number }) => ({ ...page(all, 4), items: all.slice(f.offset ?? 0, (f.offset ?? 0) + (f.limit ?? 100)).slice(0, f.limit === 500 ? 2 : 1) }));
    const suggestionIds = vi.fn(async () => all.map((s) => ({ fileId: s.fileId, topicId: s.topicId })));
    const { user } = await open({ suggestions, suggestionIds }, "Sach 1");
    await user.click(screen.getByRole("button", { name: "Chọn tất cả 4 file trong bộ lọc" }));
    expect(await screen.findByText("Đã chọn 4 file")).toBeInTheDocument();
    expect(suggestionIds).toHaveBeenCalledTimes(1);
  });

  it("drops the ticks when the filter changes, so nothing hidden can be assigned", async () => {
    const { user } = await open();
    await user.click(screen.getByRole("checkbox", { name: "Chọn Clean Code.pdf" }));
    expect(screen.getByText("Đã chọn 1 file")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Cần xem (1)" }));
    expect(await screen.findByText("Đã chọn 0 file")).toBeInTheDocument();
  });

  it("ignores a select-all answer that belongs to the filter before", async () => {
    let answer!: (v: { fileId: number; topicId: number | null }[]) => void;
    const suggestionIds = vi.fn(() => new Promise<{ fileId: number; topicId: number | null }[]>((r) => (answer = r)));
    const { user } = await open({ suggestionIds });
    await user.click(screen.getByRole("button", { name: /^Chọn tất cả 3 file/ }));
    await user.click(screen.getByLabelText("Chỉ PDF scan"));
    await act(async () => answer([{ fileId: 1, topicId: 1 }]));
    expect(screen.getByText("Đã chọn 0 file")).toBeInTheDocument();
  });
  it("keeps filter and management controls for a user-created parent topic with children", async () => {
    const tree: TopicDto[] = [
      { id: 1, name: "Cha", parentId: null, keywords: [], position: 0 },
      { id: 2, name: "Con", parentId: 1, keywords: [], position: 0 },
    ];
    const api = makeApi({ topics: async () => tree, suggestions: async () => page() });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Phân loại" }));
    await screen.findAllByText("Clean Code");
    expect(await screen.findByRole("button", { name: "Cha (1)" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Con (1)" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Đổi tên Cha" })).toBeInTheDocument();
    const select = screen.getByLabelText("Gán vào chủ đề");
    expect(select.querySelector('optgroup[label="Cha"] option[value="1"]')).not.toBeNull();
    expect(select.querySelector('optgroup[label="Cha"] option[value="2"]')).not.toBeNull();
  });

  it("renders the story genre parent as a group label and its children as filters", async () => {
    const tree: TopicDto[] = [
      { id: 1, name: "Văn học", parentId: null, keywords: [], position: 0 },
      { id: 2, name: "Thể loại truyện", parentId: null, keywords: [], position: 1 },
      { id: 3, name: "Tiên hiệp", parentId: 2, keywords: [], position: 0 },
      { id: 4, name: "Huyền huyễn", parentId: 2, keywords: [], position: 1 },
    ];
    const api = makeApi({
      topics: async () => tree,
      suggestions: async () => ({ ...page([sug(1, "Truyện", { topicId: 3, tagIds: [4] })], 1), topicCounts: { "3": 1, "4": 1 } }),
    });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Phân loại" }));
    await screen.findAllByText("Truyện");
    expect(screen.getByText("Thể loại truyện")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /Thể loại truyện \(/ })).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Tiên hiệp (1)" })).toBeInTheDocument();
    const select = screen.getByLabelText("Gán vào chủ đề");
    expect(select.querySelector('optgroup[label="Thể loại truyện"] option[value="3"]')).not.toBeNull();
    expect(within(select).queryByRole("option", { name: "Thể loại truyện" })).not.toBeInTheDocument();
  });

  it("shows secondary tag badges and adds or removes tags through the API", async () => {
    const tagFiles = vi.fn(async (r: { fileIds: number[]; topicId: number; add: boolean }) => ({ updated: r.fileIds.length }));
    const items = [sug(1, "Clean Code", { assigned: true, level: "assigned", confidence: 1, topicId: 1, tagIds: [2] })];
    const { user } = await open({ tagFiles, suggestions: async () => page(items, 1) });
    await user.click(screen.getByRole("button", { name: "Bỏ thẻ Văn học" }));
    expect(tagFiles).toHaveBeenCalledWith({ fileIds: [1], topicId: 2, add: false });
    expect(await screen.findByText("Đã cập nhật 1 thẻ thể loại.")).toBeInTheDocument();
    await user.click(screen.getByRole("checkbox", { name: "Chọn Clean Code.pdf" }));
    await user.selectOptions(screen.getByLabelText("Gắn thẻ thể loại"), "Văn học");
    await user.click(screen.getByRole("button", { name: "Gắn thẻ" }));
    expect(tagFiles).toHaveBeenCalledWith({ fileIds: [1], topicId: 2, add: true });
  });

  it("opens a file or reveals its folder from a suggestion row", async () => {
    const { api, user } = await open();
    const path = "D:\\Sach\\Clean Code.pdf";
    await user.click(screen.getByRole("button", { name: `Mở file: ${path}` }));
    await waitFor(() => expect(api.calls.openFile).toEqual([[path]]));
    await user.click(screen.getByRole("button", { name: `Mở thư mục: ${path}` }));
    await waitFor(() => expect(api.calls.reveal).toEqual([[path]]));
  });

  it("shows the error banner when opening a file fails", async () => {
    const { user } = await open({
      openFile: async () => Promise.reject({ code: "open_failed", message: "Không mở được file." }),
    });
    await user.click(screen.getByRole("button", { name: "Mở file: D:\\Sach\\Clean Code.pdf" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Không mở được file.");
  });

  it("excludes a file or folder from classification and restores it", async () => {
    let exclusions: { id: number; path: string; kind: "file" | "folder"; createdAt: string }[] = [];
    const excludeFile = vi.fn(async () => {
      exclusions = [{ id: 9, path: "D:\\Sach\\Clean Code.pdf", kind: "file", createdAt: "1" }];
      return { id: 9, path: "D:\\Sach\\Clean Code.pdf", kind: "file" as const, added: true, hiddenFiles: 1 };
    });
    const excludeFolder = vi.fn(async () => ({ id: 10, path: "D:\\Sach", kind: "folder" as const, added: true, hiddenFiles: 1 }));
    const restore = vi.fn(async () => {
      exclusions = [];
    });
    const { user } = await open({
      excludeFile,
      excludeFolder,
      restoreClassificationExclusion: restore,
      classificationExclusions: async () => exclusions,
    });
    await user.click(screen.getAllByRole("button", { name: "Bỏ khỏi phân loại" })[0]!);
    expect(excludeFile).toHaveBeenCalledWith(1);
    expect(await screen.findByText("Đã ẩn 1 file khỏi Phân loại.")).toBeInTheDocument();
    expect(await screen.findByText("Mục đã loại khỏi Phân loại (1)")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Khôi phục" }));
    expect(restore).toHaveBeenCalledWith(9);
    expect(await screen.findByText("Đã khôi phục mục vào Phân loại.")).toBeInTheDocument();

    await user.click(screen.getAllByRole("button", { name: "Bỏ thư mục" })[0]!);
    const dialog = await screen.findByRole("dialog");
    expect(dialog).toHaveTextContent("Bỏ cả thư mục");
    await user.click(within(dialog).getByRole("button", { name: "Hủy" }));
    expect(excludeFolder).not.toHaveBeenCalled();
    await user.click(screen.getAllByRole("button", { name: "Bỏ thư mục" })[0]!);
    await user.click(within(await screen.findByRole("dialog")).getByRole("button", { name: "Bỏ thư mục" }));
    expect(excludeFolder).toHaveBeenCalledWith(1);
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
    // the destination is shown below the chosen folder, the source as its folder only
    const row = screen.getByTitle("E:\\Kho\\Lập trình\\Clean Code.pdf").closest("tr") as HTMLElement;
    expect(row).toHaveTextContent("Clean Code.pdf");
    expect(row).toHaveTextContent("D:\\Sach");
    expect(row).toHaveTextContent("Lập trình");
    expect(screen.getByText(/Đường dẫn dài quá 259 ký tự/)).toBeInTheDocument();
    expect(applyMove).not.toHaveBeenCalled();
  });

  it("leaves an unticked row where it is", async () => {
    const applyMove = vi.fn(async () => ({ batchId: 5, done: 0, skipped: 0, failed: 0, blocked: 1, cancelled: false }));
    const { user } = await toPreview({ applyMove });
    await user.click(screen.getByRole("checkbox", { name: "Di chuyển Clean Code.pdf" }));
    expect(screen.getByRole("button", { name: "Áp dụng di chuyển" })).toBeDisabled();
    await user.click(screen.getByRole("checkbox", { name: "Di chuyển Clean Code.pdf" }));
    await user.click(screen.getByRole("button", { name: "Áp dụng di chuyển" }));
    await user.click(screen.getByRole("button", { name: "Xác nhận di chuyển" }));
    expect(applyMove).toHaveBeenCalledWith("E:\\Kho", [{ fileId: 1, topicId: 1 }, { fileId: 2, topicId: 2 }]);
  });

  it("sends only the ticked files", async () => {
    const applyMove = vi.fn(async () => ({ batchId: 5, done: 1, skipped: 0, failed: 0, blocked: 0, cancelled: false }));
    const two = { ...plan, ops: [plan.ops[0]!, { ...plan.ops[0]!, fileId: 2, from: "D:\\Sach\\Mắt biếc.pdf", to: "E:\\Kho\\Văn\\Mắt biếc.pdf" }], plannedCount: 2, blockedCount: 0 };
    const { user } = await toPreview({ applyMove, previewMove: async () => two });
    await user.click(screen.getByRole("checkbox", { name: "Di chuyển Clean Code.pdf" }));
    await user.click(screen.getByRole("button", { name: "Áp dụng di chuyển" }));
    expect(screen.getByRole("dialog")).toHaveTextContent("Di chuyển thật 1 file?");
    await user.click(screen.getByRole("button", { name: "Xác nhận di chuyển" }));
    expect(applyMove).toHaveBeenCalledWith("E:\\Kho", [{ fileId: 2, topicId: 2 }]);
  });

  it("can show only the blocked rows", async () => {
    const { user } = await toPreview();
    await user.click(screen.getByRole("checkbox", { name: "Chỉ hiện dòng bị chặn" }));
    expect(screen.queryByTitle("E:\\Kho\\Lập trình\\Clean Code.pdf")).not.toBeInTheDocument();
    expect(screen.getByText(/Đường dẫn dài quá 259 ký tự/)).toBeInTheDocument();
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
