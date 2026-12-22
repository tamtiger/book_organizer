import { useEffect, useRef, useState } from "react";
import type { Api } from "../api";
import { isErrorDto } from "../api";
import { S } from "../strings";
import type { SettingsDto } from "../types";
import { RootsPanel } from "./RootsPanel";
import { ThemeSwitch } from "./ThemeSwitch";

/** Formats the scanner knows about; the first six are on by default. */
const SCAN_FORMATS = ["pdf", "epub", "mobi", "azw3", "djvu", "chm", "txt", "docx"];
type NumKey = "nameThreshold" | "sizePct" | "maxBlock" | "watchMinutes";

interface Props {
  api: Api;
  onError: (e: unknown) => void;
  /** The rules that choose which copy to keep (preferred folders, format order) were saved with a change. */
  onKeepRulesChanged?: () => void;
  /** Called after every successful save: settings shape what other screens show. */
  onSaved?: () => void;
  /** An offline scan folder was forgotten. */
  onRootForgotten?: () => void;
}

export function SettingsScreen({ api, onError, onKeepRulesChanged, onSaved, onRootForgotten }: Props) {
  const [form, setForm] = useState<SettingsDto | null>(null);
  const [saved, setSaved] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const [badKey, setBadKey] = useState<NumKey | null>(null);
  const [extProblem, setExtProblem] = useState(false);
  const [loadFailed, setLoadFailed] = useState(false);
  const [tries, setTries] = useState(0);
  const [folderText, setFolderText] = useState("");
  const [typed, setTyped] = useState("");
  const [projectText, setProjectText] = useState("");
  // the keep rules as last loaded or saved, to tell whether a save changed them
  const keepBase = useRef<string | null>(null);
  const keepKey = (s: SettingsDto) => JSON.stringify([s.preferredRoots, s.formatOrder, s.uncategorizedFolders, s.preferScanNames]);

  useEffect(() => {
    let alive = true;
    setLoadFailed(false);
    api
      .settings()
      .then((s) => {
        if (!alive) return;
        keepBase.current = keepKey(s);
        setForm(s);
        setFolderText(s.uncategorizedFolders.join("\n"));
        setProjectText(s.projectFolders.join("\n"));
      })
      .catch((e: unknown) => {
        if (!alive) return;
        setLoadFailed(true);
        onError(e);
      });
    return () => {
      alive = false;
    };
  }, [api, onError, tries]);

  if (form === null) {
    return (
      <section>
        <h2>{S.settings.title}</h2>
        {loadFailed ? (
          <p className="warn">
            {S.settings.loadFailed} <button onClick={() => setTries((n) => n + 1)}>{S.settings.retry}</button>
          </p>
        ) : (
          <p className="note">{S.settings.loading}</p>
        )}
      </section>
    );
  }
  const change = (patch: Partial<SettingsDto>) => {
    setForm({ ...form, ...patch });
    setSaved(false);
    setProblem(null); // the message is about the old value
    setBadKey(null);
    setExtProblem(false);
  };
  const move = (i: number, d: number) => {
    const order = [...form.formatOrder];
    const j = i + d;
    if (j < 0 || j >= order.length) return;
    const a = order[i];
    const b = order[j];
    if (a === undefined || b === undefined) return;
    order[i] = b;
    order[j] = a;
    change({ formatOrder: order });
  };
  const addPreferred = (value: string) => {
    const folder = value.trim();
    if (folder && !form.preferredRoots.includes(folder)) change({ preferredRoots: [...form.preferredRoots, folder] });
    setTyped("");
  };
  const addFolder = async () => {
    try {
      const p = await api.pickFolder();
      if (p) addPreferred(p);
    } catch (e) {
      onError(e);
    }
  };
  const save = async () => {
    setProblem(null);
    setBadKey(null);
    setExtProblem(false);
    // an empty or non-numeric box is NaN, which would reach the backend as null
    const bad = (["nameThreshold", "sizePct", "maxBlock", "watchMinutes"] as NumKey[]).find((k) => !Number.isFinite(form[k]));
    if (bad) {
      setBadKey(bad);
      setProblem(S.settings.invalidField(S.settings.fieldName[bad] ?? bad));
      return;
    }
    if (![form.thresholdHigh, form.thresholdLow].every(Number.isFinite)) {
      setProblem(S.settings.invalidNumber);
      return;
    }
    if (form.scanExtensions.length === 0) {
      setExtProblem(true);
      return;
    }
    try {
      const next = await api.saveSettings(form);
      setForm(next);
      setFolderText(next.uncategorizedFolders.join("\n"));
      setProjectText(next.projectFolders.join("\n"));
      setSaved(true);
      onSaved?.();
      const changed = keepBase.current !== keepKey(next);
      keepBase.current = keepKey(next);
      if (changed) onKeepRulesChanged?.();
    } catch (e) {
      if (isErrorDto(e) && e.code === "bad_settings") setProblem(e.message);
      else onError(e);
    }
  };
  const toggleExt = (e: string) => change({ scanExtensions: form.scanExtensions.includes(e) ? form.scanExtensions.filter((x) => x !== e) : [...form.scanExtensions, e] });
  const formats = [...SCAN_FORMATS, ...form.scanExtensions.filter((e) => !SCAN_FORMATS.includes(e))];
  const numField = (k: NumKey, step: string, min?: string) => (
    <input type="number" step={step} min={min} aria-invalid={badKey === k || undefined} value={Number.isNaN(form[k]) ? "" : form[k]} onChange={(e) => change({ [k]: num(e.target.value) })} />
  );
  const num = (v: string) => (v.trim() === "" ? Number.NaN : Number(v.replace(",", ".")));
  return (
    <section aria-labelledby="settings-title">
      <h2 id="settings-title">{S.settings.title}</h2>
      <fieldset>
        <legend>{S.settings.keepTitle}</legend>
        <h3>{S.settings.preferred}</h3>
        {form.preferredRoots.length === 0 ? (
          <p className="note">{S.settings.noFolders}</p>
        ) : (
          <ul>
            {form.preferredRoots.map((r) => (
              <li key={r}>
                <code>{r}</code>
                <button aria-label={`${S.settings.removeFolder}: ${r}`} onClick={() => change({ preferredRoots: form.preferredRoots.filter((x) => x !== r) })}>
                  {S.settings.removeFolder}
                </button>
              </li>
            ))}
          </ul>
        )}
        <div className="row">
          <input
            aria-label={S.settings.typedFolder}
            placeholder={S.settings.typedFolder}
            value={typed}
            onChange={(e) => setTyped(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && addPreferred(typed)}
          />
          <button disabled={!typed.trim()} onClick={() => addPreferred(typed)}>
            {S.settings.addTyped}
          </button>
          <button onClick={addFolder}>{S.settings.addFolder}</button>
        </div>
        <p className="note">{S.settings.preferredNote}</p>
        <h3>{S.settings.formats}</h3>
        <ol>
          {form.formatOrder.map((e, i) => (
            <li key={e}>
              <code>{e.toUpperCase()}</code>
              <button aria-label={`${S.settings.up}: ${e}`} disabled={i === 0} onClick={() => move(i, -1)}>
                {S.settings.up}
              </button>
              <button aria-label={`${S.settings.down}: ${e}`} disabled={i === form.formatOrder.length - 1} onClick={() => move(i, 1)}>
                {S.settings.down}
              </button>
            </li>
          ))}
        </ol>
        <label className="block">
          {S.settings.uncategorizedFolders}
          <textarea
            rows={3}
            value={folderText}
            onChange={(e) => {
              setFolderText(e.target.value);
              change({ uncategorizedFolders: e.target.value.split("\n").map((x) => x.trim()).filter(Boolean) });
            }}
          />
        </label>
        <p className="note">{S.settings.uncategorizedNote}</p>
        <div className="field">
          <label>
            <input type="checkbox" checked={form.preferScanNames} onChange={(e) => change({ preferScanNames: e.target.checked })} /> {S.settings.preferScan}
          </label>
          <p className="note">{S.settings.preferScanNote}</p>
        </div>
      </fieldset>
      <fieldset>
        <legend>{S.settings.similarTitle}</legend>
        <label className="field-line">
          {S.settings.nameThreshold}
          {numField("nameThreshold", "0.05")}
        </label>
        <label className="field-line">
          {S.settings.sizePct}
          {numField("sizePct", "0.5")}
        </label>
        <label className="field-line">
          {S.settings.maxBlock}
          {numField("maxBlock", "10")}
        </label>
      </fieldset>
      <fieldset>
        <legend>{S.settings.scanTitle}</legend>
        <div className="format-grid">
          {formats.map((e) => (
            <label key={e}>
              <input type="checkbox" checked={form.scanExtensions.includes(e)} onChange={() => toggleExt(e)} /> {e.toUpperCase()}
            </label>
          ))}
        </div>
        <p className="note">{S.settings.scanNote}</p>
        {extProblem && (
          <p role="alert" className="error">
            {S.settings.scanNeedOne}
          </p>
        )}
      </fieldset>
      <fieldset>
        <legend>{S.settings.projectTitle}</legend>
        <div className="field">
          <label>
            <input type="checkbox" checked={form.skipProjectFolders} onChange={(e) => change({ skipProjectFolders: e.target.checked })} /> {S.settings.skipProjectFolders}
          </label>
          <p className="note">{S.settings.skipProjectFoldersNote}</p>
        </div>
        <label className="block">
          {S.settings.projectFolders}
          <textarea
            rows={2}
            value={projectText}
            onChange={(e) => {
              setProjectText(e.target.value);
              change({ projectFolders: e.target.value.split("\n").map((x) => x.trim()).filter(Boolean) });
            }}
          />
        </label>
        <p className="note">{S.settings.projectFoldersNote}</p>
      </fieldset>
      <fieldset>
        <legend>{S.settings.watchTitle}</legend>
        <label className="field-line">
          {S.settings.watchMinutes}
          {numField("watchMinutes", "5", "0")}
        </label>
        <p className="note">{S.settings.watchNote}</p>
      </fieldset>
      <RootsPanel api={api} onError={onError} onForgotten={() => onRootForgotten?.()} />
      <ThemeSwitch />
      <footer className="bar">
        <button className="primary" onClick={save}>
          {S.settings.save}
        </button>
        <span role="status" className="positive">
          {saved && S.settings.saved}
        </span>
        {problem && (
          <span role="alert" className="error">
            {problem}
          </span>
        )}
      </footer>
    </section>
  );
}
