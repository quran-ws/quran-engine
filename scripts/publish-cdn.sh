#!/usr/bin/env bash
# Publish one version of the page data to cdn.quran.ws/qvp/.
#
# The host carries every artefact of the stack, so the page data lives under a folder of its
# own; scripts/cdn-put.sh holds the layout and the upload itself.
#
# Versions are immutable: a path is written once and served forever, so the objects go up
# with `Cache-Control: immutable` and nothing ever overwrites them. A new build means a new
# version, never a rewrite of an old one.
#
#   scripts/publish-cdn.sh v0.1.0                 # publish an extracted package in dist/pages
#   scripts/publish-cdn.sh v0.1.0 --from-release  # fetch the release tarball instead
#   scripts/publish-cdn.sh v0.1.0 --from-release --stage-only  # stage, upload nothing
#   scripts/publish-cdn.sh v1.0.0 --from-release --mushaf hafs-kfgqpc-1405
#   scripts/publish-cdn.sh v1.2.0 --from-release --ornaments   # the small ornament files
#
# --ornaments publishes what scripts/package-ornaments.sh wrote to qvp/<version>/ornaments/, the
# one folder of the version that belongs to no mushaf, with the manifest that names every file.
#
# One run publishes one mushaf, named as scripts/mushafs.sh states, to qvp/<version>/<mushaf>/,
# with a manifest of its own, and names that version in qvp/<mushaf>/latest.json. The default is
# hafs-kfgqpc-1441, whose package is dist/pages; the others are in dist/<mushaf>/pages.
# qvp/latest.json names the newest 0.x data release, and this script leaves it alone.
#
# Two shapes of the same data go up. The individual objects are what a reader fetches — it
# wants page 42 or one surah title, not the whole data set. The bundle is for "download the
# whole mushaf": one request, with solid brotli exploiting repetition across archive members.
#
# The bundle is an opaque brotli file: no Content-Encoding, so every client receives the same
# bytes and decodes them itself. Serving it as `Content-Encoding: br` was tried and reverted —
# the edge caches one normalised body, so whichever client filled the cache first decided
# what everyone got.
# iOS decodes this with COMPRESSION_BROTLI (iOS 15+). Browsers have no brotli decoder in
# JavaScript, so a web app should fetch pages individually — 20 of them arrive in 36 ms.
#
# Objects are stored RAW. The CDN compresses them at the edge, negotiating zstd, brotli or
# gzip per client. It fails safely: without it clients get correct, larger bytes, and what
# arrives is the byte stream the manifest's sha256 covers.
#
# Needs: curl (>= 7.75, for --aws-sigv4), brotli, tar, sha256sum/shasum, jq;
# gh for --from-release. Credentials: see scripts/cdn-put.sh.
set -euo pipefail
shopt -s nullglob
cd "$(dirname "$0")/.."

# shellcheck source=scripts/mushafs.sh
. "$(dirname "$0")/mushafs.sh"
usage="usage: publish-cdn.sh <version> [--from-release] [--stage-only] [--mushaf hafs-kfgqpc-1405 | --ornaments]"
VERSION="${1:?$usage}"; shift
FROM_RELEASE=0; STAGE_ONLY=0; MUSHAF=$MUSHAF_1441; ORNAMENTS=0
while [ $# -gt 0 ]; do
  case "$1" in
    --from-release) FROM_RELEASE=1 ;;
    --stage-only)   STAGE_ONLY=1 ;;
    --ornaments)    ORNAMENTS=1 ;;
    --mushaf)       MUSHAF="${2:?$usage}"; shift ;;
    *) echo "unknown flag: $1" >&2; exit 2 ;;
  esac
  shift
done

# shellcheck source=scripts/cdn-put.sh
. scripts/cdn-put.sh

FAMILY=qvp
RELEASE="$VERSION"           # the tag, for `gh release download`
VERSION="$(cdn_version "$VERSION")"   # the folder, without the data- prefix

if [ "$ORNAMENTS" = 1 ]; then
  PREFIX="$FAMILY/$VERSION/ornaments"; SRC=dist/ornaments; ARCHIVE=quran-engine-ornaments
  if [ "$FROM_RELEASE" = 1 ]; then
    mkdir -p dist && rm -rf "$SRC"
    gh release download "$RELEASE" --repo quran-ws/quran-engine --clobber -D dist -p "$ARCHIVE.tar.gz*"
    want=$(cut -d' ' -f1 < "dist/$ARCHIVE.tar.gz.sha256"); got=$(sha256 "dist/$ARCHIVE.tar.gz")
    [ "$want" = "$got" ] || { echo "sha256 mismatch: want $want got $got" >&2; exit 1; }
    mkdir -p "$SRC" && tar -xzf "dist/$ARCHIVE.tar.gz" -C "$SRC" --strip-components=1
  fi
  [ -f "$SRC/manifest.json" ] || { echo "no $SRC/manifest.json; run scripts/package-ornaments.sh, or pass --from-release" >&2; exit 1; }
  [ "$(jq -r .version "$SRC/manifest.json")" = "${VERSION#v}" ] || {
    echo "$SRC/manifest.json is of version $(jq -r .version "$SRC/manifest.json"), not ${VERSION#v}" >&2; exit 1; }
  # what goes up is what the manifest names, each with the bytes it states
  list="$(mktemp)"; trap 'rm -f "$list"' EXIT
  jq -r '.files[] | "\(.file)\t\(.sha256)"' "$SRC/manifest.json" > "$list"
  while IFS=$'\t' read -r file want; do
    [ "$(sha256 "$SRC/$file")" = "$want" ] || { echo "$SRC/$file is not the file the manifest names" >&2; exit 1; }
  done < "$list"
  echo "== $(wc -l < "$list" | tr -d ' ') ornament files + manifest for $PREFIX"
  [ "$STAGE_ONLY" = 1 ] && { echo "== staged only: $SRC"; exit 0; }
  cdn_init
  cdn_guard "$PREFIX" || exit 1
  export PREFIX SRC
  # shellcheck disable=SC2016
  { cut -f1 "$list"; echo NOTICE.txt; } | xargs -P 16 -I{} bash -c 'cdn_put "$PREFIX/{}" "$SRC/{}"'
  cdn_put "$PREFIX/manifest.json" "$SRC/manifest.json" "public, max-age=300"
  echo "== published https://$CDN_HOST/$PREFIX/manifest.json"
  exit 0
fi
MUSHAF="$(mushaf_id "$MUSHAF")" || { echo "unknown mushaf: $MUSHAF" >&2; exit 2; }
PREFIX="$FAMILY/$VERSION/$MUSHAF"; STAGE="dist/cdn/$VERSION-$MUSHAF"
if [ "$MUSHAF" = "$MUSHAF_1441" ]; then
  SRC=dist/pages; ARCHIVE="quran-engine-pages-$(pages_name "$RELEASE")"
else
  SRC="dist/$MUSHAF/pages"; ARCHIVE="quran-engine-pages-$MUSHAF"
fi

# 1. Source the files. The release tarball is canonical; a local dist/pages must be an
#    extracted package, including VERSION.json. Either way we publish exactly the signed bytes.
if [ "$FROM_RELEASE" = 1 ]; then
  TAR="dist/$ARCHIVE.tar.gz"
  mkdir -p dist && rm -rf "$SRC"
  gh release download "$RELEASE" --repo quran-ws/quran-engine --clobber -D dist \
    -p "$ARCHIVE.tar.gz*"
  echo "== verifying $TAR"
  want=$(cut -d' ' -f1 < "$TAR.sha256"); got=$(sha256 "$TAR")
  [ "$want" = "$got" ] || { echo "sha256 mismatch: want $want got $got" >&2; exit 1; }
  mkdir -p "$SRC" && tar -xzf "$TAR" -C "$SRC" --strip-components=1
fi
if [ ! -f "$SRC/atlas.qva" ] || [ ! -f "$SRC/atlas.json" ]; then
  echo "no atlas data in $SRC — extract a packaged release, or pass --from-release" >&2
  exit 1
fi
[ -f "$SRC/VERSION.json" ] || {
  echo "no packaged VERSION.json in $SRC — run scripts/package-data.sh and publish the extracted release, or pass --from-release" >&2
  exit 1
}
pages=( "$SRC"/*.qvp )
[ "${#pages[@]}" = 604 ] || { echo "expected 604 QVP pages in $SRC, found ${#pages[@]}" >&2; exit 1; }
surah_name_qvps=( "$SRC"/surah-names/qvp/[0-9][0-9][0-9].qvp )
surah_name_svgs=( "$SRC"/surah-names/svg/[0-9][0-9][0-9].svg )
[ "${#surah_name_qvps[@]}" = 114 ] || {
  echo "expected 114 QVP surah names, found ${#surah_name_qvps[@]}" >&2
  exit 1
}
[ "${#surah_name_svgs[@]}" = 114 ] || {
  echo "expected 114 SVG surah names, found ${#surah_name_svgs[@]}" >&2
  exit 1
}
# bash 3.2, which macOS ships, drops the zeros of {001..114}; seq -w keeps them everywhere
for number in $(seq -w 1 114); do
  [ -f "$SRC/surah-names/qvp/$number.qvp" ] || { echo "missing surah-names/qvp/$number.qvp" >&2; exit 1; }
  [ -f "$SRC/surah-names/svg/$number.svg" ] || { echo "missing surah-names/svg/$number.svg" >&2; exit 1; }
done
surah_name_assets=( "${surah_name_qvps[@]}" "$SRC"/surah-names/qvp/all.qvp "${surah_name_svgs[@]}" "$SRC"/surah-names/svg/all.svg "$SRC"/surah-names/surah-names.woff2 "$SRC"/surah-names/surah-names.css "$SRC"/surah-names/map.json )
for asset in "${surah_name_assets[@]}"; do
  [ -f "$asset" ] || { echo "missing $asset" >&2; exit 1; }
done

# 2. Stage: the manifest only. Objects upload straight from the source tree — nothing is
#    rewritten, so what we publish is byte-for-byte what the release signed.
echo "== staging $PREFIX"
rm -rf "$STAGE" && mkdir -p "$STAGE"
: > "$STAGE/.files.tsv"
# The text files a bundle carries have changed between data releases, so publish the ones
# this bundle has. The page data itself is always present and is checked above.
extras=""
for f in README.md NOTICE.txt; do
  if [ -f "$SRC/$f" ]; then extras="$extras $f"; fi
done
# The letter layers are optional. A release has all 604 or none. They go up as single objects
# and are not in the bundle: a reader that needs letters fetches the layer of its page.
layers=( "$SRC"/[0-9][0-9][0-9].qvl )
[ "${#layers[@]}" = 0 ] || [ "${#layers[@]}" = 604 ] || { echo "expected 604 letter layers or none in $SRC, found ${#layers[@]}" >&2; exit 1; }
for f in "${pages[@]}" "${layers[@]}" "$SRC"/atlas.qva "$SRC"/atlas.json "$SRC"/VERSION.json "${surah_name_assets[@]}"; do
  name="${f#"$SRC/"}"
  printf '%s\t%s\t%s\n' "$name" "$(wc -c < "$f" | tr -d ' ')" "$(sha256 "$f")" >> "$STAGE/.files.tsv"
done
if [ -f "$SRC/ornaments.qvo" ]; then
  printf '%s\t%s\t%s\n' "ornaments.qvo" "$(wc -c < "$SRC/ornaments.qvo" | tr -d ' ')" "$(sha256 "$SRC/ornaments.qvo")" >> "$STAGE/.files.tsv"
fi
# the frames of the opening pages, single objects like the letter layers
for f in "$SRC"/opening/opening-*.qvo; do
  printf '%s\t%s\t%s\n' "${f#"$SRC/"}" "$(wc -c < "$f" | tr -d ' ')" "$(sha256 "$f")" >> "$STAGE/.files.tsv"
done
for f in $extras; do
  printf '%s\t%s\t%s\n' "$f" "$(wc -c < "$SRC/$f" | tr -d ' ')" "$(sha256 "$SRC/$f")" >> "$STAGE/.files.tsv"
done

# 2b. The solid bundle, named for the edition alone: the host says the format and the prefix
#     says the version, so anything more just repeats the URL. Built once per release; quality
#     11 over the complete data tree takes a few minutes.
BUNDLE="$MUSHAF.tar.br"
echo "== building $BUNDLE (solid brotli, this takes a few minutes)"
# pack.py writes a portable ustar with no owner, host date or extended attributes, so the
# archive is the same from any machine.
PACK="$PWD/scripts/pack.py"
(
  cd "$SRC"
  files=( *.qvp atlas.qva atlas.json VERSION.json surah-names/qvp/*.qvp surah-names/svg/*.svg surah-names/surah-names.woff2 surah-names/surah-names.css surah-names/map.json )
  [ -f ornaments.qvo ] && files+=( ornaments.qvo )
  for f in $extras; do files+=("$f"); done
  python3 "$PACK" tar - . "${files[@]}"
) | brotli -q 11 -c > "$STAGE/$BUNDLE"
bundle_bytes=$(wc -c < "$STAGE/$BUNDLE" | tr -d ' ')
bundle_sha=$(sha256 "$STAGE/$BUNDLE")
# also record the archive inside, so a client can check what it decoded
brotli -dc "$STAGE/$BUNDLE" > "$STAGE/.tar.tmp"
tar_bytes=$(wc -c < "$STAGE/.tar.tmp" | tr -d ' ')
tar_sha=$(sha256 "$STAGE/.tar.tmp")
python3 "$PACK" check "$STAGE/.tar.tmp"
rm -f "$STAGE/.tar.tmp"
echo "   $(echo "scale=1; $bundle_bytes/1048576" | bc) MB"

# 3. A manifest so a service worker can prefetch a range of pages and verify what it got,
#    without 604 HEAD requests. Carries the data release's own VERSION.json verbatim.
jq -n --arg version "$VERSION" --arg mushaf "$MUSHAF" \
      --arg base "https://$CDN_HOST/$PREFIX/" \
      --arg bundle "$BUNDLE" --arg bbytes "$bundle_bytes" --arg bsha "$bundle_sha" \
      --arg tbytes "$tar_bytes" --arg tsha "$tar_sha" \
      --slurpfile release "$SRC/VERSION.json" \
      --rawfile tsv "$STAGE/.files.tsv" '
  {version: $version, mushaf: $mushaf, base: $base, encoding: "identity", release: $release[0],
   bundle: {name: $bundle, bytes: ($bbytes|tonumber), sha256: $bsha,
            compression: "brotli — the client decodes it; no Content-Encoding is used",
            contains: "ustar archive of every file below",
            decoded: {bytes: ($tbytes|tonumber), sha256: $tsha}},
   files: ($tsv | rtrimstr("\n") | split("\n") | map(split("\t") |
     {name: .[0], bytes: (.[1]|tonumber), sha256: .[2]}))}
' > "$STAGE/manifest.json"
echo "   $(wc -l < "$STAGE/.files.tsv" | tr -d ' ') objects + manifest, $(du -sh "$SRC" | cut -f1) raw"

[ "$STAGE_ONLY" = 1 ] && { echo "== staged only: $STAGE"; exit 0; }

# 4. Upload. One object per file, straight from the source tree, never overwriting a version
#    that already exists. curl signs the S3 requests itself, so there is no SDK to install.
cdn_init
cdn_guard "$PREFIX" || exit 1

echo "== uploading to https://$CDN_HOST/$PREFIX"
export PREFIX SRC
# The child shell expands the exported function and environment.
# shellcheck disable=SC2016
cut -f1 "$STAGE/.files.tsv" | xargs -P 16 -I{} bash -c 'cdn_put "$PREFIX/{}" "$SRC/{}"'
cdn_put "$PREFIX/$BUNDLE" "$STAGE/$BUNDLE"
cdn_put "$PREFIX/manifest.json" "$STAGE/manifest.json" "public, max-age=300"
cdn_latest "$FAMILY/$MUSHAF" "$VERSION" "$PREFIX"

echo "== published https://$CDN_HOST/$PREFIX/manifest.json"
