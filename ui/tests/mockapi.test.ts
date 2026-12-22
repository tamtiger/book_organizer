// The browser preview backend must behave like the real one (crates/core), or the preview misleads.
import { afterEach, describe, expect, it, vi } from "vitest";
import type { ScanHandlers } from "../src/api";
import { createMockApi } from "../src/mockApi";
import type { RenameRule } from "../src/types";

const code = async (p: Promise<unknown>) => {
  try {
    await p;
  } catch (e) {
    return (e as { code?: string }).code;
  }
  return "no error";
};
const handlers = (): ScanHandlers & { progress: number; finished: number } => {
  const h = { progress: 0, finished: 0, onProgress: () => void h.progress++, onFinished: () => void h.finished++, onFailed: () => {} };
  return h;
};
const TEMPLATE: RenameRule = { type: "template", pattern: "{title}" };

afterEach(() => vi.useRealTimers());

describe("mockApi: suggestions", () => {
  it("honours query (case-insensitive path match), onlyNew and the page size", async () => {
    const api = createMockApi();
    const q = await api.suggestions({ query: "  MẮT ", offset: 0, limit: 10 });
    expect(q.items.map((i) => i.title)).toEqual(["Mắt biếc"]);
    expect(q.total).toBe(1);
    const n = await api.suggestions({ onlyNew: true, offset: 0, limit: 10 });
    expect(n.items.every((i) => i.isNew)).toBe(true);
    expect(n.total).toBe(1);
    expect(n.newCount).toBe(1); // counted before onlyNew narrows the list, like the backend
    const all = await api.suggestions({ offset: 0, limit: 0 });
    expect(all.items.length).toBe(4); // limit 0 means the default page
    const page = await api.suggestions({ offset: 1, limit: 2 });
    expect(page.items).toHaveLength(2);
    expect(page.total).toBe(4);
  });
});

describe("mockApi: topics", () => {
  it("rejects empty, too long and duplicate names with the backend codes", async () => {
    const api = createMockApi();
    expect(await code(api.addTopic("   ", null))).toBe("bad_topic");
    expect(await code(api.addTopic("x".repeat(81), null))).toBe("bad_topic");
    const t = await api.addTopic("Toán", null);
    expect(t.name).toBe("Toán");
    expect(await code(api.addTopic("TOÁN", null))).toBe("topic_exists");
    const u = await api.addTopic("Lý", null);
    expect(await code(api.renameTopic(u.id, "toán"))).toBe("topic_exists");
    expect(await code(api.renameTopic(u.id, " "))).toBe("bad_topic");
    expect(await code(api.renameTopic(9999, "A"))).toBe("unknown_topic");
    await api.renameTopic(u.id, "Lý"); // renaming to itself is fine
  });

  it("assigns only to an existing topic", async () => {
    const api = createMockApi();
    expect(await code(api.assign({ fileIds: [1], topicId: 42 }))).toBe("unknown_topic");
    const t = await api.addTopic("Toán", null);
    expect((await api.assign({ fileIds: [1], topicId: t.id })).assigned).toBe(1);
    expect((await api.suggestions({ topicId: t.id })).total).toBe(1);
  });
});

describe("mockApi: rename", () => {
  it("returns bad_rule for rules the backend rejects", async () => {
    const api = createMockApi();
    const bad = (rules: RenameRule[]) => code(api.renamePreview({ fileIds: [1], rules }));
    expect(await bad([])).toBe("bad_rule");
    expect(await bad([{ type: "find_replace", find: "", replace: "x", regex: false, case_sensitive: false }])).toBe("bad_rule");
    expect(await bad([{ type: "find_replace", find: "(", replace: "x", regex: true, case_sensitive: false }])).toBe("bad_rule");
    expect(await bad([{ type: "numbering", start: 1, step: 0, width: 2, position: "prefix", separator: " " }])).toBe("bad_rule");
    expect(await bad([{ type: "template", pattern: "{nope}" }])).toBe("bad_rule");
  });

  it("reports missing_data and blocked rows like the backend", async () => {
    const api = createMockApi();
    const miss = await api.renamePreview({ fileIds: [4], rules: [{ type: "template", pattern: "{author}" }] });
    expect(miss.rows[0]).toMatchObject({ status: "missing_data", reason: "author" });
    expect(miss.missingCount).toBe(1);
    const blocked = await api.renamePreview({ fileIds: [1], rules: [{ type: "find_replace", find: "Clean", replace: "a?b", regex: false, case_sensitive: false }] });
    expect(blocked.rows[0]).toMatchObject({ status: "blocked", reason: "bad_name" });
    expect(blocked.blockedCount).toBe(1);
    const same = await api.renamePreview({ fileIds: [1], rules: [TEMPLATE] }); // new name equals the old one
    expect(same.rows[0]?.status).toBe("unchanged");
    expect(same.unchangedCount).toBe(1);
  });

  it("applies every previewed id except excludeIds", async () => {
    const api = createMockApi();
    const r = await api.applyRename({ fileIds: [1, 2, 3], rules: [{ type: "case", mode: "upper" }], excludeIds: [2] });
    expect(r.done).toBe(2);
    const h = await api.history();
    expect(h.batches[0]?.total).toBe(2);
  });

  it("replaces a rule set with the same name and refuses empty names", async () => {
    const api = createMockApi();
    expect(await code(api.saveRuleset("  ", [TEMPLATE]))).toBe("bad_ruleset_name");
    expect(await code(api.saveRuleset("A", []))).toBe("bad_rule");
    await api.saveRuleset("Chuẩn", [TEMPLATE]);
    await api.saveRuleset("chuẩn", [{ type: "case", mode: "lower" }]);
    const sets = await api.rulesets();
    expect(sets).toHaveLength(1);
    expect(sets[0]?.rules[0]?.type).toBe("case");
  });
});

describe("mockApi: move", () => {
  it("blocks unknown files and files already in place", async () => {
    const api = createMockApi();
    const t = await api.addTopic("Lập trình", null);
    const p = await api.previewMove("D:\\Sach\\Lập trình", [
      { fileId: 1, topicId: t.id },
      { fileId: 999, topicId: t.id },
    ]);
    expect(p.ops[1]).toMatchObject({ status: "blocked", reason: "unknown_file" });
    expect(p.plannedCount).toBe(1);
    expect(p.blockedCount).toBe(1);
    expect((await api.previewMove("D:\\Sach", [{ fileId: 1, topicId: t.id }])).ops[0]).toMatchObject({ status: "planned" });
    expect(await code(api.previewMove("", [{ fileId: 1, topicId: t.id }]))).toBe("bad_dest");
  });
});

describe("mockApi: export", () => {
  it("counts the filtered rows and refuses a bad kind or file name", async () => {
    const api = createMockApi();
    expect((await api.exportCsv("books", "E:\\a.csv", { query: "mắt", offset: 5, limit: 1 }, true)).rows).toBe(1);
    expect((await api.exportCsv("books", "E:\\a.csv", null, true)).rows).toBe(4);
    expect((await api.exportCsv("duplicates", "E:\\a.csv", null, true)).rows).toBe(5); // 3 + 2 members
    expect(await code(api.exportCsv("books", "E:\\a.txt", null, true))).toBe("bad_export");
    expect(await code(api.exportCsv("nope" as "books", "E:\\a.csv", null, true))).toBe("bad_export");
  });
});

describe("mockApi: template, tags and exclusions", () => {
  it("creates the template, assigns matching books, tags secondaries and hides excluded files", async () => {
    const api = createMockApi();
    const r = await api.applyTemplate();
    expect(r.createdTopics).toBe(52);
    expect((await api.suggestions({ offset: 0, limit: 10 })).counts.assigned).toBe(0);
    const accepted = await api.applySuggestions({ offset: 0, limit: 10 });
    expect(accepted.assigned).toBeGreaterThanOrEqual(3);
    const cn = r.topics.find((t) => t.name === "Công nghệ thông tin - Lập trình")!;
    const van = r.topics.find((t) => t.name === "Văn học")!;
    const all = await api.suggestions({ offset: 0, limit: 10 });
    expect(all.items.find((i) => i.title === "Clean Code")?.topicId).toBe(cn.id);
    expect((await api.applySuggestions({ offset: 0, limit: 10 })).assigned).toBe(0);
    expect(await api.undoSuggestions(accepted.batchId)).toBe(accepted.assigned);
    expect((await api.applySuggestions({ offset: 0, limit: 10 })).assigned).toBe(accepted.assigned);
    expect((await api.applyTemplate()).createdTopics).toBe(0);

    expect((await api.tagFiles({ fileIds: [1], topicId: van.id, add: true })).updated).toBe(1);
    const byVan = await api.suggestions({ topicId: van.id, offset: 0, limit: 10 });
    expect(byVan.items.map((i) => i.title)).toEqual(["Clean Code", "Mắt biếc"]);
    expect(await code(api.tagFiles({ fileIds: [4], topicId: van.id, add: true }))).toBe("no_assignment");
    expect(await code(api.tagFiles({ fileIds: [1, 4], topicId: van.id, add: true }))).toBe("no_assignment");

    const ex = await api.excludeFile(1);
    expect(ex.hiddenFiles).toBe(1);
    expect((await api.suggestions({ offset: 0, limit: 10 })).total).toBe(3);
    const list = await api.classificationExclusions();
    expect(list).toHaveLength(1);
    await api.restoreClassificationExclusion(list[0]!.id);
    expect((await api.suggestions({ offset: 0, limit: 10 })).total).toBe(4);
  });
});

describe("mockApi: settings", () => {
  it("validates like the backend", async () => {
    const api = createMockApi();
    const s = await api.settings();
    expect(await code(api.saveSettings({ ...s, nameThreshold: Number.NaN }))).toBe("bad_settings");
    expect(await code(api.saveSettings({ ...s, nameThreshold: 0.2 }))).toBe("bad_settings");
    expect(await code(api.saveSettings({ ...s, watchMinutes: 3 }))).toBe("bad_settings");
    expect((await api.saveSettings({ ...s, watchMinutes: 10 })).watchMinutes).toBe(10);
  });
});

describe("mockApi: scan events", () => {
  it("unsubscribing one listener leaves the other one working (StrictMode mounts twice)", async () => {
    vi.useFakeTimers();
    const api = createMockApi();
    const a = handlers();
    const b = handlers();
    const offA = await api.onScan(a);
    await api.onScan(b);
    offA();
    await api.scanStart([], []);
    vi.advanceTimersByTime(2000);
    expect(a.progress).toBe(0);
    expect(b.progress).toBeGreaterThan(0);
    expect(b.finished).toBe(1);
  });

  it("batchCancel reports whether anything was running", async () => {
    const api = createMockApi();
    expect(await api.batchCancel()).toBe(false);
  });
});
