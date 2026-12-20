import { useEffect, useRef, useState } from "react";
import type { Api } from "../api";
import { Modal } from "../Modal";
import { baseName, formatBytes } from "../format";
import { S } from "../strings";
import type { ApplyResultDto, MoveItemDto, MovePlanDto } from "../types";
import { CancelBatch } from "./CancelBatch";
import { useFocusWhen } from "../useFocus";

const ROWS = 200;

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
  const [undoing, setUndoing] = useState(false);
  const [undone, setUndone] = useState(false);
  const [rows, setRows] = useState(ROWS);
  const resultTitle = useRef<HTMLHeadingElement>(null);
  useFocusWhen(resultTitle, result);
  useFocusWhen(resultTitle, undoNote);

  // A plan belongs to the exact files it was made for: a different selection makes it stale.
  const itemsKey = JSON.stringify(items);
  const seq = useRef(0); // a preview still in flight when the selection or folder changes is dropped
  useEffect(() => {
    seq.current++;
    setPlan(null);
    setConfirming(false);
    setRows(ROWS);
  }, [itemsKey]);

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
      seq.current++;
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
    setUndone(false);
    setRows(ROWS);
    const mine = ++seq.current;
    try {
      const d = await destRoot();
      if (!d) {
        onError({ code: "bad_dest", message: S.organize.noDest });
        return;
      }
      const p = await api.previewMove(d, items);
      if (mine === seq.current) setPlan(p);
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
    if (undoing) return;
    setUndoing(true);
    try {
      const r = await api.undo(id);
      setUndoNote(S.organize.undone(r.restored, r.skipped));
      setUndone(true);
      onMoved();
    } catch (e) {
      onError(e);
    } finally {
      setUndoing(false);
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
      <p className="note">{S.organize.previewFor(items.length)}</p>
      {selectedCount > items.length && <p className="warn">{S.organize.unassignedSkipped(selectedCount - items.length)}</p>}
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
                {planned.slice(0, rows).map((o) => (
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
          {planned.length > rows && (
            <p className="note">
              {S.organize.rowsShown(rows, planned.length)}{" "}
              <button onClick={() => setRows((n) => n + ROWS)}>{S.organize.moreRows}</button>
            </p>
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
      {busy && (
        <p className="note">
          {S.organize.moving} <CancelBatch api={api} onError={onError} />
        </p>
      )}
      {result && (
        <div>
          <h4 tabIndex={-1} ref={resultTitle}>
            {S.organize.resultTitle}
          </h4>
          <div role="status">
            <p className="positive">{S.organize.result(result.done, result.skipped, result.failed, result.blocked)}</p>
            {result.cancelled && <p className="warn">{S.batch.cancelledNote}</p>}
            {undoNote && <p className="positive">{undoNote}</p>}
          </div>
          {!undone && result.done > 0 && (
            <button disabled={undoing} onClick={() => undo(result.batchId)}>
              {S.organize.undo}
            </button>
          )}
          {undoing && <CancelBatch api={api} onError={onError} />}
        </div>
      )}
      {confirming && plan && (
        <Modal label={S.organize.confirmTitle} onClose={() => setConfirming(false)}>
          <h3>{S.organize.confirmTitle}</h3>
          <p>{S.organize.confirmText(plan.plannedCount)}</p>
          <div className="row">
            <button data-autofocus onClick={() => setConfirming(false)}>
              {S.organize.cancel}
            </button>
            <button className="primary" onClick={apply}>
              {S.organize.confirm}
            </button>
          </div>
        </Modal>
      )}
    </section>
  );
}
