#!/usr/bin/env python3
"""Check that the pages of a data release still hold their records.

  scripts/check-page-records.py PAGES_DIR MUSHAF

A record is a string of a page's last section that begins with a zero byte (docs/internals/format.md).
No table points at it, so a tool that drops the strings nothing uses drops the records, and the
page still opens. Every page must state the riwayah of its mushaf, and a mushaf whose print mirrors
side marks must have pages that say so."""
import struct
import sys
from pathlib import Path

# the mushafs whose pages name mirrored side marks (record kind 2)
MIRRORS = {"hafs-kfgqpc-1405"}


def records(data):
    """The records of one page, as {kind: bytes}."""
    if data[:4] != b"QVP1":
        raise ValueError("not a page file")
    n_strings = struct.unpack_from("<H", data, 32)[0]
    lengths = struct.unpack_from("<6I", data, 40)
    at = 64 + sum(lengths[:5])
    if 64 + sum(lengths) != len(data):
        raise ValueError("the sections do not cover the file")
    found = {}
    for _ in range(n_strings):
        size = shift = 0
        while True:
            byte = data[at]
            at += 1
            size |= (byte & 127) << shift
            shift += 7
            if byte < 128:
                break
        string = data[at:at + size]
        at += size
        if string[:1] == b"\0":
            found[string[1]] = string[2:]
    return found


def main(pages, mushaf):
    riwayah = mushaf.split("-")[0].encode()
    files = sorted(Path(pages).glob("[0-9][0-9][0-9].qvp"))
    if not files:
        sys.exit(f"check-page-records: no pages in {pages}")
    mirrored = 0
    for f in files:
        found = records(f.read_bytes())
        if found.get(1) != riwayah:
            sys.exit(f"check-page-records: {f} does not state the riwayah {riwayah.decode()}")
        mirrored += 2 in found
    if mushaf in MIRRORS and not mirrored:
        sys.exit(f"check-page-records: no page of {mushaf} names its mirrored side marks")
    print(f"ok  {len(files)} pages state {riwayah.decode()}, {mirrored} name mirrored side marks")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    main(*sys.argv[1:])
