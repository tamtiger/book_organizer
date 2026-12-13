#!/usr/bin/env python3
"""Spike S3: read-only probe of drives and pCloud Sync folders (docs/10-multi-drive-and-pcloud.md).

    python spikes/s3-drives/src/probe.py E:\\ "C:\\Users\\me\\pCloudSync" [--sample 500]
           [--head-kb 64] [--throughput-mb 8] [--throughput-files 6]

Read-only: it opens files for reading and queries volume/shell information. It never
creates, writes, renames or deletes anything. The report has aggregate numbers only:
no file names and no paths.
"""
from __future__ import annotations

import argparse
import ctypes
import json
import os
import re
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from ctypes import wintypes
from pathlib import Path

try:
    import winreg
except ImportError:  # non-Windows: the probe is Windows-only
    winreg = None

ATTR_SPARSE, ATTR_REPARSE, ATTR_OFFLINE = 0x200, 0x400, 0x1000
ATTR_RECALL_ON_OPEN, ATTR_RECALL_ON_DATA_ACCESS = 0x40000, 0x400000
DRIVE_TYPES = {2: "removable", 3: "fixed", 4: "network", 5: "cdrom", 6: "ramdisk"}
SKIP_NAMES = {"$recycle.bin", "system volume information", ".bookorganizer-quarantine"}


def _k32():
    k = ctypes.WinDLL("kernel32", use_last_error=True)
    k.GetFileAttributesW.argtypes = [wintypes.LPCWSTR]
    k.GetFileAttributesW.restype = wintypes.DWORD
    k.GetCompressedFileSizeW.argtypes = [wintypes.LPCWSTR, ctypes.POINTER(wintypes.DWORD)]
    k.GetCompressedFileSizeW.restype = wintypes.DWORD
    return k


def _ext(path) -> str:
    p = os.path.abspath(str(path))
    return p if p.startswith("\\\\?\\") else "\\\\?\\" + p


def _attrs(path) -> int | None:
    a = _k32().GetFileAttributesW(_ext(path))
    return None if a == 0xFFFFFFFF else a


def _allocated(path) -> int | None:
    high = wintypes.DWORD(0)
    low = _k32().GetCompressedFileSizeW(_ext(path), ctypes.byref(high))
    if low == 0xFFFFFFFF and ctypes.get_last_error() != 0:
        return None
    return (high.value << 32) | low


# --------------------------------------------------------------------------- volume
def volume_info(path) -> dict:
    k = _k32()
    root = ctypes.create_unicode_buffer(260)
    if not k.GetVolumePathNameW(os.path.abspath(str(path)), root, 260):
        raise OSError(ctypes.get_last_error(), "GetVolumePathNameW")
    r = root.value
    fs = ctypes.create_unicode_buffer(261)
    label = ctypes.create_unicode_buffer(261)
    serial, maxcomp, flags = wintypes.DWORD(), wintypes.DWORD(), wintypes.DWORD()
    ok = k.GetVolumeInformationW(r, label, 261, ctypes.byref(serial), ctypes.byref(maxcomp),
                                 ctypes.byref(flags), fs, 261)
    guid_buf = ctypes.create_unicode_buffer(60)
    k.GetVolumeNameForVolumeMountPointW(r, guid_buf, 60)
    m = re.search(r"Volume(\{[0-9a-fA-F-]{36}\})", guid_buf.value)
    f = flags.value if ok else 0
    return {
        "root": r,
        "guid": m.group(1) if m else None,
        "filesystem": fs.value if ok else None,
        "drive_type": DRIVE_TYPES.get(k.GetDriveTypeW(r), "unknown"),
        "serial": f"{serial.value:08X}" if ok else None,
        "supports_hard_links": bool(f & 0x00400000),
        "supports_open_by_file_id": bool(f & 0x01000000),
        "supports_reparse_points": bool(f & 0x00000080),
    }


class _RBInfo(ctypes.Structure):
    _fields_ = [("cbSize", wintypes.DWORD), ("i64Size", ctypes.c_int64), ("i64NumItems", ctypes.c_int64)]


def recycle_info(path) -> dict:
    v = volume_info(path)
    root = v["root"]
    out = {"bin_dir_exists": os.path.isdir(os.path.join(root, "$RECYCLE.BIN")),
           "nuke_on_delete": None, "max_capacity_mb": None, "query_items": None,
           "query_ok": False, "likely_recycles": None}
    if winreg and v["guid"]:
        key = r"Software\Microsoft\Windows\CurrentVersion\Explorer\BitBucket\Volume\\" + v["guid"]
        try:
            with winreg.OpenKey(winreg.HKEY_CURRENT_USER, key) as h:
                for name, field in (("NukeOnDelete", "nuke_on_delete"), ("MaxCapacity", "max_capacity_mb")):
                    try:
                        out[field] = int(winreg.QueryValueEx(h, name)[0])
                    except FileNotFoundError:
                        pass
        except FileNotFoundError:
            pass
    info = _RBInfo(ctypes.sizeof(_RBInfo), 0, 0)
    hr = ctypes.windll.shell32.SHQueryRecycleBinW(root, ctypes.byref(info))
    if hr == 0:
        out["query_ok"] = True
        out["query_items"] = int(info.i64NumItems)
    # Estimate only: a real delete test would write to the user's drive, which this spike avoids.
    out["likely_recycles"] = (v["drive_type"] in ("fixed", "removable") and out["nuke_on_delete"] != 1
                              and out["query_ok"])
    return out


# --------------------------------------------------------------------------- files
def file_id_info(path) -> dict:
    a, b = os.stat(path), os.stat(path)
    return {"supported": a.st_ino != 0, "stable": a.st_ino == b.st_ino, "link_count": a.st_nlink}


def _iter_files(root, limit):
    """Breadth-first, bounded, skipping system folders. Yields (path, DirEntry stat)."""
    queue, seen = [Path(root)], 0
    while queue and seen < limit:
        d = queue.pop(0)
        try:
            with os.scandir(_ext(d)) as it:
                entries = list(it)
        except OSError:
            continue
        for e in entries:
            if e.name.lower() in SKIP_NAMES:
                continue
            try:
                if e.is_dir(follow_symlinks=False):
                    queue.append(d / e.name)
                elif e.is_file(follow_symlinks=False):
                    yield d / e.name, e.stat(follow_symlinks=False)
                    seen += 1
                    if seen >= limit:
                        return
            except OSError:
                continue


def sample_files(root, limit=500) -> dict:
    c = {"files": 0, "offline": 0, "recall_on_open": 0, "recall_on_data_access": 0,
         "reparse": 0, "sparse": 0, "hardlinked": 0, "ge_4mb": 0, "max_mb": 0}
    for p, st in _iter_files(root, limit):
        a = _attrs(p) or 0
        c["files"] += 1
        c["offline"] += bool(a & ATTR_OFFLINE)
        c["recall_on_open"] += bool(a & ATTR_RECALL_ON_OPEN)
        c["recall_on_data_access"] += bool(a & ATTR_RECALL_ON_DATA_ACCESS)
        c["reparse"] += bool(a & ATTR_REPARSE)
        c["sparse"] += bool(a & ATTR_SPARSE)
        c["hardlinked"] += st.st_nlink > 1
        c["ge_4mb"] += st.st_size >= 4 * 1024 * 1024
        c["max_mb"] = max(c["max_mb"], round(st.st_size / 1048576))
    return c


def _readable_pool(root, min_bytes, want, scan_limit=3000):
    pool = []
    for p, st in _iter_files(root, scan_limit):
        if st.st_size >= min_bytes and not ((_attrs(p) or 0) & (ATTR_OFFLINE | ATTR_RECALL_ON_OPEN | ATTR_RECALL_ON_DATA_ACCESS)):
            pool.append(p)
            if len(pool) >= want:
                break
    return pool


def head_read_test(root, count=5, kb=64) -> dict:
    """Read the first kb KB of some files and see whether their attributes or allocated size change."""
    pool = _readable_pool(root, kb * 1024, count)
    attr_changed = alloc_changed = 0
    ms = []
    for p in pool:
        a0, s0 = _attrs(p), _allocated(p)
        t0 = time.perf_counter()
        with open(_ext(p), "rb", buffering=0) as fh:
            fh.read(kb * 1024)
        ms.append((time.perf_counter() - t0) * 1000)
        attr_changed += _attrs(p) != a0
        alloc_changed += _allocated(p) != s0
    return {"tested": len(pool), "bytes_per_file": kb * 1024, "attribute_changed": attr_changed,
            "allocated_size_changed": alloc_changed,
            "avg_ms": round(sum(ms) / len(ms), 2) if ms else None}


def _read_head(p, nbytes):
    done = 0
    with open(_ext(p), "rb", buffering=0) as fh:
        while done < nbytes:
            chunk = fh.read(min(1 << 20, nbytes - done))
            if not chunk:
                break
            done += len(chunk)
    return done


def _timed(paths, nbytes, workers):
    t0 = time.perf_counter()
    with ThreadPoolExecutor(max_workers=workers) as ex:
        total = sum(ex.map(lambda p: _read_head(p, nbytes), paths))
    return total / 1048576 / max(time.perf_counter() - t0, 1e-6)


def throughput_test(root, mb_per_file=8, files=6) -> dict:
    """1 thread vs 4 threads on two disjoint file sets. The OS cache can inflate the numbers."""
    nbytes = mb_per_file * 1048576
    pool = _readable_pool(root, nbytes, files * 2)
    if len(pool) < files * 2:
        return {"skipped": f"cần ít nhất {files * 2} file >= {mb_per_file} MB, tìm thấy {len(pool)}"}
    one = _timed(pool[:files], nbytes, 1)
    four = _timed(pool[files:files * 2], nbytes, 4)
    return {"files_per_run": files, "mb_per_file": mb_per_file,
            "threads_1_mb_s": round(one, 1), "threads_4_mb_s": round(four, 1),
            "ratio_4_to_1": round(four / one, 2) if one else None,
            "note": "hai tập file khác nhau; cache hệ điều hành có thể làm số liệu cao hơn thực tế"}


# --------------------------------------------------------------------------- driver
def run(paths, sample=500, head_kb=64, throughput_mb=8, throughput_files=6) -> dict:
    targets = []
    for path in paths:
        path = Path(path)
        if not path.exists():
            targets.append({"error": "đường dẫn không tồn tại"})
            continue
        first = next(_iter_files(path, 1), None)
        targets.append({
            "volume": {k: v for k, v in volume_info(path).items() if k != "root"},
            "recycle_bin": recycle_info(path),
            "file_id": file_id_info(first[0]) if first else {"supported": None},
            "sample": sample_files(path, sample),
            "head_read": head_read_test(path, 5, head_kb),
            "throughput": throughput_test(path, throughput_mb, throughput_files),
        })
    return {"probe_version": 1, "read_only": True, "targets": targets}


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("paths", nargs="+")
    ap.add_argument("--sample", type=int, default=500)
    ap.add_argument("--head-kb", type=int, default=64)
    ap.add_argument("--throughput-mb", type=int, default=8)
    ap.add_argument("--throughput-files", type=int, default=6)
    a = ap.parse_args(argv)
    if os.name != "nt":
        print("probe.py chỉ chạy trên Windows", file=sys.stderr)
        return 2
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8", errors="replace")
    print(json.dumps(run(a.paths, a.sample, a.head_kb, a.throughput_mb, a.throughput_files),
                     ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
