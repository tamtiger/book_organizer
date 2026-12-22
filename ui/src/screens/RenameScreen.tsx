import { useCallback, useEffect, useRef, useState } from "react";
import type { Api } from "../api";
import { isErrorDto } from "../api";
import { Modal } from "../Modal";
import { S } from "../strings";
import { CancelBatch } from "./CancelBatch";
import { RuleFields } from "./RuleFields";
import { useFocusWhen } from "../useFocus";
import { useReloadWhenStale } from "../useStale";
import type { ApplyResultDto, RenamePlanDto, RenameRowDto as RenameRow, RenameRule, RulesetDto, SuggestionDto } from "../types";
import { ConfirmDialog } from "../ConfirmDialog";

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
  active: boolean;
  version: number;
}

export function RenameScreen({ api, onError, active, version }: Props) {
  const [query, setQuery] = useState("");
  const [items, setItems] = useState<SuggestionDto[]>([]);
  const [total, setTotal] = useState(0);
  const [selected, setSelected] = useState<Set<number>>(new Set());
  const [rules, setRules] = useState<RenameRule[]>([]);
  const [plan, setPlan] = useState<RenamePlanDto | null>(null);
  const [ruleError, setRuleError] = useState<string | null>(null);
  const [previewing, setPreviewing] = useState(false);
  const [excluded, setExcluded] = useState<Set<number>>(new Set());
  // doubtful rows are off until ticked; the tick is for that very name and lapses when it changes
  const [approved, setApproved] = useState<Set<string>>(new Set());
  const [onlyDoubt, setOnlyDoubt] = useState(false);
  const [confirming, setConfirming] = useState(false);
  const [result, setResult] = useState<ApplyResultDto | null>(null);
  const [undoNote, setUndoNote] = useState<string | null>(null);
  const [sets, setSets] = useState<RulesetDto[]>([]);
  const [setName, setSetName] = useState("");
  const [doomed, setDoomed] = useState<RulesetDto | null>(null);
  const [setError, setSetError] = useState<string | null>(null);
  const resultTitle = useRef<HTMLHeadingElement>(null);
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
  // data changed elsewhere: refresh the list, never touch a running apply, its result or Undo
  useReloadWhenStale(version, active, busy || undoing, loadFiles);

  // A find box that is still empty is a rule the user has not filled in yet: it is neither previewed nor applied.
  const activeRules = rules.filter((r) => !(r.type === "find_replace" && r.find === ""));
  // after applying and after undo the button that was pressed is gone: keep the keyboard user in the result
  useFocusWhen(resultTitle, result);
  useFocusWhen(resultTitle, undoNote);

  // Live preview: asks the backend again (conflicts, suffixes and lengths are decided there).
  const ids = [...selected].sort((a, b) => a - b);
  const key = JSON.stringify([ids, activeRules]);
  useEffect(() => {
    if (ids.length === 0 || activeRules.length === 0) {
      seq.current++; // an answer still in flight must not bring the old plan back
      setPreviewing(false);
      setPlan(null);
      setRuleError(null);
      setRows(ROWS);
      return;
    }
    const mine = ++seq.current;
    setPreviewing(true); // the old table stays, dimmed, until the new one arrives or the rule is refused
    const t = setTimeout(async () => {
      try {
        const p = await api.renamePreview({ fileIds: ids, rules: activeRules });
        if (mine === seq.current) setRows(ROWS);
        if (mine === seq.current) {
          setPlan(p);
          setRuleError(null);
          setExcluded((cur) => new Set([...cur].filter((id) => p.rows.some((r) => r.fileId === id))));
        }
      } catch (e) {
        if (mine !== seq.current) return;
        if (isErrorDto(e) && e.code === "bad_rule") setRuleError(e.message);
        else {
          setPlan(null);
          onError(e);
        }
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

  const stale = previewing || ruleError !== null; // the table on screen is not the one for the rules as they are now
  const approval = (r: RenameRow) => `${r.fileId}:${r.newName}`;
  const used = (r: RenameRow) => r.status === "changed" && (r.doubt ? approved.has(approval(r)) : !excluded.has(r.fileId));
  const toApply = (plan?.rows ?? []).filter(used);
  const doubtful = (plan?.rows ?? []).filter((r) => r.doubt);
  const listed = onlyDoubt && doubtful.length > 0 ? doubtful : (plan?.rows ?? []);
  const toggleRow = (r: RenameRow) => {
    const flip = <T,>(cur: Set<T>, key: T) => {
      const n = new Set(cur);
      if (!n.delete(key)) n.add(key);
      return n;
    };
    if (r.doubt) setApproved((cur) => flip(cur, approval(r)));
    else setExcluded((cur) => flip(cur, r.fileId));
  };

  const apply = async () => {
    setConfirming(false);
    setBusy(true);
    try {
      // all previewed ids + the unticked ones: the numbering then matches what was previewed
      const r = await api.applyRename({
        fileIds: (plan?.rows ?? []).map((x) => x.fileId),
        rules: activeRules,
        excludeIds: (plan?.rows ?? []).filter((x) => excluded.has(x.fileId) || (x.doubt && !approved.has(approval(x)))).map((x) => x.fileId),
      });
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
          setPlan(await api.renamePreview({ fileIds: ids, rules: activeRules }));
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
    setSetError(null);
    if (!setName.trim()) {
      setSetError(S.rename.nameRequired);
      return;
    }
    try {
      await api.saveRuleset(setName, rules);
      setSetName("");
      await loadSets();
    } catch (e) {
      if (isErrorDto(e)) setSetError(e.message); // next to the box, not in the page banner
      else onError(e);
    }
  };

  const deleteSet = async (s: RulesetDto) => {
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
        <div aria-busy={stale} className={stale ? "dim" : undefined}>
          <p className="summary">{S.rename.summary(plan.changedCount, plan.unchangedCount, plan.missingCount, plan.blockedCount, plan.suffixedCount)}</p>
          {doubtful.length > 0 && (
            <p className="warn">
              {S.rename.doubtSummary(doubtful.length)}{" "}
              <label>
                <input type="checkbox" checked={onlyDoubt} onChange={(e) => setOnlyDoubt(e.target.checked)} /> {S.rename.onlyDoubt}
              </label>
            </p>
          )}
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
              {listed.slice(0, rows).map((r) => (
                <tr key={r.fileId}>
                  <td>
                    <input type="checkbox" aria-label={S.rename.useRow(r.oldName)} disabled={r.status !== "changed"} checked={used(r)} onChange={() => toggleRow(r)} />
                  </td>
                  <td>{r.oldName}</td>
                  <td>{r.status === "changed" ? r.newName : "—"}</td>
                  <td>
                    {S.rename.status[r.status]}
                    {r.status === "missing_data" && r.reason ? ` (${S.rename.missing(r.reason)})` : ""}
                    {r.status === "blocked" && r.reason ? ` (${S.organize.reason[r.reason] ?? r.reason})` : ""}
                    {r.suffixed ? ` (${S.rename.suffixed})` : ""}
                    {r.doubt ? ` (${S.rename.doubt[r.doubt] ?? r.doubt})` : ""}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
          {listed.length > rows && (
            <p className="note">
              {S.rename.rowsShown(rows, listed.length)} <button onClick={() => setRows((n) => n + ROWS)}>{S.rename.moreRows}</button>
            </p>
          )}
          <button className="primary" disabled={toApply.length === 0 || busy || stale} onClick={() => setConfirming(true)}>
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
          <h3 tabIndex={-1} ref={resultTitle}>
            {S.rename.resultTitle}
          </h3>
          <div role="status">
            <p className="positive">{S.rename.result(result.done, result.skipped, result.failed, result.blocked)}</p>
            {result.cancelled && <p className="warn">{S.batch.cancelledNote}</p>}
            {undoNote && <p className="positive">{undoNote}</p>}
          </div>
          {!undone && result.done > 0 && (
            <button disabled={undoing} onClick={() => undo(result.batchId)}>
              {S.rename.undo}
            </button>
          )}
          {undoing && <CancelBatch api={api} onError={onError} />}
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
              <button aria-label={`${S.rename.delete} ${s.name}`} onClick={() => setDoomed(s)}>
                {S.rename.delete}
              </button>
            </li>
          ))}
        </ul>
      )}
      <div className="field">
        <div className="row">
          <input
            aria-label={S.rename.setName}
            placeholder={S.rename.setName}
            value={setName}
            onChange={(e) => {
              setSetName(e.target.value);
              setSetError(null);
            }}
            onKeyDown={(e) => e.key === "Enter" && void saveSet()}
          />
          <button onClick={saveSet}>{S.rename.save}</button>
        </div>
        {setError && (
          <p role="alert" className="error">
            {setError}
          </p>
        )}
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
      {doomed && (
        <ConfirmDialog title={S.rename.deleteConfirm(doomed.name)} confirmLabel={S.rename.delete} onConfirm={() => void deleteSet(doomed)} onClose={() => setDoomed(null)} />
      )}
    </section>
  );
}
