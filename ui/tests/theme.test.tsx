import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { SettingsScreen } from "../src/screens/SettingsScreen";
import { applyTheme, readPref, resolveTheme, savePref, watchSystem } from "../src/theme";
import { makeApi } from "./fakes";

// the UI tsconfig has no node types, so node:fs is loaded the same way polish.test.tsx does
// @ts-expect-error node:fs has no type declarations here
const fs = (await import("node:fs")) as { readFileSync: (p: string, enc: string) => string; readdirSync: (p: string, o: { withFileTypes: true }) => { name: string; isDirectory: () => boolean }[] };
const here = (import.meta as unknown as { dirname: string }).dirname;
const read = (rel: string) => fs.readFileSync(`${here}/../${rel}`, "utf8");
const css = read("src/styles.css");

// ------------------------------------------------------------------ matchMedia mock
type Listener = (e: { matches: boolean }) => void;
function mockMatchMedia(initial: boolean) {
  let matches = initial;
  const listeners = new Set<Listener>();
  const mql = {
    get matches() {
      return matches;
    },
    media: "(prefers-color-scheme: dark)",
    addEventListener: vi.fn((t: string, l: Listener) => t === "change" && listeners.add(l)),
    removeEventListener: vi.fn((t: string, l: Listener) => t === "change" && listeners.delete(l)),
  };
  window.matchMedia = vi.fn(() => mql) as unknown as typeof window.matchMedia;
  return {
    mql,
    listeners,
    set(v: boolean) {
      matches = v;
      listeners.forEach((l) => l({ matches: v }));
    },
  };
}

beforeEach(() => {
  localStorage.clear();
  delete document.documentElement.dataset.theme;
  document.documentElement.style.colorScheme = "";
});
afterEach(() => {
  // jsdom has no matchMedia: remove whatever a test installed
  delete (window as unknown as { matchMedia?: unknown }).matchMedia;
});

// ------------------------------------------------------------------ ac-1
describe("ac-1 theme.ts và theme-init.js", () => {
  const initSrc = read("public/theme-init.js");
  const runInit = () => new Function(initSrc)();

  it("resolveTheme: dark/light are fixed, system follows prefersDark", () => {
    expect(resolveTheme("dark", false)).toBe("dark");
    expect(resolveTheme("light", true)).toBe("light");
    expect(resolveTheme("system", true)).toBe("dark");
    expect(resolveTheme("system", false)).toBe("light");
  });

  it("readPref defaults to dark when missing or unknown, and savePref round-trips", () => {
    expect(readPref()).toBe("dark");
    localStorage.setItem("bo-theme", "purple");
    expect(readPref()).toBe("dark");
    savePref("system");
    expect(localStorage.getItem("bo-theme")).toBe("system");
    expect(readPref()).toBe("system");
  });

  it("applyTheme sets data-theme and color-scheme, and is safe without matchMedia", () => {
    applyTheme("light");
    expect(document.documentElement.dataset.theme).toBe("light");
    expect(document.documentElement.style.colorScheme).toBe("light");
    applyTheme("system"); // no matchMedia in jsdom: treated as not preferring dark
    expect(document.documentElement.dataset.theme).toBe("light");
    applyTheme("dark");
    expect(document.documentElement.style.colorScheme).toBe("dark");
  });

  it("watchSystem listens to change and the returned function unsubscribes", () => {
    const mm = mockMatchMedia(false);
    const seen: boolean[] = [];
    const stop = watchSystem((d) => seen.push(d));
    mm.set(true);
    expect(seen).toEqual([true]);
    stop();
    expect(mm.mql.removeEventListener).toHaveBeenCalled();
    mm.set(false);
    expect(seen).toEqual([true]);
  });

  it("watchSystem is a no-op without matchMedia", () => {
    expect(() => watchSystem(() => {})()).not.toThrow();
  });

  it("theme-init.js is a classic ES5-safe script using the same key and default as theme.ts", () => {
    expect(initSrc).toContain("bo-theme");
    expect(initSrc).toMatch(/try\s*\{/);
    expect(initSrc).not.toMatch(/\b(import|export|const|let)\b|=>/);
    const prefs = [null, "dark", "light", "system", "garbage"];
    for (const stored of prefs)
      for (const prefersDark of [true, false]) {
        localStorage.clear();
        if (stored !== null) localStorage.setItem("bo-theme", stored);
        mockMatchMedia(prefersDark);
        delete document.documentElement.dataset.theme;
        runInit();
        const fromInit = document.documentElement.dataset.theme;
        const initScheme = document.documentElement.style.colorScheme;
        delete document.documentElement.dataset.theme;
        applyTheme(readPref());
        expect(fromInit, `${stored}/${prefersDark}`).toBe(document.documentElement.dataset.theme);
        expect(initScheme).toBe(document.documentElement.style.colorScheme);
      }
  });

  it("theme-init.js does not throw when localStorage or matchMedia are unavailable", () => {
    const spy = vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => {
      throw new Error("denied");
    });
    expect(() => runInit()).not.toThrow();
    expect(document.documentElement.dataset.theme).toBe("dark");
    spy.mockRestore();
    localStorage.setItem("bo-theme", "system"); // matchMedia missing
    expect(() => runInit()).not.toThrow();
    expect(document.documentElement.dataset.theme).toBe("light");
  });

  it("index.html loads /theme-init.js first (classic) and has no inline script", () => {
    const html = read("index.html");
    const scripts = [...html.matchAll(/<script\b([^>]*)>([\s\S]*?)<\/script>/g)];
    expect(scripts.length).toBeGreaterThanOrEqual(2);
    expect(scripts[0]![1]).toContain('src="/theme-init.js"');
    expect(scripts[0]![1]).not.toMatch(/type=|defer|async/);
    expect(html.indexOf("/theme-init.js")).toBeLessThan(html.indexOf("/src/main.tsx"));
    expect(html.indexOf("/theme-init.js")).toBeLessThan(html.indexOf("</head>"));
    for (const s of scripts) {
      expect(s[1]).toMatch(/\bsrc="/);
      expect((s[2] ?? "").trim()).toBe("");
    }
  });

  it("main.tsx applies the stored theme before bootApp", () => {
    const main = read("src/main.tsx");
    expect(main).toContain("applyTheme(readPref())");
    expect(main.indexOf("applyTheme(readPref())")).toBeLessThan(main.indexOf("bootApp("));
  });
});

// ------------------------------------------------------------------ ac-2
describe("ac-2 chọn giao diện trong Cài đặt", () => {
  async function open(api = makeApi()) {
    const user = userEvent.setup();
    const r = render(<SettingsScreen api={api} onError={() => {}} />);
    await screen.findByRole("group", { name: "Giao diện" });
    return { user, api, ...r };
  }
  const radio = (n: string) => screen.getByRole("radio", { name: n });

  it("shows three radios with Tối selected by default", async () => {
    await open();
    expect(radio("Tối")).toBeChecked();
    expect(radio("Sáng")).not.toBeChecked();
    expect(radio("Theo hệ thống")).not.toBeChecked();
  });

  it("applies and stores the choice at once, without Lưu or saveSettings", async () => {
    const { user, api } = await open();
    await user.click(radio("Sáng"));
    expect(document.documentElement.dataset.theme).toBe("light");
    expect(localStorage.getItem("bo-theme")).toBe("light");
    expect(api.calls.saveSettings).toBeUndefined();
    await user.click(radio("Tối"));
    expect(document.documentElement.dataset.theme).toBe("dark");
    expect(localStorage.getItem("bo-theme")).toBe("dark");
  });

  it("restores the stored choice after a remount", async () => {
    const first = await open();
    await first.user.click(radio("Sáng"));
    first.unmount();
    await open();
    expect(radio("Sáng")).toBeChecked();
    expect(radio("Tối")).not.toBeChecked();
  });

  it("in system mode follows matchMedia change events and stops after leaving it", async () => {
    const mm = mockMatchMedia(false);
    const { user } = await open();
    await user.click(radio("Theo hệ thống"));
    expect(document.documentElement.dataset.theme).toBe("light");
    act(() => mm.set(true));
    expect(document.documentElement.dataset.theme).toBe("dark");
    act(() => mm.set(false));
    expect(document.documentElement.dataset.theme).toBe("light");
    await user.click(radio("Tối"));
    act(() => mm.set(false));
    expect(document.documentElement.dataset.theme).toBe("dark");
    expect(mm.listeners.size).toBe(0);
  });

  it("unsubscribes the system listener on unmount", async () => {
    const mm = mockMatchMedia(false);
    localStorage.setItem("bo-theme", "system");
    const { unmount } = await open();
    await waitFor(() => expect(mm.listeners.size).toBe(1));
    unmount();
    await waitFor(() => expect(mm.listeners.size).toBe(0));
  });
});

// ------------------------------------------------------------------ ac-3
const THEME_SELECTOR = /([^{}]*data-theme[^{}]*)\{([^}]*)\}/g;
const strip = (s: string) => s.replace(/\/\*[\s\S]*?\*\//g, "");
const tokenBlock = (name: "dark" | "light") => {
  for (const m of strip(css).matchAll(THEME_SELECTOR)) if (m[1]!.includes(`[data-theme="${name}"]`)) return m[2]!;
  return "";
};
const tokensOf = (block: string) => Object.fromEntries([...block.matchAll(/(--[\w-]+)\s*:\s*([^;]+);/g)].map((m) => [m[1]!, m[2]!.trim()]));
const REQUIRED = [
  "--bg", "--surface", "--surface-2", "--text", "--text-muted", "--border", "--border-strong", "--btn-bg", "--primary", "--primary-text", "--primary-active", "--focus-ring",
  "--warn-bg", "--warn-border", "--warn-text", "--error-bg", "--error-border", "--error-text", "--ok-bg", "--ok-text", "--badge-ext-bg", "--badge-ext-text", "--overlay",
];

describe("ac-3 token màu trong styles.css", () => {
  for (const name of ["dark", "light"] as const) {
    it(`${name} block defines every token and color-scheme`, () => {
      const block = tokenBlock(name);
      expect(block).not.toBe("");
      const t = tokensOf(block);
      for (const k of REQUIRED) expect(t[k], `${name} ${k}`).toBeTruthy();
      expect(block).toMatch(new RegExp(`color-scheme:\\s*${name}`));
    });
  }

  it("the fallback :root (no data-theme yet) uses the dark tokens", () => {
    const sel = [...strip(css).matchAll(THEME_SELECTOR)].find((m) => m[1]!.includes('[data-theme="dark"]'))![1]!;
    expect(sel).toMatch(/(^|,)\s*:root\s*(,|$)/);
  });

  it("has no colour literal outside the token blocks", () => {
    const rest = strip(css).replace(THEME_SELECTOR, "");
    expect(rest.match(/#[0-9a-fA-F]{3,8}\b|\brgba?\(|\bhsla?\(/g)).toBeNull();
    expect(rest).toContain("var(--text)");
  });

  it("styles form controls from tokens", () => {
    const rest = strip(css);
    expect(rest).toMatch(/select[^{}]*\{[^}]*background:\s*var\(--btn-bg\)/);
    expect(rest).toMatch(/textarea[^{}]*\{[^}]*color:\s*var\(--text\)/);
  });

  it("no .tsx file carries an inline colour", () => {
    const files: string[] = [];
    const walk = (dir: string) => {
      for (const e of fs.readdirSync(`${here}/../${dir}`, { withFileTypes: true })) {
        if (e.isDirectory()) walk(`${dir}/${e.name}`);
        else if (e.name.endsWith(".tsx")) files.push(`${dir}/${e.name}`);
      }
    };
    walk("src");
    expect(files.length).toBeGreaterThan(5);
    for (const f of files) {
      const src = read(f);
      expect(src, f).not.toMatch(/#[0-9a-fA-F]{3,8}\b(?![\w-])/);
      expect(src, f).not.toMatch(/style=\{\{[^}]*(color|background)/i);
      expect(src, f).not.toMatch(/\brgba?\(/);
    }
  });
});

// ------------------------------------------------------------------ ac-4
const lum = (hex: string) => {
  const h = hex.replace("#", "");
  const full = h.length === 3 ? [...h].map((c) => c + c).join("") : h;
  const [r, g, b] = [0, 2, 4].map((i) => {
    const c = parseInt(full.slice(i, i + 2), 16) / 255;
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  }) as [number, number, number];
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
const ratio = (a: string, b: string) => {
  const [hi, lo] = [lum(a), lum(b)].sort((x, y) => y - x) as [number, number];
  return (hi + 0.05) / (lo + 0.05);
};

describe("ac-4 tỉ lệ tương phản WCAG", () => {
  const text: [string, string][] = [
    ["--text", "--bg"], ["--text", "--surface"], ["--text-muted", "--bg"], ["--text-muted", "--surface"], ["--text-muted", "--surface-2"],
    ["--primary-text", "--primary"], ["--primary-text", "--primary-active"], ["--error-text", "--error-bg"], ["--warn-text", "--warn-bg"], ["--ok-text", "--ok-bg"],
    ["--ok-text", "--bg"], ["--error-text", "--bg"], ["--badge-ext-text", "--badge-ext-bg"], ["--text", "--btn-bg"], ["--text", "--surface-2"],
  ];
  const ui: [string, string][] = [["--focus-ring", "--bg"], ["--focus-ring", "--surface"], ["--primary", "--bg"]];
  it("ratio helper sanity", () => {
    expect(ratio("#000", "#fff")).toBeCloseTo(21, 0);
  });
  for (const name of ["dark", "light"] as const) {
    const t = tokensOf(tokenBlock(name));
    for (const [fg, bg] of text)
      it(`${name} ${fg} on ${bg} >= 4.5`, () => {
        expect(t[fg] && t[bg], "token missing").toBeTruthy();
        expect(ratio(t[fg]!, t[bg]!)).toBeGreaterThanOrEqual(4.5);
      });
    for (const [fg, bg] of ui)
      it(`${name} ${fg} on ${bg} >= 3`, () => {
        expect(t[fg] && t[bg], "token missing").toBeTruthy();
        expect(ratio(t[fg]!, t[bg]!)).toBeGreaterThanOrEqual(3);
      });
  }
});
