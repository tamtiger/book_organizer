import { useEffect, useRef } from "react";

/**
 * A screen that stays mounted must not be remounted (that would drop a running apply, its result and
 * Undo). Instead App bumps `version` when the data under it changed; the screen reloads once, and only
 * while it is visible (`active`) and idle (`!busy`). A hidden screen reloads when it is opened again.
 */
export function useReloadWhenStale(version: number, active: boolean, busy: boolean, reload: () => void | Promise<void>) {
  const handled = useRef(version);
  const fn = useRef(reload);
  fn.current = reload;
  useEffect(() => {
    if (!active || busy || handled.current === version) return;
    handled.current = version;
    void fn.current();
  }, [version, active, busy]);
}

/** Errors that mean the backend refused the request before it touched any file. */
export function rejectedBeforeRunning(e: unknown): boolean {
  const code = typeof e === "object" && e !== null && "code" in e ? (e as { code: unknown }).code : null;
  return typeof code === "string" && (code === "scan_running" || code === "busy" || code.startsWith("bad_"));
}
