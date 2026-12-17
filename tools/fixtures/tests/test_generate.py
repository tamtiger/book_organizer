"""Tests for the synthetic fixture generator (docs/09-formats-and-test-data.md)."""
import hashlib
import json
import os
import subprocess
import sys
import tempfile
import unicodedata
import unittest
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
TOOL_DIR = HERE.parent
sys.path.insert(0, str(TOOL_DIR))

import generate  # noqa: E402

IS_WINDOWS = os.name == "nt"
REQUIRED_GROUPS = {
    "exact_dup", "same_size_diff_content", "unicode_names", "empty_files",
    "edition_pair", "format_pair", "pdf_text", "pdf_scan", "rename_inputs",
    "hardlink", "symlink", "junction", "long_path", "locked_file", "offline_file",
}


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def extended(path: Path) -> str:
    p = str(path.resolve())
    return "\\\\?\\" + p if IS_WINDOWS and not p.startswith("\\\\?\\") else p


class GeneratedTree(unittest.TestCase):
    """One generated tree shared by the read-only structure tests."""

    @classmethod
    def setUpClass(cls):
        cls._tmp = tempfile.TemporaryDirectory()
        cls.out = Path(cls._tmp.name) / "fx"
        generate.generate(cls.out, seed=7)
        cls.expected = json.loads((cls.out / "expected.json").read_text(encoding="utf-8"))
        cls.cases = {c["group"]: c for c in cls.expected["cases"]}

    @classmethod
    def tearDownClass(cls):
        cls._tmp.cleanup()

    def files_of(self, group):
        return self.cases[group]["files"]

    def path_of(self, entry):
        return Path(extended(self.out / entry["path"]))

    def test_expected_json_covers_every_group(self):
        self.assertEqual(self.expected["seed"], 7)
        self.assertTrue(REQUIRED_GROUPS <= set(self.cases), REQUIRED_GROUPS - set(self.cases))

    def test_every_created_file_matches_size_and_hash(self):
        checked = 0
        for case in self.expected["cases"]:
            if case["status"] != "created":
                continue
            for entry in case["files"]:
                p = self.path_of(entry)
                self.assertTrue(p.exists(), entry["path"])
                self.assertEqual(p.stat().st_size, entry["size"], entry["path"])
                self.assertEqual(sha256(p), entry["sha256"], entry["path"])
                checked += 1
        self.assertGreater(checked, 20)

    def test_exact_dup_same_hash_different_names_and_older_original(self):
        files = self.files_of("exact_dup")
        self.assertGreaterEqual(len(files), 3)
        self.assertEqual(len({f["sha256"] for f in files}), 1)
        self.assertEqual(len({Path(f["path"]).name for f in files}), len(files))
        mtimes = [f["mtime"] for f in files]
        self.assertEqual(files[0]["mtime"], min(mtimes))
        self.assertEqual(len(set(mtimes)), len(mtimes))
        self.assertEqual(self.cases["exact_dup"]["expect"]["duplicate_kind"], "exact")

    def test_same_size_diff_content_shares_size_and_head_tail_only(self):
        a, b = self.files_of("same_size_diff_content")[:2]
        self.assertEqual(a["size"], b["size"])
        self.assertNotEqual(a["sha256"], b["sha256"])
        pa, pb = self.path_of(a), self.path_of(b)
        n = 64 * 1024
        da, db = pa.read_bytes(), pb.read_bytes()
        self.assertEqual(da[:n], db[:n])
        self.assertEqual(da[-n:], db[-n:])
        self.assertEqual(Path(a["path"]).name, Path(b["path"]).name)
        self.assertEqual(self.cases["same_size_diff_content"]["expect"]["duplicate_kind"], None)

    def test_unicode_names_nfc_and_nfd_same_content(self):
        a, b = self.files_of("unicode_names")[:2]
        na, nb = Path(a["path"]).name, Path(b["path"]).name
        self.assertNotEqual(na, nb)
        self.assertEqual(unicodedata.normalize("NFC", na), unicodedata.normalize("NFC", nb))
        self.assertEqual(a["sha256"], b["sha256"])
        self.assertTrue(any(ord(ch) > 127 for ch in na))

    def test_empty_files_are_zero_bytes(self):
        files = self.files_of("empty_files")
        self.assertGreaterEqual(len(files), 2)
        self.assertTrue(all(f["size"] == 0 for f in files))
        self.assertEqual(self.cases["empty_files"]["expect"]["duplicate_kind"], None)

    def test_edition_and_format_pairs(self):
        e1, e2 = self.files_of("edition_pair")[:2]
        self.assertNotEqual(e1["sha256"], e2["sha256"])
        self.assertIn("2nd", e1["path"] + e2["path"])
        self.assertIn("3rd", e1["path"] + e2["path"])
        exts = {Path(f["path"]).suffix for f in self.files_of("format_pair")}
        self.assertEqual(exts, {".epub", ".pdf"})

    def test_pdf_text_and_scan_and_epub_content(self):
        text_pdf = self.path_of(self.files_of("pdf_text")[0]).read_bytes()
        scan_pdf = self.path_of(self.files_of("pdf_scan")[0]).read_bytes()
        self.assertTrue(text_pdf.startswith(b"%PDF-") and scan_pdf.startswith(b"%PDF-"))
        self.assertIn(b" Tj", text_pdf)
        self.assertNotIn(b" Tj", scan_pdf)
        self.assertIn(b"/Subtype /Image", scan_pdf)
        self.assertTrue(self.cases["pdf_scan"]["expect"]["scan_pdf"])
        self.assertFalse(self.cases["pdf_text"]["expect"]["scan_pdf"])
        epub = next(f for f in self.files_of("format_pair") if f["path"].endswith(".epub"))
        with zipfile.ZipFile(self.path_of(epub)) as z:
            self.assertEqual(z.namelist()[0], "mimetype")
            opf = z.read("OEBPS/content.opf").decode("utf-8")
        self.assertIn("<dc:title>", opf)
        self.assertIn("<dc:creator>", opf)
        self.assertIn("urn:isbn:", opf)

    def test_rename_inputs_include_collision_and_swap_candidates(self):
        names = [Path(f["path"]).name for f in self.files_of("rename_inputs")]
        self.assertTrue(any("(1)" in n for n in names))
        self.assertTrue(any("Copy" in n for n in names))
        self.assertIn("collision_pairs", self.cases["rename_inputs"]["expect"])
        self.assertTrue(self.cases["rename_inputs"]["expect"]["collision_pairs"])

    def test_platform_cases_are_created_or_skipped_with_reason(self):
        for group in ("hardlink", "symlink", "junction", "long_path", "locked_file", "offline_file"):
            case = self.cases[group]
            self.assertIn(case["status"], ("created", "skipped"), group)
            if case["status"] == "skipped":
                self.assertTrue(case.get("skip_reason"), group)
            else:
                self.assertTrue(case["files"], group)

    @unittest.skipUnless(IS_WINDOWS, "Windows-only behaviours")
    def test_windows_cases_are_actually_created(self):
        self.assertEqual(self.cases["hardlink"]["status"], "created")
        self.assertEqual(self.cases["long_path"]["status"], "created")
        self.assertEqual(self.cases["junction"]["status"], "created")
        self.assertEqual(self.cases["offline_file"]["status"], "created")
        a, b = [self.path_of(f) for f in self.files_of("hardlink")[:2]]
        self.assertEqual(os.stat(a).st_nlink, 2)
        self.assertTrue(os.path.samefile(a, b))
        self.assertGreater(len(str(self.out / self.files_of("long_path")[0]["path"])), 260)

    def test_expected_json_has_no_absolute_paths(self):
        raw = (self.out / "expected.json").read_text(encoding="utf-8")
        self.assertNotIn(str(self.out), raw)
        for case in self.expected["cases"]:
            for f in case["files"]:
                self.assertFalse(os.path.isabs(f["path"]), f["path"])


class Determinism(unittest.TestCase):
    def snapshot(self, seed):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "fx"
            generate.generate(out, seed=seed)
            data = json.loads((out / "expected.json").read_text(encoding="utf-8"))
            return data, (out / "expected.json").read_text(encoding="utf-8")

    def test_same_seed_gives_identical_expected_json(self):
        d1, raw1 = self.snapshot(11)
        d2, raw2 = self.snapshot(11)
        self.assertEqual(raw1, raw2)

    def test_different_seed_changes_content_hashes(self):
        d1, _ = self.snapshot(1)
        d2, _ = self.snapshot(2)
        h1 = {f["path"]: f["sha256"] for c in d1["cases"] for f in c["files"]}
        h2 = {f["path"]: f["sha256"] for c in d2["cases"] for f in c["files"]}
        common = [p for p in h1 if p in h2 and h1[p] and not p.endswith(("empty1.pdf", "empty2.pdf"))]
        self.assertTrue(any(h1[p] != h2[p] for p in common))


class Options(unittest.TestCase):
    def test_bulk_and_large_options(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "fx"
            generate.generate(out, seed=3, bulk=40, large_mb=2)
            exp = json.loads((out / "expected.json").read_text(encoding="utf-8"))
            groups = {c["group"]: c for c in exp["cases"]}
            self.assertEqual(len(groups["bulk"]["files"]), 40)
            self.assertGreaterEqual(groups["large_pdf"]["files"][0]["size"], 2 * 1024 * 1024)
            self.assertTrue(self.path_exists(out, groups["large_pdf"]["files"][0]["path"]))

    @staticmethod
    def path_exists(out, rel):
        return Path(extended(out / rel)).exists()

    def test_default_has_no_bulk_or_large_case(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "fx"
            generate.generate(out, seed=3)
            exp = json.loads((out / "expected.json").read_text(encoding="utf-8"))
            self.assertNotIn("bulk", {c["group"] for c in exp["cases"]})
            self.assertNotIn("large_pdf", {c["group"] for c in exp["cases"]})


class Safety(unittest.TestCase):
    def test_refuses_non_empty_directory_and_leaves_it_untouched(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "mine"
            out.mkdir()
            keep = out / "precious.txt"
            keep.write_text("do not touch", encoding="utf-8")
            with self.assertRaises(generate.FixtureError):
                generate.generate(out, seed=1)
            self.assertEqual(os.listdir(out), ["precious.txt"])
            self.assertEqual(keep.read_text(encoding="utf-8"), "do not touch")

    def test_refuses_file_target_drive_root_and_home(self):
        with tempfile.TemporaryDirectory() as tmp:
            f = Path(tmp) / "a_file"
            f.write_text("x", encoding="utf-8")
            with self.assertRaises(generate.FixtureError):
                generate.generate(f, seed=1)
        root = Path(HERE.anchor)  # the drive root of this file, independent of the working directory
        for bad in (root, Path.home()):
            with self.assertRaises(generate.FixtureError):
                generate.generate(bad, seed=1)

    def test_accepts_existing_empty_directory(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "empty"
            out.mkdir()
            generate.generate(out, seed=1)
            self.assertTrue((out / "expected.json").exists())

    @unittest.skipUnless(IS_WINDOWS, "needs Windows share modes")
    def test_hold_exclusive_blocks_other_readers(self):
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / "locked.pdf"
            p.write_bytes(b"data")
            with generate.hold_exclusive(p):
                with self.assertRaises(PermissionError):
                    open(p, "rb").close()
            with open(p, "rb") as fh:
                self.assertEqual(fh.read(), b"data")


class Cli(unittest.TestCase):
    def test_cli_runs_and_reports_exit_codes(self):
        script = TOOL_DIR / "generate.py"
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "fx"
            ok = subprocess.run([sys.executable, "-I", str(script), str(out), "--seed", "5"],
                                capture_output=True, text=True, encoding="utf-8")
            self.assertEqual(ok.returncode, 0, ok.stderr)
            self.assertTrue((out / "expected.json").exists())
            again = subprocess.run([sys.executable, "-I", str(script), str(out), "--seed", "5"],
                                   capture_output=True, text=True, encoding="utf-8")
            self.assertEqual(again.returncode, 2)
            self.assertIn("không rỗng", again.stderr)


if __name__ == "__main__":
    unittest.main()
