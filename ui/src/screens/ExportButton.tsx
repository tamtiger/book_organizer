import { useState } from "react";
import type { Api } from "../api";
import { S } from "../strings";
import type { SuggestionFilterDto } from "../types";

interface Props {
  api: Api;
  kind: "books" | "duplicates";
  filter?: SuggestionFilterDto | null;
  onError: (e: unknown) => void;
}

/** Asks where to save (the save dialog confirms overwriting), then writes the CSV. */
export function ExportButton({ api, kind, filter = null, onError }: Props) {
  const [note, setNote] = useState<string | null>(null);
  const run = async () => {
    setNote(null);
    try {
      const dest = await api.pickSaveFile(S.exportCsv.defaultName[kind] ?? S.exportCsv.fallbackName);
      if (!dest) return;
      const r = await api.exportCsv(kind, dest, filter, true);
      setNote(S.exportCsv.done(r.rows));
    } catch (e) {
      onError(e);
    }
  };
  return (
    <span className="export">
      <button onClick={run}>{S.exportCsv[kind]}</button>
      {note && <span className="positive"> {note}</span>}
    </span>
  );
}
