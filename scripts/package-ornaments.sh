#!/usr/bin/env bash
# Package the small ornament files of a data release: one file for each kind of each style, one
# with all kinds of the style, and a manifest. They serve every mushaf, so they stand once beside
# the mushaf folders, qvp/<version>/ornaments/<style>/<kind>.qvo, with an archive of their own.
# The whole set and the frames of the opening pages stay in the mushaf packages
# (scripts/package-data.sh).
#
# Usage: QVP_ASSETS_COMMIT=<commit> scripts/package-ornaments.sh X.Y.Z <quran-assets checkout>
# Output: dist/ornaments/, dist/quran-engine-ornaments.tar.gz and .sha256.
set -euo pipefail
cd "$(dirname "$0")/.."
usage="usage: QVP_ASSETS_COMMIT=<commit> scripts/package-ornaments.sh X.Y.Z <quran-assets checkout>"
v="${1:?$usage}"; assets="${2:?$usage}"
: "${QVP_ASSETS_COMMIT:?set QVP_ASSETS_COMMIT to the quran-assets commit of the checkout}"
[ -f "$assets/catalog.json" ] || { echo "error: $assets has no catalog.json" >&2; exit 1; }
cargo build -q -p qvp-convert --release
name=quran-engine-ornaments
stage="$(mktemp -d)"; trap 'rm -rf "$stage"' EXIT
export SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-$(git log -1 --format=%ct)}"
python3 scripts/ornament-files.py "${CARGO_TARGET_DIR:-target}/release/qvp-convert" "$assets" "$stage/$name" \
  "$v" "$(git rev-parse HEAD)" "$QVP_ASSETS_COMMIT"
awk '/^THIRD-PARTY MATERIAL/{on=1} /^FULL LICENCE TEXTS/{on=0} on' LICENSE | sed '$d' > "$stage/$name/NOTICE.txt"
[ -s "$stage/$name/NOTICE.txt" ] || { echo "error: LICENSE has no third-party section for NOTICE.txt" >&2; exit 1; }
mkdir -p dist
rm -rf dist/ornaments
cp -R "$stage/$name" dist/ornaments
python3 scripts/pack.py tar "dist/$name.tar.gz" "$stage" "$name"
python3 scripts/pack.py check "dist/$name.tar.gz"
python3 scripts/check-ornament-writing.py "dist/$name.tar.gz"
(cd dist && shasum -a 256 "$name.tar.gz" > "$name.tar.gz.sha256")
echo "packaged dist/$name.tar.gz (data version $v); add it to gh release create data-v$v"
