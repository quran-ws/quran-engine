#!/usr/bin/env bash
# The engine's zoom step tables, one a mushaf. Run after the last change to any page data:
#   scripts/zoom-tables.sh <1441 pages dir> <1405 pages dir>           write the tables
#   scripts/zoom-tables.sh <1441 pages dir> <1405 pages dir> --check   fail if one is stale
# A table answers only for the pages it was searched on, so a stale row costs a search at
# run time and never gives a wrong step.
set -euo pipefail
[ $# -ge 2 ] || { echo "usage: $0 <1441 pages> <1405 pages> [--check]" >&2; exit 2; }
cd "$(dirname "$0")/.."
cargo run -q -p qvp-convert --release -- zoom-levels "$1" crates/qvp-core/src/zoom_table.rs "${@:3}"
cargo run -q -p qvp-convert --release -- zoom-levels "$2" crates/qvp-core/src/zoom_table_1405.rs "${@:3}"
