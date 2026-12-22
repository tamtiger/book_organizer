// Runs every ui_*.mjs scenario one after another on the real app and fails if any of them fails.
import { spawnSync } from "node:child_process";
import { readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const scenarios = readdirSync(here).filter((f) => /^ui_.+\.mjs$/.test(f) && f !== "ui_all.mjs" && f !== "ui_harness.mjs").sort();
const failed = scenarios.filter((f) => {
  console.log(`== ${f}`);
  return spawnSync(process.execPath, [join(here, f)], { stdio: "inherit" }).status !== 0;
});
console.log(failed.length ? `FAILED: ${failed.join(", ")}` : `OK: ${scenarios.length} scenarios`);
process.exit(failed.length ? 1 : 0);
