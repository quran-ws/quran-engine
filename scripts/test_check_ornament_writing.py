#!/usr/bin/env python3
"""scripts/check-ornament-writing.py: prints that write differently may not share a label file."""
import io
import subprocess
import sys
import tarfile
import tempfile
import unittest
from pathlib import Path

CHECK = Path(__file__).with_name("check-ornament-writing.py")


def check(labels):
    """The check's run on an archive whose prints have these label files."""
    with tempfile.TemporaryDirectory() as tmp:
        archive = Path(tmp) / "ornaments.tar.gz"
        with tarfile.open(archive, "w:gz") as tar:
            for style, data in labels.items():
                member = tarfile.TarInfo(f"quran-engine-ornaments/{style}/labels.qvo")
                member.size = len(data)
                tar.addfile(member, io.BytesIO(data))
        return subprocess.run([sys.executable, str(CHECK), str(archive)], capture_output=True, text=True)


class Writing(unittest.TestCase):
    def test_own_files_pass(self):
        self.assertEqual(check({"hafs-kfgqpc-1405": b"a", "hafs-kfgqpc-1441": b"b"}).returncode, 0)

    def test_one_writing_may_share(self):
        self.assertEqual(check({"hafs-kfgqpc-1405": b"a", "hafs-kfgqpc-1405-coloured": b"a"}).returncode, 0)

    def test_the_part_mushafs_may_share_the_1441_file(self):
        parts = ("1440-quarter-yasin", "1441", "1441-juz-28", "1442-juz-29")
        self.assertEqual(check({f"hafs-kfgqpc-{p}": b"a" for p in parts}).returncode, 0)

    def test_another_writing_may_not(self):
        done = check({"hafs-kfgqpc-1405": b"a", "hafs-kfgqpc-1441": b"a", "hafs-kfgqpc-1414": b"c"})
        self.assertEqual(done.returncode, 1)
        self.assertIn("hafs-kfgqpc-1405, hafs-kfgqpc-1441", done.stderr)

    def test_the_listed_prints_may_share_until_their_own_writing(self):
        group = ("hafs-kfgqpc-1441", "hafs-kfgqpc-1414", "hafs-kfgqpc-1440-large", "hafs-kfgqpc-1443-premium")
        done = check({**{s: b"a" for s in group}, "duri-kfgqpc-1443": b"d", "susi-kfgqpc-1437": b"d"})
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertIn("susi-kfgqpc-1437 writes as duri-kfgqpc-1443, until ornaments 0.4.0", done.stdout)

    def test_a_print_that_is_not_listed_may_not(self):
        done = check({"hafs-kfgqpc-1441": b"a", "hafs-kfgqpc-1414": b"a", "warsh-kfgqpc-1440": b"a"})
        self.assertEqual(done.returncode, 1)
        self.assertIn("warsh-kfgqpc-1440", done.stderr)

    def test_an_archive_without_labels_fails(self):
        self.assertNotEqual(check({}).returncode, 0)


if __name__ == "__main__":
    unittest.main()
