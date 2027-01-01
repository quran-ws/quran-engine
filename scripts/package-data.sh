#!/usr/bin/env bash
# Package a data release from dist/pages: VERSION.json, the upstream notice, the tarball
# and its checksum. Run after `qvp-convert batch` and the full identity gate.
#
# Usage: scripts/package-data.sh X.Y.Z [hafs-kfgqpc-1441|hafs-kfgqpc-1405]
# One run packages one mushaf, named as scripts/mushafs.sh states. The default is hafs-kfgqpc-1441.
# Inputs of hafs-kfgqpc-1405: dist/hafs-kfgqpc-1405/pages/ and .../letters/ (same layout as below),
#         and dist/hafs-kfgqpc-1405/source.tag, the quran-svg-elements release of its words archive.
#         The ornament set and the opening frames below serve every mushaf, and each package
#         holds them.
# Inputs of hafs-kfgqpc-1441: dist/pages/ (604 pages, atlas.qva, generated surah-name assets),
#         pages/.tag (the quran-svg-elements tag).
#         Optional: dist/letters/ (604 letter layers, NNN.qvl, built from the same source
#         release as the pages).
#         Optional: dist/pages/ornaments.qvo, built with --redistributable, and
#         QVP_ASSETS_COMMIT. The script refuses a set with any ornament whose licence
#         is not confirmed.
#         Optional: dist/opening/opening-<style>.qvo, the decorated frames of pages 1 and 2,
#         built from the same commit with --opening --redistributable.
# Output: dist/quran-engine-pages-<mushaf>.tar.gz and .sha256, ready for
#         `gh release create data-vX.Y.Z`.
set -euo pipefail
cd "$(dirname "$0")/.."
. scripts/mushafs.sh
v="${1:?usage: scripts/package-data.sh X.Y.Z [$MUSHAF_1441|$MUSHAF_1405]}"
mushaf="$(mushaf_id "${2:-$MUSHAF_1441}")" || {
  echo "error: unknown mushaf '$2'; use $MUSHAF_1441 or $MUSHAF_1405" >&2; exit 2; }
if [ "$mushaf" = "$MUSHAF_1441" ]; then
  pages=dist/pages; layers=dist/letters; tagfile=pages/.tag
else
  pages=dist/$mushaf/pages; layers=dist/$mushaf/letters; tagfile=dist/$mushaf/source.tag
fi
# the ornaments serve every mushaf, so each package holds the one set
ornaments=dist/pages/ornaments.qvo
name="quran-engine-pages-$mushaf"
[ -f "$pages/atlas.qva" ] || { echo "error: $pages is missing; run the batch converter first" >&2; exit 1; }
count="$(find "$pages" -maxdepth 1 -type f -name '*.qvp' | wc -l | tr -d ' ')"
[ "$count" = 604 ] || { echo "error: expected 604 pages in $pages, found $count" >&2; exit 1; }
if [ ! -d "$pages/surah-names/qvp" ] || [ ! -d "$pages/surah-names/svg" ]; then
  echo "error: $pages/surah-names is incomplete; run the batch converter first" >&2
  exit 1
fi
surah_names="$(find "$pages/surah-names/qvp" -maxdepth 1 -type f -name '[0-9][0-9][0-9].qvp' | wc -l | tr -d ' ')"
surah_svgs="$(find "$pages/surah-names/svg" -maxdepth 1 -type f -name '[0-9][0-9][0-9].svg' | wc -l | tr -d ' ')"
[ "$surah_names" = 114 ] || { echo "error: expected 114 QVP surah names, found $surah_names" >&2; exit 1; }
[ "$surah_svgs" = 114 ] || { echo "error: expected 114 SVG surah names, found $surah_svgs" >&2; exit 1; }
# bash 3.2, which macOS ships, drops the zeros of {001..114}; seq -w keeps them everywhere
for number in $(seq -w 1 114); do
  [ -f "$pages/surah-names/qvp/$number.qvp" ] || { echo "error: missing surah-names/qvp/$number.qvp" >&2; exit 1; }
  [ -f "$pages/surah-names/svg/$number.svg" ] || { echo "error: missing surah-names/svg/$number.svg" >&2; exit 1; }
done
for asset in qvp/all.qvp svg/all.svg surah-names.woff2 surah-names.css map.json; do
  [ -f "$pages/surah-names/$asset" ] || { echo "error: missing surah-names/$asset" >&2; exit 1; }
done

# a page that lost its records still opens, so the packer looks for them itself
python3 scripts/check-page-records.py "$pages" "$mushaf"

# The ornament set is optional: a release without one is still a page release. When it is
# present it must be the redistributable build, and its source commit is recorded.
ornaments_commit="${QVP_ASSETS_COMMIT:-}"
if [ -n "$ornaments" ] && [ -f "$ornaments" ]; then
  [ -n "$ornaments_commit" ] || { echo "error: $ornaments is present; set QVP_ASSETS_COMMIT to the quran-assets commit it was built from" >&2; exit 1; }
  cargo build -q -p qvp-convert --release
  info="$(target/release/qvp-convert ornaments-info "$ornaments")" || {
    echo "error: $ornaments does not decode" >&2
    exit 1
  }
  last="$(printf '%s\n' "$info" | tail -n 1)"
  if [[ ! "$last" =~ ^redistributable:\ ([0-9]+)\ of\ ([0-9]+)$ ]]; then
    echo "error: unexpected ornaments-info output: $last" >&2
    exit 1
  fi
  if [ "${BASH_REMATCH[1]}" != "${BASH_REMATCH[2]}" ]; then
    echo "error: $ornaments has ${BASH_REMATCH[1]} redistributable ornaments of ${BASH_REMATCH[2]}; build it with --redistributable" >&2
    exit 1
  fi
fi

# The frames of the two opening pages are optional too, one file a style, for every mushaf.
opening=()
if [ -d dist/opening ]; then
  for f in dist/opening/opening-*.qvo; do
    [ -f "$f" ] || continue
    [ -n "$ornaments_commit" ] || { echo "error: $f is present; set QVP_ASSETS_COMMIT to the quran-assets commit it was built from" >&2; exit 1; }
    cargo build -q -p qvp-convert --release
    last="$(target/release/qvp-convert ornaments-info "$f" | tail -n 1)"
    if [[ ! "$last" =~ ^redistributable:\ ([0-9]+)\ of\ ([0-9]+)$ ]] || [ "${BASH_REMATCH[1]}" != "${BASH_REMATCH[2]}" ]; then
      echo "error: $f: $last; build it with --redistributable" >&2; exit 1
    fi
    opening+=( "$f" )
  done
fi

# The letter layers are optional. A layer is built for one exact page file, so the engine
# must accept each layer for its page before the release carries them.
letters=0
if [ -d "$layers" ]; then
  letters="$(find "$layers" -maxdepth 1 -type f -name '[0-9][0-9][0-9].qvl' | wc -l | tr -d ' ')"
  [ "$letters" = 604 ] || { echo "error: expected 604 letter layers in $layers, found $letters" >&2; exit 1; }
  [ "$mushaf" != "$MUSHAF_1441" ] || [ "$(cat pages-letters/.tag 2>/dev/null)" = "$(cat pages/.tag 2>/dev/null)" ] || {
    echo "error: pages/ and pages-letters/ are not from the same quran-svg-elements release" >&2; exit 1; }
fi

stage="$(mktemp -d)/$name"; trap 'rm -rf "$(dirname "$stage")"' EXIT
mkdir -p "$stage/surah-names"
if [ -n "$ornaments" ] && [ -f "$ornaments" ]; then
  cp "$ornaments" "$stage/"
fi
cp "$pages"/*.qvp "$pages"/atlas.qva "$pages"/atlas.json "$stage/"
cp -R "$pages"/surah-names/. "$stage/surah-names/"
if [ "$letters" = 604 ]; then cp "$layers"/[0-9][0-9][0-9].qvl "$stage/"; fi
if [ "${#opening[@]}" != 0 ]; then mkdir "$stage/opening"; cp "${opening[@]}" "$stage/opening/"; fi
# every date the package holds is the commit's, so a rebuild from it gives the same bytes
export SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct)}"
python3 - "$stage" "$v" "$(cat "$tagfile" 2>/dev/null || echo unknown)" "$(git rev-parse HEAD)" "$ornaments_commit" "$name" "$mushaf" "$QURAN_TEXT_COMMIT" <<'PY'
import hashlib, json, os, pathlib, sys, datetime
stage, v, svg_tag, commit, assets_commit, name, mushaf, text_commit = sys.argv[1:9]
root = pathlib.Path(stage)
files = sorted(p for p in root.rglob("*") if p.is_file())
version = {
    "name": name, "version": v, "mushaf": mushaf,
    "source": "quran-ws/quran-svg-elements", "source_version": svg_tag,
    "engine_commit": commit, "format_version": 2,
    "text": {"source": "quran-ws/quran-text", "commit": text_commit},
    "generated_at": datetime.datetime.fromtimestamp(int(os.environ["SOURCE_DATE_EPOCH"]), datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "pages": sum(1 for p in files if p.parent == root and p.suffix == ".qvp"),
    "surah_names": sum(1 for p in files if p.parent.name == "qvp" and p.stem.isdigit() and p.suffix == ".qvp"),
    "surah_name_formats": ["qvp", "svg", "woff2"],
    "surah_name_assets": {
        "individual": {kind: sum(1 for p in files if p.parent.name == kind and p.stem.isdigit()) for kind in ("qvp", "svg")},
        "combined": ["surah-names/qvp/all.qvp", "surah-names/svg/all.svg"],
        "font": "surah-names/surah-names.woff2",
    },
    "letters": ({"count": sum(1 for p in files if p.parent == root and p.suffix == ".qvl"), "format": "QVL1",
                 "source": "the letters archive of quran-ws/quran-svg-elements " + svg_tag,
                 "division": "DigitalKhatt medinamushafanalyzer, commit 056191f, MIT licence"}
                if any(p.suffix == ".qvl" for p in files) else None),
    "ornaments": ({"source": "quran-ws/quran-assets", "source_commit": assets_commit, "redistributable_only": True}
                  if (root / "ornaments.qvo").exists() or (root / "opening").exists() else None),
    "files": {p.relative_to(root).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest() for p in files},
}
(root / "VERSION.json").write_text(json.dumps(version, indent=1) + "\n")
PY
# The notice: the third-party part of LICENSE, up to the full licence texts. It must not be
# empty, so a LICENSE that no longer has these headings stops the release.
awk '/^THIRD-PARTY MATERIAL/{on=1} /^FULL LICENCE TEXTS/{on=0} on' LICENSE | sed '$d' > "$stage/NOTICE.txt"
[ -s "$stage/NOTICE.txt" ] || { echo "error: LICENSE has no third-party section for NOTICE.txt" >&2; exit 1; }
if [ "$letters" = 604 ]; then
  printf '\n%s\n%s\n' 'Letter division by DigitalKhatt medinamushafanalyzer (commit 056191f),' \
    'MIT licence. https://github.com/DigitalKhatt/medinamushafanalyzer' >> "$stage/NOTICE.txt"
fi
if [ -n "$ornaments" ] && [ -f "$ornaments" ]; then
  cat >> "$stage/NOTICE.txt" <<'TXT'

ORNAMENTS (ornaments.qvo and opening/)
The ornaments with kfgqpc in their style name come from mushafs of the King Fahd
Glorious Qur'an Printing Complex: drawings and tracings of its prints, and outlines of its page
files. The designs belong to the Complex, which permits all use except printing inside Saudi
Arabia. Name the Complex.
The ornaments with a style name that starts with font- are outlines of fonts under the SIL
Open Font License 1.1. The notice of each font is in sources/licenses/ of
https://github.com/quran-ws/quran-assets, at the commit that VERSION.json names.
TXT
fi
if [ "$mushaf" = "$MUSHAF_1405" ]; then
  cat >> "$stage/NOTICE.txt" <<'TXT'

MUSHAF OF 1405 AH (hafs-kfgqpc-1405)
The page artwork is a tracing by Quran.ws of the writing approved in 1405 AH, from a printed copy
of the King Fahd Glorious Qur'an Printing Complex. The artwork and the Quranic text are the
Complex's. Name the Complex and Quran.ws.
TXT
fi
mkdir -p dist
python3 scripts/pack.py tar "dist/$name.tar.gz" "$(dirname "$stage")" "$name"
python3 scripts/pack.py check "dist/$name.tar.gz"
(cd dist && shasum -a 256 "$name.tar.gz" > "$name.tar.gz.sha256")
extra=""; [ -n "$ornaments" ] && [ -f "$ornaments" ] && extra=" $ornaments"
echo "packaged dist/$name.tar.gz ($letters letter layers, $count pages, $surah_names surah names, data version $v); next: gh release create data-v$v dist/$name.tar.gz dist/$name.tar.gz.sha256$extra"
