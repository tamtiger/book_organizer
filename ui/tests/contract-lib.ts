// Static comparison of ui/src/types.ts with the Rust DTOs in crates/core/src. No dependencies:
// it reads both as text, so a renamed or retyped field on either side fails `npm run test`.

export type Shape =
  | { k: "string" | "number" | "boolean" | "unknown" }
  | { k: "array"; of: Shape }
  | { k: "record"; of: Shape }
  | { k: "ref"; name: string }
  | { k: "nullable"; of: Shape };

export interface Field {
  name: string;
  shape: Shape;
  optional: boolean; // may be absent in the JSON (Rust `default`)
}

export interface RustStruct {
  name: string;
  fields: Field[];
}
export interface RustEnum {
  name: string;
  variants: string[]; // JSON tags
}
export interface RustTagged {
  name: string;
  variants: Record<string, string[]>; // tag -> field names
}

const camel = (s: string) => s.replace(/_([a-z0-9])/g, (_, c: string) => c.toUpperCase());
const snake = (s: string) => s.replace(/([a-z0-9])([A-Z])/g, "$1_$2").toLowerCase();

function rustShape(t: string): Shape {
  const ty = t.trim();
  const opt = /^Option<(.+)>$/.exec(ty);
  if (opt) return { k: "nullable", of: rustShape(opt[1] as string) };
  const vec = /^Vec<(.+)>$/.exec(ty);
  if (vec) return { k: "array", of: rustShape(vec[1] as string) };
  const map = /^(?:[\w:]*::)?(?:BTreeMap|HashMap)<\s*[^,]+,\s*(.+)>$/.exec(ty);
  if (map) return { k: "record", of: rustShape(map[1] as string) };
  if (/^(String|&str)$/.test(ty)) return { k: "string" };
  if (ty === "bool") return { k: "boolean" };
  if (/^(u8|u16|u32|u64|usize|i8|i16|i32|i64|isize|f32|f64)$/.test(ty)) return { k: "number" };
  return { k: "ref", name: ty };
}

function blockAfter(text: string, open: number): string {
  let depth = 0;
  for (let i = open; i < text.length; i++) {
    if (text[i] === "{") depth++;
    else if (text[i] === "}" && --depth === 0) return text.slice(open + 1, i);
  }
  throw new Error("unbalanced braces");
}

/** Attribute lines directly above `index` (derive, serde, doc comments). */
function attrsBefore(text: string, index: number): string {
  const lines = text.slice(0, index).split("\n");
  lines.pop();
  const out: string[] = [];
  while (lines.length > 0) {
    const l = (lines.pop() as string).trim();
    if (l.startsWith("#[") || l.startsWith("//")) out.unshift(l);
    else break;
  }
  return out.join("\n");
}

export function parseRust(source: string): { structs: Map<string, RustStruct>; enums: Map<string, RustEnum>; tagged: Map<string, RustTagged> } {
  const text = source.replace(/\r\n/g, "\n");
  const structs = new Map<string, RustStruct>();
  const enums = new Map<string, RustEnum>();
  const tagged = new Map<string, RustTagged>();
  for (const m of text.matchAll(/pub struct (\w+)\s*\{/g)) {
    const attrs = attrsBefore(text, m.index as number);
    const body = blockAfter(text, (m.index as number) + m[0].length - 1);
    const camelCase = /rename_all\s*=\s*"camelCase"/.test(attrs);
    const structDefault = /serde\([^)]*\bdefault\b/.test(attrs);
    const fields: Field[] = [];
    let pending = "";
    for (const raw of body.split("\n")) {
      const l = raw.trim();
      if (l.startsWith("#[")) {
        pending += l;
        continue;
      }
      if (l === "" || l.startsWith("//")) continue;
      const f = /^pub (\w+):\s*(.+?),?$/.exec(l);
      if (f) {
        const rename = /rename\s*=\s*"(\w+)"/.exec(pending);
        const name = rename ? (rename[1] as string) : camelCase ? camel(f[1] as string) : (f[1] as string);
        fields.push({ name, shape: rustShape(f[2] as string), optional: structDefault || /^Option</.test((f[2] as string).trim()) || /\bdefault\b|skip_serializing_if/.test(pending) });
      }
      pending = "";
    }
    structs.set(m[1] as string, { name: m[1] as string, fields });
  }
  for (const m of text.matchAll(/pub enum (\w+)\s*\{/g)) {
    const attrs = attrsBefore(text, m.index as number);
    const body = blockAfter(text, (m.index as number) + m[0].length - 1);
    const name = m[1] as string;
    if (/serde\([^)]*tag\s*=\s*"type"/.test(attrs)) {
      const variants: Record<string, string[]> = {};
      for (const v of body.matchAll(/^\s{4}(\w+)\s*\{([^}]*)\}/gm)) {
        const names = [...(v[2] as string).matchAll(/^\s*(?:#\[[^\]]*\]\s*)*(\w+):/gm)].map((f) => f[1] as string);
        variants[snake(v[1] as string)] = names;
      }
      tagged.set(name, { name, variants });
    } else if (/rename_all\s*=\s*"snake_case"/.test(attrs)) {
      const variants = body
        .split("\n")
        .map((l) => /^\s*(\w+),?\s*$/.exec(l)?.[1])
        .filter((x): x is string => !!x)
        .map(snake);
      enums.set(name, { name, variants });
    }
  }
  return { structs, enums, tagged };
}

// ---------------------------------------------------------------- TypeScript side

export interface TsModel {
  interfaces: Map<string, Field[]>;
  literals: Map<string, string[]>; // type X = "a" | "b"
  unions: Map<string, Record<string, string[]>>; // discriminated union -> tag -> field names
}

function tsShape(t: string): { shape: Shape; literals?: string[] } {
  let ty = t.trim();
  const lits = ty.split("|").map((x) => x.trim());
  if (lits.length > 1 && lits.every((x) => /^"[^"]*"$/.test(x) || x === "null")) {
    const nullable = lits.includes("null");
    const values = lits.filter((x) => x !== "null").map((x) => x.slice(1, -1));
    const base: Shape = { k: "string" };
    return { shape: nullable ? { k: "nullable", of: base } : base, literals: values };
  }
  if (/\|\s*null$/.test(ty)) {
    ty = ty.replace(/\s*\|\s*null$/, "");
    const inner = tsShape(ty);
    return { shape: { k: "nullable", of: inner.shape }, literals: inner.literals };
  }
  if (/^\(.+\)\[\]$/.test(ty) || ty.endsWith("[]")) return { shape: { k: "array", of: tsShape(ty.replace(/\[\]$/, "")).shape } };
  const rec = /^Record<string,\s*(.+)>$/.exec(ty);
  if (rec) return { shape: { k: "record", of: tsShape(rec[1] as string).shape } };
  if (ty === "string" || ty === "number" || ty === "boolean") return { shape: { k: ty } };
  return { shape: { k: "ref", name: ty } };
}

export function parseTs(source: string): TsModel {
  const text = source.replace(/\r\n/g, "\n");
  const interfaces = new Map<string, Field[]>();
  const literals = new Map<string, string[]>();
  const unions = new Map<string, Record<string, string[]>>();
  for (const m of text.matchAll(/export interface (\w+)\s*\{/g)) {
    const body = blockAfter(text, (m.index as number) + m[0].length - 1);
    const fields: Field[] = [];
    for (const l of body.split("\n")) {
      const f = /^\s*(\w+)(\?)?:\s*(.+?);\s*$/.exec(l);
      if (!f) continue;
      const { shape, literals: lit } = tsShape(f[3] as string);
      fields.push({ name: f[1] as string, shape, optional: !!f[2] });
      if (lit) literals.set(`${m[1] as string}.${f[1] as string}`, lit);
    }
    interfaces.set(m[1] as string, fields);
  }
  for (const m of text.matchAll(/export type (\w+) =/g)) {
    const from = (m.index as number) + m[0].length;
    const end = text.indexOf("\n\n", from);
    const rhs = text.slice(from, end < 0 ? text.length : end);
    if (/^\s*\|?\s*\{/.test(rhs)) {
      const variants: Record<string, string[]> = {};
      for (const v of rhs.matchAll(/\{\s*type:\s*"(\w+)";([^}]*)\}/g)) {
        variants[v[1] as string] = [...(v[2] as string).matchAll(/(\w+):/g)].map((f) => f[1] as string);
      }
      unions.set(m[1] as string, variants);
    } else {
      const parts = rhs.trim().replace(/;$/, "").split("|").map((x) => x.trim());
      if (parts.every((x) => /^"[^"]*"$/.test(x))) literals.set(m[1] as string, parts.map((x) => x.slice(1, -1)));
    }
  }
  return { interfaces, literals, unions };
}

// ---------------------------------------------------------------- comparison

const RUST_NAME: Record<string, string> = { SettingsDto: "Settings" };
const sameShape = (r: Shape, t: Shape, rustName: (n: string) => string, isLiteral: (n: string) => boolean): boolean => {
  // a TypeScript alias for a string-literal union is a plain Rust String (or a Rust enum of that name)
  if (t.k === "ref" && isLiteral(t.name) && (r.k === "string" || (r.k === "ref" && r.name === t.name))) return true;
  if (r.k === "nullable" || t.k === "nullable") return r.k === t.k && sameShape((r as { of: Shape }).of, (t as { of: Shape }).of, rustName, isLiteral);
  if (r.k === "array" || r.k === "record") return t.k === r.k && sameShape(r.of, (t as { of: Shape }).of, rustName, isLiteral);
  if (r.k === "ref") return t.k === "ref" && rustName(t.name) === r.name;
  return r.k === t.k;
};
const show = (s: Shape): string => (s.k === "array" || s.k === "record" || s.k === "nullable" ? `${s.k}<${show(s.of)}>` : s.k === "ref" ? s.name : s.k);

export interface Rust {
  structs: Map<string, RustStruct>;
  enums: Map<string, RustEnum>;
  tagged: Map<string, RustTagged>;
}

/** Returns one message per difference; empty when the TypeScript types match the Rust DTOs. */
export function compare(rust: Rust, ts: TsModel): string[] {
  const out: string[] = [];
  const isLiteral = (n: string) => ts.literals.has(n);
  const rustName = (n: string) => RUST_NAME[n] ?? (n === "RenameRule" ? "Rule" : n);
  for (const [name, tsFields] of ts.interfaces) {
    const rs = rust.structs.get(RUST_NAME[name] ?? name);
    if (!rs) {
      out.push(`${name}: no Rust struct`);
      continue;
    }
    const rf = new Map(rs.fields.map((f) => [f.name, f]));
    const tf = new Map(tsFields.map((f) => [f.name, f]));
    for (const f of rs.fields) if (!tf.has(f.name)) out.push(`${name}.${f.name}: in Rust, missing in types.ts`);
    for (const f of tsFields) {
      const r = rf.get(f.name);
      if (!r) {
        out.push(`${name}.${f.name}: in types.ts, missing in Rust`);
        continue;
      }
      if (f.optional && !r.optional) out.push(`${name}.${f.name}: optional in types.ts but required in Rust`);
      // an optional TS field mirrors a Rust `default`: the shape check still applies to the value
      if (!sameShape(r.shape, f.shape, rustName, isLiteral)) out.push(`${name}.${f.name}: Rust ${show(r.shape)} vs types.ts ${show(f.shape)}`);
    }
  }
  for (const [name, variants] of ts.unions) {
    const rt = rust.tagged.get(rustName(name));
    if (!rt) {
      out.push(`${name}: no Rust tagged enum`);
      continue;
    }
    const a = Object.keys(rt.variants).sort().join(",");
    const b = Object.keys(variants).sort().join(",");
    if (a !== b) out.push(`${name}: tags Rust [${a}] vs types.ts [${b}]`);
    for (const [tag, fields] of Object.entries(variants)) {
      const rf = rt.variants[tag];
      if (rf && [...rf].sort().join(",") !== fields.filter((x) => x !== "type").sort().join(",")) {
        out.push(`${name}.${tag}: fields Rust [${[...rf].sort()}] vs types.ts [${fields.filter((x) => x !== "type").sort()}]`);
      }
    }
  }
  for (const [name, values] of ts.literals) {
    if (name.includes(".")) continue;
    const re = rust.enums.get(name);
    if (re && [...re.variants].sort().join(",") !== [...values].sort().join(",")) out.push(`${name}: variants Rust [${re.variants}] vs types.ts [${values}]`);
  }
  return out;
}

/** Every string-literal union member of types.ts must be produced somewhere in the Rust source. */
export function missingLiterals(ts: TsModel, rustText: string, enums: Map<string, RustEnum>): string[] {
  const out: string[] = [];
  for (const [name, values] of ts.literals) {
    if (enums.has(name)) continue; // a real Rust enum: `compare` checks its variants
    for (const v of values) if (!rustText.includes(`"${v}"`)) out.push(`${name}: "${v}" never appears in the Rust source`);
  }
  return out;
}
