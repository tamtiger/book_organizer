"""Dọn dung lượng build của repo (thư mục `target/`).

Dùng: python tools/clean_build.py            # chỉ in kế hoạch và dung lượng sẽ giải phóng
      python tools/clean_build.py --apply    # thực hiện

Vì sao: mỗi lần mã nguồn đổi, cargo tạo thêm một bản mới của ~35 file test tích hợp (.exe và .pdb)
mà không xóa bản cũ, nên `target/` phình lên hàng chục GB. Công cụ này xóa các bản cũ đó bằng
`cargo clean -p bo_core -p bo_app` (giữ nguyên các dependency lớn như tauri và windows, nên lần build
sau vẫn nhanh), xóa cache `target/debug/incremental` và bundle/installer cũ trong
`target/debug/bundle`, `target/release/bundle`. Tauri tự chạy `--apply` trước mỗi lần build release
(`beforeBuildCommand` trong `src-tauri/tauri.conf.json`).

An toàn: chỉ đụng vào bên trong `<repo>/target`; từ chối chạy nếu thư mục không phải gốc workspace,
nếu `target` là liên kết (symlink/junction) hoặc nếu một đường dẫn xóa nằm ngoài `target`.
Chỉ dùng thư viện chuẩn; chạy được từ bất kỳ thư mục nào.
"""

from __future__ import annotations

import argparse
import os
import shutil
import stat
import subprocess
import sys
from pathlib import Path

CRATES = ("bo_core", "bo_app")


class Unsafe(Exception):
    """Một thao tác sẽ chạm ra ngoài `target/` hoặc repo không đúng dạng."""


def repo_root(start: Path | None = None) -> Path:
    return (start or Path(__file__).resolve().parent.parent).resolve()


def is_link(path: Path) -> bool:
    """Symlink hoặc junction/reparse point (Windows): không đi theo."""
    try:
        st = os.lstat(path)
    except OSError:
        return False
    if stat.S_ISLNK(st.st_mode):
        return True
    return bool(getattr(st, "st_file_attributes", 0) & getattr(stat, "FILE_ATTRIBUTE_REPARSE_POINT", 0x400))


def dir_size(path: Path) -> int:
    """Tổng dung lượng tệp dưới `path`, không đi theo liên kết."""
    total = 0
    stack = [path]
    while stack:
        cur = stack.pop()
        try:
            with os.scandir(cur) as it:
                for e in it:
                    if e.is_symlink() or is_link(Path(e.path)):
                        continue
                    if e.is_dir(follow_symlinks=False):
                        stack.append(Path(e.path))
                    else:
                        try:
                            total += e.stat(follow_symlinks=False).st_size
                        except OSError:
                            pass
        except OSError:
            pass
    return total


def human(n: int) -> str:
    size = float(n)
    for unit in ("B", "KB", "MB", "GB"):
        if size < 1024 or unit == "GB":
            return f"{size:.1f} {unit}" if unit != "B" else f"{int(size)} B"
        size /= 1024
    return f"{size:.1f} GB"


def check_repo(repo: Path) -> Path:
    """Trả về `target` đã kiểm tra, hoặc ném `Unsafe`."""
    if not (repo / "Cargo.toml").is_file() or "[workspace]" not in (repo / "Cargo.toml").read_text(encoding="utf-8"):
        raise Unsafe(f"{repo.name}: không phải gốc workspace cargo (thiếu [workspace] trong Cargo.toml)")
    target = repo / "target"
    if is_link(target):
        raise Unsafe("target là liên kết (symlink/junction), từ chối chạy")
    return target


def inside(target: Path, path: Path) -> bool:
    try:
        path.resolve().relative_to(target.resolve())
        return True
    except ValueError:
        return False


def plan(repo: Path) -> dict:
    """Mô tả việc sẽ làm: các thư mục sẽ xóa và dung lượng ước tính giải phóng."""
    target = check_repo(repo)
    build = target / "debug" / "build"
    owned = [build / c for c in CRATES]
    remove = [
        target / "debug" / "incremental",
        target / "debug" / "bundle",
        target / "release" / "bundle",
    ]
    for p in remove:
        if not inside(target, p):
            raise Unsafe(f"{p} nằm ngoài target")
    est = sum(dir_size(p) for p in owned + remove if p.is_dir())
    return {"target": target, "remove": remove, "estimate": est}


def run(repo: Path, apply: bool, use_cargo: bool = True, out=print) -> int:
    try:
        p = plan(repo)
    except Unsafe as e:
        out(f"TỪ CHỐI: {e}")
        return 2
    target: Path = p["target"]
    cmd = ["cargo", "clean", *sum((["-p", c] for c in CRATES), [])]
    out(f"Thư mục build: {target} ({human(dir_size(target)) if target.is_dir() else 'chưa có'})")
    if use_cargo:
        out("Sẽ chạy: " + " ".join(cmd))
    for d in p["remove"]:
        out(f"Sẽ xóa: {d} ({human(dir_size(d)) if d.is_dir() else 'không có'})")
    out(f"Ước tính giải phóng: {human(p['estimate'])}")
    if not apply:
        out("Chế độ xem trước (dry-run): chưa xóa gì. Thêm --apply để thực hiện.")
        return 0
    before = dir_size(target) if target.is_dir() else 0
    if use_cargo and target.is_dir():
        r = subprocess.run(cmd, cwd=repo)
        if r.returncode != 0:
            out(f"cargo clean lỗi (mã {r.returncode}), dừng.")
            return r.returncode
    for d in p["remove"]:
        if d.is_dir():
            if is_link(d) or not inside(target, d):
                out(f"TỪ CHỐI xóa {d}")
                return 2
            shutil.rmtree(d)
    after = dir_size(target) if target.is_dir() else 0
    out(f"Đã giải phóng: {human(max(before - after, 0))} (target còn {human(after)}).")
    return 0


def main(argv: list[str] | None = None) -> int:
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8", errors="replace")  # console Windows mặc định cp1252
    ap = argparse.ArgumentParser(description="Dọn dung lượng build của repo (mặc định chỉ xem trước).")
    ap.add_argument("--apply", action="store_true", help="thực hiện thật")
    ap.add_argument("--repo", type=Path, default=None, help="gốc repo (mặc định: thư mục cha của tools/)")
    ap.add_argument("--no-cargo", action="store_true", help="bỏ qua cargo clean (chỉ xóa incremental)")
    a = ap.parse_args(argv)
    return run(repo_root(a.repo), a.apply, use_cargo=not a.no_cargo)


if __name__ == "__main__":
    sys.exit(main())
