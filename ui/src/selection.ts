import type { GroupDto, PlanDto, SelectionDto } from "./types";

/** groupId -> ids of the members marked to be removed. */
export type Selection = Record<string, number[]>;

/** Mark every copy except the suggested keeper. */
export function defaultSelection(groups: GroupDto[]): Selection {
  const sel: Selection = {};
  for (const g of groups) {
    // copies named as different parts are not marked: one of them may be a wrong download
    sel[g.id] = g.nameWarning ? [] : g.members.filter((_, i) => i !== g.keepIndex).map((m) => m.id);
  }
  return sel;
}

/** Keeps the marks of groups that are still listed; only new (or changed) groups get the default. */
export function mergeSelection(prev: Selection, groups: GroupDto[]): Selection {
  const fresh = defaultSelection(groups);
  const out: Selection = {};
  for (const g of groups) {
    const old = prev[g.id];
    const ids = new Set(g.members.map((m) => m.id));
    // the old marks stay only if every marked file is still a member and one copy remains unmarked
    const valid = old !== undefined && old.every((id) => ids.has(id)) && old.length < g.members.length;
    out[g.id] = valid ? old : (fresh[g.id] ?? []);
  }
  return out;
}

export function isMarked(sel: Selection, g: GroupDto, memberId: number): boolean {
  return (sel[g.id] ?? []).includes(memberId);
}

/** A member can be marked only while at least one other copy stays unmarked. */
export function canMark(sel: Selection, g: GroupDto, memberId: number): boolean {
  if (isMarked(sel, g, memberId)) return true; // unmarking is always allowed
  const marked = new Set(sel[g.id] ?? []);
  const remaining = g.members.filter((m) => !marked.has(m.id) && m.id !== memberId);
  return remaining.length > 0;
}

export function toggle(sel: Selection, g: GroupDto, memberId: number): Selection {
  const current = sel[g.id] ?? [];
  if (current.includes(memberId)) {
    return { ...sel, [g.id]: current.filter((id) => id !== memberId) };
  }
  if (!canMark(sel, g, memberId)) return sel;
  return { ...sel, [g.id]: [...current, memberId] };
}

/** Keep exactly one copy: `memberId` is unmarked and every other member of the group is marked. */
export function keepOnly(sel: Selection, g: GroupDto, memberId: number): Selection {
  if (!g.members.some((m) => m.id === memberId)) return sel;
  return { ...sel, [g.id]: g.members.filter((m) => m.id !== memberId).map((m) => m.id) };
}

/** True while the only unmarked copy is the one the backend suggested. */
export function isDefaultKeep(sel: Selection, g: GroupDto): boolean {
  const marked = new Set(sel[g.id] ?? []);
  const kept = g.members.filter((m) => !marked.has(m.id));
  return kept.length === 1 && kept[0]?.id === g.members[g.keepIndex]?.id;
}

export function markedCount(sel: Selection): number {
  return Object.values(sel).reduce((n, ids) => n + ids.length, 0);
}

/** Estimated bytes freed by the current marks (the authoritative figure comes from the plan). */
export function estimateReclaim(groups: GroupDto[], sel: Selection): number {
  let total = 0;
  for (const g of groups) {
    const marked = new Set(sel[g.id] ?? []);
    total += g.members.filter((m) => marked.has(m.id)).reduce((n, m) => n + m.size, 0);
  }
  return total;
}

export function toDtos(sel: Selection): SelectionDto[] {
  return Object.entries(sel)
    .filter(([, ids]) => ids.length > 0)
    .map(([groupId, deleteIds]) => ({ groupId, deleteIds: [...deleteIds] }));
}

/** Apply is allowed only for a fresh, successful preview that has something to run. */
export function canApply(preview: PlanDto | null, stale: boolean): boolean {
  return preview !== null && !stale && preview.plannedCount > 0;
}

/** Bytes of operations that will actually run (blocked ones never count). */
export function plannedBytes(plan: PlanDto): number {
  return plan.ops.filter((o) => o.status === "planned").reduce((n, o) => n + o.size, 0);
}
