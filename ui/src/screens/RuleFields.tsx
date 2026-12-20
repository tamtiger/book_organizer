import { useEffect, useState } from "react";
import { S } from "../strings";
import type { CaseMode, RenameRule } from "../types";

/** A number box that may be empty while the user types; an empty or invalid box goes back to the last good value on blur. */
function NumInput({ value, onCommit }: { value: number; onCommit: (n: number) => void }) {
  const [text, setText] = useState(String(value));
  useEffect(() => {
    setText((t) => (t.trim() !== "" && Number(t) === value ? t : String(value)));
  }, [value]);
  return (
    <input
      type="number"
      value={text}
      onChange={(e) => {
        setText(e.target.value);
        const n = Number(e.target.value);
        if (e.target.value.trim() !== "" && Number.isFinite(n)) onCommit(n);
      }}
      onBlur={() => setText(String(value))}
    />
  );
}

export function RuleFields({ rule, onChange }: { rule: RenameRule; onChange: (p: Partial<RenameRule>) => void }) {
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
        <div className="rule-fields">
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
        <div className="rule-fields">
          <label>
            {S.rename.pattern} <input value={rule.pattern} onChange={(e) => onChange({ pattern: e.target.value })} />
          </label>
          <p className="note">{S.rename.patternHelp}</p>
        </div>
      );
    case "numbering":
      return (
        <div className="rule-fields">
          <label>
            {S.rename.start} <input type="number" value={rule.start}  />
          </label>
          <label>
            {S.rename.step} <NumInput value={rule.step} onCommit={(n) => onChange({ step: n })} />
          </label>
          <label>
            {S.rename.width} <NumInput value={rule.width} onCommit={(n) => onChange({ width: n })} />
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
