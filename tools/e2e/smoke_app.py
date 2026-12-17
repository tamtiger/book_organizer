"""Smoke test: build the UI and bo_app, launch it, find the main window, wait for its database, check it did not crash.

Usage: python -B tools/e2e/smoke_app.py   (opens the app window for a few seconds)
Uses a throwaway WebView2 profile dir and a throwaway data dir (BO_DATA_DIR, honoured by debug
builds only) so nothing of the user's is touched. It waits for conditions (window shown, database
created) instead of sleeping for a fixed time.
"""
import ctypes
import shutil
import os
import subprocess
import sys
import tempfile
import time
from ctypes import wintypes
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TITLE = "Book Organizer"
user32 = ctypes.windll.user32


def run(cmd, **kw):
    return subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace", **kw)


def windows_of(pid):
    found = []
    cb_t = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)

    def cb(hwnd, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value == pid:
            n = user32.GetWindowTextLengthW(hwnd)
            buf = ctypes.create_unicode_buffer(n + 1)
            user32.GetWindowTextW(hwnd, buf, n + 1)
            if buf.value and user32.IsWindowVisible(hwnd):
                found.append(buf.value)
        return True

    user32.EnumWindows(cb_t(cb), 0)
    return found


def wait_for(proc, cond, timeout, what, step=0.1):
    """Polls `cond` until it holds. Returns an error text if the app exits first or time runs out."""
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        if proc.poll() is not None:
            return f"ứng dụng thoát sớm, mã {proc.returncode}"
        if cond():
            return None
        time.sleep(step)
    return f"hết {timeout:g} giây mà chưa thấy {what}"


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    env = dict(os.environ, PATH=str(Path.home() / ".cargo" / "bin") + os.pathsep + os.environ["PATH"])
    npm = shutil.which("npm", path=env["PATH"]) or "npm"
    cargo = shutil.which("cargo", path=env["PATH"]) or "cargo"
    for cmd, cwd in ((([npm, "run", "build"]), ROOT / "ui"), ([cargo, "build", "-p", "bo_app", "-j", "2"], ROOT)):
        r = run(cmd, cwd=cwd, env=env)
        if r.returncode != 0:
            print("build thất bại:", " ".join(cmd), "\n", (r.stdout + r.stderr)[-600:])
            return 1
    exe = ROOT / "target" / "debug" / "bo_app.exe"
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        profile = Path(tmp) / "webview"
        data = Path(tmp) / "data"
        profile.mkdir()
        data.mkdir()
        env["WEBVIEW2_USER_DATA_FOLDER"] = str(profile)
        env["BO_DATA_DIR"] = str(data)
        p = subprocess.Popen([str(exe)], env=env, cwd=tmp)
        try:
            err = wait_for(p, lambda: TITLE in windows_of(p.pid), 20, "cửa sổ chính 'Book Organizer'")
            if err:
                print(err)
                return 1
            # the backend is up once it has created its database in the throwaway folder
            err = wait_for(p, lambda: (data / "bo.db").exists(), 20, "cơ sở dữ liệu trong thư mục dữ liệu tạm")
            if err:
                print(err)
                return 1
            if p.poll() is not None:  # it must not have crashed right after start-up
                print("ứng dụng chết sau khi tạo DB, mã", p.returncode)
                return 1
            print("smoke: cửa sổ 'Book Organizer' đã mở, DB tạm đã được tạo và ứng dụng vẫn chạy")
            return 0
        finally:
            if p.poll() is None:
                p.terminate()
                try:
                    p.wait(5)
                except subprocess.TimeoutExpired:
                    p.kill()


if __name__ == "__main__":
    sys.exit(main())
