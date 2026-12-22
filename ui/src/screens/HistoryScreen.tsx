import { useCallback, useEffect, useState } from "react";
import type { Api } from "../api";
import { formatDate } from "../format";
import { ConfirmDialog } from "../ConfirmDialog";
import { DataTable } from "../ui/DataTable";
import { S } from "../strings";
import type { BatchDto, BatchFileDto } from "../types";
import { CancelBatch } from "./CancelBatch";

const UNDOABLE = new Set(["done", "done_with_issues", "partially_undone", "interrupted", "cancelled"]);

export function HistoryScreen({ api, onError, onUndone }: { api: Api; onError: (e: unknown) => void; onUndone: () => void }) {
  const [batches, setBatches] = useState<BatchDto[] | null>(null);
  const [notes, setNotes] = useState<Record<number, string>>({});
  const [busy, setBusy] = useState(false);
  const [failed, setFailed] = useState(false);
  const [noteFocus, setNoteFocus] = useState<number | null>(null);
  /** The batch waiting for the answer to "undo?". */
  const [asking, setAsking] = useState<BatchDto | null>(null);
  const [open, setOpen] = useState<{ id: number; files: BatchFileDto[] } | null>(null);

  const showFiles = async (id: number) => {
    if (open?.id === id) return setOpen(null);
    try {
      setOpen({ id, files: await api.batchFiles(id) });
    } catch (e) {
      onError(e);
    }
  };

  const load = useCallback(async () => {
    setFailed(false);
    try {
      setBatches((await api.history()).batches);
    } catch (e) {
      setFailed(true);
      onError(e);
    }
  }, [api, onError]);

  useEffect(() => {
    void load();
  }, [load]);

  // the undo button may disappear: send the keyboard user to the note that reports the result
  useEffect(() => {
    if (noteFocus !== null) document.getElementById(`undo-note-${noteFocus}`)?.focus();
  }, [noteFocus, notes]);

  const undo = async (id: number) => {
    if (busy) return;
    setBusy(true);
    try {
      const r = await api.undo(id);
      onUndone();
      setNotes((n) => ({ ...n, [id]: S.history.undone(r.restored, r.skipped) }));
      setNoteFocus(id);
      setOpen(null); // its states are old now
      await load();
    } catch (e) {
      onError(e);
    } finally {
      setBusy(false);
    }
  };

  return (
    <section aria-labelledby="history-title">
      <h2 id="history-title">{S.history.title}</h2>
      <p className="note">{S.history.undoWarning}</p>
      <p className="note">{S.history.moveWarning}</p>
      {busy && (
        <p className="note">
          {S.batch.undoing} <CancelBatch api={api} onError={onError} />
        </p>
      )}
      {batches === null ? (
        failed ? (
          <p className="warn">
            {S.history.loadFailed} <button onClick={load}>{S.history.retry}</button>
          </p>
        ) : (
          <p className="note">{S.history.loading}</p>
        )
      ) : batches.length === 0 ? (
        <p className="note">{S.history.empty}</p>
      ) : (
        <ul className="batches">
          {batches.map((b) => (
            <li key={b.id}>
              <header>
                <strong>{S.history.batch(b.id)}</strong>
                <span>{formatDate(b.createdAtSecs)}</span>
                <span className="badge ext">{S.history.kind[b.kind] ?? b.kind}</span>
                <span className="badge">{S.history.status[b.status] ?? b.status}</span>
              </header>
              <p className="note">
                {Object.entries(b.counts)
                  .map(([k, v]) => `${S.history.counts[k] ?? k}: ${v}`)
                  .join(" · ")}
              </p>
              {b.status === "interrupted" && <p className="warn">{S.history.unfinished}</p>}
              {notes[b.id] && (
                <p className="positive" role="status" id={`undo-note-${b.id}`} tabIndex={-1}>
                  {notes[b.id]}
                </p>
              )}
              <div className="row">
                <button aria-expanded={open?.id === b.id} aria-label={S.history.filesOf(open?.id === b.id ? S.history.hideFiles : S.history.showFiles, S.history.batch(b.id))} onClick={() => void showFiles(b.id)}>
                  {open?.id === b.id ? S.history.hideFiles : S.history.showFiles}
                </button>
                {UNDOABLE.has(b.status) && (
                  <button aria-label={`${S.history.undo} ${S.history.batch(b.id)}`} disabled={busy} onClick={() => setAsking(b)}>
                    {S.history.undo}
                  </button>
                )}
              </div>
              {open?.id === b.id && (
                <DataTable
                  rows={open.files}
                  rowKey={(f) => `${f.from}>${f.to ?? ""}`}
                  columns={[
                    { header: S.history.colFrom, cell: (f) => <code>{f.from}</code> },
                    { header: S.history.colTo, cell: (f) => (f.to === null ? S.history.bin : <code>{f.to}</code>) },
                    { header: S.history.colState, cell: (f) => S.history.counts[f.state] ?? f.state },
                  ]}
                />
              )}
            </li>
          ))}
        </ul>
      )}
      {asking && (
        <ConfirmDialog
          title={S.history.undoTitle(S.history.batch(asking.id))}
          message={S.history.undoMessage(asking.counts.done ?? asking.total)}
          confirmLabel={S.history.undo}
          onConfirm={() => void undo(asking.id)}
          onClose={() => setAsking(null)}
        />
      )}
    </section>
  );
}
