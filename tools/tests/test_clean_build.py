"""Test cho tools/clean_build.py: dry-run không xóa gì, apply chỉ xóa trong target, chốt an toàn."""

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import clean_build  # noqa: E402


def make_repo(root: Path) -> Path:
    (root / "Cargo.toml").write_text('[workspace]\nmembers = ["crates/core"]\n', encoding="utf-8")
    inc = root / "target" / "debug" / "incremental"
    inc.mkdir(parents=True)
    (inc / "cache.bin").write_bytes(b"x" * 2048)
    keep = root / "target" / "debug" / "deps"
    keep.mkdir(parents=True)
    (keep / "dep.rlib").write_bytes(b"y" * 100)
    (root / "src.txt").write_text("không được xóa", encoding="utf-8")
    return root


class CleanBuild(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.repo = make_repo(Path(self._tmp.name))
        self.lines: list[str] = []

    def run_tool(self, apply: bool):
        return clean_build.run(self.repo, apply, use_cargo=False, out=self.lines.append)

    def test_dry_run_deletes_nothing_and_reports_estimate(self):
        self.assertEqual(self.run_tool(False), 0)
        self.assertTrue((self.repo / "target/debug/incremental/cache.bin").exists())
        self.assertTrue(any("dry-run" in l for l in self.lines))
        self.assertTrue(any("Ước tính giải phóng" in l for l in self.lines))

    def test_apply_removes_incremental_only(self):
        self.assertEqual(self.run_tool(True), 0)
        self.assertFalse((self.repo / "target/debug/incremental").exists())
        self.assertTrue((self.repo / "target/debug/deps/dep.rlib").exists())
        self.assertTrue((self.repo / "src.txt").exists())

    def test_refuses_a_directory_that_is_not_a_workspace_root(self):
        (self.repo / "Cargo.toml").write_text('[package]\nname = "x"\n', encoding="utf-8")
        self.assertEqual(self.run_tool(True), 2)
        self.assertTrue((self.repo / "target/debug/incremental/cache.bin").exists())

    def test_refuses_when_target_is_a_link(self):
        real = self.repo / "real_target"
        (self.repo / "target").rename(real)
        link = self.repo / "target"
        try:
            if os.name == "nt":
                r = subprocess.run(["cmd", "/c", "mklink", "/J", str(link), str(real)], capture_output=True)
                if r.returncode != 0:
                    self.skipTest("không tạo được junction")
            else:
                link.symlink_to(real, target_is_directory=True)
        except OSError:
            self.skipTest("không tạo được liên kết")
        self.assertEqual(self.run_tool(True), 2)
        self.assertTrue((real / "debug/incremental/cache.bin").exists())

    def test_inside_rejects_paths_outside_target(self):
        target = self.repo / "target"
        self.assertTrue(clean_build.inside(target, target / "debug" / "x"))
        self.assertFalse(clean_build.inside(target, self.repo / "src.txt"))
        self.assertFalse(clean_build.inside(target, target / ".." / "src.txt"))

    def test_prints_vietnamese_even_when_the_console_is_cp1252(self):
        env = {**os.environ, "PYTHONIOENCODING": "cp1252", "PYTHONUTF8": "0"}
        script = Path(clean_build.__file__)
        r = subprocess.run([sys.executable, str(script), "--repo", str(self.repo)], env=env, capture_output=True)
        self.assertEqual(r.returncode, 0, r.stderr.decode("utf-8", "replace"))
        self.assertIn("dry-run".encode(), r.stdout)

    def test_human_sizes(self):
        self.assertEqual(clean_build.human(512), "512 B")
        self.assertEqual(clean_build.human(2048), "2.0 KB")


if __name__ == "__main__":
    unittest.main()
