import { useState } from "react";
import type { Api } from "../api";
import { baseName, formatBytes } from "../format";
import { S } from "../strings";
import type { ApplyResultDto, MoveItemDto, MovePlanDto } from "../types";

interface Props {
  api: Api;
  items: MoveItemDto[];
  selectedCount: number;
  onError: (e: unknown) => void;
  onMoved: () => void;
}

/** Destination folder, preview, confirmation and result of a move. Nothing moves before Confirm. */
export function MovePanel({ api, items, selectedCount, onError, onMoved }: Props) {
  const [dest, setDest] = useState<string | null>(null);
  const [plan, setPlan] = useState<MovePlanDto | null>(null);
  const [confirming, setConfirming] = useState(false);
  const [busy, setBusy] = useState(false);
  const [result, setResult] = useState<ApplyResultDto | null>(null);
  const [undoNote, setUndoNote] = useState<string | null>(null);

  // The saved folder is loaded lazily the first time the panel needs it.
  const destRoot = async (): Promise<string> => {
    if (dest !== null) return dest;
    const s = await api.settings();
    setDest(s.destRoot);
    return s.destRoot;
  };

  const pick = async () => {
    try {
      const d = await api.pickFolder();
      if (!d) return;
      setDest(d);
      setPlan(null);
      const s = await api.settings();
      await api.saveSettings({ ...s, destRoot: d });
    } catch (e) {
      onError(e);
    }
  };

  const preview = async () => {
    setResult(null);
    setUndoNote(null);
    try {
      const d = await destRoot();
      if (!d) {
        onError({ code: "bad_dest", message: S.organize.noDest });
        return;
      }
      setPlan(await api.previewMove(d, items));
    } catch (e) {
      onError(e);
    }
  };

  const apply = async () => {
    setConfirming(false);
    setBusy(true);
    try {
      const r = await api.applyMove(dest ?? "", items);
      setResult(r);
      setPlan(null);
      onMoved();
    } catch (e) {
      onError(e);
    } finally {
      setBusy(false);
    }
  };

  const undo = async (id: number) => {
    try {
      const r = await api.undo(id);
      setUndoNote(S.organize.undone(r.restored, r.skipped));
      onMoved();
    } catch (e) {
      onError(e);
    }
  };

  const planned = plan?.ops.filter((o) => o.status === "planned") ?? [];
  const blocked = plan?.ops.filter((o) => o.status === "blocked") ?? [];
  return (
    <section aria-labelledby="move-title" className="move-panel">
      <h3 id="move-title">{S.organize.moveTitle}</h3>
      <div className="row">
        <span>{S.organize.destRoot}:</span>
        <code>{dest || S.organize.noDest}</code>
        <button onClick={pick}>{S.organize.pick}</button>
      </div>
      <p className="note">{S.organize.previewFor(selectedCount)}</p>
      <button disabled={items.length === 0 || busy} onClick={preview}>
        {S.organize.preview}
      </button>
      {plan && (
        <div>
          <p className="summary">
            {S.organize.summary(plan.plannedCount, plan.blockedCount, plan.renamedCount, plan.crossVolumeCount, formatBytes(plan.totalBytes))}
          </p>
          {plan.crossVolumeCount > 0 && <p className="warn">{S.organize.crossNote}</p>}
          {planned.length > 0 && (
            <table>
              <thead>
                <tr>
                  <th>{S.organize.col.from}</th>
                  <th>{S.organize.col.to}</th>
                  <th>{S.organize.col.note}</th>
                </tr>
              </thead>
              <tbody>
                {planned.slice(0, 200).map((o) => (
                  <tr key={o.fileId}>
                    <td title={o.from}>{baseName(o.from)}</td>
                    <td>
                      <code>{o.to}</code>
                    </td>
                    <td>{[o.renamed && S.organize.renamed, o.crossVolume && S.organize.cross].filter(Boolean).join(", ")}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
          {blocked.length > 0 && (
            <ul className="blocked">
              {blocked.map((o) => (
                <li key={o.fileId}>
                  {baseName(o.from) || o.to}: {S.organize.reason[o.reason ?? ""] ?? o.reason}
                </li>
              ))}
            </ul>
          )}
          <button className="primary" disabled={plan.plannedCount === 0 || busy} onClick={() => setConfirming(true)}>
            {S.organize.apply}
          </button>
        </div>
      )}
      {busy && <p className="note">{S.organize.moving}</p>}
      {result && (
        <div>
          <p className="positive">{S.organize.result(result.done, result.skipped, result.failed, result.blocked)}</p>
          <button onClick={() => undo(result.batchId)}>{S.organize.undo}</button>
        </div>
      )}
      {undoNote && <p className="positive">{undoNote}</p>}
      {confirming && plan && (
        <div className="modal" role="dialog" aria-modal="true" aria-label={S.organize.confirmTitle}>
          <div className="modal-box">
            <h3>{S.organize.confirmTitle}</h3>
            <p>{S.organize.confirmText(plan.plannedCount)}</p>
            <div className="row">
              <button onClick={() => setConfirming(false)}>{S.organize.cancel}</button>
              <button className="primary" onClick={apply}>
                {S.organize.confirm}
              </button>
            </div>
          </div>
        </div>
      )}
    </section>
  );
}
