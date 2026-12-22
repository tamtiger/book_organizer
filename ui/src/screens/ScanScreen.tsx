import { useEffect, useRef, useState } from "react";
import type { Api } from "../api";
import { isErrorDto } from "../api";
import { S } from "../strings";
import { ScanSummary } from "./ScanSummary";
import type { ProgressDto, ScanResultDto } from "../types";

interface Props {
  api: Api;
  onError: (e: unknown) => void;
  /** `manual` = the user pressed scan; false for a scan nobody asked for (the folder watcher). */
  onScanned: (manual: boolean) => Promise<void> | void;
  onViewGroups: () => void;
}

/** A drive path (C:\\ or C:/) or a network share (\\\\server\\share). */
const ABSOLUTE = /^([A-Za-z]:[\\/]|\\\\|\/\/)/;
/** Windows paths ignore case and a trailing separator. */
const norm = (p: string) => p.replace(/\//g, "\\").replace(/\\+$/, "").toLowerCase();
const sameRoot = (a: string, b: string) => norm(a) === norm(b);

export function ScanScreen({ api, onError, onScanned, onViewGroups }: Props) {
  const [roots, setRoots] = useState<string[]>([]);
  const [draft, setDraft] = useState("");
  const [rootWarn, setRootWarn] = useState<string | null>(null);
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

  // Folders unreachable at the last check, by normalised path.
  const [offline, setOffline] = useState<Set<string>>(new Set());

  // After a restart the last scan's folders are listed again; anything typed meanwhile wins.
  useEffect(() => {
    let disposed = false;
    void Promise.all([api.lastScan(), api.listRoots()])
      .then(([last, known]) => {
        if (disposed) return;
        setRoots((cur) => (cur.length > 0 ? cur : last.roots));
        setExcludes((cur) => (cur ? cur : last.excludes.join("\n")));
        setOffline(new Set(known.filter((r) => !r.online).map((r) => norm(r.path))));
      })
      .catch((e: unknown) => {
        if (!disposed) cb.current.onError(e);
      });
    return () => {
      disposed = true;
    };
  }, [api]);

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

  const addRoot = async (p: string) => {
    const path = p.trim();
    if (!path) return;
    if (!ABSOLUTE.test(path)) return setRootWarn(S.scan.rootRelative(path)); // the draft stays so it can be fixed
    if (roots.some((r) => sameRoot(r, path))) {
      setRootWarn(S.scan.rootExists(path));
      return setDraft("");
    }
    try {
      await api.checkRoot(path);
    } catch (e) {
      // the draft stays so it can be fixed
      if (isErrorDto(e)) return setRootWarn(e.message);
      return onError(e);
    }
    setRoots((cur) => (cur.some((r) => sameRoot(r, path)) ? cur : [...cur, path]));
    setRootWarn(null);
    // something typed while the folder was being checked stays
    setDraft((cur) => (cur.trim() === path ? "" : cur));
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
      if (p) await addRoot(p);
    } catch (e) {
      onError(e);
    }
  };

  return (
    <section aria-labelledby="scan-title" className="scan-screen">
      <h2 id="scan-title">{S.scan.title}</h2>
      <p className="note">{S.scan.readOnlyNote}</p>
      <div className="panel scan-setup">
        <div className="row">
          <input
            aria-label={S.scan.rootPlaceholder}
            placeholder={S.scan.rootPlaceholder}
            value={draft}
            disabled={running}
            onChange={(e) => {
              setDraft(e.target.value);
              setRootWarn(null);
            }}
            onKeyDown={(e) => e.key === "Enter" && void addRoot(draft)}
          />
          <button disabled={running || !draft.trim()} onClick={() => void addRoot(draft)}>
            {S.scan.add}
          </button>
          <button disabled={running} onClick={pick}>
            {S.scan.pick}
          </button>
        </div>
        {rootWarn && (
          <p role="alert" className="warn">
            {rootWarn}
          </p>
        )}
        {roots.length === 0 ? (
          <p className="note">{S.scan.noRoots}</p>
        ) : (
          <ul className="roots">
            {roots.map((r) => (
              <li key={r}>
                <code>{r}</code>
                {offline.has(norm(r)) && <span className="badge ext">{S.scan.offlineBadge}</span>}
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
      </div>
      {progress && (
        <div className="progress" aria-live="polite">
          <strong>{result && !running ? S.scan.phase[result.status === "completed" ? "done" : "cancelled"] : S.scan.phase[progress.phase]}</strong>
          <dl>
            <dt>{S.scan.seen}</dt>
            <dd>{progress.filesSeen.toLocaleString("vi-VN")}</dd>
            <dt>{S.scan.hashed}</dt>
            <dd>{progress.filesHashed.toLocaleString("vi-VN")}</dd>
            <dt>{S.scan.errors}</dt>
            <dd>{progress.errors.toLocaleString("vi-VN")}</dd>
            {progress.total > 0 && !result && (
              <>
                <dt>{S.scan.doneLabel}</dt>
                <dd>{S.scan.done(progress.done, progress.total)}</dd>
              </>
            )}
          </dl>
          {progress.total > 0 && !result && <progress aria-label={S.scan.doneLabel} max={progress.total} value={progress.done} />}
        </div>
      )}
      {result && !running && <ScanSummary api={api} result={result} onError={onError} onViewGroups={onViewGroups} />}
    </section>
  );
}
