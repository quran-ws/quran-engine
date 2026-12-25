#!/usr/bin/env bash
# Package a data release from dist/pages: VERSION.json, the upstream notice, the tarball
# and its checksum. Run after `qvp-convert batch` and the full identity gate.
#
# Usage: scripts/package-data.sh X.Y.Z
# Inputs: dist/pages/ (604 pages and sidecars, atlas.qva, generated surah-name assets),
#         pages/.tag (the quran-svg-elements tag).
#         Optional: dist/letters/ (604 letter layers, NNN.qvl, built from the same source
#         release as the pages).
#         Optional: dist/pages/ornaments.qvo, built with --redistributable, and
#         QVP_ASSETS_COMMIT. The script refuses a set with any ornament whose licence
#         is not confirmed.
# Output: dist/quran-engine-pages-hafs-kfgqpc.tar.gz and .sha256, ready for
#         `gh release create data-vX.Y.Z`.
set -euo pipefail
cd "$(dirname "$0")/.."
v="${1:?usage: scripts/package-data.sh X.Y.Z}"
name="quran-engine-pages-hafs-kfgqpc"
[ -f dist/pages/atlas.qva ] || { echo "error: dist/pages is missing; run the batch converter first" >&2; exit 1; }
count="$(find dist/pages -maxdepth 1 -type f -name '*.qvp' | wc -l | tr -d ' ')"
[ "$count" = 604 ] || { echo "error: expected 604 pages in dist/pages, found $count" >&2; exit 1; }
sidecars="$(find dist/pages -maxdepth 1 -type f -name '*.words.json' | wc -l | tr -d ' ')"
[ "$sidecars" = 604 ] || { echo "error: expected 604 word sidecars in dist/pages, found $sidecars" >&2; exit 1; }
if [ ! -d dist/pages/surah-names/qvp ] || [ ! -d dist/pages/surah-names/svg ]; then
  echo "error: dist/pages/surah-names is incomplete; run the batch converter first" >&2
  exit 1
fi
surah_names="$(find dist/pages/surah-names/qvp -maxdepth 1 -type f -name '[0-9][0-9][0-9].qvp' | wc -l | tr -d ' ')"
surah_svgs="$(find dist/pages/surah-names/svg -maxdepth 1 -type f -name '[0-9][0-9][0-9].svg' | wc -l | tr -d ' ')"
[ "$surah_names" = 114 ] || { echo "error: expected 114 QVP surah names, found $surah_names" >&2; exit 1; }
[ "$surah_svgs" = 114 ] || { echo "error: expected 114 SVG surah names, found $surah_svgs" >&2; exit 1; }
# bash 3.2, which macOS ships, drops the zeros of {001..114}; seq -w keeps them everywhere
for number in $(seq -w 1 114); do
  [ -f "dist/pages/surah-names/qvp/$number.qvp" ] || { echo "error: missing surah-names/qvp/$number.qvp" >&2; exit 1; }
  [ -f "dist/pages/surah-names/svg/$number.svg" ] || { echo "error: missing surah-names/svg/$number.svg" >&2; exit 1; }
done
for asset in qvp/all.qvp svg/all.svg surah-names.woff2 surah-names.css map.json; do
  [ -f "dist/pages/surah-names/$asset" ] || { echo "error: missing surah-names/$asset" >&2; exit 1; }
done

# The ornament set is optional: a release without one is still a page release. When it is
# present it must be the redistributable build, and its source commit is recorded.
ornaments_commit="${QVP_ASSETS_COMMIT:-}"
if [ -f dist/pages/ornaments.qvo ]; then
  [ -n "$ornaments_commit" ] || { echo "error: dist/pages/ornaments.qvo is present; set QVP_ASSETS_COMMIT to the quran-assets commit it was built from" >&2; exit 1; }
  cargo build -q -p qvp-convert --release
  info="$(target/release/qvp-convert ornaments-info dist/pages/ornaments.qvo)" || {
    echo "error: dist/pages/ornaments.qvo does not decode" >&2
    exit 1
  }
  last="$(printf '%s\n' "$info" | tail -n 1)"
  if [[ ! "$last" =~ ^redistributable:\ ([0-9]+)\ of\ ([0-9]+)$ ]]; then
    echo "error: unexpected ornaments-info output: $last" >&2
    exit 1
  fi
  if [ "${BASH_REMATCH[1]}" != "${BASH_REMATCH[2]}" ]; then
    echo "error: dist/pages/ornaments.qvo has ${BASH_REMATCH[1]} redistributable ornaments of ${BASH_REMATCH[2]}; build it with --redistributable" >&2
    exit 1
  fi
fi

# The letter layers are optional. A layer is built for one exact page file, so the engine
# must accept each layer for its page before the release carries them.
letters=0
if [ -d dist/letters ]; then
  letters="$(find dist/letters -maxdepth 1 -type f -name '[0-9][0-9][0-9].qvl' | wc -l | tr -d ' ')"
  [ "$letters" = 604 ] || { echo "error: expected 604 letter layers in dist/letters, found $letters" >&2; exit 1; }
  [ "$(cat pages-letters/.tag 2>/dev/null)" = "$(cat pages/.tag 2>/dev/null)" ] || {
    echo "error: pages/ and pages-letters/ are not from the same quran-svg-elements release" >&2; exit 1; }
fi

stage="$(mktemp -d)/$name"; trap 'rm -rf "$(dirname "$stage")"' EXIT
mkdir -p "$stage/surah-names"
if [ -f dist/pages/ornaments.qvo ]; then
  cp dist/pages/ornaments.qvo "$stage/"
fi
cp dist/pages/*.qvp dist/pages/*.words.json dist/pages/atlas.qva dist/pages/atlas.json "$stage/"
cp -R dist/pages/surah-names/. "$stage/surah-names/"
if [ "$letters" = 604 ]; then cp dist/letters/[0-9][0-9][0-9].qvl "$stage/"; fi
python3 - "$stage" "$v" "$(cat pages/.tag 2>/dev/null || echo unknown)" "$(git rev-parse HEAD)" "$ornaments_commit" <<'PY'
import hashlib, json, pathlib, sys, datetime
stage, v, svg_tag, commit, assets_commit = sys.argv[1:6]
root = pathlib.Path(stage)
files = sorted(p for p in root.rglob("*") if p.is_file())
version = {
    "name": "quran-engine-pages-hafs-kfgqpc", "version": v,
    "source": "quran-ws/quran-svg-elements", "source_version": svg_tag,
    "engine_commit": commit, "format_version": 1,
    "generated_at": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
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
                  if (root / "ornaments.qvo").exists() else None),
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
if [ -f dist/pages/ornaments.qvo ]; then
  cat >> "$stage/NOTICE.txt" <<'TXT'

ORNAMENTS (ornaments.qvo)
The ornaments with a style name that starts with mushaf- come from mushafs of the King Fahd
Glorious Qur'an Printing Complex: drawings and tracings of its prints, and outlines of its page
files. The designs belong to the Complex, which permits all use except printing inside Saudi
Arabia. Name the Complex.
The ornaments with a style name that starts with font- are outlines of fonts under the SIL
Open Font License 1.1. The notice of each font is in sources/licenses/ of
https://github.com/quran-ws/quran-assets, at the commit that VERSION.json names.
TXT
fi
mkdir -p dist
tar -czf "dist/$name.tar.gz" -C "$(dirname "$stage")" "$name"
(cd dist && shasum -a 256 "$name.tar.gz" > "$name.tar.gz.sha256")
extra=""; [ -f dist/pages/ornaments.qvo ] && extra=" dist/pages/ornaments.qvo"
echo "packaged dist/$name.tar.gz ($letters letter layers, $count pages, $sidecars word sidecars, $surah_names surah names, data version $v); next: gh release create data-v$v dist/$name.tar.gz dist/$name.tar.gz.sha256$extra"
