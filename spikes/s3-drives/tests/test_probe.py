"""Tests for the read-only drive/pCloud probe (docs/10-multi-drive-and-pcloud.md)."""
import ctypes
import json
import os
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "src"))

import probe  # noqa: E402

IS_WINDOWS = os.name == "nt"


def snapshot(root: Path):
    """Names, sizes and mtimes only: reading must not change any of them."""
    out = {}
    for dirpath, dirnames, filenames in os.walk(root):
        for n in dirnames + filenames:
            p = Path(dirpath) / n
            st = p.stat()
            out[str(p.relative_to(root))] = (st.st_size, st.st_mtime_ns)
    return out


def make_tree(root: Path, files=12, size=3 * 1024 * 1024):
    (root / "sub").mkdir()
    for i in range(files):
        d = root / ("sub" if i % 2 else "")
        (d / f"book{i}.bin").write_bytes(bytes([i]) * size)


@unittest.skipUnless(IS_WINDOWS, "Windows APIs")
class ProbeTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.root = Path(self._tmp.name)
        make_tree(self.root)

    def tearDown(self):
        self._tmp.cleanup()

    def test_volume_info_has_guid_filesystem_and_type(self):
        v = probe.volume_info(self.root)
        self.assertRegex(v["guid"], r"^\{[0-9a-fA-F-]{36}\}$")
        self.assertEqual(v["filesystem"], "NTFS")
        self.assertIn(v["drive_type"], ("fixed", "removable", "network", "cdrom", "ramdisk", "unknown"))
        self.assertTrue(v["root"].endswith("\\"))

    def test_recycle_bin_report_has_expected_fields(self):
        r = probe.recycle_info(self.root)
        self.assertIn("bin_dir_exists", r)
        self.assertIn("nuke_on_delete", r)       # None when the registry has no entry
        self.assertIn("max_capacity_mb", r)
        self.assertIn("query_items", r)
        self.assertIsInstance(r["bin_dir_exists"], bool)

    def test_file_id_support_detected_on_ntfs(self):
        f = probe.file_id_info(self.root / "book0.bin")
        self.assertTrue(f["supported"])
        self.assertTrue(f["stable"])
        self.assertEqual(f["link_count"], 1)

    def test_sample_files_counts_attributes_including_offline(self):
        off = self.root / "sub" / "book1.bin"
        k32 = ctypes.WinDLL("kernel32", use_last_error=True)
        self.assertTrue(k32.SetFileAttributesW(str(off), 0x20 | 0x1000))
        s = probe.sample_files(self.root, limit=50)
        self.assertEqual(s["files"], 12)
        self.assertEqual(s["offline"], 1)
        self.assertEqual(s["reparse"], 0)
        self.assertEqual(s["hardlinked"], 0)

    def test_scan_never_modifies_the_tree(self):
        before = snapshot(self.root)
        probe.run([self.root], sample=50, head_kb=64, throughput_mb=1, throughput_files=4)
        self.assertEqual(snapshot(self.root), before)

    def test_head_read_reports_bytes_and_no_attribute_change(self):
        h = probe.head_read_test(self.root, count=3, kb=64)
        self.assertEqual(h["tested"], 3)
        self.assertEqual(h["bytes_per_file"], 64 * 1024)
        self.assertEqual(h["attribute_changed"], 0)
        self.assertEqual(h["allocated_size_changed"], 0)

    def test_throughput_compares_one_and_four_threads(self):
        t = probe.throughput_test(self.root, mb_per_file=1, files=4)
        self.assertGreater(t["threads_1_mb_s"], 0)
        self.assertGreater(t["threads_4_mb_s"], 0)
        self.assertEqual(t["files_per_run"], 4)

    def test_throughput_needs_enough_large_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp) / "tiny.txt").write_text("x")
            t = probe.throughput_test(Path(tmp), mb_per_file=1, files=4)
            self.assertIn("skipped", t)

    def test_run_output_is_json_serialisable_and_has_no_file_names(self):
        rep = probe.run([self.root], sample=50, head_kb=64, throughput_mb=1, throughput_files=4)
        text = json.dumps(rep, ensure_ascii=False)
        self.assertNotIn("book0.bin", text)
        self.assertNotIn(str(self.root), text)
        self.assertEqual(len(rep["targets"]), 1)
        self.assertEqual(set(rep["targets"][0]) >= {"volume", "recycle_bin", "file_id", "sample", "head_read", "throughput"}, True)

    def test_missing_path_is_reported_not_raised(self):
        rep = probe.run([self.root / "nope"], sample=5, head_kb=4, throughput_mb=1, throughput_files=2)
        self.assertIn("error", rep["targets"][0])


class SourceIsReadOnly(unittest.TestCase):
    def test_probe_source_has_no_write_or_delete_calls(self):
        src = (Path(__file__).resolve().parents[1] / "src" / "probe.py").read_text(encoding="utf-8")
        for banned in ("os.remove", "os.unlink", "shutil.", "os.rename", "os.replace", "os.rmdir",
                       "open(p, \"w", ".write(", "SHFileOperation", "DeleteFile", "MoveFile", "mkdir("):
            self.assertNotIn(banned, src, banned)


if __name__ == "__main__":
    unittest.main()
