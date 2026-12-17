import { useCallback, useEffect, useRef, useState } from "react";
import type { Api } from "../api";
import { isErrorDto } from "../api";
import { Modal } from "../Modal";
import { S } from "../strings";
import { CancelBatch } from "./CancelBatch";
import type { ApplyResultDto, CaseMode, RenamePlanDto, RenameRule, RulesetDto, SuggestionDto } from "../types";

const PAGE = 100;
const ROWS = 500;
const STANDARD: RenameRule = { type: "template", pattern: "{title}[ - {author}][ ({year})]" };

const NEW_RULE: Record<string, RenameRule> = {
  cleanup: { type: "cleanup", underscores_to_spaces: true, strip_copy_markers: true, strip_brackets: false, collapse_spaces: true, trim: true },
  case: { type: "case", mode: "title" },
  find_replace: { type: "find_replace", find: "", replace: "", regex: false, case_sensitive: false },
  template: { type: "template", pattern: "{title}" },
  numbering: { type: "numbering", start: 1, step: 1, width: 2, position: "prefix", separator: " " },
};

interface Props {
  api: Api;
  onError: (e: unknown) => void;
}

export function RenameScreen({ api, onError }: Props) {
  const [query, setQuery] = useState("");
  const [items, setItems] = useState<SuggestionDto[]>([]);
  const [total, setTotal] = useState(0);
  const [selected, setSelected] = useState<Set<number>>(new Set());
  const [rules, setRules] = useState<RenameRule[]>([]);
  const [plan, setPlan] = useState<RenamePlanDto | null>(null);
  const [ruleError, setRuleError] = useState<string | null>(null);
  const [previewing, setPreviewing] = useState(false);
  const [excluded, setExcluded] = useState<Set<number>>(new Set());
  const [confirming, setConfirming] = useState(false);
  const [result, setResult] = useState<ApplyResultDto | null>(null);
  const [undoNote, setUndoNote] = useState<string | null>(null);
  const [sets, setSets] = useState<RulesetDto[]>([]);
  const [setName, setSetName] = useState("");
  const [busy, setBusy] = useState(false);
  const [undoing, setUndoing] = useState(false);
  const [undone, setUndone] = useState(false);
  const [rows, setRows] = useState(ROWS);
  const seq = useRef(0);
  const filesSeq = useRef(0); // only the newest file-list request may update the list

  const loadFiles = useCallback(async () => {
    const mine = ++filesSeq.current;
    try {
      const p = await api.suggestions({ query, offset: 0, limit: PAGE });
      if (mine !== filesSeq.current) return;
      setItems(p.items);
      setTotal(p.total);
    } catch (e) {
      if (mine === filesSeq.current) onError(e);
    }
  }, [api, query, onError]);

  const loadSets = useCallback(async () => {
    try {
      setSets(await api.rulesets());
    } catch (e) {
      onError(e);
    }
  }, [api, onError]);

  useEffect(() => {
    void loadFiles();
  }, [loadFiles]);
  useEffect(() => {
    void loadSets();
  }, [loadSets]);

  // Live preview: asks the backend again (conflicts, suffixes and lengths are decided there).
  const ids = [...selected].sort((a, b) => a - b);
  const key = JSON.stringify([ids, rules]);
  useEffect(() => {
    if (ids.length === 0 || rules.length === 0) {
      seq.current++; // an answer still in flight must not bring the old plan back
      setPreviewing(false);
      setPlan(null);
      setRuleError(null);
      setRows(ROWS);
      return;
    }
    const mine = ++seq.current;
    setPreviewing(true);
    setPlan(null);
    setRows(ROWS);
    const t = setTimeout(async () => {
      try {
        const p = await api.renamePreview({ fileIds: ids, rules });
        if (mine === seq.current) {
          setPlan(p);
          setRuleError(null);
          setExcluded((cur) => new Set([...cur].filter((id) => p.rows.some((r) => r.fileId === id))));
        }
      } catch (e) {
        if (mine !== seq.current) return;
        setPlan(null);
        if (isErrorDto(e) && e.code === "bad_rule") setRuleError(e.message);
        else onError(e);
      } finally {
        if (mine === seq.current) setPreviewing(false);
      }
    }, 300);
    return () => clearTimeout(t);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key, api]);

  const more = async () => {
    const mine = filesSeq.current;
    try {
      const p = await api.suggestions({ query, offset: items.length, limit: PAGE });
      if (mine !== filesSeq.current) return; // the query changed meanwhile
      setItems((cur) => [...cur, ...p.items]);
    } catch (e) {
      onError(e);
    }
  };

  const selectAll = async () => {
    try {
      const all: SuggestionDto[] = [];
      for (;;) {
        const p = await api.suggestions({ query, offset: all.length, limit: 500 });
        all.push(...p.items);
        if (p.items.length === 0 || all.length >= p.total) break;
      }
      setSelected(new Set(all.map((s) => s.fileId)));
    } catch (e) {
      onError(e);
    }
  };

  const toggleFile = (id: number) =>
    setSelected((cur) => {
      const n = new Set(cur);
      if (n.has(id)) n.delete(id);
      else n.add(id);
      return n;
    });

  const patch = (i: number, p: Partial<RenameRule>) => setRules((rs) => rs.map((r, j) => (j === i ? ({ ...r, ...p } as RenameRule) : r)));
  const move = (i: number, d: number) =>
    setRules((rs) => {
      const j = i + d;
      if (j < 0 || j >= rs.length) return rs;
      const n = [...rs];
      [n[i], n[j]] = [n[j] as RenameRule, n[i] as RenameRule];
      return n;
    });

  const toApply = (plan?.rows ?? []).filter((r) => r.status === "changed" && !excluded.has(r.fileId));

  const apply = async () => {
    setConfirming(false);
    setBusy(true);
    try {
      // all previewed ids + the unticked ones: the numbering then matches what was previewed
      const r = await api.applyRename({ fileIds: (plan?.rows ?? []).map((x) => x.fileId), rules, excludeIds: [...excluded] });
      setResult(r);
      setUndoNote(null);
      setUndone(false);
      setSelected(new Set());
      setPlan(null);
      await loadFiles();
    } catch (e) {
      onError(e);
      if (isErrorDto(e) && e.code === "rename_plan_changed") {
        // the data moved since the preview: show the user the new plan so a second Apply can work
        try {
          setPlan(await api.renamePreview({ fileIds: ids, rules }));
        } catch (e2) {
          onError(e2);
        }
      }
    } finally {
      setBusy(false);
    }
  };

  const undo = async (id: number) => {
    if (undoing) return;
    setUndoing(true);
    try {
      const r = await api.undo(id);
      setUndoNote(S.rename.undone(r.restored, r.skipped));
      setUndone(true);
      await loadFiles();
    } catch (e) {
      onError(e);
    } finally {
      setUndoing(false);
    }
  };

  const saveSet = async () => {
    if (!setName.trim()) {
      onError({ code: "bad_ruleset_name", message: S.rename.nameRequired });
      return;
    }
    try {
      await api.saveRuleset(setName, rules);
      setSetName("");
      await loadSets();
    } catch (e) {
      onError(e);
    }
  };

  const deleteSet = async (s: RulesetDto) => {
    if (!window.confirm(S.rename.deleteConfirm(s.name))) return;
    try {
      await api.deleteRuleset(s.id);
      await loadSets();
    } catch (e) {
      onError(e);
    }
  };

  return (
    <section aria-labelledby="rename-title" className="rename">
      <h2 id="rename-title">{S.rename.title}</h2>
      <p className="note">{S.rename.intro}</p>

      <div className="row">
        <input aria-label={S.rename.search} placeholder={S.rename.search} value={query} onChange={(e) => setQuery(e.target.value)} />
        <button onClick={selectAll} disabled={total === 0}>
          {S.rename.selectAll(total)}
        </button>
        <button onClick={() => setSelected(new Set())} disabled={selected.size === 0}>
          {S.rename.clear}
        </button>
      </div>
      <p className="note">{S.rename.selected(selected.size)}</p>
      {items.length === 0 ? (
        <p className="note">{S.rename.empty}</p>
      ) : (
        <>
          <ul className="file-list">
            {items.map((s) => (
              <li key={s.fileId}>
                <label>
                  <input type="checkbox" aria-label={S.rename.selectFile(s.path)} checked={selected.has(s.fileId)} onChange={() => toggleFile(s.fileId)} /> <code>{s.path}</code>
                </label>
              </li>
            ))}
          </ul>
          <p className="note">{S.rename.shown(items.length, total)}</p>
          {items.length < total && <button onClick={more}>{S.rename.more}</button>}
        </>
      )}

      <h3>{S.rename.rulesTitle}</h3>
      <div className="row">
        <button onClick={() => setRules((r) => [...r, STANDARD])}>{S.rename.standard}</button>
        {Object.keys(NEW_RULE).map((t) => (
          <button key={t} onClick={() => setRules((r) => [...r, NEW_RULE[t] as RenameRule])}>
            + {S.rename.add[t]}
          </button>
        ))}
      </div>
      {rules.length === 0 && <p className="note">{S.rename.noRules}</p>}
      <ol className="rules">
        {rules.map((r, i) => (
          <li key={i} className="card">
            <strong>{S.rename.add[r.type]}</strong>
            <RuleFields rule={r} onChange={(p) => patch(i, p)} />
            <span className="row">
              <button aria-label={`${S.rename.up} ${i + 1}`} disabled={i === 0} onClick={() => move(i, -1)}>
                {S.rename.up}
              </button>
              <button aria-label={`${S.rename.down} ${i + 1}`} disabled={i === rules.length - 1} onClick={() => move(i, 1)}>
                {S.rename.down}
              </button>
              <button aria-label={`${S.rename.remove} ${i + 1}`} onClick={() => setRules((rs) => rs.filter((_, j) => j !== i))}>
                {S.rename.remove}
              </button>
            </span>
          </li>
        ))}
      </ol>
      {ruleError && (
        <p role="alert" className="error">
          {ruleError}
        </p>
      )}

      <h3>{S.rename.previewTitle}</h3>
      {previewing && <p className="note">{S.rename.previewing}</p>}
      {plan && (
        <div>
          <p className="summary">{S.rename.summary(plan.changedCount, plan.unchangedCount, plan.missingCount, plan.blockedCount, plan.suffixedCount)}</p>
          <table>
            <thead>
              <tr>
                <th>{S.rename.col.use}</th>
                <th>{S.rename.col.old}</th>
                <th>{S.rename.col.new}</th>
                <th>{S.rename.col.status}</th>
              </tr>
            </thead>
            <tbody>
              {plan.rows.slice(0, rows).map((r) => (
                <tr key={r.fileId}>
                  <td>
                    <input
                      type="checkbox"
                      aria-label={S.rename.useRow(r.oldName)}
                      disabled={r.status !== "changed"}
                      checked={r.status === "changed" && !excluded.has(r.fileId)}
                      onChange={() =>
                        setExcluded((cur) => {
                          const n = new Set(cur);
                          if (n.has(r.fileId)) n.delete(r.fileId);
                          else n.add(r.fileId);
                          return n;
                        })
                      }
                    />
                  </td>
                  <td>{r.oldName}</td>
                  <td>{r.status === "changed" ? r.newName : "—"}</td>
                  <td>
                    {S.rename.status[r.status]}
                    {r.status === "missing_data" && r.reason ? ` (${S.rename.missing(r.reason)})` : ""}
                    {r.status === "blocked" && r.reason ? ` (${S.organize.reason[r.reason] ?? r.reason})` : ""}
                    {r.suffixed ? ` (${S.rename.suffixed})` : ""}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
          {plan.rows.length > rows && (
            <p className="note">
              {S.rename.rowsShown(rows, plan.rows.length)} <button onClick={() => setRows((n) => n + ROWS)}>{S.rename.moreRows}</button>
            </p>
          )}
          <button className="primary" disabled={toApply.length === 0 || busy} onClick={() => setConfirming(true)}>
            {S.rename.apply}
          </button>
        </div>
      )}
      {busy && (
        <p className="note">
          {S.rename.applying} <CancelBatch api={api} onError={onError} />
        </p>
      )}
      {result && (
        <div>
          <p className="positive">{S.rename.result(result.done, result.skipped, result.failed, result.blocked)}</p>
          {result.cancelled && <p className="warn">{S.batch.cancelledNote}</p>}
          {!undone && (
            <button disabled={undoing} onClick={() => undo(result.batchId)}>
              {S.rename.undo}
            </button>
          )}
          {undoing && <CancelBatch api={api} onError={onError} />}
          {undoNote && <p className="positive">{undoNote}</p>}
        </div>
      )}

      <h3>{S.rename.sets}</h3>
      {sets.length === 0 ? (
        <p className="note">{S.rename.noSets}</p>
      ) : (
        <ul className="rulesets">
          {sets.map((s) => (
            <li key={s.id} className="row">
              <strong>{s.name}</strong>
              <button aria-label={`${S.rename.load} ${s.name}`} onClick={() => setRules(s.rules)}>
                {S.rename.load}
              </button>
              <button aria-label={`${S.rename.delete} ${s.name}`} onClick={() => deleteSet(s)}>
                {S.rename.delete}
              </button>
            </li>
          ))}
        </ul>
      )}
      <div className="row">
        <input aria-label={S.rename.setName} placeholder={S.rename.setName} value={setName} onChange={(e) => setSetName(e.target.value)} />
        <button onClick={saveSet}>{S.rename.save}</button>
      </div>

      {confirming && (
        <Modal label={S.rename.confirmTitle} onClose={() => setConfirming(false)}>
          <h3>{S.rename.confirmTitle}</h3>
          <p>{S.rename.confirmText(toApply.length)}</p>
          <div className="row">
            <button data-autofocus onClick={() => setConfirming(false)}>
              {S.rename.cancel}
            </button>
            <button className="primary" onClick={apply}>
              {S.rename.confirm}
            </button>
          </div>
        </Modal>
      )}
    </section>
  );
}

function RuleFields({ rule, onChange }: { rule: RenameRule; onChange: (p: Partial<RenameRule>) => void }) {
  switch (rule.type) {
    case "cleanup":
      return (
        <fieldset>
          {(["underscores_to_spaces", "strip_copy_markers", "strip_brackets", "collapse_spaces", "trim"] as const).map((k) => (
            <label key={k}>
              <input type="checkbox" checked={rule[k]} onChange={(e) => onChange({ [k]: e.target.checked })} /> {S.rename.cleanup[k]}
            </label>
          ))}
        </fieldset>
      );
    case "case":
      return (
        <select aria-label={S.rename.add.case} value={rule.mode} onChange={(e) => onChange({ mode: e.target.value as CaseMode })}>
          {Object.entries(S.rename.caseMode).map(([k, v]) => (
            <option key={k} value={k}>
              {v}
            </option>
          ))}
        </select>
      );
    case "find_replace":
      return (
        <div>
          <label>
            {S.rename.find} <input value={rule.find} onChange={(e) => onChange({ find: e.target.value })} />
          </label>
          <label>
            {S.rename.replace} <input value={rule.replace} onChange={(e) => onChange({ replace: e.target.value })} />
          </label>
          <label>
            <input type="checkbox" checked={rule.regex} onChange={(e) => onChange({ regex: e.target.checked })} /> {S.rename.regex}
          </label>
          <label>
            <input type="checkbox" checked={rule.case_sensitive} onChange={(e) => onChange({ case_sensitive: e.target.checked })} /> {S.rename.caseSensitive}
          </label>
        </div>
      );
    case "template":
      return (
        <div>
          <label>
            {S.rename.pattern} <input value={rule.pattern} onChange={(e) => onChange({ pattern: e.target.value })} />
          </label>
          <p className="note">{S.rename.patternHelp}</p>
        </div>
      );
    case "numbering":
      return (
        <div>
          <label>
            {S.rename.start} <input type="number" value={rule.start} onChange={(e) => onChange({ start: Number(e.target.value) })} />
          </label>
          <label>
            {S.rename.step} <input type="number" value={rule.step} onChange={(e) => onChange({ step: Number(e.target.value) })} />
          </label>
          <label>
            {S.rename.width} <input type="number" value={rule.width} onChange={(e) => onChange({ width: Number(e.target.value) })} />
          </label>
          <label>
            {S.rename.position}{" "}
            <select value={rule.position} onChange={(e) => onChange({ position: e.target.value as "prefix" | "suffix" })}>
              <option value="prefix">{S.rename.prefix}</option>
              <option value="suffix">{S.rename.suffix}</option>
            </select>
          </label>
          <label>
            {S.rename.separator} <input value={rule.separator} onChange={(e) => onChange({ separator: e.target.value })} />
          </label>
        </div>
      );
  }
}
