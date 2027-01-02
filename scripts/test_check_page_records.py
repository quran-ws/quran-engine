#!/usr/bin/env python3
"""scripts/check-page-records.py: a page whose unused strings were dropped does not pass."""
import struct
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

CHECK = Path(__file__).with_name("check-page-records.py")


def page(*strings):
    """A page file with these strings and nothing in its other sections."""
    section = b"".join(bytes([len(s)]) + s for s in strings)
    header = bytearray(64)
    header[:4] = b"QVP1"
    struct.pack_into("<H", header, 32, len(strings))
    struct.pack_into("<6I", header, 40, 0, 0, 0, 0, 0, len(section))
    return bytes(header) + section


def check(pages, mushaf="hafs-kfgqpc-1441"):
    with tempfile.TemporaryDirectory() as tmp:
        for number, data in enumerate(pages, 1):
            (Path(tmp) / f"{number:03}.qvp").write_bytes(data)
        return subprocess.run([sys.executable, str(CHECK), tmp, mushaf], capture_output=True, text=True)


RIWAYAH = b"\0\x01hafs"
HANDS = b"\0\x02\x01m\x01"


class Records(unittest.TestCase):
    def test_pages_with_their_records_pass(self):
        self.assertEqual(check([page(b"name", RIWAYAH)]).returncode, 0)
        self.assertEqual(check([page(RIWAYAH, HANDS), page(RIWAYAH)], "hafs-kfgqpc-1405").returncode, 0)

    def test_a_page_stripped_of_unused_strings_fails(self):
        done = check([page(b"name", RIWAYAH), page(b"name")])
        self.assertEqual(done.returncode, 1)
        self.assertIn("002.qvp does not state the riwayah hafs", done.stderr)

    def test_a_mushaf_that_lost_its_mirrored_marks_fails(self):
        self.assertEqual(check([page(RIWAYAH)], "hafs-kfgqpc-1405").returncode, 1)


if __name__ == "__main__":
    unittest.main()
