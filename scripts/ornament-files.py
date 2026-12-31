#!/usr/bin/env python3
"""Write the small ornament files of a data release and their manifest.

  scripts/ornament-files.py QVP_CONVERT ASSETS_DIR OUT_DIR VERSION ENGINE_COMMIT ASSETS_COMMIT

Run scripts/package-ornaments.sh, which packs the result. Only assets whose licence is
confirmed are taken."""
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

# the kinds a style can have a file of, as `--kind` names them, and as `ornaments-info` does
KINDS = {
    "surah-headers": "surah_header",
    "page-frames": "page_frame",
    "margin-frames": "margin_frame",
    "ayah-markers": "ayah_mark",
    "labels": "lettering",
}
# the decorated frames of pages 1 and 2: a file of their own, and no part of `all`, for their size
OPENING = "opening-frames"
ROOT = Path(__file__).resolve().parent.parent


def holds(tool, file):
    """The (kind, style) pairs of a set, in the set's order."""
    out = subprocess.run([tool, "ornaments-info", file], check=True, capture_output=True, text=True).stdout
    found = []
    for line in out.splitlines():
        head = re.match(r"(\S+) (\w+): ", line)
        if head and head[1] != "redistributable":
            found.append((head[2], head[1]))
    return found


def aliases():
    """The older style ids the engine reads, from its own table."""
    source = (ROOT / "crates/qvp-format/src/ornaments.rs").read_text()
    table = source.split("pub const STYLE_ALIASES", 1)[1].split("];", 1)[0]
    found = dict(re.findall(r'\("([^"]+)", "([^"]+)"\)', table))
    if not found:
        sys.exit("ornament-files: no STYLE_ALIASES in qvp-format")
    return found


def magic():
    source = (ROOT / "crates/qvp-format/src/ornaments.rs").read_text()
    return re.search(r'ORNAMENTS_MAGIC: &\[u8; 4\] = b"(\w+)"', source)[1]


def main(tool, assets, out, version, engine_commit, assets_commit):
    out = Path(out)
    out.mkdir(parents=True)

    def build(file, *args):
        command = [tool, "ornaments", assets, str(file), "--redistributable", *args]
        done = subprocess.run(command, capture_output=True, text=True)
        if done.returncode:
            sys.exit(f"ornament-files: {' '.join(command)}\n{done.stderr}")

    catalog = json.loads((Path(assets) / "catalog.json").read_text())
    opening = {a["style"] for a in catalog["assets"] if a["type"] == OPENING and a["license"]["status"] == "confirmed"}
    whole = out / "whole.tmp"
    build(whole)
    kinds_of = {}
    for kind, style in holds(tool, whole):
        kinds_of.setdefault(style, set()).add(kind)
    whole.unlink()
    files = []
    for style in sorted(kinds_of):
        kinds = kinds_of[style]
        # a lettering with no drawing beside it stands in the folder of the frames that name it
        if kinds == {"lettering"}:
            continue
        folder = out / style
        folder.mkdir()
        wanted = [k for k, inner in KINDS.items() if inner in kinds or (k == "labels" and "page_frame" in kinds)]
        for kind in [*wanted, *([OPENING] if style in opening else []), "all"]:
            path = folder / f"{kind}.qvo"
            build(path, "--style", style, *([] if kind == "all" else ["--kind", kind]))
            data = path.read_bytes()
            files.append({
                "mushaf": style,
                "kind": kind,
                "file": f"{style}/{kind}.qvo",
                "bytes": len(data),
                "sha256": hashlib.sha256(data).hexdigest(),
                "holds": [{"kind": k, "style": s} for k, s in holds(tool, path)],
            })
    # every lettering of the whole set is in the folder of some frame, so none is lost
    held = {(h["kind"], h["style"]) for f in files for h in f["holds"]}
    lost = {(k, s) for s, kinds in kinds_of.items() for k in kinds} - held
    if lost:
        sys.exit(f"ornament-files: in the whole set and in no small file: {sorted(lost)}")
    lost = opening - {f["mushaf"] for f in files if f["kind"] == OPENING}
    if lost:
        sys.exit(f"ornament-files: opening frames of a style with no folder: {sorted(lost)}")
    manifest = {
        "name": "quran-engine-ornaments",
        "version": version,
        "format": magic(),
        "engine_commit": engine_commit,
        "source": "quran-ws/quran-assets",
        "source_commit": assets_commit,
        "redistributable_only": True,
        "aliases": aliases(),
        "files": files,
    }
    (out / "manifest.json").write_text(json.dumps(manifest, indent=1) + "\n")
    print(f"{len(files)} files of {len({f['mushaf'] for f in files})} styles")


if __name__ == "__main__":
    if len(sys.argv) != 7:
        sys.exit(__doc__)
    main(*sys.argv[1:])
