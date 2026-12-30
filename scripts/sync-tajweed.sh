#!/usr/bin/env bash
# Fetch the tajweed schemes into dist/tajweed/: one file a printed mushaf's colour scheme,
# <scheme>.qtd (docs/API.md "Tajweed"), from the npm package @quran.ws/tajweed-schemes.
#
# The package is built from quran-ws/quran-tajweed. Each release carries the fixes of its
# rules and schemes, so a build takes the latest release unless it names one. The files
# hold no Quranic text, only the offsets of the letters each class colours.
#
# Environment:
#   QVP_TAJWEED_VERSION  a version or dist-tag of @quran.ws/tajweed-schemes (default latest)
#   QVP_TAJWEED_FROM     a directory of .qtd files to copy instead, such as
#                        quran-tajweed/packages/schemes/draws after `pnpm build` there
# Output: dist/tajweed/*.qtd, from 0.6.0 dist/tajweed/<mushaf>/*.qtd too, and
# dist/tajweed/.version; a line saying fetched, kept or copied.
set -euo pipefail
cd "$(dirname "$0")/.."

out=dist/tajweed
if [ -n "${QVP_TAJWEED_FROM:-}" ]; then
  rm -rf "$out" && mkdir -p "$out"
  cp "$QVP_TAJWEED_FROM"/*.qtd "$out"/
  for f in "$QVP_TAJWEED_FROM"/*/*.qtd; do
    [ -f "$f" ] || continue
    dir="$out/$(basename "$(dirname "$f")")"
    mkdir -p "$dir" && cp "$f" "$dir"/
  done
  echo "local" > "$out/.version"
  echo "copied   $out ($(find "$out" -maxdepth 1 -name '*.qtd' | wc -l | tr -d ' ') schemes from $QVP_TAJWEED_FROM)"
  exit 0
fi

want="${QVP_TAJWEED_VERSION:-latest}"
meta="$(curl --fail --location --retry 3 --silent --show-error "https://registry.npmjs.org/@quran.ws%2ftajweed-schemes/$want")"
read -r version tarball integrity < <(python3 -c '
import json, sys
d = json.load(sys.stdin)
print(d["version"], d["dist"]["tarball"], d["dist"]["integrity"])' <<<"$meta")

if [ "$(cat "$out/.version" 2>/dev/null)" = "$version" ] && ls "$out"/*.qtd >/dev/null 2>&1; then
  echo "kept     $out (@quran.ws/tajweed-schemes $version)"
  exit 0
fi

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
curl --fail --location --retry 3 --silent --show-error "$tarball" --output "$tmp/schemes.tgz"
# npm's integrity: sha512 of the tarball, base64
got="sha512-$(openssl dgst -sha512 -binary "$tmp/schemes.tgz" | openssl base64 -A)"
[ "$got" = "$integrity" ] || { echo "error: @quran.ws/tajweed-schemes $version: integrity mismatch" >&2; exit 1; }
tar -xzf "$tmp/schemes.tgz" -C "$tmp" package/draws 2>/dev/null || true
ls "$tmp"/package/draws/*.qtd >/dev/null 2>&1 || { echo "error: @quran.ws/tajweed-schemes $version has no draws/" >&2; exit 1; }
rm -rf "$out" && mkdir -p "$out"
cp -R "$tmp"/package/draws/. "$out"/
echo "$version" > "$out/.version"
echo "fetched  $out (@quran.ws/tajweed-schemes $version, integrity verified, $(find "$out" -maxdepth 1 -name '*.qtd' | wc -l | tr -d ' ') schemes)"
