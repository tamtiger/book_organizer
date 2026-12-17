import { describe, expect, it } from "vitest";

// Every user-facing Vietnamese string lives in strings.ts (the mock backend's sample data excepted).
const files = import.meta.glob(["../src/**/*.{ts,tsx}", "!../src/strings.ts", "!../src/mockApi.ts"], { query: "?raw", import: "default", eager: true }) as Record<string, string>;
const VI = /[àáảãạăằắẳẵặâầấẩẫậèéẻẽẹêềếểễệìíỉĩịòóỏõọôồốổỗộơờớởỡợùúủũụưừứửữựỳýỷỹỵđ]/i;

describe("strings", () => {
  it("scans the source files", () => {
    expect(Object.keys(files).length).toBeGreaterThan(10);
  });

  it("has no hard-coded Vietnamese or file-name literal outside strings.ts", () => {
    const bad: string[] = [];
    for (const [file, text] of Object.entries(files)) {
      text.split("\n").forEach((line, i) => {
        const code = line.replace(/\/\/.*$/, "").replace(/\{?\/\*.*?\*\/\}?/g, "");
        if (code.trim().startsWith("*")) return;
        if (VI.test(code) || /["']xuat\.csv["']/.test(code)) bad.push(`${file}:${i + 1}: ${line.trim()}`);
      });
    }
    expect(bad).toEqual([]);
  });
});
