import { useEffect, useState } from "react";
import { S } from "../strings";
import { applyTheme, readPref, savePref, watchSystem, type ThemePref } from "../theme";

const CHOICES: { value: ThemePref; label: string }[] = [
  { value: "dark", label: S.settings.themeDark },
  { value: "light", label: S.settings.themeLight },
  { value: "system", label: S.settings.themeSystem },
];

/** Theme choice: takes effect at once and lives in localStorage, independent of the Save button. */
export function ThemeSwitch() {
  const [pref, setPref] = useState<ThemePref>(readPref);

  useEffect(() => {
    if (pref !== "system") return;
    return watchSystem(() => applyTheme("system"));
  }, [pref]);

  const choose = (p: ThemePref) => {
    setPref(p);
    savePref(p);
    applyTheme(p);
  };
  return (
    <fieldset>
      <legend>{S.settings.themeTitle}</legend>
      <div className="theme-options">
        {CHOICES.map((c) => (
          <label key={c.value}>
            <input type="radio" name="theme" value={c.value} checked={pref === c.value} onChange={() => choose(c.value)} /> {c.label}
          </label>
        ))}
      </div>
    </fieldset>
  );
}
