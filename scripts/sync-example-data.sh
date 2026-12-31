#!/usr/bin/env bash
# Put the files of the example apps (docs/EXAMPLE-APP.md, "Data") into a platform's example, in
# the folders of the CDN: qvp/<version>/<mushaf>/ and tajweed/<version>/<mushaf>/.
#
# Usage: scripts/sync-example-data.sh android|flutter|react-native|ios|web|all
# Input, for each mushaf: the pages (.qvp, atlas.qva, ornaments.qvo, opening/), the
# letter layers NNN.qvl and the tajweed scheme dar-al-maarifa.qtd.
#   hafs-kfgqpc-1441  dist/pages, dist/letters, dist/tajweed/hafs-kfgqpc-1441 (else dist/tajweed)
#                     QVP_PAGES_DIR, QVP_LETTERS_DIR name other directories
#   hafs-kfgqpc-1405  dist/hafs-kfgqpc-1405/{pages,letters}, dist/tajweed/hafs-kfgqpc-1405
#                     QVP_PAGES_DIR_1405, QVP_LETTERS_DIR_1405
# QVP_TAJWEED_DIR names another dist/tajweed. A mushaf with no pages is left out, and the script
# says so. A layer attaches only to the page file it was built with. Output: the example's
# gitignored assets directory; iOS and web take all 604 pages, and iOS delegates to
# example/sync-pages.sh.
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/mushafs.sh
. scripts/mushafs.sh
tajweed="${QVP_TAJWEED_DIR:-dist/tajweed}"
[ -f "${QVP_PAGES_DIR:-dist/pages}/atlas.qva" ] || { echo "error: ${QVP_PAGES_DIR:-dist/pages} is missing; run scripts/sync-test-data.sh" >&2; exit 1; }

example_pages="$(seq -f '%03g' 1 21) $(seq -f '%03g' 440 445) 582 604"

# $1 the assets directory, $2 the pages to copy
stage() {
  local out=$1 m pages letters schemes data p n
  # the folders' READMEs are tracked: an app that lists a folder as an asset needs it to exist
  for d in "$out/qvp/$DATA_VERSION" "$out/tajweed/$TAJWEED_VERSION"; do
    if [ -d "$d" ]; then find "$d" -type f ! -name README.md -delete; fi
  done
  for m in "$MUSHAF_1441" "$MUSHAF_1405"; do
    data="$out/qvp/$DATA_VERSION/$m"
    schemes="$out/tajweed/$TAJWEED_VERSION/$m"
    mkdir -p "$data/opening" "$schemes"
    if [ "$m" = "$MUSHAF_1441" ]; then
      pages="${QVP_PAGES_DIR:-dist/pages}"; letters="${QVP_LETTERS_DIR:-dist/letters}"
    else
      pages="${QVP_PAGES_DIR_1405:-dist/$m/pages}"; letters="${QVP_LETTERS_DIR_1405:-dist/$m/letters}"
    fi
    [ -d "$letters" ] || letters="$pages"
    if [ ! -f "$pages/atlas.qva" ]; then echo "skipped  $m: no page data at $pages"; continue; fi
    n=0
    for p in $2; do
      cp "$pages/$p.qvp" "$data/"
      if [ -f "$letters/$p.qvl" ]; then cp "$letters/$p.qvl" "$data/"; n=$((n + 1)); fi
    done
    cp "$pages/atlas.qva" "$data/"
    if [ -f "$pages/ornaments.qvo" ]; then cp "$pages/ornaments.qvo" "$data/"; fi
    if [ -f "$pages/opening/opening-$m.qvo" ]; then cp "$pages/opening/opening-$m.qvo" "$data/opening/"; fi
    if [ -f "$tajweed/$m/dar-al-maarifa.qtd" ]; then
      cp "$tajweed/$m/dar-al-maarifa.qtd" "$schemes/"
    elif [ "$m" = "$MUSHAF_1441" ] && [ -f "$tajweed/dar-al-maarifa.qtd" ]; then
      cp "$tajweed/dar-al-maarifa.qtd" "$schemes/"
    fi
    echo "synced   $data ($(echo "$2" | wc -w | tr -d ' ') pages, $n letter layers)"
  done
  # an app cannot open without its default mushaf
  if [ -z "$(find "$out/qvp/$DATA_VERSION/$MUSHAF_1441" -name '*.qvp' -print -quit)" ]; then
    echo "error: $out/qvp/$DATA_VERSION/$MUSHAF_1441 stays empty" >&2
    exit 1
  fi
}

for platform in "${@:-all}"; do
  case "$platform" in
    android) stage packages/android/example/src/main/assets "$example_pages" ;;
    flutter) stage packages/flutter/qvp_flutter/example/assets "$example_pages" ;;
    react-native)
      for d in packages/react-native/example/android/app/src/main/assets packages/react-native/example/ios/QvpExample; do
        stage "$d" "$example_pages"
      done ;;
    ios)
      # sync-pages.sh works in its own directory, so it takes absolute paths
      abs() { case "$1" in /*) echo "$1" ;; *) echo "$PWD/$1" ;; esac; }
      stage packages/ios/example/data "$(seq -f '%03g' 1 604)" ;;
    web) stage web "$(seq -f '%03g' 1 604)" ;;
    all) "$0" android flutter react-native ios web ;;
    *) echo "unknown platform: $platform" >&2; exit 2 ;;
  esac
done
