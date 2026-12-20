import { useState } from "react";
import type { Api } from "../api";
import { baseName, formatBytes } from "../format";
import { canMark, estimateReclaim, isDefaultKeep, isMarked, markedCount, type Selection } from "../selection";
import { S } from "../strings";
import type { GroupDto } from "../types";
import { ExportButton } from "./ExportButton";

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
}

const PAGE = 25;
const SHORT_PATH_MAX = 72;

/** Keeps short paths intact for tests and reading; long paths keep the file name and nearest folder. */
function compactPath(path: string): string {
  if (path.length <= SHORT_PATH_MAX) return path;
  const parts = path.split(/[\\/]/).filter(Boolean);
  if (parts.length < 2) return `…${path.slice(-(SHORT_PATH_MAX - 1))}`;
  const tail = parts.slice(-2).join("\\");
  if (`…\\${tail}`.length <= SHORT_PATH_MAX) return `…\\${tail}`;
  const name = baseName(path);
  return name.length + 2 <= SHORT_PATH_MAX ? `…\\${name}` : `…${name.slice(-(SHORT_PATH_MAX - 1))}`;
}

// This screen only marks files for the plan. It has no delete or move action.
export function GroupsScreen({ api, onError, groups, selection, needsRescan, onToggle, onKeep, onGoScan, onToPlan }: Props) {
  const [query, setQuery] = useState("");
  const [limit, setLimit] = useState(PAGE);
  const [collapsed, setCollapsed] = useState<Set<string>>(new Set());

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
  const visible = filtered.slice(0, limit);
  const totalMembers = groups.reduce((n, g) => n + g.members.length, 0);
  const totalReclaim = groups.reduce((n, g) => n + g.reclaimableBytes, 0);
  const toggleGroup = (id: string) =>
    setCollapsed((cur) => {
      const next = new Set(cur);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });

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
                  setLimit(PAGE);
                }}
              />
              {filtering && (
                <button
                  onClick={() => {
                    setQuery("");
                    setLimit(PAGE);
                  }}
                >
                  {S.groups.clearFilter}
                </button>
              )}
            </div>
          </div>
          <p className="note groups-shown">{S.groups.shownGroups(visible.length, filtered.length, groups.length, filtering)}</p>
          {filtered.length === 0 ? (
            <p className="note">{S.groups.noMatch(query.trim())}</p>
          ) : (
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
                        <p className="note">{isDefaultKeep(selection, g) ? g.keepReason : S.groups.keepChosen}</p>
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
                                {marked && !needsRescan && (
                                  <button aria-label={S.groups.keepThisFile(m.path)} onClick={() => onKeep(g, m.id)}>
                                    {S.groups.keepThis}
                                  </button>
                                )}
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
          )}
          {filtered.length > limit && (
            <p className="note groups-more">
              <button onClick={() => setLimit((n) => n + PAGE)}>{S.groups.moreGroups(visible.length, filtered.length)}</button>
            </p>
          )}
          <footer className="bar">
            <span>
              {S.groups.selected(marked)} · {formatBytes(estimateReclaim(groups, selection))}
            </span>
            <button className="primary" disabled={needsRescan} onClick={onToPlan}>
              {S.groups.toPlan}
            </button>
          </footer>
        </>
      )}
    </section>
  );
}
