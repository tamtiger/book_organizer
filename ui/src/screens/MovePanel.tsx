import { useEffect, useRef, useState } from "react";
import type { Api } from "../api";
import { Modal } from "../Modal";
import { baseName, dirName, formatBytes, shortFolder } from "../format";
import { DataTable } from "../ui/DataTable";
import { S } from "../strings";
import type { ApplyResultDto, MoveItemDto, MovePlanDto } from "../types";
import { CancelBatch } from "./CancelBatch";
import { useFocusWhen } from "../useFocus";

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
  const [excluded, setExcluded] = useState<Set<number>>(new Set());
  const [onlyBlocked, setOnlyBlocked] = useState(false);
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
    setExcluded(new Set());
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
    setExcluded(new Set());
    setOnlyBlocked(false);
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
      const r = await api.applyMove(dest ?? "", items.filter((i) => !excluded.has(i.fileId)));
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

  const blocked = plan?.ops.filter((o) => o.status === "blocked") ?? [];
  const chosen = plan?.ops.filter((o) => o.status === "planned" && !excluded.has(o.fileId)).length ?? 0;
  const toggle = (id: number) =>
    setExcluded((cur) => {
      const next = new Set(cur);
      if (!next.delete(id)) next.add(id);
      return next;
    });
  /** A destination below the chosen folder reads as its topic path. */
  const destFolder = (to: string) => {
    const folder = dirName(to);
    const root = (dest ?? "").replace(/[\\/]+$/, "");
    return root && folder.toLowerCase().startsWith(`${root.toLowerCase()}\\`) ? folder.slice(root.length + 1) : shortFolder(folder);
  };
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
          {blocked.length > 0 && (
            <label>
              <input type="checkbox" checked={onlyBlocked} onChange={(e) => setOnlyBlocked(e.target.checked)} /> {S.organize.onlyBlocked}
            </label>
          )}
          <DataTable
            rows={onlyBlocked && blocked.length > 0 ? blocked : plan.ops}
            rowKey={(o) => o.fileId}
            columns={[
              {
                header: S.organize.col.use,
                cell: (o) => (
                  <input
                    type="checkbox"
                    aria-label={S.organize.useRow(baseName(o.from))}
                    disabled={o.status !== "planned" || busy}
                    checked={o.status === "planned" && !excluded.has(o.fileId)}
                    onChange={() => toggle(o.fileId)}
                  />
                ),
              },
              { header: S.organize.col.name, cell: (o) => <span className="clamp">{baseName(o.from)}</span> },
              {
                header: S.organize.col.from,
                cell: (o) => (
                  <span className="clamp" title={o.from}>
                    {shortFolder(dirName(o.from))}
                  </span>
                ),
              },
              {
                header: S.organize.col.to,
                cell: (o) =>
                  o.status === "planned" ? (
                    <span className="clamp" title={o.to}>
                      {destFolder(o.to)}
                    </span>
                  ) : (
                    "—"
                  ),
              },
              {
                header: S.organize.col.note,
                cell: (o) =>
                  o.status === "blocked"
                    ? (S.organize.reason[o.reason ?? ""] ?? o.reason)
                    : [o.renamed && `${S.organize.renamed}: ${baseName(o.to)}`, o.crossVolume && S.organize.cross].filter(Boolean).join(", "),
              },
            ]}
          />
          <button className="primary" disabled={chosen === 0 || busy} onClick={() => setConfirming(true)}>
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
          <p>{S.organize.confirmText(chosen)}</p>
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
