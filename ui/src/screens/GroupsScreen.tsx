import { useState } from "react";
import type { Api } from "../api";
import { baseName, formatBytes } from "../format";
import { canMark, estimateReclaim, isDefaultKeep, isMarked, markedCount, type Selection } from "../selection";
import { S } from "../strings";
import type { GroupDto, PlanDto, SelectionDto } from "../types";
import { ExportButton } from "./ExportButton";
import { Modal } from "../Modal";

interface Props {
  api: Api;
  onError: (e: unknown) => void;
  groups: GroupDto[] | null;
  selection: Selection;
  needsRescan: boolean;
  onToggle: (g: GroupDto, memberId: number) => void;
  onKeep: (g: GroupDto, memberId: number) => void;
  onGoScan: () => void;
  onToPlan: () => void;
  /** Called after a per-page apply: `groupIds` to drop when the batch was fully clean, else none. */
  onPageApplied: (groupIds: string[], clean: boolean) => void;
}

const PAGE = 25;
const SHORT_PATH_MAX = 72;

/** Keeps short paths intact; long paths drop only leading folders and never cut the file name. */
function compactPath(path: string): string {
  if (path.length <= SHORT_PATH_MAX) return path;
  const parts = path.split(/[\\/]/).filter(Boolean);
  const name = baseName(path) || parts.at(-1) || path;
  const parent = parts.length >= 2 ? parts.at(-2) : undefined;
  if (parent && `…\\${parent}\\${name}`.length <= SHORT_PATH_MAX) return `…\\${parent}\\${name}`;
  return name;
}

// This screen only marks files for the plan or applies the reviewed page. It has no delete or move action.
export function GroupsScreen({ api, onError, groups, selection, needsRescan, onToggle, onKeep, onGoScan, onToPlan, onPageApplied }: Props) {
  const [query, setQuery] = useState("");
  const [page, setPage] = useState(0);
  const [collapsed, setCollapsed] = useState<Set<string>>(new Set());
  const [pending, setPending] = useState<SelectionDto[]>([]);
  const [plan, setPlan] = useState<PlanDto | null>(null);
  const [confirming, setConfirming] = useState(false);
  const [busy, setBusy] = useState(false);
  const [resultNote, setResultNote] = useState<string | null>(null);

  if (groups === null) {
    return (
      <section>
        <h2>{S.groups.title}</h2>
        <p className="note">{S.groups.notScanned}</p>
      </section>
    );
  }
  const marked = markedCount(selection);
  const q = query.trim().toLowerCase();
  const filtering = q.length > 0;
  const filtered = filtering
    ? groups.filter((g) => g.id.toLowerCase().includes(q) || g.members.some((m) => m.path.toLowerCase().includes(q)))
    : groups;
  const pages = Math.max(1, Math.ceil(filtered.length / PAGE));
  const currentPage = Math.min(page, pages - 1);
  const visible = filtered.slice(currentPage * PAGE, (currentPage + 1) * PAGE);
  const pageSels: SelectionDto[] = visible.flatMap((g) => {
    const deleteIds = (selection[g.id] ?? []).filter((id) => g.members.some((m) => m.id === id));
    return deleteIds.length > 0 ? [{ groupId: g.id, deleteIds }] : [];
  });
  const pageCount = pageSels.reduce((n, s) => n + s.deleteIds.length, 0);
  const totalMembers = groups.reduce((n, g) => n + g.members.length, 0);
  const totalReclaim = groups.reduce((n, g) => n + g.reclaimableBytes, 0);
  const from = filtered.length === 0 ? 0 : currentPage * PAGE + 1;
  const to = Math.min(filtered.length, (currentPage + 1) * PAGE);
  const toggleGroup = (id: string) =>
    setCollapsed((cur) => {
      const next = new Set(cur);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });

  const startPageApply = async () => {
    if (pageSels.length === 0 || busy || needsRescan) return;
    setBusy(true);
    setResultNote(null);
    try {
      const p = await api.preview(pageSels);
      setPending(pageSels);
      setPlan(p);
      setConfirming(true);
    } catch (e) {
      onError(e);
    } finally {
      setBusy(false);
    }
  };

  const openFile = async (path: string) => {
    try {
      await api.openFile(path);
    } catch (e) {
      onError(e);
    }
  };

  const reveal = async (path: string) => {
    try {
      await api.reveal(path);
    } catch (e) {
      onError(e);
    }
  };

  const applyPage = async () => {
    if (!plan || busy || pending.length === 0) return;
    setBusy(true);
    const total = pending.reduce((n, s) => n + s.deleteIds.length, 0);
    try {
      const r = await api.apply(pending);
      const clean = r.done === total && r.skipped === 0 && r.failed === 0 && r.blocked === 0 && !r.cancelled;
      setConfirming(false);
      setPlan(null);
      const ids = clean ? pending.map((s) => s.groupId) : [];
      setPending([]);
      setResultNote(S.groups.pageApplied(r.done, r.skipped, r.failed, r.blocked));
      onPageApplied(ids, clean);
      // After applying a page the list shifts to the next page: bring the user back to the top.
      window.scrollTo({ top: 0, behavior: "smooth" });
    } catch (e) {
      setConfirming(false);
      setPlan(null);
      setPending([]);
      onError(e);
      onPageApplied([], false);
    } finally {
      setBusy(false);
    }
  };

  return (
    <section aria-labelledby="groups-title">
      <div className="title-row">
        <h2 id="groups-title">{S.groups.title}</h2>
        {groups.length > 0 && <ExportButton api={api} kind="duplicates" onError={onError} />}
      </div>
      {needsRescan && (
        <p className="warn">
          {S.groups.rescan} <button onClick={onGoScan}>{S.groups.goScan}</button>
        </p>
      )}
      {groups.length === 0 ? (
        <p className="positive">{S.groups.empty}</p>
      ) : (
        <>
          <p className="note">{S.groups.safeNote}</p>
          <div className="groups-toolbar">
            <p className="note groups-totals">{S.groups.totals(groups.length, totalMembers, formatBytes(totalReclaim))}</p>
            <div className="groups-search">
              <input
                type="search"
                aria-label={S.groups.search}
                placeholder={S.groups.search}
                value={query}
                onChange={(e) => {
                  setQuery(e.target.value);
                  setPage(0);
                  setResultNote(null);
                }}
              />
              {filtering && (
                <button
                  onClick={() => {
                    setQuery("");
                    setPage(0);
                    setResultNote(null);
                  }}
                >
                  {S.groups.clearFilter}
                </button>
              )}
            </div>
          </div>
          <p className="note groups-shown">{S.groups.shownGroups(from, to, filtered.length, groups.length, filtering)}</p>
          {resultNote && (
            <p className="positive page-result" role="status">
              {resultNote}
            </p>
          )}
          {filtered.length === 0 ? (
            <p className="note">{S.groups.noMatch(query.trim())}</p>
          ) : (
            <>
              <ul className="groups">
                {visible.map((g) => {
                  const isCollapsed = collapsed.has(g.id);
                  const hasLocked = !needsRescan && g.members.some((m) => !canMark(selection, g, m.id));
                  return (
                    <li key={g.id} className="group">
                      <header>
                        <button
                          className="group-toggle"
                          aria-expanded={!isCollapsed}
                          aria-label={isCollapsed ? S.groups.expand : S.groups.collapse}
                          onClick={() => toggleGroup(g.id)}
                        >
                          {isCollapsed ? S.groups.expand : S.groups.collapse}
                        </button>
                        <strong>{S.groups.copies(g.members.length)}</strong>
                        <span>{formatBytes(g.size)}</span>
                        <span>
                          {S.groups.reclaim}: {formatBytes(g.reclaimableBytes)}
                        </span>
                      </header>
                      {!isCollapsed && (
                        <>
                          {g.nameWarning && <p className="warn">{S.groups.nameWarning}</p>}
                          <p className="note group-keep-reason">
                            {(selection[g.id] ?? []).length === 0 ? S.groups.keepAll : isDefaultKeep(selection, g) ? g.keepReason : S.groups.keepChosen}
                          </p>
                          {hasLocked && <p className="note group-lock-note">{S.groups.cannotMark}</p>}
                          <ul>
                            {g.members.map((m) => {
                              const marked = isMarked(selection, g, m.id);
                              const allowed = canMark(selection, g, m.id);
                              const detail = g.keepDetails?.find((d) => d.memberId === m.id);
                              return (
                                <li key={m.id}>
                                  <label>
                                    <input type="checkbox" aria-label={S.groups.markFile(m.path)} checked={marked} disabled={!allowed || needsRescan} onChange={() => onToggle(g, m.id)} />
                                    <span>{S.groups.mark}</span>
                                  </label>
                                  <code title={m.path}>{compactPath(m.path)}</code>
                                  <span className="member-badges">
                                    {m.ext && <span className="badge ext">{m.ext.toUpperCase()}</span>}
                                    {!marked && <span className="badge">{S.groups.keep}</span>}
                                    {detail?.summary && (
                                      <span
                                        className="badge keep-detail"
                                        data-rank={detail.rank}
                                        title={[detail.summary, ...detail.factors].join(" · ")}
                                        aria-label={[detail.summary, ...detail.factors].join(" · ")}
                                      >
                                        {detail.summary}
                                      </span>
                                    )}
                                  </span>
                                  <span className="member-actions">
                                    <button
                                      className="link-btn open-file"
                                      aria-label={`${S.groups.openFile}: ${m.path}`}
                                      onClick={() => void openFile(m.path)}
                                    >
                                      {S.groups.openFile}
                                    </button>
                                    <button
                                      className="link-btn open-folder"
                                      aria-label={`${S.groups.openFolder}: ${m.path}`}
                                      onClick={() => void reveal(m.path)}
                                    >
                                      {S.groups.openFolder}
                                    </button>
                                    {marked && !needsRescan ? (
                                      <button className="keep-this" aria-label={S.groups.keepThisFile(m.path)} onClick={() => onKeep(g, m.id)}>
                                        {S.groups.keepThis}
                                      </button>
                                    ) : (
                                      <span className="action-placeholder" aria-hidden="true" />
                                    )}
                                  </span>
                                </li>
                              );
                            })}
                          </ul>
                        </>
                      )}
                    </li>
                  );
                })}
              </ul>
              <div className="groups-pager" aria-label={S.groups.pageInfo(currentPage + 1, pages)}>
                <button disabled={currentPage === 0} onClick={() => setPage(currentPage - 1)}>
                  {S.groups.prevPage}
                </button>
                <span className="note">{S.groups.pageInfo(currentPage + 1, pages)}</span>
                <button disabled={currentPage >= pages - 1} onClick={() => setPage(currentPage + 1)}>
                  {S.groups.nextPage}
                </button>
              </div>
            </>
          )}
          <footer className="bar">
            <span>
              {S.groups.selected(marked)} · {formatBytes(estimateReclaim(groups, selection))}
            </span>
            <button className="primary apply-page" disabled={pageCount === 0 || needsRescan || busy} onClick={() => void startPageApply()}>
              {S.groups.applyPage(pageCount)}
            </button>
            <button className="primary" disabled={needsRescan} onClick={onToPlan}>
              {S.groups.toPlan}
            </button>
          </footer>
          {confirming && plan && (
            <Modal
              labelledBy="apply-page-title"
              onClose={() => {
                if (busy) return;
                setConfirming(false);
                setPlan(null);
                setPending([]);
              }}
            >
              <h3 id="apply-page-title">{S.groups.applyPageTitle}</h3>
              {plan.plannedCount > 0 ? (
                <p>{S.groups.applyPageText(plan.plannedCount, formatBytes(plan.reclaimableBytes))}</p>
              ) : (
                <p className="warn">{S.groups.applyPageBlocked(plan.blockedCount)}</p>
              )}
              {plan.plannedCount > 0 && plan.blockedCount > 0 && <p className="warn">{S.groups.applyPageBlocked(plan.blockedCount)}</p>}
              <div className="row">
                <button
                  data-autofocus
                  disabled={busy}
                  onClick={() => {
                    setConfirming(false);
                    setPlan(null);
                    setPending([]);
                  }}
                >
                  {S.groups.applyPageCancel}
                </button>
                <button className="primary" disabled={busy || plan.plannedCount === 0} onClick={() => void applyPage()}>
                  {busy ? S.groups.applyPageApplying : S.groups.applyPageConfirm}
                </button>
              </div>
            </Modal>
          )}
        </>
      )}
    </section>
  );
}
