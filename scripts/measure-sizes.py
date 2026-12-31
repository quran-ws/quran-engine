#!/usr/bin/env python3
"""The sizes of a whole mushaf, for docs/internals/measured.md and the site's comparison table.

  scripts/measure-sizes.py NAME DIR PATTERN...

Prints for the files of DIR that match any PATTERN: their number, their size, their size with
each file packed alone by gzip -9 (as a server sends it), and by brotli at quality 11 when the
`brotli` module is there. 1 MB = 1,048,576 bytes."""
import gzip
import sys
from pathlib import Path

try:
    import brotli
except ImportError:
    brotli = None

name, root, *patterns = sys.argv[1:]
files = sorted({f for p in patterns for f in Path(root).glob(p)})
if not files:
    sys.exit(f"{root}: no file matches {patterns}")
raw = gz = br = 0
for f in files:
    data = f.read_bytes()
    raw += len(data)
    gz += len(gzip.compress(data, 9, mtime=0))
    if brotli:
        br += len(brotli.compress(data, quality=11))
mb = lambda n: f"{n:,} B ({n / 1048576:.1f} MB)"
print(f"{name}: {len(files)} files, {mb(raw)}, gzip -9 {mb(gz)}" + (f", brotli 11 {mb(br)}" if brotli else ""))
