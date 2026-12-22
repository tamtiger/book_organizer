import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { App } from "../src/App";
import type { Api } from "../src/api";
import type { RenamePlanDto, RenameRow, SuggestionDto } from "./rename-types";
import type { RenameRequestDto } from "../src/types";
import { makeApi } from "./fakes";

const file = (id: number, name: string): SuggestionDto => ({
  fileId: id,
  path: `D:\\Sach\\${name}`,
  title: name,
  author: null,
  year: null,
  isScan: false,
  isNew: false,
  topicId: null,
  tagIds: [],
  confidence: 0,
  level: "low",
  assigned: false, source: null,
  reasons: [],
});

const FILES = [file(1, "a_b.pdf"), file(2, "c_d.pdf"), file(3, "e.pdf")];

const row = (id: number, o: string, n: string, over: Partial<RenameRow> = {}): RenameRow => ({
  fileId: id,
  path: `D:\\Sach\\${o}`,
  oldName: o,
  newName: n,
  status: "changed",
  reason: null,
  suffixed: false,
  truncated: false,
  doubt: null,
  ...over,
});

function plan(rows: RenameRow[]): RenamePlanDto {
  const n = (s: string) => rows.filter((r) => r.status === s).length;
  return {
    rows,
    changedCount: n("changed"),
    unchangedCount: n("unchanged"),
    missingCount: n("missing_data"),
    blockedCount: n("blocked"),
    suffixedCount: rows.filter((r) => r.suffixed).length,
  };
}

// The preview is debounced by 300 ms. `fake()` installs fake timers just before an edit that starts
// the debounce, `debounce()` moves the clock past it and goes back to real timers (findBy and
// waitFor need them), so the tests never sleep for the real 300 ms.
const fake = () => vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
const debounce = async () => {
  await act(async () => void (await vi.advanceTimersByTimeAsync(300)));
  vi.useRealTimers();
};
afterEach(() => {
  vi.useRealTimers();
});

async function open(over: Partial<Api> = {}, first = "D:\\Sach\\a_b.pdf") {
  const api = makeApi({
    suggestions: async () => ({ total: 3, counts: { high: 0, medium: 0, low: 3, assigned: 0 }, topicCounts: {}, newCount: 0, items: FILES }),
    ...over,
  });
  const user = userEvent.setup({ delay: null });
  render(<App api={api} />);
  await user.click(screen.getByRole("button", { name: "Đổi tên" }));
  await screen.findByText(first);
  return { api, user };
}

describe("Đổi tên hàng loạt", () => {
  it("searches by path through the API and selects files", async () => {
    const suggestions = vi.fn(async () => ({ total: 3, counts: { high: 0, medium: 0, low: 3, assigned: 0 }, topicCounts: {}, newCount: 0, items: FILES }));
    const { user } = await open({ suggestions });
    await user.type(screen.getByLabelText("Tìm theo đường dẫn hoặc tên"), "pdf");
    await waitFor(() => expect(suggestions).toHaveBeenLastCalledWith(expect.objectContaining({ query: "pdf" })));
    await user.click(screen.getByRole("checkbox", { name: "Chọn D:\\Sach\\a_b.pdf" }));
    expect(screen.getByText("Đã chọn 1 file")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Chọn tất cả 3 file" }));
    expect(await screen.findByText("Đã chọn 3 file")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Bỏ chọn" }));
    expect(screen.getByText("Đã chọn 0 file")).toBeInTheDocument();
  });

  it("selects all pages of the filter, not only the loaded ones", async () => {
    const all = [1, 2, 3, 4].map((i) => file(i, `f${i}.pdf`));
    const suggestions = vi.fn(async (f: { offset?: number; limit?: number }) => ({
      total: 4,
      counts: { high: 0, medium: 0, low: 4, assigned: 0 },
      topicCounts: {}, newCount: 0,
      items: all.slice(f.offset ?? 0).slice(0, f.limit === 500 ? 2 : 1),
    }));
    const suggestionIds = vi.fn(async () => all.map((s) => ({ fileId: s.fileId, topicId: null })));
    const { user } = await open({ suggestions, suggestionIds }, "D:\\Sach\\f1.pdf");
    await user.click(await screen.findByRole("button", { name: "Chọn tất cả 4 file" }));
    expect(await screen.findByText("Đã chọn 4 file")).toBeInTheDocument();
  });

  it("builds rules, previews live and shows every status", async () => {
    const renamePreview = vi.fn(async () =>
      plan([
        row(1, "a_b.pdf", "A B.pdf"),
        row(2, "c_d.pdf", "c_d.pdf", { status: "unchanged" }),
        row(3, "e.pdf", "e.pdf", { status: "missing_data", reason: "title" }),
        row(4, "x.pdf", "x.pdf", { status: "blocked", reason: "path_too_long" }),
        row(5, "same.pdf", "same (2).pdf", { suffixed: true }),
      ]),
    );
    const { user } = await open({ renamePreview });
    expect(renamePreview).not.toHaveBeenCalled();
    await user.click(screen.getByRole("checkbox", { name: "Chọn D:\\Sach\\a_b.pdf" }));
    fake();
    fireEvent.click(screen.getByRole("button", { name: "Mẫu chuẩn: Tên sách - Tác giả (năm)" }));
    expect(renamePreview).not.toHaveBeenCalled(); // still inside the debounce window
    await debounce();
    expect(await screen.findByText("A B.pdf")).toBeInTheDocument();
    expect(renamePreview).toHaveBeenLastCalledWith({ fileIds: [1], rules: [{ type: "template", pattern: "{title}[ - {author}][ ({year})]" }] });
    expect(screen.getByText("2 sẽ đổi tên; 1 không đổi; 1 thiếu dữ liệu; 1 bị chặn; 1 thêm hậu tố vì trùng.")).toBeInTheDocument();
    expect(screen.getByText(/Thiếu dữ liệu \(thiếu: title\)/)).toBeInTheDocument();
    expect(screen.getByText(/Bị chặn \(Đường dẫn dài quá 259 ký tự\)/)).toBeInTheDocument();
    expect(screen.getByText(/Đổi tên \(thêm hậu tố vì trùng\)/)).toBeInTheDocument();
  });

  it("adds, reorders and removes rules", async () => {
    const renamePreview = vi.fn(async (_r: RenameRequestDto) => plan([]));
    const { user } = await open({ renamePreview });
    await user.click(screen.getByRole("checkbox", { name: "Chọn D:\\Sach\\a_b.pdf" }));
    fake();
    fireEvent.click(screen.getByRole("button", { name: "+ Làm sạch" }));
    fireEvent.click(screen.getByRole("button", { name: "+ Hoa/thường" }));
    fireEvent.click(screen.getByRole("button", { name: "+ Đánh số" }));
    await debounce();
    expect(renamePreview).toHaveBeenCalledTimes(1); // one call for the three quick edits
    fake();
    fireEvent.click(screen.getByRole("button", { name: "Lên 3" }));
    await debounce();
    await waitFor(() => {
      const last = renamePreview.mock.calls.at(-1)?.[0] as unknown as { rules: { type: string }[] };
      expect(last.rules.map((r) => r.type)).toEqual(["cleanup", "numbering", "case"]);
    });
    fake();
    fireEvent.click(screen.getByRole("button", { name: "Xóa quy tắc 1" }));
    await debounce();
    await waitFor(() => {
      const last = renamePreview.mock.calls.at(-1)?.[0] as unknown as { rules: { type: string }[] };
      expect(last.rules.map((r) => r.type)).toEqual(["numbering", "case"]);
    });
  });

  it("edits find/replace with regex and case options", async () => {
    const renamePreview = vi.fn(async (_r: RenameRequestDto) => plan([]));
    const { user } = await open({ renamePreview });
    await user.click(screen.getByRole("checkbox", { name: "Chọn D:\\Sach\\a_b.pdf" }));
    fake();
    fireEvent.click(screen.getByRole("button", { name: "+ Tìm và thay" }));
    fireEvent.change(screen.getByLabelText("Tìm"), { target: { value: "a+" } });
    fireEvent.change(screen.getByLabelText("Thay bằng"), { target: { value: "x" } });
    fireEvent.click(screen.getByLabelText("Biểu thức chính quy"));
    fireEvent.click(screen.getByLabelText("Phân biệt hoa thường"));
    await debounce();
    await waitFor(() => {
      const last = renamePreview.mock.calls.at(-1)?.[0] as unknown as { rules: unknown[] };
      expect(last.rules).toEqual([{ type: "find_replace", find: "a+", replace: "x", regex: true, case_sensitive: true }]);
    });
  });

  it("shows a backend rule error in Vietnamese and no table", async () => {
    const renamePreview = vi.fn(async () => {
      throw { code: "bad_rule", message: "Quy tắc 1: Trường “{nope}” không tồn tại." };
    });
    const { user } = await open({ renamePreview });
    await user.click(screen.getByRole("checkbox", { name: "Chọn D:\\Sach\\a_b.pdf" }));
    fake();
    fireEvent.click(screen.getByRole("button", { name: "+ Mẫu từ metadata" }));
    await debounce();
    expect(await screen.findByText(/Quy tắc 1: Trường “\{nope\}” không tồn tại/)).toBeInTheDocument();
    expect(screen.queryByRole("table")).not.toBeInTheDocument();
  });

  async function toPreview(over: Partial<Api> = {}) {
    const ctx = await open({
      renamePreview: async () => plan([row(1, "a_b.pdf", "A B.pdf"), row(2, "c_d.pdf", "C D.pdf"), row(3, "e.pdf", "e.pdf", { status: "unchanged" })]),
      ...over,
    });
    await ctx.user.click(screen.getByRole("checkbox", { name: "Chọn D:\\Sach\\a_b.pdf" }));
    fake();
    fireEvent.click(screen.getByRole("button", { name: "+ Hoa/thường" }));
    await debounce();
    await screen.findByText("A B.pdf");
    return ctx;
  }

  it("applies only after confirmation and only the rows that are ticked", async () => {
    const applyRename = vi.fn(async () => ({ batchId: 9, done: 1, skipped: 0, failed: 0, blocked: 0, cancelled: false }));
    const undo = vi.fn(async (id: number) => ({ batchId: id, restored: 1, skipped: 0 }));
    const { user } = await toPreview({ applyRename, undo });
    await user.click(screen.getByRole("checkbox", { name: "Dùng c_d.pdf" }));
    await user.click(screen.getByRole("button", { name: "Áp dụng đổi tên" }));
    expect(applyRename).not.toHaveBeenCalled();
    expect(screen.getByRole("dialog")).toHaveTextContent("Đổi tên thật 1 file?");
    await user.click(screen.getByRole("button", { name: "Hủy" }));
    expect(applyRename).not.toHaveBeenCalled();
    await user.click(screen.getByRole("button", { name: "Áp dụng đổi tên" }));
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Xác nhận đổi tên" }));
    expect(applyRename).toHaveBeenCalledWith({ fileIds: [1, 2, 3], rules: [{ type: "case", mode: "title" }], excludeIds: [2] });
    expect(await screen.findByText("Đã đổi tên 1, bỏ qua 0, lỗi 0, bị chặn 0.")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Hoàn tác lô này" }));
    expect(undo).toHaveBeenCalledWith(9);
    expect(await screen.findByText("Đã trả tên cũ cho 1 file, bỏ qua 0.")).toBeInTheDocument();
  });

  it("leaves doubtful names unticked, shows why, and can list only those", async () => {
    const applyRename = vi.fn(async () => ({ batchId: 9, done: 1, skipped: 0, failed: 0, blocked: 0, cancelled: false }));
    const renamePreview = async () =>
      plan([
        row(1, "a_b.pdf", "A B.pdf"),
        row(2, "c_d.pdf", "New Microsoft Excel Worksheet.pdf", { doubt: "junk_title" }),
        row(3, "e.pdf", "Khác hẳn.pdf", { doubt: "unrelated" }),
      ]);
    const { user } = await open({ renamePreview, applyRename });
    await user.click(screen.getByRole("button", { name: "Chọn tất cả 3 file" }));
    fake();
    fireEvent.click(screen.getByRole("button", { name: "+ Hoa/thường" }));
    await debounce();
    expect(await screen.findByRole("checkbox", { name: "Dùng a_b.pdf" })).toBeChecked();
    expect(screen.getByRole("checkbox", { name: "Dùng c_d.pdf" })).not.toBeChecked();
    expect(screen.getByRole("checkbox", { name: "Dùng e.pdf" })).not.toBeChecked();
    expect(screen.getByText(/2 dòng cần xem lại/)).toBeInTheDocument();
    expect(screen.getByText(/tiêu đề do phần mềm để lại/)).toBeInTheDocument();
    expect(screen.getByText(/khác xa tên đang có/)).toBeInTheDocument();
    await user.click(screen.getByRole("checkbox", { name: "Chỉ hiện dòng cần xem lại" }));
    expect(screen.queryByRole("checkbox", { name: "Dùng a_b.pdf" })).not.toBeInTheDocument();
    // the user may still take one of them
    await user.click(screen.getByRole("checkbox", { name: "Dùng e.pdf" }));
    await user.click(screen.getByRole("button", { name: "Áp dụng đổi tên" }));
    await user.click(screen.getByRole("button", { name: "Xác nhận đổi tên" }));
    expect(applyRename).toHaveBeenCalledWith(expect.objectContaining({ excludeIds: [2] }));
  });

  it("re-previews after the backend says the plan changed, so the user can apply the new plan", async () => {
    let calls = 0;
    const renamePreview = vi.fn(async () => {
      calls += 1;
      return calls === 1 ? plan([row(1, "a_b.pdf", "A B.pdf")]) : plan([row(1, "a_b.pdf", "A B (2).pdf", { suffixed: true })]);
    });
    const applyRename = vi.fn(async () => {
      throw { code: "rename_plan_changed", message: "Dữ liệu đã thay đổi kể từ lúc xem trước. Hãy xem trước lại rồi áp dụng." };
    });
    const { user } = await open({ renamePreview, applyRename });
    await user.click(screen.getByRole("checkbox", { name: "Chọn D:\\Sach\\a_b.pdf" }));
    fake();
    fireEvent.click(screen.getByRole("button", { name: "+ Hoa/thường" }));
    await debounce();
    await screen.findByText("A B.pdf");
    await user.click(screen.getByRole("button", { name: "Áp dụng đổi tên" }));
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Xác nhận đổi tên" }));
    expect(await screen.findByText("A B (2).pdf")).toBeInTheDocument();
    expect(renamePreview).toHaveBeenCalledTimes(2);
  });

  it("cannot apply when every row is unticked or nothing changes", async () => {
    const { user } = await toPreview();
    await user.click(screen.getByRole("checkbox", { name: "Dùng a_b.pdf" }));
    await user.click(screen.getByRole("checkbox", { name: "Dùng c_d.pdf" }));
    expect(screen.getByRole("button", { name: "Áp dụng đổi tên" })).toBeDisabled();
    expect(screen.getByRole("checkbox", { name: "Dùng e.pdf" })).toBeDisabled();
  });

  it("saves, loads and deletes rule sets", async () => {
    const saved = { id: 4, name: "Chuẩn", rules: [{ type: "case", mode: "upper" }] } as const;
    const saveRuleset = vi.fn(async (name: string, rules: unknown[]) => ({ id: 5, name, rules: rules as never }));
    const deleteRuleset = vi.fn(async () => {});
    const renamePreview = vi.fn(async (_r: RenameRequestDto) => plan([]));
    const { user } = await open({ rulesets: async () => [saved as never], saveRuleset, deleteRuleset, renamePreview });
    await screen.findByText("Chuẩn");
    await user.click(screen.getByRole("checkbox", { name: "Chọn D:\\Sach\\a_b.pdf" }));
    fake();
    fireEvent.click(screen.getByRole("button", { name: "Nạp Chuẩn" }));
    await debounce();
    await waitFor(() => expect(renamePreview).toHaveBeenLastCalledWith({ fileIds: [1], rules: [{ type: "case", mode: "upper" }] }));
    // empty name is refused in Vietnamese without calling the backend
    await user.click(screen.getByRole("button", { name: "Lưu bộ quy tắc" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Hãy nhập tên cho bộ quy tắc.");
    expect(saveRuleset).not.toHaveBeenCalled();
    await user.type(screen.getByLabelText("Tên bộ quy tắc"), "Mới");
    await user.click(screen.getByRole("button", { name: "Lưu bộ quy tắc" }));
    expect(saveRuleset).toHaveBeenCalledWith("Mới", [{ type: "case", mode: "upper" }]);
    await user.click(screen.getByRole("button", { name: "Xóa bộ Chuẩn" }));
    const dialog = screen.getByRole("dialog");
    expect(dialog).toHaveTextContent("Chuẩn");
    await user.click(within(dialog).getByRole("button", { name: "Hủy" }));
    expect(deleteRuleset).not.toHaveBeenCalled();
    await user.click(screen.getByRole("button", { name: "Xóa bộ Chuẩn" }));
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Xóa bộ" }));
    await waitFor(() => expect(deleteRuleset).toHaveBeenCalledWith(4));
  });
});

describe("Xem trước cũ không quay lại", () => {
  it("drops an answer that arrives after the selection was cleared", async () => {
    let release: (p: RenamePlanDto) => void = () => {};
    const renamePreview = vi.fn(() => new Promise<RenamePlanDto>((res) => (release = res)));
    const { user } = await open({ renamePreview });
    await user.click(screen.getByRole("checkbox", { name: "Chọn D:\\Sach\\a_b.pdf" }));
    fake();
    fireEvent.click(screen.getByRole("button", { name: "+ Hoa/thường" }));
    await debounce();
    expect(renamePreview).toHaveBeenCalled();
    await user.click(screen.getByRole("button", { name: "Bỏ chọn" }));
    release(plan([row(1, "a_b.pdf", "A B.pdf")]));
    await waitFor(() => expect(screen.queryByText("Đang xem trước…")).not.toBeInTheDocument());
    expect(screen.queryByText("A B.pdf")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Áp dụng đổi tên" })).not.toBeInTheDocument();
  });
});
