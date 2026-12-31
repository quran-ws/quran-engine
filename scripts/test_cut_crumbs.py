#!/usr/bin/env python3
"""scripts/cut_crumbs.py: a clean page keeps its bytes, and a word it cannot read fails the run
by name instead of passing through uncleaned or misread."""
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

CLEANER = Path(__file__).with_name("cut_crumbs.py")
SQUARE = "M10.00 10.00c10 0 20 0 30 0 0 10 0 20 0 30-10 0-20 0-30 0 0-10 0-20 0-30z"


def word(key, d, cut=""):
    return (f'<g class="word" data-word-key="{key}">\n<g class="letter" data-index="0">\n'
            f'<path data-kind="body"{cut} d="{d}"/>\n</g>\n</g>\n')


class CutCrumbs(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.dir = Path(self.tmp.name)
        (self.dir / "in").mkdir()
        self.clean = "<svg>\n" + word("1:1:1", SQUARE) + word("1:1:2", SQUARE, ' data-cut="a"') + "</svg>\n"
        for n in range(1, 605):
            (self.dir / "in" / f"{n:03d}.svg").write_text(self.clean)
        (self.dir / "faults.json").write_text("[]")

    def run_cleaner(self):
        args = [self.dir / "in", self.dir / "out", self.dir / "report.json", self.dir / "faults.json"]
        return subprocess.run([sys.executable, str(CLEANER), *map(str, args)], capture_output=True, text=True)

    def test_clean_pages_keep_their_bytes(self):
        r = self.run_cleaner()
        self.assertEqual(r.returncode, 0, r.stderr)
        for n in (1, 302, 604):
            self.assertEqual((self.dir / "out" / f"{n:03d}.svg").read_bytes(), self.clean.encode())
        self.assertEqual(json.loads((self.dir / "report.json").read_text()), [])

    def test_unread_commands_fail_and_name_the_word(self):
        # with and without data-cut: every word is read, so none is passed over
        for command, cut in (("l", ' data-cut="a"'), ("h", ' data-cut="a"'), ("v", ""), ("x", "")):
            with self.subTest(command=command):
                planted = word("2:3:4", SQUARE[:-1] + command + "1 0z", cut)
                page = "<svg>\n" + word("1:1:1", SQUARE) + planted + "</svg>\n"
                (self.dir / "in/007.svg").write_text(page)
                r = self.run_cleaner()
                self.assertNotEqual(r.returncode, 0)
                self.assertIn("1 word(s) not cleaned", r.stderr)
                self.assertIn("page 007 word 2:3:4", r.stderr)
                self.assertIn(f"path command '{command}' is not read", r.stderr)


if __name__ == "__main__":
    unittest.main()
