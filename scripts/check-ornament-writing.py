#!/usr/bin/env python3
"""Check the ornament archive of a data release: two prints that write differently may not ship
the same label file.

  scripts/check-ornament-writing.py ARCHIVE.tar.gz

It reads the archive itself, the file that is published. A print with no label drawings of its own
gets those of another, and draws its side marks and heads in the wrong letters."""
import hashlib
import sys
import tarfile
from collections import defaultdict

# The prints that may share a label file: each with the print whose writing it has, and why. Every
# print not named here writes its own.
BY_1441 = "by record served by the hafs-kfgqpc-1441 set: it has no writing of its own"
SAME_WRITING = {
    "hafs-kfgqpc-1405-coloured": ("hafs-kfgqpc-1405", "by record served by the 1405 set: the same drawing"),
    "hafs-kfgqpc-1440-quarter-yasin": ("hafs-kfgqpc-1441", BY_1441),
    "hafs-kfgqpc-1441-juz-28": ("hafs-kfgqpc-1441", BY_1441),
    "hafs-kfgqpc-1442-juz-29": ("hafs-kfgqpc-1441", BY_1441),
}


def shared_by_other_writing(archive):
    """The groups of prints that have one label file and do not write the same."""
    prints = defaultdict(list)
    with tarfile.open(archive) as tar:
        for member in tar:
            parts = member.name.split("/")
            if member.isfile() and parts[-1] == "labels.qvo":
                prints[hashlib.sha256(tar.extractfile(member).read()).hexdigest()].append(parts[-2])
    if not prints:
        sys.exit(f"check-ornament-writing: no labels.qvo in {archive}")
    return [sorted(p) for p in prints.values() if len({SAME_WRITING.get(s, (s,))[0] for s in p}) > 1]


def main(archive):
    wrong = sorted(shared_by_other_writing(archive))
    for prints in wrong:
        print(f"one label file for prints that write differently: {', '.join(prints)}", file=sys.stderr)
    if wrong:
        sys.exit(1)
    print("ok  each writing has its own label files")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    main(sys.argv[1])
