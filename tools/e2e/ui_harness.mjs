// Runs a scenario against the real app (debug build) over WebView2's remote debugging port.
// Uses a throwaway data dir (BO_DATA_DIR), WebView2 profile and book folder, and stops only the
// processes it started. Playwright is the globally installed one (`npm i -g playwright`).
import { spawn, spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { createServer } from "node:net";
import { homedir, tmpdir } from "node:os";
import { delimiter, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

export const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
const UI = join(ROOT, "ui");
const env = { ...process.env, PATH: join(homedir(), ".cargo", "bin") + delimiter + process.env.PATH };

function playwright() {
  const global = spawnSync("npm root -g", { shell: true, encoding: "utf8" }).stdout.trim();
  return createRequire(join(global, "index.js"))("playwright");
}

const freePort = (port = 0) =>
  new Promise((done, fail) => {
    const server = createServer();
    server.once("error", () => fail(new Error(`cổng ${port} đang bận: hãy đóng Vite hoặc app đang chạy`)));
    server.listen(port, "127.0.0.1", () => {
      const { port: got } = server.address();
      server.close(() => done(got));
    });
  });

async function until(what, check, timeout = 30_000) {
  const end = Date.now() + timeout;
  let last;
  for (;;) {
    try {
      const value = await check();
      if (value) return value;
    } catch (e) {
      last = e;
    }
    if (Date.now() > end) throw new Error(`hết giờ chờ ${what}${last ? `: ${last.message}` : ""}`);
    await new Promise((r) => setTimeout(r, 150));
  }
}

const killTree = (child) => {
  if (child?.pid && child.exitCode === null) spawnSync("taskkill", ["/PID", String(child.pid), "/T", "/F"]);
};

/** Small fake books with distinct content: `{ "Folder/name.pdf": "text" }`. */
export function writeBooks(dir, books) {
  for (const [name, content] of Object.entries(books)) {
    const path = join(dir, name);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, content);
  }
}

/** Starts the app, hands `run` a driver and always tears everything down. Exit code 1 on failure. */
export async function withApp(name, run) {
  const tmp = mkdtempSync(join(tmpdir(), `bo-e2e-${name}-`));
  const books = join(tmp, "books");
  const data = join(tmp, "data");
  const profile = join(tmp, "webview");
  for (const d of [books, data, profile]) mkdirSync(d);
  let vite;
  let app;
  let browser;
  const failures = [];
  const consoleErrors = [];
  try {
    await freePort(1420);
    const build = spawnSync("cargo", ["build", "-p", "bo_app", "-j", "4"], { cwd: ROOT, env, encoding: "utf8" });
    if (build.status !== 0) throw new Error(`cargo build thất bại:\n${build.stderr?.slice(-1500)}`);
    vite = spawn(process.execPath, [join(UI, "node_modules", "vite", "bin", "vite.js"), "--port", "1420", "--strictPort"], { cwd: UI, env, stdio: "ignore" });
    await until("Vite", async () => (await fetch("http://localhost:1420")).ok);
    const port = await freePort();
    const { chromium } = playwright();
    let page;
    /** Starts the app (again) on the same data and returns its page. */
    const launch = async () => {
      app = spawn(join(ROOT, "target", "debug", "bo_app.exe"), [], {
        cwd: tmp,
        stdio: "ignore",
        env: {
          ...env,
          BO_DATA_DIR: data,
          WEBVIEW2_USER_DATA_FOLDER: profile,
          WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}`,
        },
      });
      browser = await until("cổng CDP", () => chromium.connectOverCDP(`http://127.0.0.1:${port}`));
      page = await until("trang app", () => browser.contexts()[0]?.pages()[0]);
      page.setDefaultTimeout(10_000);
      page.on("console", (m) => m.type() === "error" && consoleErrors.push(m.text()));
      page.on("pageerror", (e) => consoleErrors.push(String(e)));
      await until("màn hình đầu", () => page.getByRole("navigation").isVisible());
      return page;
    };
    await launch();
    /** `between(dataDir)` runs while the app is closed. */
    const restart = async (between) => {
      await browser.close();
      const gone = new Promise((done) => app.once("exit", done));
      killTree(app);
      await gone;
      await between?.(data);
      return launch();
    };
    const nav = (label) => page.getByRole("navigation").getByRole("button", { name: label, exact: true }).click();

    const invoke = (cmd, args = {}) => page.evaluate(([c, a]) => window.__TAURI_INTERNALS__.invoke(c, a), [cmd, args]);
    const check = (ok, what) => {
      console.log(`${ok ? "PASS" : "FAIL"}  ${what}`);
      if (!ok) failures.push(what);
    };
    /** Indexes the throwaway book folder and waits until `count` books can be listed. */
    const scan = async (count) => {
      await invoke("scan_start", { roots: [books], excludes: [] });
      await until("quét xong", async () => (await invoke("suggestions", { filter: ALL })).total >= count, 60_000);
    };
    const reload = async () => {
      await page.reload();
      await until("màn hình đầu", () => page.getByRole("navigation").isVisible());
    };
    await run({ page, nav, invoke, check, scan, reload, restart, until, books, consoleErrors });
  } catch (e) {
    failures.push(e.message);
    console.log(`ERROR ${e.message.slice(0, 2000)}`);
  } finally {
    await browser?.close().catch(() => {});
    killTree(app);
    killTree(vite);
    try {
      rmSync(tmp, { recursive: true, force: true, maxRetries: 20, retryDelay: 250 });
    } catch {
      console.log("không xóa được thư mục tạm của lần chạy này");
    }
  }
  if (consoleErrors.length) console.log(`CONSOLE ERRORS (${consoleErrors.length}):`, consoleErrors.slice(0, 5));
  console.log(failures.length ? `FAILED: ${failures.length}` : "OK");
  process.exit(failures.length ? 1 : 0);
}

export const ALL = { level: null, topicId: null, onlyScans: false, onlyNew: false, offset: 0, limit: 500 };
