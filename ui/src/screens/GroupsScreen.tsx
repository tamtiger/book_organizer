import { formatBytes } from "../format";
import { canMark, estimateReclaim, isDefaultKeep, isMarked, markedCount, type Selection } from "../selection";
import { S } from "../strings";
import type { GroupDto } from "../types";

interface Props {
  groups: GroupDto[] | null;
  selection: Selection;
  needsRescan: boolean;
  onToggle: (g: GroupDto, memberId: number) => void;
  onKeep: (g: GroupDto, memberId: number) => void;
  onGoScan: () => void;
  onToPlan: () => void;
}

// This screen only marks files for the plan. It has no delete or move action.
export function GroupsScreen({ groups, selection, needsRescan, onToggle, onKeep, onGoScan, onToPlan }: Props) {
  if (groups === null) {
    return (
      <section>
        <h2>{S.groups.title}</h2>
        <p className="note">{S.groups.notScanned}</p>
      </section>
    );
  }
  const marked = markedCount(selection);
  return (
    <section aria-labelledby="groups-title">
      <h2 id="groups-title">{S.groups.title}</h2>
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
          <ul className="groups">
            {groups.map((g) => (
              <li key={g.id} className="group">
                <header>
                  <strong>{S.groups.copies(g.members.length)}</strong>
                  <span>{formatBytes(g.size)}</span>
                  <span>
                    {S.groups.reclaim}: {formatBytes(g.reclaimableBytes)}
                  </span>
                </header>
                <p className="note">{isDefaultKeep(selection, g) ? g.keepReason : S.groups.keepChosen}</p>
                <ul>
                  {g.members.map((m) => {
                    const marked = isMarked(selection, g, m.id);
                    const allowed = canMark(selection, g, m.id);
                    return (
                      <li key={m.id}>
                        <label>
                          <input type="checkbox" aria-label={S.groups.markFile(m.path)} checked={marked} disabled={!allowed || needsRescan} onChange={() => onToggle(g, m.id)} />
                          <span>{S.groups.mark}</span>
                        </label>
                        <code>{m.path}</code>
                        {m.ext && <span className="badge ext">{m.ext.toUpperCase()}</span>}
                        {!marked && <span className="badge">{S.groups.keep}</span>}
                        {marked && !needsRescan && (
                          <button aria-label={S.groups.keepThisFile(m.path)} onClick={() => onKeep(g, m.id)}>
                            {S.groups.keepThis}
                          </button>
                        )}
                        {!allowed && !needsRescan && <span className="note">{S.groups.cannotMark}</span>}
                      </li>
                    );
                  })}
                </ul>
              </li>
            ))}
          </ul>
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
