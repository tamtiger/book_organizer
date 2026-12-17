import { useState } from "react";
import type { Api } from "../api";
import { S } from "../strings";

/** Shown only while an apply, move, rename or undo batch runs; stops it between files. */
export function CancelBatch({ api, onError }: { api: Api; onError: (e: unknown) => void }) {
  const [asked, setAsked] = useState(false);
  const cancel = async () => {
    setAsked(true);
    try {
      await api.batchCancel();
    } catch (e) {
      setAsked(false);
      onError(e);
    }
  };
  return (
    <span className="row">
      <button disabled={asked} onClick={cancel}>
        {S.batch.cancel}
      </button>
      {asked && <span className="note">{S.batch.cancelRequested}</span>}
    </span>
  );
}
