export type ThemePref = "dark" | "light" | "system";
export const THEME_KEY = "bo-theme";
const QUERY = "(prefers-color-scheme: dark)";

export function resolveTheme(pref: ThemePref, prefersDark: boolean): "dark" | "light" {
  if (pref === "system") return prefersDark ? "dark" : "light";
  return pref;
}

/** The stored preference; missing, unknown or unreadable storage means dark. */
export function readPref(): ThemePref {
  try {
    const v = window.localStorage.getItem(THEME_KEY);
    if (v === "dark" || v === "light" || v === "system") return v;
  } catch {
    // storage blocked: fall through to the default
  }
  return "dark";
}

export function savePref(pref: ThemePref): void {
  try {
    window.localStorage.setItem(THEME_KEY, pref);
  } catch {
    // not persisted, still applied for this session
  }
}

/** jsdom and some webviews have no matchMedia: treat that as "does not prefer dark". */
function systemDark(): boolean {
  return typeof window.matchMedia === "function" && window.matchMedia(QUERY).matches;
}

export function applyTheme(pref: ThemePref): void {
  const theme = resolveTheme(pref, systemDark());
  document.documentElement.dataset.theme = theme;
  document.documentElement.style.colorScheme = theme;
}

/** Calls onChange(prefersDark) whenever the OS theme changes; returns the unsubscribe function. */
export function watchSystem(onChange: (prefersDark: boolean) => void): () => void {
  if (typeof window.matchMedia !== "function") return () => {};
  const mql = window.matchMedia(QUERY);
  const handler = (e: { matches: boolean }) => onChange(e.matches);
  mql.addEventListener("change", handler);
  return () => mql.removeEventListener("change", handler);
}
