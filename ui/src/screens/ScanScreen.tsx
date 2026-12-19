import { useEffect, useRef, useState } from "react";
import type { Api } from "../api";
import { isErrorDto } from "../api";
import { S } from "../strings";
import type { ProgressDto, ScanResultDto } from "../types";

interface Props {
  api: Api;
  onError: (e: unknown) => void;
  /** `manual` = the user pressed scan; false for a scan nobody asked for (the folder watcher). */
  onScanned: (manual: boolean) => Promise<void> | void;
  onViewGroups: () => void;
}

export function ScanScreen({ api, onError, onScanned, onViewGroups }: Props) {
  const [roots, setRoots] = useState<string[]>([]);
  const [draft, setDraft] = useState("");
  const [excludes, setExcludes] = useState("");
  const [running, setRunning] = useState(false);
  const [progress, setProgress] = useState<ProgressDto | null>(null);
  const [result, setResult] = useState<ScanResultDto | null>(null);
  const cb = useRef({ onError, onScanned });
  cb.current = { onError, onScanned };
  // set when this screen starts a scan, consumed by the scan's end (finished or failed)
  const manualScan = useRef(false);
  // synchronous guard: two clicks before React re-renders must start only one scan
  const starting = useRef(false);

  useEffect(() => {
    let off: (() => void) | undefined;
    let disposed = false;
    void api
      .onScan({
        onProgress: setProgress,
        onFinished: (r) => {
          starting.current = false;
          setRunning(false);
          setResult(r);
          const manual = manualScan.current;
          manualScan.current = false;
          if (r.status === "completed") void cb.current.onScanned(manual);
        },
        onFailed: (e) => {
          starting.current = false;
          manualScan.current = false;
          setRunning(false);
          cb.current.onError(e);
        },
      })
      .then((unsub) => {
        if (disposed) unsub();
        else off = unsub;
      })
      .catch((e: unknown) => {
        if (!disposed) cb.current.onError(isErrorDto(e) ? e : { code: "scan_listen", message: S.errors.scanListen });
      });
    return () => {
      disposed = true;
      off?.();
    };
  }, [api]);

  const addRoot = (p: string) => {
    const path = p.trim();
    if (path && !roots.includes(path)) setRoots([...roots, path]);
    setDraft("");
  };

  const start = async () => {
    if (starting.current) return;
    starting.current = true;
    setResult(null);
    setProgress(null);
    setRunning(true);
    manualScan.current = true;
    try {
      await api.scanStart(
        roots,
        excludes.split("\n").map((l) => l.trim()).filter(Boolean),
      );
    } catch (e) {
      starting.current = false;
      manualScan.current = false;
      setRunning(false);
      onError(e);
    }
  };

  const pick = async () => {
    try {
      const p = await api.pickFolder();
      if (p) addRoot(p);
    } catch (e) {
      onError(e);
    }
  };

  return (
    <section aria-labelledby="scan-title">
      <h2 id="scan-title">{S.scan.title}</h2>
      <p className="note">{S.scan.readOnlyNote}</p>
      <div className="row">
        <input
          aria-label={S.scan.rootPlaceholder}
          placeholder={S.scan.rootPlaceholder}
          value={draft}
          disabled={running}
          onChange={(e) => setDraft(e.target.value)}
          onKeyDown={(e) => e.key === "Enter" && addRoot(draft)}
        />
        <button disabled={running || !draft.trim()} onClick={() => addRoot(draft)}>
          {S.scan.add}
        </button>
        <button disabled={running} onClick={pick}>
          {S.scan.pick}
        </button>
      </div>
      {roots.length === 0 ? (
        <p className="note">{S.scan.noRoots}</p>
      ) : (
        <ul className="roots">
          {roots.map((r) => (
            <li key={r}>
              <code>{r}</code>
              <button disabled={running} aria-label={`${S.scan.remove} ${r}`} onClick={() => setRoots(roots.filter((x) => x !== r))}>
                {S.scan.remove}
              </button>
            </li>
          ))}
        </ul>
      )}
      <label className="block">
        {S.scan.excludes}
        <textarea rows={3} value={excludes} disabled={running} onChange={(e) => setExcludes(e.target.value)} />
      </label>
      <div className="row">
        <button className="primary" disabled={running || roots.length === 0} onClick={start}>
          {running ? S.scan.running : S.scan.start}
        </button>
        {running && <button onClick={() => void api.scanCancel().catch(onError)}>{S.scan.cancel}</button>}
      </div>
      {progress && (
        <div className="progress" aria-live="polite">
          <strong>{S.scan.phase[progress.phase]}</strong>
          <dl>
            <dt>{S.scan.seen}</dt>
            <dd>{progress.filesSeen.toLocaleString("vi-VN")}</dd>
            <dt>{S.scan.hashed}</dt>
            <dd>{progress.filesHashed.toLocaleString("vi-VN")}</dd>
            <dt>{S.scan.errors}</dt>
            <dd>{progress.errors.toLocaleString("vi-VN")}</dd>
          </dl>
        </div>
      )}
      {result && !running && (
        <div className="done">
          <p>{result.status === "completed" ? S.scan.finished : S.scan.cancelledMsg}</p>
          {result.status === "completed" && <button onClick={onViewGroups}>{S.scan.viewGroups}</button>}
        </div>
      )}
    </section>
  );
}
