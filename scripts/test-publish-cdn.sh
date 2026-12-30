#!/usr/bin/env bash
# Run scripts/publish-cdn.sh for each mushaf against a CDN that only writes down what it is
# asked, and check the keys: a folder and a latest.json for each mushaf, and never
# qvp/latest.json, which names the newest 0.x data release.
set -euo pipefail
repo="$(cd "$(dirname "$0")/.." && pwd)"
tree="$(mktemp -d)"
trap 'rm -rf "$tree"' EXIT
# shellcheck source=scripts/mushafs.sh
. "$repo/scripts/mushafs.sh"

mkdir -p "$tree/scripts" "$tree/bin"
cp "$repo/scripts/publish-cdn.sh" "$repo/scripts/cdn-put.sh" "$repo/scripts/mushafs.sh" "$tree/scripts/"

# the CDN: nothing is published yet, and every upload succeeds
cat > "$tree/bin/curl" <<'SH'
#!/usr/bin/env bash
method=GET url=""
while [ $# -gt 0 ]; do
  case "$1" in
    -X) method="$2"; shift ;;
    -I) method=HEAD ;;
    -o|-w|-H|--user|--aws-sigv4|--retry|--retry-delay|--data-binary) shift ;;
    http*) url="$1" ;;
  esac
  shift
done
echo "$method ${url#*/bucket/}" >> "$CDN_LOG"
case "$method" in
  PUT) printf 200 ;;
  HEAD) printf 404 ;;
  *) exit 22 ;;
esac
SH
# shellcheck disable=SC2016  # the dollars are for the script written
printf '#!/bin/sh\nif [ "$1" = -dc ]; then cat "$2"; else cat; fi\n' > "$tree/bin/brotli"   # the bundle's bytes are of no account here
chmod +x "$tree/bin/curl" "$tree/bin/brotli"

# a package of empty files, with the names publish-cdn.sh asks for
package() {
  mkdir -p "$1/surah-names/qvp" "$1/surah-names/svg" "$1/opening"
  for n in $(seq -w 1 604); do : > "$1/$n.qvp"; : > "$1/$n.words.json"; done
  for n in $(seq -w 1 114); do : > "$1/surah-names/qvp/$n.qvp"; : > "$1/surah-names/svg/$n.svg"; done
  for f in atlas.qva atlas.json ornaments.qvo opening/opening-mushaf-test.qvo surah-names/qvp/all.qvp \
    surah-names/svg/all.svg surah-names/surah-names.woff2 surah-names/surah-names.css surah-names/map.json; do
    : > "$1/$f"
  done
  echo '{}' > "$1/VERSION.json"
}
package "$tree/dist/pages"
package "$tree/dist/$MUSHAF_1405/pages"

export CDN_LOG="$tree/log" R2_ACCOUNT_ID=a R2_ACCESS_KEY_ID=b R2_SECRET_ACCESS_KEY=c R2_BUCKET=bucket
for mushaf in "$MUSHAF_1441" "$MUSHAF_1405"; do
  PATH="$tree/bin:$PATH" bash "$tree/scripts/publish-cdn.sh" data-v9.9.9 --mushaf "$mushaf" >"$tree/out" 2>&1 || {
    cat "$tree/out" >&2; exit 1; }
  for key in "qvp/v9.9.9/$mushaf/manifest.json" "qvp/v9.9.9/$mushaf/001.qvp" "qvp/v9.9.9/$mushaf/ornaments.qvo" \
    "qvp/v9.9.9/$mushaf/opening/opening-mushaf-test.qvo" "qvp/$mushaf/latest.json"; do
    grep -qxF "PUT $key" "$CDN_LOG" || { echo "FAIL: $mushaf did not write $key" >&2; exit 1; }
  done
done
if grep -qE ' qvp/latest\.json$' "$CDN_LOG"; then
  echo "FAIL: publish-cdn.sh touched qvp/latest.json" >&2
  exit 1
fi
echo "ok   publish-cdn.sh: a folder and a latest.json for each mushaf, qvp/latest.json untouched"
