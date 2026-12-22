import { describe, expect, it } from "vitest";
import {
  canApply,
  canMark,
  defaultSelection,
  estimateReclaim,
  isMarked,
  mergeSelection,
  markedCount,
  plannedBytes,
  toDtos,
  toggle,
} from "../src/selection";
import type { GroupDto, PlanDto } from "../src/types";

const member = (id: number, size = 100) => ({ id, path: `C:\\f${id}`, size, mtimeSecs: 0, volumeId: "V", ext: "pdf" });
const group = (id: string, ids: number[], keepIndex = 0, size = 100): GroupDto => ({
  id,
  size,
  members: ids.map((i) => member(i, size)),
  keepIndex, nameWarning: false,
  keepReason: "x",
  keepDetails: [],
  reclaimableByVolume: {},
  reclaimableBytes: 0,
});

describe("defaultSelection", () => {
  it("marks every copy except the suggested keeper", () => {
    const sel = defaultSelection([group("g1", [1, 2, 3]), group("g2", [4, 5], 1)]);
    expect(sel).toEqual({ g1: [2, 3], g2: [4] });
  });
});

describe("toggle / canMark", () => {
  const g = group("g1", [1, 2, 3]);

  it("cannot mark the last remaining copy", () => {
    let sel = defaultSelection([g]); // 2,3 marked; 1 is the only one left
    expect(canMark(sel, g, 1)).toBe(false);
    expect(toggle(sel, g, 1)).toBe(sel);
    expect(isMarked(sel, g, 1)).toBe(false);
    // unmark 3, then 1 may be marked because 3 remains
    sel = toggle(sel, g, 3);
    expect(canMark(sel, g, 1)).toBe(true);
    sel = toggle(sel, g, 1);
    expect(sel.g1?.slice().sort()).toEqual([1, 2]);
    // now 3 is the last one: it must not be markable
    expect(canMark(sel, g, 3)).toBe(false);
  });

  it("unmarking is always allowed", () => {
    const sel = defaultSelection([g]);
    expect(canMark(sel, g, 2)).toBe(true);
    expect(toggle(sel, g, 2).g1).toEqual([3]);
  });

  it("never lets a group end up with every copy marked, whatever the click order", () => {
    let sel = { g1: [] as number[] };
    for (const id of [1, 2, 3, 1, 3, 2, 2, 1, 3]) sel = toggle(sel, g, id) as typeof sel;
    expect(sel.g1.length).toBeLessThan(g.members.length);
  });
});

describe("totals and dtos", () => {
  it("counts marks and estimates reclaimable bytes", () => {
    const gs = [group("g1", [1, 2, 3], 0, 100), group("g2", [4, 5], 0, 40)];
    const sel = defaultSelection(gs);
    expect(markedCount(sel)).toBe(3);
    expect(estimateReclaim(gs, sel)).toBe(240);
  });

  it("toDtos skips empty groups", () => {
    expect(toDtos({ g1: [2], g2: [] })).toEqual([{ groupId: "g1", deleteIds: [2] }]);
  });
});

describe("apply gating", () => {
  const plan = (planned: number, blocked = 0): PlanDto => ({
    ops: [
      ...Array.from({ length: planned }, (_, i) => ({ id: i, path: "p", size: 10, groupId: "g", status: "planned" as const, blockReason: null })),
      ...Array.from({ length: blocked }, (_, i) => ({ id: 100 + i, path: "q", size: 99, groupId: "g", status: "blocked" as const, blockReason: "no_recycle_bin" })),
    ],
    plannedCount: planned,
    blockedCount: blocked,
    reclaimableBytes: planned * 10,
  });

  it("needs a fresh preview with at least one runnable operation", () => {
    expect(canApply(null, false)).toBe(false);
    expect(canApply(plan(2), true)).toBe(false);
    expect(canApply(plan(0, 3), false)).toBe(false);
    expect(canApply(plan(2), false)).toBe(true);
  });

  it("blocked operations never count toward reclaimed bytes", () => {
    expect(plannedBytes(plan(2, 5))).toBe(20);
  });
});

describe("mergeSelection", () => {
  it("keeps the marks of groups that are still there and defaults only the new ones", () => {
    const g1 = group("g1", [1, 2, 3]);
    const g2 = group("g2", [4, 5]);
    const prev = { g1: [2], g2: [] as number[], gone: [9] };
    const next = mergeSelection(prev, [g1, g2, group("g3", [7, 8])]);
    expect(next).toEqual({ g1: [2], g2: [], g3: [8] });
  });

  it("falls back to the default for a group whose members changed under the old marks", () => {
    const next = mergeSelection({ g1: [2, 3] }, [group("g1", [1, 2])]);
    expect(next).toEqual({ g1: [2] });
  });

  it("never keeps marks that would leave no copy unmarked", () => {
    const next = mergeSelection({ g1: [1, 2] }, [group("g1", [1, 2])]);
    expect(next).toEqual({ g1: [2] });
  });
});
