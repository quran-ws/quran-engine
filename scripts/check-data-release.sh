#!/usr/bin/env bash
# The full-total run before a data release: identity, letters and letters_engine over all 604
# pages, for both mushafs. The tests of a pull request read 8 pages only.
#
# Usage: scripts/check-data-release.sh [--spurs] <1441 data dir> <1405 data dir>
#
# Inputs: each data dir holds pages/, index/ and pages-letters/, as
# `QVP_SYNC=letters scripts/sync-test-data.sh` leaves them. The tests are those of the committed
# HEAD. --spurs also searches the letter outlines for spurs (about an hour, needs numpy and
# scipy): use it when the SVG outlines changed.
# Output: a log per step in target/data-release/; exit 0 when every step passes. The spur list
# does not fail the run: read it.
# Memory: capped at 6 GB where systemd-run is there.
set -euo pipefail

if [ -z "${QVP_CAPPED:-}" ] && command -v systemd-run >/dev/null; then
  exec systemd-run --user --scope -q -p MemoryMax=6G env QVP_CAPPED=1 bash "$0" "$@"
fi

spurs=""
if [ "${1:-}" = --spurs ]; then spurs=1; shift; fi
[ $# -eq 2 ] || { echo "usage: $0 [--spurs] <1441 data dir> <1405 data dir>" >&2; exit 2; }
d1441="$(cd "$1" && pwd)"
d1405="$(cd "$2" && pwd)"
for d in "$d1441" "$d1405"; do
  for f in pages/001.svg index/by-page/001.json pages-letters/001.svg; do
    [ -f "$d/$f" ] || { echo "error: $d/$f is missing" >&2; exit 1; }
  done
done

cd "$(dirname "$0")/.."
root="$PWD"
git diff --quiet HEAD -- || { echo "error: commit your changes first; the run tests HEAD" >&2; exit 1; }
logs="$root/target/data-release"
mkdir -p "$logs"
tmp="$(mktemp -d)"
trap 'git -C "$root" worktree remove --force "$tmp/repo" 2>/dev/null || true; rm -rf "$tmp"' EXIT
git worktree add -q --detach "$tmp/repo" HEAD
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/target}"

failed=""
for mushaf in 1441 1405; do
  data="$d1441"; [ "$mushaf" = 1405 ] && data="$d1405"
  ln -sfn "$data/pages" "$tmp/repo/pages"
  ln -sfn "$data/index" "$tmp/repo/index"
  for gate in identity letters letters_engine; do
    log="$logs/$gate-$mushaf.log"
    if (cd "$tmp/repo" && QVP_TEST_ALL=1 QVP_REQUIRE_DATA=1 QVP_REQUIRE_LETTERS=1 QVP_LETTERS_DIR="$data/pages-letters" \
      cargo test -q --release -p qvp-convert --test "$gate" -- --nocapture) >"$log" 2>&1; then
      echo "passed  $gate $mushaf"
    else
      echo "FAILED  $gate $mushaf: $log"
      failed=1
    fi
  done
  if [ -n "$spurs" ]; then
    python3 scripts/find-spurs.py "$data/pages" "$data/pages-letters" >"$logs/spurs-$mushaf.tsv"
  fi
done
[ -z "$failed" ]
