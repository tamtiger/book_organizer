import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { App } from "../src/App";
import type { Api, ScanHandlers } from "../src/api";
import { GroupsScreen } from "../src/screens/GroupsScreen";
import { HistoryScreen } from "../src/screens/HistoryScreen";
import { MovePanel } from "../src/screens/MovePanel";
import { PlanScreen } from "../src/screens/PlanScreen";
import { RenameScreen } from "../src/screens/RenameScreen";
import { S } from "../src/strings";
import type { GroupDto, ScanResultDto, SuggestionDto } from "../src/types";
import { DEFAULT_SETTINGS, makeApi } from "./fakes";

afterEach(() => {
  vi.useRealTimers();
});

// ------------------------------------------------------------------ ac-1: CSS
/** Bodies of every top-level rule whose selector list contains `sel` (media blocks excluded). */
function bodies(source: string, sel: string): string {
  const out: string[] = [];
  const re = /([^{}]+)\{([^{}]*)\}/g;
  for (let m = re.exec(source); m; m = re.exec(source)) {
    const selectors = m[1]!.split(",").map((s) => s.trim().replace(/^[\s\S]*\}\s*/, ""));
    if (selectors.includes(sel)) out.push(m[2]!);
  }
  return out.join(" ");
}
function media(source: string, query: string): string {
  const at = source.indexOf(`@media ${query}`);
  if (at < 0) return "";
  const open = source.indexOf("{", at);
  let depth = 0;
  for (let i = open; i < source.length; i++) {
    if (source[i] === "{") depth++;
    if (source[i] === "}" && --depth === 0) return source.slice(open + 1, i);
  }
  return "";
}

// vitest returns an empty string for a stylesheet imported with ?raw, so the file is read with node:fs (the UI tsconfig has no node types)
// @ts-expect-error node:fs has no type declarations here
const fs = (await import("node:fs")) as { readFileSync: (p: string, enc: string) => string };
const css = fs.readFileSync(`${(import.meta as unknown as { dirname: string }).dirname}/../src/styles.css`, "utf8");

describe("ac-1 bố cục hẹp và focus", () => {
  const narrow = media(css, "(max-width: 900px)");
  it("has a 900px media block that stacks the organize layout in one column", () => {
    expect(narrow).not.toBe("");
    expect(bodies(narrow, ".organize-layout")).toMatch(/flex-direction:\s*column/);
    expect(bodies(narrow, ".organize-layout aside")).toMatch(/flex:\s*0 0 auto|width:\s*100%/);
  });
  it("makes the action bar compact on narrow screens", () => {
    expect(bodies(narrow, ".bar")).toMatch(/position:\s*static/);
  });
  it("lets the filter row wrap", () => {
    expect(bodies(css, ".filters")).toMatch(/flex-wrap:\s*wrap/);
  });
  it("does not stretch chips and buttons inside cards", () => {
    expect(bodies(css, ".compare .card")).toMatch(/align-items:\s*flex-start/);
  });
  it("gives select and checkbox a focus ring", () => {
    const rule = css.split("}").find((r) => r.includes("outline: 3px solid var(--focus-ring)")) ?? "";
    expect(rule).toContain("select:focus-visible");
    expect(rule).toContain('input[type="checkbox"]:focus-visible');
  });
});

// ------------------------------------------------------------------ helpers
const OK_RESULT: ScanResultDto = { status: "completed", filesSeen: 10, errors: 0, reparse: 0, cloudOnly: 0, headTailHashed: 1, fullHashed: 1, metadataRead: 0, scanPdfs: 0, offlineRoots: [], skippedProjectDirs: 0 };

function scanApi(over: Partial<Api> = {}) {
  let handlers: ScanHandlers | null = null;
  const api = makeApi({
    onScan: async (h) => {
      handlers = h;
      return () => {};
    },
    ...over,
  });
  return { api, h: () => handlers! };
}

async function addRoot(user: ReturnType<typeof userEvent.setup>, path: string) {
  await user.type(screen.getByPlaceholderText(/Dán đường dẫn/), `${path}{Enter}`);
}

async function runScan(user: ReturnType<typeof userEvent.setup>, ctl: ReturnType<typeof scanApi>, result: ScanResultDto) {
  await addRoot(user, "D:\\Sach");
  await user.click(screen.getByRole("button", { name: "Bắt đầu quét" }));
  await waitFor(() => expect(ctl.h()).not.toBeNull());
  act(() => ctl.h().onProgress({ phase: "hashing", filesSeen: 10, filesHashed: 4, errors: result.errors, done: 0, total: 0 }));
  act(() => ctl.h().onFinished(result));
}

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
const FILES = [file(1, "a_b.pdf"), file(2, "c_d.pdf")];
const filesApi = (over: Partial<Api> = {}) =>
  makeApi({ suggestions: async () => ({ total: 2, counts: { high: 0, medium: 0, low: 2, assigned: 0 }, topicCounts: {}, newCount: 0, items: FILES }), ...over });

const rrow = (id: number, o: string, n: string) => ({ fileId: id, path: `D:\\Sach\\${o}`, oldName: o, newName: n, status: "changed" as const, reason: null, suffixed: false, truncated: false, doubt: null });
const RPLAN = { rows: [rrow(1, "a_b.pdf", "a b.pdf"), rrow(2, "c_d.pdf", "c d.pdf")], changedCount: 2, unchangedCount: 0, missingCount: 0, blockedCount: 0, suffixedCount: 0 };

async function openRename(over: Partial<Api> = {}) {
  const api = filesApi({ renamePreview: async () => RPLAN, ...over });
  const user = userEvent.setup({ delay: null });
  const onError = vi.fn();
  render(<RenameScreen api={api} onError={onError} active version={0} />);
  await screen.findByText("D:\\Sach\\a_b.pdf");
  await user.click(screen.getByRole("checkbox", { name: "Chọn D:\\Sach\\a_b.pdf" }));
  return { api, user, onError };
}

// ------------------------------------------------------------------ ac-2: lỗi theo màn
describe("ac-2 lỗi gắn với ô và màn", () => {
  it("clears the global banner when the screen changes", async () => {
    const api = makeApi({ scanStart: async () => Promise.reject({ code: "scan_running", message: "Đang có một lần quét chạy." }) });
    const user = userEvent.setup();
    render(<App api={api} />);
    await addRoot(user, "D:\\Sach");
    await user.click(screen.getByRole("button", { name: "Bắt đầu quét" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Đang có một lần quét chạy");
    await user.click(screen.getByRole("button", { name: "Cài đặt" }));
    await waitFor(() => expect(screen.queryByRole("alert")).toBeNull());
  });

  it("topic add: Enter adds, and a refusal shows next to the box (not in the global banner)", async () => {
    const addTopic = vi.fn(async () => Promise.reject({ code: "topic_exists", message: "Đã có chủ đề cùng tên ở cấp này." }));
    const api = makeApi({ topics: async () => [], addTopic });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Phân loại" }));
    const box = await screen.findByLabelText(S.organize.topicName);
    await user.type(box, "Lập trình{Enter}");
    expect(addTopic).toHaveBeenCalledTimes(1);
    const alerts = await screen.findAllByRole("alert");
    expect(alerts).toHaveLength(1);
    expect(box.closest(".field")).toContainElement(alerts[0]!);
    expect(alerts[0]).toHaveTextContent("Đã có chủ đề cùng tên");
    await user.type(box, "x");
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("ruleset name: Enter saves, and an empty name shows next to the box", async () => {
    const { api, user, onError } = await openRename();
    await user.click(screen.getByRole("button", { name: "+ Làm sạch" }));
    const box = screen.getByLabelText(S.rename.setName);
    await user.click(screen.getByRole("button", { name: S.rename.save }));
    const alert = await screen.findByRole("alert");
    expect(box.closest(".field")).toContainElement(alert);
    expect(alert).toHaveTextContent(S.rename.nameRequired);
    expect(onError).not.toHaveBeenCalled();
    await user.type(box, "Bộ A{Enter}");
    await waitFor(() => expect(api.calls.saveRuleset).toHaveLength(1));
  });

  it("settings: an empty number names the box, shows next to Lưu and clears when the user edits", async () => {
    const api = makeApi();
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Cài đặt" }));
    const field = await screen.findByLabelText(/Ngưỡng giống tên/);
    await user.clear(field);
    const save = screen.getByRole("button", { name: "Lưu" });
    await user.click(save);
    const alert = await screen.findByRole("alert");
    expect(alert).toHaveTextContent("Ngưỡng giống tên");
    expect(save.closest("footer")).toContainElement(alert);
    expect(api.calls.saveSettings).toBeUndefined();
    await user.type(field, "0.9");
    expect(screen.queryByRole("alert")).toBeNull();
  });
});

// ------------------------------------------------------------------ ac-3: focus và status
describe("ac-3 focus và vùng status", () => {
  const stateOf = () => document.activeElement;

  it("Di chuyển: after the confirmation the focus is on the result heading and the result is a status", async () => {
    const api = makeApi({
      settings: async () => ({ ...DEFAULT_SETTINGS, destRoot: "E:\\Dich" }),
      previewMove: async () => ({
        ops: [{ fileId: 1, from: "D:\\a.pdf", to: "E:\\Dich\\a.pdf", status: "planned", reason: null, renamed: false, crossVolume: false, size: 10 }],
        plannedCount: 1, blockedCount: 0, renamedCount: 0, crossVolumeCount: 0, totalBytes: 10,
      }),
      applyMove: async () => ({ batchId: 5, done: 1, skipped: 0, failed: 0, blocked: 0, cancelled: false }),
    });
    const user = userEvent.setup();
    render(<MovePanel api={api} items={[{ fileId: 1, topicId: 1 }]} selectedCount={1} onError={vi.fn()} onMoved={vi.fn()} />);
    await user.click(screen.getByRole("button", { name: S.organize.preview }));
    await user.click(await screen.findByRole("button", { name: S.organize.apply }));
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Xác nhận di chuyển" }));
    const heading = await screen.findByRole("heading", { name: S.organize.resultTitle });
    await waitFor(() => expect(stateOf()).toBe(heading));
    expect(screen.getByRole("status")).toHaveTextContent("Đã chuyển 1");
  });

  it("Kế hoạch: focus goes to the result heading after Apply and again after Hoàn tác", async () => {
    const api = makeApi({
      preview: async () => ({ ops: [{ id: 2, path: "D:\\b.pdf", size: 5, groupId: "g", status: "planned", blockReason: null }], plannedCount: 1, blockedCount: 0, reclaimableBytes: 5 }),
      apply: async () => ({ batchId: 7, done: 1, skipped: 0, failed: 0, blocked: 0, cancelled: false }),
      undo: async (id: number) => ({ batchId: id, restored: 1, skipped: 0 }),
    });
    const user = userEvent.setup();
    render(<PlanScreen api={api} selection={{ g: [2] }} active onError={vi.fn()} onApplied={vi.fn()} onApplyFailed={vi.fn()} onUndone={vi.fn()} onGoHistory={vi.fn()} version={0} />);
    const applyBtn = await screen.findByRole("button", { name: S.plan.apply });
    await waitFor(() => expect(applyBtn).toBeEnabled());
    await user.click(applyBtn);
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Xác nhận áp dụng" }));
    const heading = await screen.findByRole("heading", { name: S.plan.result });
    await waitFor(() => expect(stateOf()).toBe(heading));
    expect(screen.getByRole("status")).toHaveTextContent("Đã chuyển 1");
    await user.click(screen.getByRole("button", { name: S.plan.undoNow }));
    await screen.findByText(/Đã khôi phục 1/);
    await waitFor(() => expect(stateOf()).toBe(screen.getByRole("heading", { name: S.plan.result })));
    expect(screen.getByRole("status")).toHaveTextContent("Đã khôi phục 1");
  });

  it("Đổi tên: focus goes to the result heading after the confirmation", async () => {
    const { user } = await openRename({ applyRename: async () => ({ batchId: 3, done: 2, skipped: 0, failed: 0, blocked: 0, cancelled: false }) });
    await user.click(screen.getByRole("button", { name: "+ Làm sạch" }));
    await user.click(await screen.findByRole("button", { name: S.rename.apply }, { timeout: 2000 }));
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Xác nhận đổi tên" }));
    const heading = await screen.findByRole("heading", { name: S.rename.resultTitle });
    await waitFor(() => expect(stateOf()).toBe(heading));
    expect(within(screen.getByRole("status")).getByText(/Đã đổi tên 2/)).toBeInTheDocument();
  });

  it("Lịch sử: after Hoàn tác the focus is on the status note of that batch", async () => {
    const api = makeApi({
      history: async () => ({ batches: [{ id: 4, createdAtSecs: 1_699_000_000, status: "done", kind: "move", total: 1, counts: { done: 1 } }] }),
      undo: async (id: number) => ({ batchId: id, restored: 1, skipped: 0 }),
    });
    const user = userEvent.setup();
    render(<HistoryScreen api={api} onError={vi.fn()} onUndone={vi.fn()} />);
    await user.click(await screen.findByRole("button", { name: /Hoàn tác Lô #4/ }));
    await user.click(within(await screen.findByRole("dialog")).getByRole("button", { name: "Hoàn tác" }));
    const note = await screen.findByRole("status");
    expect(note).toHaveTextContent("Đã khôi phục 1");
    await waitFor(() => expect(stateOf()).toBe(note));
  });

  it("Cài đặt: Đã lưu is announced from a status region", async () => {
    const api = makeApi();
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Cài đặt" }));
    await user.click(await screen.findByRole("button", { name: "Lưu" }));
    await waitFor(() => expect(screen.getByRole("status")).toHaveTextContent("Đã lưu"));
  });
});

// ------------------------------------------------------------------ ac-4: màn Quét
describe("ac-4 màn Quét", () => {
  it("summarizes the finished scan and the last phase is no longer 'Đang tính hash'", async () => {
    const ctl = scanApi();
    const user = userEvent.setup();
    render(<App api={ctl.api} />);
    await runScan(user, ctl, { ...OK_RESULT, filesSeen: 1234, errors: 3, cloudOnly: 2, reparse: 1, offlineRoots: ["Z:\\Sach rời"] });
    expect(await screen.findByText("Quét xong")).toBeInTheDocument();
    expect(screen.queryByText(S.scan.phase.hashing)).toBeNull();
    expect(screen.getAllByText(S.scan.phase.done).length).toBeGreaterThan(0);
    const summary = screen.getByRole("status");
    expect(summary).toHaveTextContent("1.234");
    expect(summary).toHaveTextContent(S.scan.summaryCloud);
    expect(summary).toHaveTextContent(S.scan.summaryReparse);
    expect(screen.getByText(/Z:\\Sach rời/)).toBeInTheDocument();
  });

  it("lists the files that failed (at most 50) with a Vietnamese reason", async () => {
    const scanErrors = vi.fn(async () => [
      { path: "D:\\Sach\\a.pdf", reason: "locked" },
      { path: "D:\\Sach\\b.pdf", reason: "access_denied" },
      { path: "D:\\Sach\\c.pdf", reason: "unreadable" },
      { path: "D:\\Sach\\d.pdf", reason: "vanished" },
    ]);
    const ctl = scanApi({ scanErrors });
    const user = userEvent.setup();
    render(<App api={ctl.api} />);
    await runScan(user, ctl, { ...OK_RESULT, errors: 4 });
    await user.click(await screen.findByRole("button", { name: S.scan.viewErrors }));
    expect(scanErrors).toHaveBeenCalledWith(50);
    expect(await screen.findByText("D:\\Sach\\a.pdf")).toBeInTheDocument();
    for (const r of ["locked", "access_denied", "unreadable", "vanished"]) {
      expect(screen.getAllByText(new RegExp(S.scan.errorReason[r]!)).length).toBeGreaterThan(0);
    }
  });

  it("has no error button when nothing failed", async () => {
    const ctl = scanApi();
    const user = userEvent.setup();
    render(<App api={ctl.api} />);
    await runScan(user, ctl, OK_RESULT);
    await screen.findByText("Quét xong");
    expect(screen.queryByRole("button", { name: S.scan.viewErrors })).toBeNull();
  });

  it("warns about a relative root and does not add it", async () => {
    const ctl = scanApi();
    const user = userEvent.setup();
    render(<App api={ctl.api} />);
    await addRoot(user, "sach\\con");
    expect(await screen.findByRole("alert")).toHaveTextContent(/đầy đủ/);
    expect(screen.getByText(S.scan.noRoots)).toBeInTheDocument();
  });

  it("says a root is already listed (case and trailing backslash ignored)", async () => {
    const ctl = scanApi();
    const user = userEvent.setup();
    render(<App api={ctl.api} />);
    await addRoot(user, "D:\\Sach");
    await addRoot(user, "d:\\sach\\");
    expect(await screen.findByRole("alert")).toHaveTextContent("đã có trong danh sách");
    expect(document.querySelectorAll(".roots li")).toHaveLength(1);
  });

  it("accepts UNC and drive roots", async () => {
    const ctl = scanApi();
    const user = userEvent.setup();
    render(<App api={ctl.api} />);
    await addRoot(user, "\\\\nas\\sach");
    await addRoot(user, "E:/Sach");
    expect(document.querySelectorAll(".roots li")).toHaveLength(2);
    expect(screen.queryByRole("alert")).toBeNull();
  });
});

// ------------------------------------------------------------------ ac-5: Cài đặt
describe("ac-5 định dạng quét và tải lỗi", () => {
  async function openSettings(api = makeApi()) {
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Cài đặt" }));
    await screen.findByRole("group", { name: S.settings.scanTitle });
    return { api, user };
  }
  const box = (ext: string) => screen.getByRole("checkbox", { name: ext.toUpperCase() });

  it("shows the default book formats plus txt and docx as checkboxes", async () => {
    await openSettings();
    for (const e of ["pdf", "epub", "mobi", "azw3", "djvu", "chm"]) expect(box(e)).toBeChecked();
    expect(box("txt")).not.toBeChecked();
    expect(box("docx")).not.toBeChecked();
    expect(screen.getByText(S.settings.scanNote)).toBeInTheDocument();
  });

  it("saves the chosen formats and loads them back", async () => {
    const { user, api } = await openSettings();
    await user.click(box("txt"));
    await user.click(box("djvu"));
    await user.click(screen.getByRole("button", { name: "Lưu" }));
    await waitFor(() => expect(api.calls.saveSettings).toHaveLength(1));
    expect((api.calls.saveSettings![0]![0] as { scanExtensions: string[] }).scanExtensions.sort()).toEqual(["azw3", "chm", "epub", "mobi", "pdf", "txt"]);
  });

  it("does not save with no format chosen and says so next to the section", async () => {
    const api = makeApi({ settings: async () => ({ ...DEFAULT_SETTINGS, scanExtensions: ["pdf"] }) });
    const { user } = await openSettings(api);
    await user.click(box("pdf"));
    await user.click(screen.getByRole("button", { name: "Lưu" }));
    const alert = await screen.findByRole("alert");
    expect(alert).toHaveTextContent(S.settings.scanNeedOne);
    expect(screen.getByRole("group", { name: S.settings.scanTitle })).toContainElement(alert);
    expect(api.calls.saveSettings).toBeUndefined();
  });

  it("a failed load shows a message and a Thử lại button that loads again", async () => {
    let n = 0;
    const api = makeApi({ settings: async () => (++n === 1 ? Promise.reject({ code: "x", message: "hỏng" }) : DEFAULT_SETTINGS) });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Cài đặt" }));
    expect(await screen.findByText(S.settings.loadFailed)).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: S.settings.retry }));
    expect(await screen.findByRole("group", { name: S.settings.scanTitle })).toBeInTheDocument();
  });
});

// ------------------------------------------------------------------ ac-6
describe("ac-6 lỗi UX nhỏ", () => {
  it("U15: adding Tìm và thay does not ask the backend or show an error before the user types", async () => {
    const renamePreview = vi.fn(async () => RPLAN);
    const { user, onError } = await openRename({ renamePreview });
    await user.click(screen.getByRole("button", { name: "+ Tìm và thay" }));
    await new Promise((r) => setTimeout(r, 450));
    expect(renamePreview).not.toHaveBeenCalled();
    expect(screen.queryByRole("alert")).toBeNull();
    expect(onError).not.toHaveBeenCalled();
    await user.type(screen.getByLabelText(S.rename.find), "x");
    await waitFor(() => expect(renamePreview).toHaveBeenCalled(), { timeout: 2000 });
    expect((renamePreview.mock.calls[0] as unknown as [{ rules: { find: string }[] }])[0].rules[0]!.find).toBe("x");
  });

  it("U15: a bad rule keeps the old preview, dimmed, with an alert", async () => {
    let bad = false;
    const renamePreview = vi.fn(async () => (bad ? Promise.reject({ code: "bad_rule", message: "Quy tắc 1: sai." }) : RPLAN));
    const { user } = await openRename({ renamePreview });
    await user.click(screen.getByRole("button", { name: "+ Làm sạch" }));
    await screen.findByText("a b.pdf", {}, { timeout: 2000 });
    bad = true;
    await user.click(screen.getByRole("checkbox", { name: S.rename.cleanup.trim! }));
    expect(await screen.findByRole("alert", {}, { timeout: 2000 })).toHaveTextContent("Quy tắc 1: sai.");
    const table = screen.getByRole("table");
    expect(table).toBeInTheDocument();
    expect(table.closest("[aria-busy]")).toHaveAttribute("aria-busy", "true");
    expect(screen.getByRole("button", { name: S.rename.apply })).toBeDisabled();
  });

  it("U16: the Bước box can be empty while typing and is normalised on blur", async () => {
    const { user } = await openRename();
    await user.click(screen.getByRole("button", { name: "+ Đánh số" }));
    const step = screen.getByLabelText(S.rename.step) as HTMLInputElement;
    await user.clear(step);
    expect(step.value).toBe("");
    await user.type(step, "3");
    expect(step.value).toBe("3");
    await user.clear(step);
    await user.tab();
    expect(step.value).toBe("3");
  });

  it("U18: the 'Đã gán' note goes away when the user changes the filter", async () => {
    const api = makeApi({
      topics: async () => [{ id: 1, name: "Lập trình", parentId: null, keywords: [], position: 0 }],
      suggestions: async () => ({
        total: 1, counts: { high: 1, medium: 0, low: 0, assigned: 0 }, topicCounts: {}, newCount: 0,
        items: [{ ...file(1, "Clean Code"), topicId: 1, confidence: 0.9, level: "high" }],
      }),
    });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Phân loại" }));
    await user.click(await screen.findByRole("checkbox", { name: /Chọn Clean Code/ }));
    await user.selectOptions(screen.getByLabelText(S.organize.assignTo), "1");
    await user.click(screen.getByRole("button", { name: S.organize.assign }));
    expect(await screen.findByText(/^Đã gán 1 file/)).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: /^Trung bình/ }));
    expect(screen.queryByText(/^Đã gán 1 file/)).toBeNull();
  });

  it("U18: the 'Đã gán' note also disappears by itself after a few seconds", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const api = makeApi({
      topics: async () => [{ id: 1, name: "Lập trình", parentId: null, keywords: [], position: 0 }],
      suggestions: async () => ({
        total: 1, counts: { high: 1, medium: 0, low: 0, assigned: 0 }, topicCounts: {}, newCount: 0,
        items: [{ ...file(1, "Clean Code"), topicId: 1, confidence: 0.9, level: "high" }],
      }),
    });
    const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Phân loại" }));
    await user.click(await screen.findByRole("checkbox", { name: /Chọn Clean Code/ }));
    await user.selectOptions(screen.getByLabelText(S.organize.assignTo), "1");
    await user.click(screen.getByRole("button", { name: S.organize.assign }));
    expect(await screen.findByText(/^Đã gán 1 file/)).toBeInTheDocument();
    await act(async () => void (await vi.advanceTimersByTimeAsync(9000)));
    expect(screen.queryByText(/^Đã gán 1 file/)).toBeNull();
  });

  it("U20: error messages say what to do next", () => {
    expect(S.errors.generic).toMatch(/Thử lại/);
    expect(S.errors.generic).toMatch(/quét lại/);
    expect(S.organize.noDest).toContain(S.organize.pick);
  });

  it("U20: an unknown error shows the generic message with a next step", async () => {
    const api = makeApi({ scanStart: async () => Promise.reject(new Error("boom")) });
    const user = userEvent.setup();
    render(<App api={api} />);
    await addRoot(user, "D:\\Sach");
    await user.click(screen.getByRole("button", { name: "Bắt đầu quét" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("quét lại thư mục");
  });

  it("U27: the export button sits next to the Nhóm trùng heading", () => {
    const g: GroupDto = { id: "g1", size: 10, members: [{ id: 1, path: "D:\\a", size: 10, mtimeSecs: 1, volumeId: "V", ext: "pdf" }, { id: 2, path: "D:\\b", size: 10, mtimeSecs: 1, volumeId: "V", ext: "pdf" }], keepIndex: 0, nameWarning: false, keepReason: "x", keepDetails: [], reclaimableByVolume: {}, reclaimableBytes: 10 };
    render(<GroupsScreen api={makeApi()} onError={vi.fn()} groups={[g]} selection={{ g1: [2] }} needsRescan={false} onToggle={vi.fn()} onKeep={vi.fn()} onGoScan={vi.fn()} onToPlan={vi.fn()} onPageApplied={vi.fn()} />);
    const heading = screen.getByRole("heading", { name: S.groups.title });
    expect(heading.parentElement).toContainElement(screen.getByRole("button", { name: S.exportCsv.duplicates }));
  });

  it("the confirm buttons name the action", async () => {
    // Kế hoạch, Di chuyển and Đổi tên are covered by the ac-3 tests above (they click these exact names)
    expect(S.plan.confirm).toBe("Xác nhận áp dụng");
    expect(S.organize.confirm).toBe("Xác nhận di chuyển");
    expect(S.rename.confirm).toBe("Xác nhận đổi tên");
  });

  it("Lịch sử: counts are capitalised consistently", async () => {
    const api = makeApi({
      history: async () => ({ batches: [{ id: 1, createdAtSecs: 1_699_000_000, status: "done", kind: "move", total: 3, counts: { done: 2, undone: 1 } }] }),
    });
    render(<HistoryScreen api={api} onError={vi.fn()} onUndone={vi.fn()} />);
    expect(await screen.findByText("Xong: 2 · Đã hoàn tác: 1")).toBeInTheDocument();
  });
});

