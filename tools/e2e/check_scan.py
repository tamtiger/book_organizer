"""E2E: generate a fixture, run bo-cli scan, compare the DB with the fixture's expected.json.

Usage: python -B tools/e2e/check_scan.py
Builds bo-cli with cargo, writes only inside a temp dir, prints counts and group names only.
"""
import json
import os
import sqlite3
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GENERATE = ROOT / "tools" / "fixtures" / "generate.py"


def run(cmd, **kw):
    return subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", **kw)


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    cargo = Path.home() / ".cargo" / "bin"
    env = dict(os.environ, PATH=str(cargo) + os.pathsep + os.environ.get("PATH", ""))
    b = run(["cargo", "build", "--quiet", "-p", "bo_core", "--bin", "bo-cli"], cwd=ROOT, env=env)
    if b.returncode != 0:
        print("cargo build thất bại:\n" + b.stderr[-800:])
        return 1
    exe = ROOT / "target" / "debug" / "bo-cli.exe"
    with tempfile.TemporaryDirectory() as tmp:
        fx, db = Path(tmp) / "fx", Path(tmp) / "bo.db"
        fx.mkdir()
        g = run([sys.executable, "-B", str(GENERATE), str(fx), "--bulk", "50"])
        if g.returncode != 0:
            print("generate.py thất bại:\n" + g.stderr[-800:])
            return 1
        r = run([str(exe), "scan", str(fx), "--db", str(db)])
        print(r.stdout.strip())
        if r.returncode != 0:
            print("bo-cli thoát mã", r.returncode, r.stderr[-400:])
            return 1
        expected = json.loads((fx / "expected.json").read_text(encoding="utf-8"))
        con = sqlite3.connect(db)
        fails = []

        def row(rel):
            full = str(fx / Path(rel))
            got = con.execute(
                "SELECT hash_full, hash_head, file_id, volume_id, status FROM files WHERE path = ?", (full,)
            ).fetchone()
            return got

        for case in expected["cases"]:
            group, files = case["group"], case.get("files", [])
            if case.get("status") != "created":
                continue
            if group == "exact_dup":
                rows = [row(f["path"]) for f in files]
                if any(x is None or x[0] is None for x in rows) or len({x[0] for x in rows}) != 1:
                    fails.append(f"{group}: các file phải có cùng hash_full")
            elif group == "same_size_diff_content":
                rows = [row(f["path"]) for f in files]
                if any(x is None or x[0] is None for x in rows) or len({x[0] for x in rows}) != len(rows):
                    fails.append(f"{group}: hash_full phải khác nhau")
            elif group == "empty_files":
                rows = [row(f["path"]) for f in files]
                if any(x is None or x[0] is not None or x[1] is not None for x in rows):
                    fails.append(f"{group}: file rỗng không được hash")
            elif group == "hardlink":
                rows = [row(f["path"]) for f in files]
                if any(x is None for x in rows) or len({(x[3], x[2]) for x in rows}) != 1:
                    fails.append(f"{group}: hai đường dẫn phải cùng file_id")
            elif group == "pdf_text" or group == "pdf_scan":
                if any(row(f["path"]) is None for f in files):
                    fails.append(f"{group}: thiếu file trong DB")
            elif group == "offline_file":
                f = files[0]
                x = con.execute(
                    "SELECT flags, hash_head FROM files WHERE path = ?", (str(fx / Path(f["path"])),)
                ).fetchone()
                if x is None or not (x[0] & 2) or x[1] is not None:
                    fails.append(f"{group}: phải có cờ cloud_only và không được đọc")
            elif group == "long_path":
                if row(files[0]["path"]) is None:
                    fails.append(f"{group}: đường dẫn dài không được quét")
            print(("OK   " if not any(x.startswith(group + ":") for x in fails) else "FAIL ") + group)
        con.close()
    if fails:
        print("\n".join(fails))
        return 1
    print("e2e: tất cả khớp expected.json")
    return 0


if __name__ == "__main__":
    sys.exit(main())
