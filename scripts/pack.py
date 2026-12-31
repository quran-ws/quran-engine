#!/usr/bin/env python3
"""The archives a release publishes, written so that the same files give the same bytes and
nothing of the machine that packed them goes along: entries in name order, owner and group 0
with no name, one date, fixed modes, no name or date in the gzip header.

  scripts/pack.py tar OUT DIR PATH...   a tar of the files under DIR named by PATH (a directory
                                        means all its files); gzipped when OUT ends in .gz,
                                        to standard output when OUT is -
  scripts/pack.py zip OUT DIR PATH...   the same as a zip
  scripts/pack.py check FILE...         fail unless each tar, tar.gz or zip is written this way

The date of the tar entries is SOURCE_DATE_EPOCH, or 0. A zip entry has the earliest date a zip
can hold."""
import gzip
import io
import os
import stat
import sys
import tarfile
import zipfile
from pathlib import Path

ZIP_DATE = (1980, 1, 1, 0, 0, 0)


def files(root, paths):
    root = Path(root)
    found = set()
    for name in paths:
        path = root / name
        inside = path.rglob("*") if path.is_dir() else [path]
        for file in inside:
            if file.is_file():
                found.add(file.relative_to(root).as_posix())
            elif not file.is_dir():
                sys.exit(f"pack: {file} is not a file")
    return [(name, root / name) for name in sorted(found)]


def mode(path):
    return 0o755 if path.stat().st_mode & stat.S_IXUSR else 0o644


def write_tar(out, root, paths):
    epoch = int(os.environ.get("SOURCE_DATE_EPOCH", "0"))
    raw = sys.stdout.buffer if out == "-" else open(out, "wb")
    stream = gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=0) if out.endswith(".gz") else raw
    with tarfile.open(fileobj=stream, mode="w|", format=tarfile.USTAR_FORMAT) as tar:
        for name, path in files(root, paths):
            data = path.read_bytes()
            info = tarfile.TarInfo(name)
            info.size, info.mtime, info.mode = len(data), epoch, mode(path)
            tar.addfile(info, io.BytesIO(data))
    if stream is not raw:
        stream.close()
    if out != "-":
        raw.close()


def write_zip(out, root, paths):
    with zipfile.ZipFile(out, "w") as archive:
        for name, path in files(root, paths):
            info = zipfile.ZipInfo(name, ZIP_DATE)
            info.create_system = 3
            info.external_attr = (stat.S_IFREG | mode(path)) << 16
            info.compress_type = zipfile.ZIP_DEFLATED
            archive.writestr(info, path.read_bytes(), compresslevel=9)


def faults(file):
    """What in the archive `file` depends on when or where it was packed."""
    out = []
    if str(file).endswith(".zip"):
        with zipfile.ZipFile(file) as archive:
            entries = archive.infolist()
            names = [e.filename for e in entries]
            out += [f"{e.filename}: date {e.date_time}" for e in entries if e.date_time != ZIP_DATE]
            out += [f"{e.filename}: extra fields (owner, times)" for e in entries if e.extra]
    else:
        head = Path(file).read_bytes()[:10]
        if head[:2] == b"\x1f\x8b" and (head[3] & 0x08 or head[4:8] != bytes(4)):
            out.append("the gzip header holds a name or a date")
        with tarfile.open(file) as archive:
            entries = archive.getmembers()
            names = [e.name for e in entries]
            out += [f"{e.name}: owner {e.uid}:{e.gid} {e.uname}:{e.gname}"
                    for e in entries if (e.uid, e.gid, e.uname, e.gname) != (0, 0, "", "")]
            out += [f"{e.name}: extended header" for e in entries if e.pax_headers]
            if len({e.mtime for e in entries}) > 1:
                out.append("the entries have more than one date")
    if names != sorted(names):
        out.append("the entries are not in name order")
    return out


def main(argv):
    if len(argv) >= 2 and argv[0] == "check":
        bad = [f"{file}: {fault}" for file in argv[1:] for fault in faults(file)[:5]]
        if bad:
            sys.exit("pack check failed:\n" + "\n".join(bad))
    elif len(argv) >= 4 and argv[0] in ("tar", "zip"):
        (write_tar if argv[0] == "tar" else write_zip)(argv[1], argv[2], argv[3:])
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
