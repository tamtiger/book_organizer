import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { App } from "../src/App";
import { DEFAULT_SETTINGS, SIMILAR, makeApi } from "./fakes";

async function openSimilar(api = makeApi()) {
  const user = userEvent.setup();
  render(<App api={api} />);
  await user.click(screen.getByRole("button", { name: "Trùng lặp" }));
  await user.click(screen.getByRole("button", { name: "Nghi trùng" }));
  await screen.findByRole("heading", { name: /Nghi trùng/ });
  return { user, api };
}

describe("Nghi trùng", () => {
  it("lists groups with kind, reason and side-by-side cards", async () => {
    await openSimilar();
    const groups = await screen.findAllByRole("listitem", { name: "" }).catch(() => []);
    expect(groups).toBeDefined();
    expect(await screen.findByText("Khác định dạng", { selector: "strong" })).toBeInTheDocument();
    expect(screen.getByText("Tên gần giống", { selector: "strong" })).toBeInTheDocument();
    expect(screen.getByText(/Cùng tên, khác định dạng \(EPUB, PDF\)/)).toBeInTheDocument();
    expect(screen.getByText("Mặc định giữ cả hai")).toBeInTheDocument();
    // cards show name, format, size
    expect(screen.getAllByText("EPUB").length).toBeGreaterThan(0);
    expect(screen.getByText("1 MB")).toBeInTheDocument();
    expect(screen.getByText("Dune.epub")).toBeInTheDocument();
    // keep suggestion appears once per group, with its reason as a tooltip
    const badges = screen.getAllByText("Gợi ý giữ");
    expect(badges).toHaveLength(SIMILAR.length);
    expect(badges[0]).toHaveAttribute("title", "giữ bản có định dạng ưu tiên (EPUB)");
  });

  it("has no delete, move or apply action", async () => {
    await openSimilar();
    const text = document.body.textContent ?? "";
    expect(text).not.toMatch(/Xóa|Áp dụng|Chuyển vào Thùng rác|Bỏ bản này/);
    const buttons = screen.getAllByRole("button").map((b) => b.textContent);
    expect(buttons.some((t) => /Mở thư mục/.test(t ?? ""))).toBe(true);
    expect(buttons.some((t) => /Không phải trùng/.test(t ?? ""))).toBe(true);
  });

  it("filters by kind", async () => {
    const { user } = await openSimilar();
    await user.click(screen.getByRole("button", { name: "Tên gần giống" }));
    expect(screen.queryByText("Mặc định giữ cả hai")).not.toBeInTheDocument();
    expect(screen.getByText("Atlas.pdf")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Tất cả" }));
    expect(screen.getByText("Dune.epub")).toBeInTheDocument();
  });

  it("dismisses a group through the backend and removes it", async () => {
    const { user, api } = await openSimilar();
    const card = screen.getByText("Atlas.pdf").closest("li.group") as HTMLElement;
    await user.click(within(card).getByRole("button", { name: "Không phải trùng" }));
    await waitFor(() => expect(api.calls.dismissSimilar).toEqual([["s:nm"]]));
    expect(screen.queryByText("Atlas.pdf")).not.toBeInTheDocument();
    expect(screen.getByText("Dune.epub")).toBeInTheDocument();
  });

  it("opens the folder of one file", async () => {
    const { user, api } = await openSimilar();
    await user.click(screen.getByRole("button", { name: "Mở thư mục: Dune.epub" }));
    expect(api.calls.reveal).toEqual([["D:\\Sach\\Dune.epub"]]);
  });

  it("shows a warning when blocks were skipped, and an empty state otherwise", async () => {
    await openSimilar(makeApi({ similarGroups: async () => ({ groups: [], dismissed: [], comparisons: 0, skippedBlocks: 2, skippedFiles: 900 }) }));
    expect(screen.getByText(/2 nhóm tên quá phổ biến.*900 file/)).toBeInTheDocument();
    expect(screen.getByText("Không có nhóm nghi trùng nào cần xem.")).toBeInTheDocument();
  });

  it("keeps the list when the screen is reopened and reloads it when opened after saved settings", async () => {
    const api = makeApi();
    const { user } = await openSimilar(api);
    await user.click(screen.getByRole("button", { name: "Lịch sử" }));
    await user.click(screen.getByRole("button", { name: "Trùng lặp" }));
    await user.click(screen.getByRole("button", { name: "Nghi trùng" }));
    expect(api.calls.similarGroups?.length).toBe(1);
    await user.click(screen.getByRole("button", { name: "Cài đặt" }));
    await user.click(await screen.findByRole("button", { name: "Lưu" }));
    await screen.findByText("Đã lưu");
    // hidden now: no request until the screen is opened again
    expect(api.calls.similarGroups?.length).toBe(1);
    await user.click(screen.getByRole("button", { name: "Trùng lặp" }));
    await user.click(screen.getByRole("button", { name: "Nghi trùng" }));
    await waitFor(() => expect(api.calls.similarGroups?.length).toBe(2));
    expect(DEFAULT_SETTINGS.maxBlock).toBe(300);
  });
});

describe("Nghi trùng: phân trang và nhóm đã bỏ qua", () => {
  const many = Array.from({ length: 45 }, (_, i) => ({ ...SIMILAR[1]!, id: `s:${i}` }));
  const report = (dismissed: typeof many) => async () => ({ groups: many.filter((g) => !dismissed.includes(g)), dismissed, comparisons: 0, skippedBlocks: 0, skippedFiles: 0 });

  it("shows 20 groups a page", async () => {
    const { user } = await openSimilar(makeApi({ similarGroups: report([]) }));
    await screen.findByText("Trang 1/3 (45 dòng)");
    expect(screen.getAllByRole("button", { name: "Không phải trùng" })).toHaveLength(20);
    await user.click(screen.getByRole("button", { name: "Trang sau" }));
    expect(screen.getByText("Trang 2/3 (45 dòng)")).toBeInTheDocument();
  });

  it("lists dismissed groups in their own view and can restore one", async () => {
    const dismissed = [many[0]!];
    const restored: string[] = [];
    const api = makeApi({
      similarGroups: async () => report(restored.length ? [] : dismissed)(),
      restoreSimilar: async (id) => void restored.push(id),
    });
    const { user } = await openSimilar(api);
    await user.click(await screen.findByRole("button", { name: "Đã bỏ qua (1)" }));
    await user.click(screen.getByRole("button", { name: "Khôi phục nhóm" }));
    expect(restored).toEqual(["s:0"]);
    await waitFor(() => expect(screen.queryByRole("button", { name: "Đã bỏ qua (1)" })).not.toBeInTheDocument());
  });
});
