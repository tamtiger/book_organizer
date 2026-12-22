import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { App } from "../src/App";
import type { Api } from "../src/api";
import type { SuggestionDto, SuggestionFilterDto } from "../src/types";
import { DEFAULT_SETTINGS, makeApi } from "./fakes";

const item = (id: number, name: string, isNew: boolean): SuggestionDto => ({
  fileId: id,
  path: `D:\\Sach\\${name}.pdf`,
  title: name,
  author: null,
  year: null,
  isScan: false,
  isNew,
  topicId: null,
  tagIds: [],
  confidence: 0,
  level: "low",
  assigned: false, source: null,
  reasons: [],
});

const ALL = [item(1, "Cu", false), item(2, "Moi", true)];

function page(f: SuggestionFilterDto, newCount = 1) {
  const items = f.onlyNew ? ALL.filter((i) => i.isNew) : ALL;
  return { total: items.length, counts: { high: 0, medium: 0, low: items.length, assigned: 0 }, topicCounts: {}, newCount, items };
}

async function organize(over: Partial<Api> = {}) {
  const api = makeApi({ suggestions: async (f) => page(f), ...over });
  const user = userEvent.setup();
  render(<App api={api} />);
  await user.click(screen.getByRole("button", { name: "Phân loại" }));
  await screen.findByText("Moi");
  return { api, user };
}

describe("Sách mới", () => {
  it("badges new books, filters to them and clears the list", async () => {
    const suggestions = vi.fn(async (f: SuggestionFilterDto) => page(f));
    const markNewReviewed = vi.fn(async () => {});
    const { user } = await organize({ suggestions, markNewReviewed });
    expect(screen.getAllByText("mới")).toHaveLength(1);
    await user.click(screen.getByRole("checkbox", { name: /Sách mới \(1\)/ }));
    await waitFor(() => expect(suggestions).toHaveBeenLastCalledWith(expect.objectContaining({ onlyNew: true })));
    await waitFor(() => expect(screen.queryByText("Cu")).not.toBeInTheDocument());
    await user.click(screen.getByRole("button", { name: "Đã xem hết sách mới" }));
    expect(markNewReviewed).toHaveBeenCalled();
    expect(await screen.findByText("Đã xóa danh sách sách mới.")).toBeInTheDocument();
    await waitFor(() => expect(suggestions).toHaveBeenLastCalledWith(expect.objectContaining({ onlyNew: false })));
  });

  it("disables clearing when nothing is new", async () => {
    await organize({ suggestions: async (f) => page(f, 0) });
    expect(screen.getByRole("button", { name: "Đã xem hết sách mới" })).toBeDisabled();
  });
});

describe("Xuất CSV", () => {
  it("exports the filtered book list to the chosen file", async () => {
    const exportCsv = vi.fn(async () => ({ rows: 2 }));
    const pickSaveFile = vi.fn(async () => "E:\\ds.csv");
    const { user } = await organize({ exportCsv, pickSaveFile });
    await user.click(screen.getByRole("button", { name: "Xuất danh sách CSV" }));
    expect(pickSaveFile).toHaveBeenCalledWith("danh-sach-sach.csv");
    expect(exportCsv).toHaveBeenCalledWith("books", "E:\\ds.csv", expect.objectContaining({ offset: 0 }), true);
    expect(await screen.findByText("Đã xuất 2 dòng ra file CSV.")).toBeInTheDocument();
  });

  it("does nothing when the save dialog is cancelled and shows backend errors", async () => {
    const exportCsv = vi.fn(async () => ({ rows: 0 }));
    const { user } = await organize({ exportCsv, pickSaveFile: async () => null });
    await user.click(screen.getByRole("button", { name: "Xuất danh sách CSV" }));
    expect(exportCsv).not.toHaveBeenCalled();
  });

  it("surfaces a failed export", async () => {
    const exportCsv = vi.fn(async () => {
      throw { code: "bad_export", message: "File xuất phải có đuôi .csv." };
    });
    const { user } = await organize({ exportCsv });
    await user.click(screen.getByRole("button", { name: "Xuất danh sách CSV" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("File xuất phải có đuôi .csv.");
  });
});

describe("Theo dõi thư mục trong Cài đặt", () => {
  it("edits the watch interval and shows the backend validation message", async () => {
    const saveSettings = vi.fn(async (s: typeof DEFAULT_SETTINGS) => {
      if (s.watchMinutes === 3) throw { code: "bad_settings", message: "Chu kỳ theo dõi phải là 0 (tắt) hoặc từ 5 đến 1440 phút." };
      return s;
    });
    const api = makeApi({ settings: async () => DEFAULT_SETTINGS, saveSettings });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Cài đặt" }));
    const input = await screen.findByLabelText(/Tự quét lại sau mỗi/);
    expect(input).toHaveValue(0);
    await user.clear(input);
    await user.type(input, "3");
    await user.click(screen.getByRole("button", { name: "Lưu" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Chu kỳ theo dõi phải là 0");
    await user.clear(input);
    await user.type(input, "30");
    await user.click(screen.getByRole("button", { name: "Lưu" }));
    await waitFor(() => expect(saveSettings).toHaveBeenLastCalledWith(expect.objectContaining({ watchMinutes: 30 })));
    expect(await screen.findByText("Đã lưu")).toBeInTheDocument();
  });
});

describe("Xuất nhóm trùng", () => {
  it("shows the export only when there are groups and exports them", async () => {
    const group = {
      id: "g1",
      size: 1024,
      members: [
        { id: 1, path: "D:\\a.pdf", size: 1024, mtimeSecs: 1, volumeId: null, ext: "pdf" },
        { id: 2, path: "D:\\b.pdf", size: 1024, mtimeSecs: 1, volumeId: null, ext: "pdf" },
      ],
      keepIndex: 0, nameWarning: false,
      keepReason: "x",
      keepDetails: [],
      reclaimableByVolume: {},
      reclaimableBytes: 1024,
    };
    const exportCsv = vi.fn(async () => ({ rows: 2 }));
    let handlers: Parameters<Api["onScan"]>[0] | null = null;
    const api = makeApi({
      groups: async () => [group],
      exportCsv,
      onScan: async (h) => {
        handlers = h;
        return () => {};
      },
    });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.type(screen.getByPlaceholderText(/Dán đường dẫn/), "D:\\Sach{Enter}");
    await user.click(screen.getByRole("button", { name: "Bắt đầu quét" }));
    await waitFor(() => expect(handlers).not.toBeNull());
    (handlers as unknown as { onFinished: (r: unknown) => void }).onFinished({ status: "completed", filesSeen: 2, errors: 0, reparse: 0, cloudOnly: 0, headTailHashed: 1, fullHashed: 1, metadataRead: 0, scanPdfs: 0, offlineRoots: [], skippedProjectDirs: 0 });
    await user.click(screen.getByRole("button", { name: "Trùng lặp" }));
    await user.click(screen.getByRole("button", { name: "Giống hệt" }));
    await user.click(await screen.findByRole("button", { name: "Xuất nhóm trùng CSV" }));
    expect(exportCsv).toHaveBeenCalledWith("duplicates", "E:\\out.csv", null, true);
    expect(await screen.findByText("Đã xuất 2 dòng ra file CSV.")).toBeInTheDocument();
  });

  it("has no export button when there are no duplicates", async () => {
    const api = makeApi({ groups: async () => [] });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Trùng lặp" }));
    await user.click(screen.getByRole("button", { name: "Giống hệt" }));
    expect(screen.queryByRole("button", { name: "Xuất nhóm trùng CSV" })).not.toBeInTheDocument();
  });
});
