#!/usr/bin/env python3
"""scripts/pack.py: the same files give the same bytes whenever they are packed, and `check`
refuses an archive that a plain tar or zip would write."""
import os
import subprocess
import sys
import tarfile
import tempfile
import unittest
import zipfile
from pathlib import Path

PACK = Path(__file__).with_name("pack.py")


def pack(*args):
    return subprocess.run([sys.executable, str(PACK), *map(str, args)], capture_output=True)


class Pack(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.dir = Path(self.tmp.name)
        (self.dir / "data/sub").mkdir(parents=True)
        (self.dir / "data/b").write_text("b")
        (self.dir / "data/sub/a").write_text("a")

    def test_same_files_same_bytes(self):
        for kind, name in (("tar", "x.tar.gz"), ("zip", "x.zip")):
            first, second = self.dir / f"1-{name}", self.dir / f"2-{name}"
            self.assertEqual(pack(kind, first, self.dir, "data").returncode, 0)
            os.utime(self.dir / "data/b", (1, 1))
            self.assertEqual(pack(kind, second, self.dir, "data").returncode, 0)
            self.assertEqual(first.read_bytes(), second.read_bytes())
            self.assertEqual(pack("check", first).returncode, 0)

    def test_check_refuses_a_plain_archive(self):
        plain = self.dir / "plain.tar.gz"
        with tarfile.open(plain, "w:gz") as tar:
            tar.add(self.dir / "data", arcname="data")
        self.assertNotEqual(pack("check", plain).returncode, 0)
        plain = self.dir / "plain.zip"
        with zipfile.ZipFile(plain, "w") as archive:
            archive.write(self.dir / "data/b", "b")
        self.assertNotEqual(pack("check", plain).returncode, 0)


if __name__ == "__main__":
    unittest.main()
