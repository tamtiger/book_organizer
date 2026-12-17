"""Kiểm tra tài liệu: liên kết, đường dẫn trong README, mục lục.

Dùng: python tools/check_docs.py   (chạy được từ bất kỳ thư mục nào; chỉ dùng thư viện chuẩn)
Thoát 0 khi sạch, 1 khi có lỗi; mỗi lỗi in một dòng `tệp:dòng: thông báo`.

Kiểm tra:
1. Mọi liên kết/ảnh Markdown tương đối trong README.md và docs/**/*.md trỏ tới đường dẫn có thật.
2. Mọi đường dẫn đặt trong dấu backtick ở README.md trông như đường dẫn repo (có `/` và có phần mở
   rộng hoặc kết thúc bằng `/`) đều tồn tại. Thư mục sinh ra khi build (`target/`, `ui/dist/`,
   `ui/node_modules/`) được bỏ qua vì chưa chắc đã có.
3. README.md không còn cụm "chưa có code".
4. Mục lục của README.md liên kết tới mọi docs/NN-*.md và đủ cả 01..11.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
README = ROOT / "README.md"
DOCS = ROOT / "docs"

LINK_RE = re.compile(r"!?\[[^\]]*\]\(\s*<?([^)\s>]+)>?(?:\s+\"[^\"]*\")?\s*\)")
TICK_RE = re.compile(r"`([^`\n]+)`")
FENCE_RE = re.compile(r"^\s*(```|~~~)")
GENERATED = ("target/", "ui/dist/", "ui/node_modules/")
EXPECTED_DOC_NUMBERS = [f"{n:02d}" for n in range(1, 12)]


def rel(p: Path) -> str:
    try:
        return p.relative_to(ROOT).as_posix()
    except ValueError:
        return p.as_posix()


def lines_outside_fences(path: Path):
    """Yield (số dòng, nội dung) bỏ qua khối mã rào bằng ``` hoặc ~~~."""
    in_fence = False
    for no, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if FENCE_RE.match(line):
            in_fence = not in_fence
            continue
        if not in_fence:
            yield no, line


def check_links(path: Path, problems: list[str]) -> None:
    for no, line in lines_outside_fences(path):
        line = TICK_RE.sub("", line)  # `[x](y)` trong backtick là ví dụ, không phải liên kết
        for m in LINK_RE.finditer(line):
            target = m.group(1)
            if re.match(r"^[a-zA-Z][a-zA-Z0-9+.-]*:", target) or target.startswith("#"):
                continue  # http:, mailto:, neo trong cùng tệp
            target = target.split("#", 1)[0].split("?", 1)[0]
            if not target:
                continue
            dest = (path.parent / target).resolve()
            if not dest.exists():
                problems.append(f"{rel(path)}:{no}: liên kết hỏng -> {m.group(1)}")


def looks_like_repo_path(s: str) -> bool:
    if " " in s or any(c in s for c in "{}*<>|=%$\\:"):
        return False
    if s.startswith(("/", "~", ".", "http")):
        return False
    if "/" not in s:
        return False
    return s.endswith("/") or re.search(r"\.[A-Za-z0-9]+$", s.rsplit("/", 1)[-1]) is not None


def check_readme_paths(problems: list[str]) -> None:
    for no, line in lines_outside_fences(README):
        for m in TICK_RE.finditer(line):
            s = m.group(1).strip()
            if not looks_like_repo_path(s) or s.startswith(GENERATED):
                continue
            if not (ROOT / s).exists():
                problems.append(f"{rel(README)}:{no}: đường dẫn không tồn tại -> {s}")


def check_phrase(problems: list[str]) -> None:
    for no, line in enumerate(README.read_text(encoding="utf-8").splitlines(), 1):
        if "chưa có code" in line.lower():
            problems.append(f"{rel(README)}:{no}: còn cụm \"chưa có code\"")


def check_toc(problems: list[str]) -> None:
    text = README.read_text(encoding="utf-8")
    present = sorted(p.name for p in DOCS.glob("[0-9][0-9]-*.md"))
    numbers = {n[:2] for n in present}
    for n in EXPECTED_DOC_NUMBERS:
        if n not in numbers:
            problems.append(f"docs/{n}-*.md:1: thiếu tài liệu số {n}")
    for name in present:
        if f"docs/{name}" not in text:
            problems.append(f"{rel(README)}:1: mục lục không liệt kê docs/{name}")


def main() -> int:
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8", errors="replace")  # console Windows mặc định cp1252
    sys.stdout.reconfigure(encoding="utf-8")
    problems: list[str] = []
    if not README.is_file():
        print("README.md:1: không có README.md")
        return 1
    for md in [README, *sorted(DOCS.rglob("*.md"))]:
        check_links(md, problems)
    check_readme_paths(problems)
    check_phrase(problems)
    check_toc(problems)
    for p in problems:
        print(p)
    if problems:
        print(f"{len(problems)} vấn đề.")
        return 1
    print("Tài liệu sạch: liên kết, đường dẫn README và mục lục đều khớp.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
