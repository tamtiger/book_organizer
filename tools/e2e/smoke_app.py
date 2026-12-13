"""Smoke test: build the UI and bo_app, launch it, find the main window, check it stays alive.

Usage: python -B tools/e2e/smoke_app.py   (opens the app window for a few seconds)
Uses a throwaway WebView2 profile dir so nothing of the user's is touched.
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
        env["WEBVIEW2_USER_DATA_FOLDER"] = tmp
        p = subprocess.Popen([str(exe)], env=env, cwd=tmp)
        try:
            title = None
            for _ in range(40):
                time.sleep(0.5)
                if p.poll() is not None:
                    print("ứng dụng thoát sớm, mã", p.returncode)
                    return 1
                if TITLE in windows_of(p.pid):
                    title = TITLE
                    break
            if not title:
                print("không thấy cửa sổ chính 'Book Organizer'")
                return 1
            time.sleep(3)
            if p.poll() is not None:
                print("ứng dụng chết sau khi mở cửa sổ, mã", p.returncode)
                return 1
            print("smoke: cửa sổ 'Book Organizer' đã mở và vẫn chạy sau 3 giây")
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
