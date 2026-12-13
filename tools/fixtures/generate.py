#!/usr/bin/env python3
"""Synthetic fixture generator for Book Organizer (docs/09-formats-and-test-data.md).

Usage:
    python tools/fixtures/generate.py <empty_target_dir> [--seed N] [--bulk N]
                                      [--large-mb N] [--hold-locks]

Writes a deterministic tree of book-like files plus ``expected.json`` describing
what each case should produce. It only ever creates files inside the target
directory and never deletes anything. The target must not exist yet or be empty.
"""
from __future__ import annotations

import argparse
import contextlib
import hashlib
import io
import json
import os
import random
import sys
import unicodedata
import zipfile
from pathlib import Path

FIXTURE_VERSION = 1
BASE_MTIME = 1_600_000_000  # 2020-09-13, fixed so results do not depend on "now"
DAY = 86_400
IS_WINDOWS = os.name == "nt"


class FixtureError(Exception):
    """Raised for an unsafe target or an unusable option."""


# --------------------------------------------------------------------------- paths
def _ext(path: Path | str) -> str:
    """Path string that tolerates > 260 characters on Windows."""
    p = os.path.abspath(str(path))
    if IS_WINDOWS and not p.startswith("\\\\?\\"):
        p = "\\\\?\\" + p
    return p


def _check_target(out: Path) -> Path:
    out = Path(os.path.abspath(out))
    home = Path.home().resolve()
    resolved = out.resolve()
    if resolved == Path(resolved.anchor) or resolved == home or resolved in home.parents:
        raise FixtureError(f"Từ chối thư mục đích quá rộng: {resolved}")
    if out.exists():
        if not out.is_dir():
            raise FixtureError(f"Đích không phải thư mục: {out}")
        if any(out.iterdir()):
            raise FixtureError(f"Thư mục đích không rỗng: {out}")
    return out


def _safe_rel(rel: str) -> str:
    p = Path(rel)
    if p.is_absolute() or ".." in p.parts or not rel:
        raise FixtureError(f"Đường dẫn tương đối không hợp lệ: {rel}")
    return rel


def _reason(prefix: str, err: BaseException) -> str:
    """Skip reason without OS messages, which can embed absolute paths."""
    code = getattr(err, "winerror", None) or getattr(err, "errno", None)
    return f"{prefix} (mã lỗi {code})" if code else prefix


# --------------------------------------------------------------------------- builders
def _pdf(objects: list[bytes]) -> bytes:
    """Assemble a minimal valid PDF from already-numbered object bodies."""
    buf = bytearray(b"%PDF-1.4\n")
    offsets = []
    for i, body in enumerate(objects, start=1):
        offsets.append(len(buf))
        buf += f"{i} 0 obj\n".encode() + body + b"\nendobj\n"
    xref = len(buf)
    buf += f"xref\n0 {len(objects) + 1}\n".encode() + b"0000000000 65535 f \n"
    for off in offsets:
        buf += f"{off:010d} 00000 n \n".encode()
    buf += f"trailer\n<< /Size {len(objects) + 1} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n".encode()
    return bytes(buf)


def make_text_pdf(title: str, body: str) -> bytes:
    safe = (title + " " + body).replace("\\", "").replace("(", "").replace(")", "")
    stream = f"BT /F1 12 Tf 72 720 Td ({safe}) Tj ET".encode("ascii", "replace")
    return _pdf([
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 4 0 R "
        b"/Resources << /Font << /F1 5 0 R >> >> >>",
        b"<< /Length " + str(len(stream)).encode() + b" >>\nstream\n" + stream + b"\nendstream",
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
    ])


def make_scan_pdf(pixels: bytes) -> bytes:
    """A page that is only an image: no text operators at all."""
    stream = b"q 595 0 0 842 0 0 cm /Im0 Do Q"
    return _pdf([
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 4 0 R "
        b"/Resources << /XObject << /Im0 5 0 R >> >> >>",
        b"<< /Length " + str(len(stream)).encode() + b" >>\nstream\n" + stream + b"\nendstream",
        b"<< /Type /XObject /Subtype /Image /Width 8 /Height 8 /ColorSpace /DeviceGray "
        b"/BitsPerComponent 8 /Length 64 >>\nstream\n" + pixels[:64].ljust(64, b"\0") + b"\nendstream",
    ])


def make_epub(title: str, author: str, isbn: str) -> bytes:
    def info(name: str) -> zipfile.ZipInfo:
        zi = zipfile.ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
        zi.external_attr = 0o644 << 16
        return zi

    container = ('<?xml version="1.0"?><container version="1.0" '
                 'xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles>'
                 '<rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>'
                 '</rootfiles></container>')
    opf = ('<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" '
           'version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/">'
           f'<dc:title>{title}</dc:title><dc:creator>{author}</dc:creator>'
           f'<dc:identifier id="id">urn:isbn:{isbn}</dc:identifier><dc:language>en</dc:language>'
           '<dc:subject>Programming</dc:subject></metadata><manifest/><spine/></package>')
    bio = io.BytesIO()
    with zipfile.ZipFile(bio, "w") as z:
        z.writestr(info("mimetype"), "application/epub+zip", compress_type=zipfile.ZIP_STORED)
        z.writestr(info("META-INF/container.xml"), container, compress_type=zipfile.ZIP_DEFLATED)
        z.writestr(info("OEBPS/content.opf"), opf, compress_type=zipfile.ZIP_DEFLATED)
    return bio.getvalue()


# --------------------------------------------------------------------------- Windows helpers
@contextlib.contextmanager
def hold_exclusive(path: Path | str):
    """Hold an exclusive (share mode 0) handle so other opens raise PermissionError."""
    if not IS_WINDOWS:
        raise FixtureError("hold_exclusive cần Windows (share mode).")
    import ctypes
    from ctypes import wintypes

    k32 = ctypes.WinDLL("kernel32", use_last_error=True)
    k32.CreateFileW.restype = wintypes.HANDLE
    k32.CreateFileW.argtypes = [wintypes.LPCWSTR, wintypes.DWORD, wintypes.DWORD, wintypes.LPVOID,
                                wintypes.DWORD, wintypes.DWORD, wintypes.HANDLE]
    k32.CloseHandle.argtypes = [wintypes.HANDLE]
    handle = k32.CreateFileW(_ext(path), 0x80000000, 0, None, 3, 0x80, None)
    invalid = ctypes.c_void_p(-1).value
    if handle is None or handle == invalid:
        raise OSError(ctypes.get_last_error(), "không giữ được handle độc quyền")
    try:
        yield
    finally:
        k32.CloseHandle(handle)


def _set_offline(path: str) -> None:
    import ctypes
    k32 = ctypes.WinDLL("kernel32", use_last_error=True)
    FILE_ATTRIBUTE_ARCHIVE, FILE_ATTRIBUTE_OFFLINE = 0x20, 0x1000
    if not k32.SetFileAttributesW(path, FILE_ATTRIBUTE_ARCHIVE | FILE_ATTRIBUTE_OFFLINE):
        raise OSError(ctypes.get_last_error(), "SetFileAttributesW thất bại")


# --------------------------------------------------------------------------- generator
class _Builder:
    def __init__(self, out: Path, seed: int):
        self.out, self.seed = out, seed
        self.cases: list[dict] = []
        self.counter = 0
        self.lock_paths: list[Path] = []

    def blob(self, label: str, n: int) -> bytes:
        return random.Random(f"{self.seed}:{label}").randbytes(n)

    def text_pdf(self, label: str, title: str) -> bytes:
        token = self.blob(label, 6).hex()
        return make_text_pdf(title, f"fixture body {token}")

    def write(self, rel: str, data: bytes, mtime: int | None = None) -> dict:
        rel = _safe_rel(rel)
        target = _ext(self.out / rel)
        os.makedirs(os.path.dirname(target), exist_ok=True)
        with open(target, "wb") as fh:
            fh.write(data)
        self.counter += 1
        mt = BASE_MTIME + self.counter * 60 if mtime is None else mtime
        os.utime(target, (mt, mt))
        return self.entry(rel)

    def entry(self, rel: str) -> dict:
        target = _ext(self.out / rel)
        h = hashlib.sha256()
        with open(target, "rb") as fh:
            for chunk in iter(lambda: fh.read(1 << 20), b""):
                h.update(chunk)
        st = os.stat(target)
        return {"path": rel.replace("\\", "/"), "size": st.st_size, "sha256": h.hexdigest(),
                "mtime": int(st.st_mtime)}

    def add(self, group: str, files: list[dict], expect: dict | None = None) -> None:
        self.cases.append({"group": group, "status": "created", "files": files, "expect": expect or {}})

    def skip(self, group: str, reason: str, expect: dict | None = None) -> None:
        self.cases.append({"group": group, "status": "skipped", "skip_reason": reason,
                           "files": [], "expect": expect or {}})


def _build_portable(b: _Builder, bulk: int, large_mb: int) -> None:
    # exact duplicates: different names and folders, the oldest copy is the original
    clean = b.text_pdf("clean-code", "Clean Code")
    b.add("exact_dup", [
        b.write("books/Programming/Clean Code.pdf", clean, BASE_MTIME),
        b.write("books/Downloads/clean_code_final (1).pdf", clean, BASE_MTIME + 30 * DAY),
        b.write("books/Backup/Clean Code - Copy.pdf", clean, BASE_MTIME + 90 * DAY),
    ], {"duplicate_kind": "exact", "keep_oldest": "books/Programming/Clean Code.pdf"})

    # same name and size, same first/last 64 KB, different middle: must NOT be an exact dup
    head, tail = b"%PDF-1.4\n" + b.blob("rep-head", 64 * 1024 - 9), b.blob("rep-tail", 64 * 1024)
    mid_a, mid_b = b.blob("rep-mid-a", 72 * 1024), b.blob("rep-mid-b", 72 * 1024)
    b.add("same_size_diff_content", [
        b.write("books/A/Report.pdf", head + mid_a + tail),
        b.write("books/B/Report.pdf", head + mid_b + tail),
    ], {"duplicate_kind": None, "note": "cùng size, cùng 64 KB đầu và cuối, khác nội dung giữa"})

    # NFC vs NFD names with the same content
    viet = b.text_pdf("python", "Lap trinh Python")
    nfc = unicodedata.normalize("NFC", "Lập trình Python.pdf")
    nfd = unicodedata.normalize("NFD", "Lập trình Python.pdf")
    b.add("unicode_names", [
        b.write(f"books/Tiếng Việt/{nfc}", viet),
        b.write(f"books/Other/{nfd}", viet),
    ], {"duplicate_kind": "exact", "note": "tên khác nhau theo byte, bằng nhau sau chuẩn hóa NFC"})

    b.add("empty_files", [b.write("books/Misc/empty1.pdf", b""), b.write("books/Misc/empty2.pdf", b"")],
          {"duplicate_kind": None, "note": "file rỗng: nhóm riêng, không tính là trùng"})

    b.add("edition_pair", [
        b.write("books/Programming/Clean Code 2nd edition.pdf", b.text_pdf("cc-2", "Clean Code 2nd")),
        b.write("books/Programming/Clean Code 3rd edition.pdf", b.text_pdf("cc-3", "Clean Code 3rd")),
    ], {"duplicate_kind": "same_book_diff_edition"})

    b.add("format_pair", [
        b.write("books/Programming/Design Patterns.epub",
                make_epub("Design Patterns", "Erich Gamma", "9780201633610")),
        b.write("books/Programming/Design Patterns.pdf", b.text_pdf("dp", "Design Patterns")),
    ], {"duplicate_kind": "same_book_diff_format"})

    b.add("pdf_text", [b.write("books/Text/Algorithms.pdf", b.text_pdf("algo", "Algorithms"))],
          {"scan_pdf": False})
    b.add("pdf_scan", [
        b.write("books/Scans/scan_0001.pdf", make_scan_pdf(b.blob("scan-1", 64))),
        b.write("books/Scans/scan_0002.pdf", make_scan_pdf(b.blob("scan-2", 64))),
    ], {"scan_pdf": True, "note": "không có lớp text: chỉ dùng tên file và thư mục"})

    rn = [b.write(f"rename/{name}", b.text_pdf(f"rn-{name}", name)) for name in (
        "Sach_final_v2 (1).pdf", "Clean Code (1).pdf", "Clean Code - Copy.pdf",
        "A.pdf", "B.pdf", "lots__of___underscores_.pdf")]
    b.add("rename_inputs", rn, {
        "collision_pairs": [["rename/Clean Code (1).pdf", "rename/Clean Code - Copy.pdf"]],
        "swap_pairs": [["rename/A.pdf", "rename/B.pdf"]],
        "note": "kết quả đổi tên cụ thể do bộ quy tắc đổi tên định nghĩa, không cố định ở đây",
    })

    if bulk > 0:
        files = []
        for i in range(bulk):
            # every 10th file repeats the previous content, giving a realistic duplicate rate
            seed_label = f"bulk-{i - 1 if i % 10 == 9 else i}"
            files.append(b.write(f"books_bulk/{i // 100:03d}/Bulk Book {i:05d}.pdf",
                                 b.text_pdf(seed_label, f"Bulk Book {i}")))
        b.add("bulk", files, {"note": "dữ liệu cho benchmark và blocking"})

    if large_mb > 0:
        rel = _safe_rel("large/large_book.pdf")
        target = _ext(b.out / rel)
        os.makedirs(os.path.dirname(target), exist_ok=True)
        rng = random.Random(f"{b.seed}:large")
        with open(target, "wb") as fh:
            fh.write(b"%PDF-1.4\n")
            for _ in range(large_mb):
                fh.write(rng.randbytes(1 << 20))
        os.utime(target, (BASE_MTIME, BASE_MTIME))
        b.add("large_pdf", [b.entry(rel)], {"note": "kiểm tra hash theo khối và RAM ổn định"})


def _build_platform(b: _Builder) -> None:
    # hardlink
    base = b.write("links/original.pdf", b.text_pdf("link", "Linked Book"))
    try:
        os.link(_ext(b.out / "links/original.pdf"), _ext(b.out / "links/hardlink.pdf"))
        b.add("hardlink", [base, b.entry("links/hardlink.pdf")],
              {"duplicate_kind": None, "link_count": 2, "note": "hardlink không phải bản trùng thật"})
    except OSError as e:
        b.skip("hardlink", _reason("không tạo được hardlink", e))

    # symlink (needs privilege or Developer Mode on Windows)
    try:
        os.symlink("original.pdf", _ext(b.out / "links/symlink.pdf"))
        b.add("symlink", [b.entry("links/symlink.pdf")], {"duplicate_kind": None})
    except (OSError, NotImplementedError) as e:
        b.skip("symlink", _reason("không tạo được symlink (cần quyền hoặc Developer Mode)", e))

    # junction
    if not IS_WINDOWS:
        b.skip("junction", "junction chỉ có trên Windows")
    else:
        inside = b.write("links/real_dir/inside.pdf", b.text_pdf("junction", "Junction Book"))
        try:
            import _winapi  # CreateJunction: no shell, so odd characters in the path are safe
            _winapi.CreateJunction(str(b.out / "links" / "real_dir"), str(b.out / "links" / "junction"))
            b.add("junction", [inside, b.entry("links/junction/inside.pdf")],
                  {"duplicate_kind": None, "note": "cùng một file qua hai đường dẫn"})
        except (OSError, ImportError, AttributeError) as e:
            b.skip("junction", _reason("không tạo được junction", e))

    # long path (> 260 characters)
    parts = ["long"] + [f"{'d' * 40}{i}" for i in range(7)]
    rel = "/".join(parts + ["book_in_a_very_deep_folder.pdf"])
    try:
        entry = b.write(rel, b.text_pdf("long", "Deep Book"))
        b.add("long_path", [entry], {"path_length": len(rel), "note": "đường dẫn tương đối dài hơn 260 ký tự"})
    except OSError as e:
        b.skip("long_path", _reason("không tạo được đường dẫn dài", e))

    # locked file: needs a live exclusive handle, see --hold-locks / hold_exclusive()
    if IS_WINDOWS:
        e = b.write("locked/locked_book.pdf", b.text_pdf("locked", "Locked Book"))
        b.add("locked_file", [e], {"requires_hold": True,
                                   "note": "chỉ bị khóa khi giữ handle: chạy --hold-locks hoặc dùng hold_exclusive()"})
        b.lock_paths.append(b.out / "locked/locked_book.pdf")
    else:
        b.skip("locked_file", "khóa độc quyền theo share mode chỉ có trên Windows")

    # simulated cloud-only (OFFLINE attribute; real RECALL_ON_DATA_ACCESS cannot be set by users)
    if IS_WINDOWS:
        e = b.write("cloud/offline_book.pdf", b.text_pdf("offline", "Offline Book"))
        try:
            _set_offline(_ext(b.out / "cloud/offline_book.pdf"))
            b.add("offline_file", [e], {"flags": ["offline"], "should_read_content": False,
                                        "note": "giả lập bằng FILE_ATTRIBUTE_OFFLINE"})
        except OSError as err:
            b.skip("offline_file", _reason("không đặt được thuộc tính offline", err))
    else:
        b.skip("offline_file", "thuộc tính offline chỉ có trên Windows")


def generate(out: Path | str, seed: int = 1, bulk: int = 0, large_mb: int = 0) -> dict:
    """Create the fixture tree under ``out`` and return the expected.json content."""
    if bulk < 0 or large_mb < 0:
        raise FixtureError("--bulk và --large-mb phải >= 0")
    out = _check_target(Path(out))
    out.mkdir(parents=True, exist_ok=True)
    b = _Builder(out, seed)
    _build_portable(b, bulk, large_mb)
    _build_platform(b)
    expected = {"generator_version": FIXTURE_VERSION, "seed": seed,
                "options": {"bulk": bulk, "large_mb": large_mb}, "cases": b.cases}
    (out / "expected.json").write_text(
        json.dumps(expected, ensure_ascii=False, indent=2) + "\n", encoding="utf-8", newline="\n")
    generate.locked_paths = b.lock_paths  # for --hold-locks
    return expected


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("target", help="thư mục đích (chưa tồn tại hoặc rỗng)")
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--bulk", type=int, default=0, help="số file nhỏ cho benchmark")
    ap.add_argument("--large-mb", type=int, default=0, help="tạo thêm một PDF lớn (MB)")
    ap.add_argument("--hold-locks", action="store_true", help="giữ khóa độc quyền cho ca locked_file")
    args = ap.parse_args(argv)
    for stream in (sys.stdout, sys.stderr):
        with contextlib.suppress(AttributeError, ValueError):
            stream.reconfigure(encoding="utf-8", errors="replace")
    try:
        expected = generate(Path(args.target), args.seed, args.bulk, args.large_mb)
    except FixtureError as e:
        print(f"Lỗi: {e}", file=sys.stderr)
        return 2
    created = sum(1 for c in expected["cases"] if c["status"] == "created")
    skipped = [c["group"] for c in expected["cases"] if c["status"] == "skipped"]
    print(f"Đã tạo {created} nhóm ca tại {args.target}; bỏ qua: {', '.join(skipped) or 'không'}")
    if args.hold_locks and generate.locked_paths:
        with contextlib.ExitStack() as stack:
            for p in generate.locked_paths:
                stack.enter_context(hold_exclusive(p))
            input("Đang giữ khóa các file locked. Nhấn Enter để thả... ")
    return 0


if __name__ == "__main__":
    sys.exit(main())
