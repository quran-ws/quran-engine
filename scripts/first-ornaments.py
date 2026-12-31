#!/usr/bin/env python3
"""Write the showcase's first ornament file: what the first leaf of a phone and its neighbours
wear, so that the whole set can come after the first drawing.

  scripts/first-ornaments.py QVP_CONVERT ASSETS_DIR OUT_FILE

ASSETS_DIR is quran-assets at the source commit of the ornament release. No surah begins on pages 40 to 42. The file holds the
frame, side frame and ayah mark of the mushaf of 1441, and of its writing the names of juz 2
and 3, of surahs 2 and 3, and the digits."""
import json
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

STYLE = "hafs-kfgqpc-1441"
JUZ, SURAHS = (2, 3), (2, 3)
UNUSED = ("back-matter", "end-pieces", "opening-frames", "title-pages", "surah-headers")


def main(tool, assets, out):
    with tempfile.TemporaryDirectory() as tmp:
        subset = Path(tmp) / "assets"
        shutil.copytree(assets, subset, ignore=shutil.ignore_patterns(".git"))
        catalog = json.loads((subset / "catalog.json").read_text())

        catalog["assets"] = [a for a in catalog["assets"] if a["type"] not in UNUSED]
        (subset / "catalog.json").write_text(json.dumps(catalog))
        # The other names become one dot each. Their entries stay: the head of a page is placed by
        # the measures of them all, and it must stand where the whole set puts it.
        for file in subset.glob(f"assets/running-heads/{STYLE}/*.svg"):
            number = re.fullmatch(r"(juz|surah)-0*(\d+)", file.stem)
            if number and int(number[2]) not in (JUZ if number[1] == "juz" else SURAHS):
                head = re.search(r"<svg[^>]*>", file.read_text())[0]
                file.write_text(f'{head}<path d="M0 0h.1v.1z"/></svg>')
        subprocess.run([tool, "ornaments", str(subset), out, "--redistributable", "--style", STYLE], check=True)


if __name__ == "__main__":
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    main(*sys.argv[1:])
