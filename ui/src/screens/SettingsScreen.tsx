import { useEffect, useRef, useState } from "react";
import type { Api } from "../api";
import { isErrorDto } from "../api";
import { S } from "../strings";
import type { SettingsDto } from "../types";

interface Props {
  api: Api;
  onError: (e: unknown) => void;
  /** The rules that choose which copy to keep (preferred folders, format order) were saved with a change. */
  onKeepRulesChanged?: () => void;
  /** Called after every successful save: settings shape what other screens show. */
  onSaved?: () => void;
}

export function SettingsScreen({ api, onError, onKeepRulesChanged, onSaved }: Props) {
  const [form, setForm] = useState<SettingsDto | null>(null);
  const [saved, setSaved] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  // the keep rules as last loaded or saved, to tell whether a save changed them
  const keepBase = useRef<string | null>(null);
  const keepKey = (s: SettingsDto) => JSON.stringify([s.preferredRoots, s.formatOrder]);

  useEffect(() => {
    let alive = true;
    api
      .settings()
      .then((s) => {
        if (!alive) return;
        keepBase.current = keepKey(s);
        setForm(s);
      })
      .catch(onError);
    return () => {
      alive = false;
    };
  }, [api, onError]);

  if (form === null) {
    return (
      <section>
        <h2>{S.settings.title}</h2>
        <p className="note">{S.settings.loading}</p>
      </section>
    );
  }
  const change = (patch: Partial<SettingsDto>) => {
    setForm({ ...form, ...patch });
    setSaved(false);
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
  const addFolder = async () => {
    try {
      const p = await api.pickFolder();
      if (p && !form.preferredRoots.includes(p)) change({ preferredRoots: [...form.preferredRoots, p] });
    } catch (e) {
      onError(e);
    }
  };
  const save = async () => {
    setProblem(null);
    // an empty or non-numeric box is NaN, which would reach the backend as null
    const numbers = [form.nameThreshold, form.sizePct, form.maxBlock, form.watchMinutes, form.thresholdHigh, form.thresholdLow];
    if (!numbers.every(Number.isFinite)) {
      setProblem(S.settings.invalidNumber);
      return;
    }
    try {
      const next = await api.saveSettings(form);
      setForm(next);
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
  const num = (v: string) => (v.trim() === "" ? Number.NaN : Number(v.replace(",", ".")));
  return (
    <section aria-labelledby="settings-title">
      <h2 id="settings-title">{S.settings.title}</h2>
      {problem && (
        <p role="alert" className="error">
          {problem}
        </p>
      )}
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
        <button onClick={addFolder}>{S.settings.addFolder}</button>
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
      </fieldset>
      <fieldset>
        <legend>{S.settings.similarTitle}</legend>
        <label>
          {S.settings.nameThreshold}
          <input type="number" step="0.05" value={Number.isNaN(form.nameThreshold) ? "" : form.nameThreshold} onChange={(e) => change({ nameThreshold: num(e.target.value) })} />
        </label>
        <label>
          {S.settings.sizePct}
          <input type="number" step="0.5" value={Number.isNaN(form.sizePct) ? "" : form.sizePct} onChange={(e) => change({ sizePct: num(e.target.value) })} />
        </label>
        <label>
          {S.settings.maxBlock}
          <input type="number" step="10" value={Number.isNaN(form.maxBlock) ? "" : form.maxBlock} onChange={(e) => change({ maxBlock: num(e.target.value) })} />
        </label>
      </fieldset>
      <fieldset>
        <legend>{S.settings.watchTitle}</legend>
        <label>
          {S.settings.watchMinutes}
          <input type="number" step="5" min="0" value={Number.isNaN(form.watchMinutes) ? "" : form.watchMinutes} onChange={(e) => change({ watchMinutes: num(e.target.value) })} />
        </label>
        <p className="note">{S.settings.watchNote}</p>
      </fieldset>
      <footer className="bar">
        <button className="primary" onClick={save}>
          {S.settings.save}
        </button>
        {saved && <span className="positive">{S.settings.saved}</span>}
      </footer>
    </section>
  );
}
