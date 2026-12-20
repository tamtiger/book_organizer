import { useEffect, useRef, useState } from "react";
import type { Api } from "../api";
import { Modal } from "../Modal";
import { formatBytes } from "../format";
import { canApply, plannedBytes, toDtos, type Selection } from "../selection";
import { S } from "../strings";
import type { ApplyResultDto, PlanDto, UndoResultDto } from "../types";
import { CancelBatch } from "./CancelBatch";
import { useFocusWhen } from "../useFocus";
import { rejectedBeforeRunning } from "../useStale";

interface Props {
  api: Api;
  selection: Selection;
  onError: (e: unknown) => void;
  /** Apply finished: the marks are spent. */
  onApplied: () => void;
  /** Apply threw: files may have moved, but the marks stay. */
  onApplyFailed: () => void;
  onUndone: () => void;
  /** False while another screen is shown: no new preview is requested, the rest of the state stays. */
  active: boolean;
  onGoHistory: () => void;
  /** Bumped when a scan or an undo elsewhere made the plan obsolete; ignored while a result is shown. */
  version: number;
}

export function PlanScreen({ api, selection, onError, onApplied, onApplyFailed, onUndone, active, onGoHistory, version }: Props) {
  const [plan, setPlan] = useState<PlanDto | null>(null);
  const [stale, setStale] = useState(true);
  const [confirming, setConfirming] = useState(false);
  const [applying, setApplying] = useState(false);
  const [result, setResult] = useState<ApplyResultDto | null>(null);
  const [undone, setUndone] = useState<UndoResultDto | null>(null);
  const [undoing, setUndoing] = useState(false);
  const frozen = useRef<Selection | null>(null);
  const resultTitle = useRef<HTMLHeadingElement>(null);
  // after Apply and after undo the confirming button is gone: keep the keyboard user in the result
  useFocusWhen(resultTitle, result);
  useFocusWhen(resultTitle, undone);
  const [replan, setReplan] = useState(0);
  const cb = useRef({ onError, onApplied, onApplyFailed, onUndone });
  cb.current = { onError, onApplied, onApplyFailed, onUndone };

  // a newer version starts the plan over, but never while the result (and its Undo) is on screen or an apply runs
  const seenVersion = useRef(version);
  useEffect(() => {
    if (seenVersion.current === version || result || applying) return;
    seenVersion.current = version;
    frozen.current = null;
    setConfirming(false);
    setPlan(null);
    setStale(true);
    setReplan((n) => n + 1);
  }, [version, result, applying]);

  const dtos = toDtos(frozen.current ?? selection);
  const key = JSON.stringify(dtos);

  // Re-plan whenever the selection changes; Apply stays disabled until the new plan arrives.
  useEffect(() => {
    if (result) return;
    setStale(true);
    if (!active) return;
    let cancelled = false;
    if (dtos.length === 0) {
      setPlan(null);
      return;
    }
    api
      .preview(dtos)
      .then((p) => {
        if (cancelled) return;
        setPlan(p);
        setStale(false);
      })
      .catch((e) => {
        if (cancelled) return;
        setPlan(null);
        cb.current.onError(e);
      });
    return () => {
      cancelled = true;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [api, key, result, active, replan]);

  const apply = async () => {
    setConfirming(false);
    setApplying(true);
    frozen.current = selection;
    try {
      const r = await api.apply(dtos);
      setResult(r);
      cb.current.onApplied();
    } catch (e) {
      frozen.current = null;
      // a request refused before it ran changed nothing: no lock, the marks stay usable
      if (!rejectedBeforeRunning(e)) cb.current.onApplyFailed(); // files may already have moved: lock the list, keep the marks
      setReplan((n) => n + 1); // the plan is re-checked against the disk
      cb.current.onError(e);
    } finally {
      setApplying(false);
    }
  };

  // leave the result (a scan or an undo may have made it old) and plan again from the current marks
  const newPlan = () => {
    frozen.current = null;
    setResult(null);
    setUndone(null);
    setConfirming(false);
    setPlan(null);
    setStale(true);
    setReplan((n) => n + 1);
  };

  const undo = async () => {
    if (!result || undoing) return;
    setUndoing(true);
    try {
      setUndone(await api.undo(result.batchId));
      cb.current.onUndone();
    } catch (e) {
      onError(e);
    } finally {
      setUndoing(false);
    }
  };

  if (result) {
    return (
      <section aria-labelledby="plan-title">
        <h2 id="plan-title" tabIndex={-1} ref={resultTitle}>
          {S.plan.result}
        </h2>
        <div role="status">
          <p>{S.plan.resultLine(result.done, result.skipped, result.failed, result.blocked)}</p>
          {result.cancelled && <p className="warn">{S.batch.cancelledNote}</p>}
          {undone && <p className="positive">{S.history.undone(undone.restored, undone.skipped)}</p>}
        </div>
        {undoing && <CancelBatch api={api} onError={onError} />}
        {undone ? null : (
          <div className="row">
            {result.done > 0 && (
              <button disabled={undoing} onClick={undo}>
                {S.plan.undoNow}
              </button>
            )}
            <button onClick={onGoHistory}>{S.nav.history}</button>
          </div>
        )}
        {!undoing && (
          <div className="row">
            <button onClick={newPlan}>{S.plan.newPlan}</button>
          </div>
        )}
        <p className="note">{S.history.undoWarning}</p>
      </section>
    );
  }

  const blocked = plan?.ops.filter((o) => o.status === "blocked") ?? [];
  const planned = plan?.ops.filter((o) => o.status === "planned") ?? [];

  return (
    <section aria-labelledby="plan-title">
      <h2 id="plan-title">{S.plan.title}</h2>
      <p className="note">{S.plan.binNote}</p>
      {dtos.length === 0 ? (
        <p className="note">{S.plan.empty}</p>
      ) : stale || !plan ? (
        <p className="note">{S.plan.stale}</p>
      ) : (
        <>
          <p className="summary">{S.plan.summary(plan.plannedCount, formatBytes(plannedBytes(plan)))}</p>
          <table>
            <thead>
              <tr>
                <th>{S.plan.col.path}</th>
                <th>{S.plan.col.size}</th>
                <th>{S.plan.col.status}</th>
              </tr>
            </thead>
            <tbody>
              {planned.map((o) => (
                <tr key={o.id}>
                  <td>
                    <code>{o.path}</code>
                  </td>
                  <td>{formatBytes(o.size)}</td>
                  <td>{S.plan.planned}</td>
                </tr>
              ))}
            </tbody>
          </table>
          {blocked.length > 0 && (
            <div className="blocked">
              <h3>{S.plan.blockedTitle}</h3>
              <ul>
                {blocked.map((o) => (
                  <li key={o.id}>
                    <code>{o.path}</code> — {S.block[o.blockReason ?? ""] ?? S.plan.blocked}
                  </li>
                ))}
              </ul>
            </div>
          )}
        </>
      )}
      <div className="row">
        {applying && <CancelBatch api={api} onError={onError} />}
        <button className="primary" disabled={!canApply(plan, stale) || applying} onClick={() => setConfirming(true)}>
          {applying ? S.plan.applying : S.plan.apply}
        </button>
      </div>
      {confirming && plan && (
        <Modal labelledBy="confirm-title" onClose={() => setConfirming(false)}>
          <h3 id="confirm-title">{S.plan.confirmTitle}</h3>
          <p>{S.plan.confirmText(plan.plannedCount)}</p>
          <div className="row">
            <button className="primary" onClick={apply}>
              {S.plan.confirm}
            </button>
            <button data-autofocus onClick={() => setConfirming(false)}>
              {S.plan.cancel}
            </button>
          </div>
        </Modal>
      )}
    </section>
  );
}
