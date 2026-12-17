import { describe, expect, it } from "vitest";
import { compare, missingLiterals, parseRust, parseTs } from "./contract-lib";
import typesSource from "../src/types.ts?raw";

const rustFiles = import.meta.glob("../../crates/core/src/**/*.rs", { query: "?raw", import: "default", eager: true }) as Record<string, string>;
const rustText = Object.values(rustFiles).join("\n");
const rust = parseRust(rustText);
const ts = parseTs(typesSource);

describe("types.ts matches the Rust DTOs", () => {
  it("reads both sides", () => {
    expect(Object.keys(rustFiles).length).toBeGreaterThan(5);
    expect(ts.interfaces.size).toBeGreaterThan(30);
    expect(rust.structs.has("GroupDto")).toBe(true);
    expect(rust.tagged.get("Rule")?.variants.numbering).toContain("separator");
  });

  it("has the same fields, nullability and kinds for every DTO", () => {
    expect(compare(rust, ts)).toEqual([]);
  });

  it("has the same rename rule tags and fields", () => {
    expect([...ts.unions.keys()]).toContain("RenameRule");
    expect(Object.keys(rust.tagged.get("Rule")?.variants ?? {}).sort()).toEqual(["case", "cleanup", "find_replace", "numbering", "template"]);
  });

  it("only uses string-literal values that the backend produces", () => {
    expect(missingLiterals(ts, rustText, rust.enums)).toEqual([]);
  });

  it("detects drift (the check itself works)", () => {
    const drifted = parseRust(rustText.replace("pub keep_index: usize,", "pub keep_idx: usize,"));
    expect(compare(drifted, ts).join("\n")).toMatch(/keepIndex/);
    const retyped = parseRust(rustText.replace("pub reclaimable_bytes: u64,", "pub reclaimable_bytes: String,"));
    expect(compare(retyped, ts).join("\n")).toMatch(/reclaimableBytes/);
    const mutated = parseTs(typesSource.replace("blockReason: string | null;", "blockReason: string;"));
    expect(compare(rust, mutated).join("\n")).toMatch(/blockReason/);
    const tag = parseRust(rustText.replace("FindReplace {", "Replace {"));
    expect(compare(tag, ts).join("\n")).toMatch(/RenameRule/);
  });
});
