// Every command the UI calls is registered in the app, nothing registered is left unused, and the
// browser mock offers exactly the same methods.
import { describe, expect, it } from "vitest";
import apiSource from "../src/api.ts?raw";

import { createMockApi } from "../src/mockApi";

// a glob, like the contract test: a plain ?raw import outside ui/ is refused by the dev server
const libSource = Object.values(import.meta.glob("../../src-tauri/src/lib.rs", { query: "?raw", import: "default", eager: true }) as Record<string, string>)[0] ?? "";
const invoked = [...apiSource.matchAll(/\binvoke(?:<[^>]*>)?\("(\w+)"/g)].map((m) => m[1]!);
const registered = (/generate_handler!\[([^\]]*)\]/.exec(libSource)?.[1] ?? "").split(",").map((s) => s.trim()).filter(Boolean);
/** The members of `interface Api`. */
const declared = [...(/export interface Api \{([\s\S]*?)\n\}/.exec(apiSource)?.[1] ?? "").matchAll(/^ {2}(\w+)\(/gm)].map((m) => m[1]!);

const only = (a: string[], b: string[]) => a.filter((x) => !b.includes(x)).sort();

describe("commands", () => {
  it("api.ts and lib.rs name the same commands", () => {
    expect(invoked.length).toBeGreaterThan(30);
    expect({ unregistered: only(invoked, registered), unused: only(registered, invoked) }).toEqual({ unregistered: [], unused: [] });
  });

  it("the mock has every method of the API and no other", () => {
    const mocked = Object.keys(createMockApi());
    expect(declared.length).toBeGreaterThan(30);
    expect({ missing: only(declared, mocked), extra: only(mocked, declared) }).toEqual({ missing: [], extra: [] });
  });
});
