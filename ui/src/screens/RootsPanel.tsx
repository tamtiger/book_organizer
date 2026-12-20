import { useCallback, useEffect, useState } from "react";
import type { Api } from "../api";
import { isErrorDto } from "../api";
import { Modal } from "../Modal";
import { S } from "../strings";
import type { RootDto } from "../types";

interface Props {
  api: Api;
  onError: (e: unknown) => void;
  /** A root was forgotten: the files and groups built from it are gone from the index. */
  onForgotten: () => void;
}

/** Scan folders known to the index; an offline one can be forgotten (index rows only, never files). */
export function RootsPanel({ api, onError, onForgotten }: Props) {
  const [roots, setRoots] = useState<RootDto[] | null>(null);
  const [asking, setAsking] = useState<RootDto | null>(null);
  const [online, setOnline] = useState<number | null>(null); // root the backend refused to forget

  const load = useCallback(async () => {
    try {
      setRoots(await api.listRoots());
    } catch (e) {
      onError(e);
    }
  }, [api, onError]);

  useEffect(() => {
    void load();
  }, [load]);

  const forget = async (r: RootDto) => {
    setAsking(null);
    setOnline(null);
    try {
      await api.forgetRoot(r.id);
    } catch (e) {
      if (isErrorDto(e) && e.code === "root_online") {
        setOnline(r.id);
        void load(); // the folder came back: show it as online
      } else onError(e);
      return;
    }
    await load();
    onForgotten();
  };

  return (
    <fieldset>
      <legend>{S.roots.title}</legend>
      {roots === null ? (
        <p className="note">{S.roots.loading}</p>
      ) : roots.length === 0 ? (
        <p className="note">{S.roots.empty}</p>
      ) : (
        <ul>
          {roots.map((r) => (
            <li key={r.id}>
              <code>{r.path}</code>
              {!r.online && <span className="badge">{S.roots.offline}</span>}
              {!r.online && (
                <button aria-label={S.roots.forgetLabel(r.path)} onClick={() => setAsking(r)}>
                  {S.roots.forget}
                </button>
              )}
              {online === r.id && (
                <span role="alert" className="error">
                  {S.roots.online}
                </span>
              )}
            </li>
          ))}
        </ul>
      )}
      {asking && (
        <Modal labelledBy="forget-root-title" onClose={() => setAsking(null)}>
          <h3 id="forget-root-title">{S.roots.confirmTitle}</h3>
          <p>{S.roots.confirmText(asking.path)}</p>
          <div className="row">
            <button className="primary" onClick={() => void forget(asking)}>
              {S.roots.confirm}
            </button>
            <button data-autofocus onClick={() => setAsking(null)}>
              {S.roots.cancel}
            </button>
          </div>
        </Modal>
      )}
    </fieldset>
  );
}
