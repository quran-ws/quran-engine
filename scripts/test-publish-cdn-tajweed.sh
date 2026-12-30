#!/usr/bin/env bash
# Run scripts/publish-cdn-tajweed.sh on a release that the test writes, against an npm and a CDN
# that are files here: every mushaf's draws are uploaded beside the files of the version
# folder, and a release that lacks a mushaf or a scheme is refused before any upload.
set -euo pipefail
repo="$(cd "$(dirname "$0")/.." && pwd)"
tree="$(mktemp -d)"
trap 'rm -rf "$tree"' EXIT
# shellcheck source=scripts/mushafs.sh
. "$repo/scripts/mushafs.sh"

mkdir -p "$tree/scripts" "$tree/bin"
cp "$repo/scripts/publish-cdn-tajweed.sh" "$repo/scripts/sync-tajweed.sh" "$repo/scripts/cdn-put.sh" \
  "$repo/scripts/mushafs.sh" "$tree/scripts/"

# npm serves $NPM; the CDN has nothing yet, and every upload succeeds
cat > "$tree/bin/curl" <<'SH'
#!/usr/bin/env bash
method=GET url="" out=""
while [ $# -gt 0 ]; do
  case "$1" in
    -X) method="$2"; shift ;;
    -I) method=HEAD ;;
    -o|--output) out="$2"; shift ;;
    -w|-H|--user|--aws-sigv4|--retry|--retry-delay|--data-binary) shift ;;
    http*) url="$1" ;;
  esac
  shift
done
case "$url" in
  https://registry.npmjs.org/*) cat "$NPM/meta.json"; exit ;;
  https://npm.test/*) cp "$NPM/schemes.tgz" "$out"; exit ;;
esac
echo "$method ${url#*/bucket/}" >> "$CDN_LOG"
case "$method" in
  PUT) printf 200 ;;
  HEAD) printf 404 ;;
  *) exit 22 ;;
esac
SH
chmod +x "$tree/bin/curl"

# release <version> <mushaf>...: the schemes a and b, at the top and for each mushaf named
release() {
  rm -rf "$tree/npm" "$tree/dist" && mkdir -p "$tree/npm/package/draws"
  python3 - "$tree/npm" "$MUSHAF_1441" "$@" <<'PY'
import base64, hashlib, json, pathlib, struct, subprocess, sys
npm, default, version, mushafs = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3], sys.argv[4:]
draws = npm / 'package' / 'draws'
def qtd(path, scheme, mushaf):
    header = json.dumps({'scheme': scheme, 'edition': {'id': mushaf}}).encode()
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(b'QTD1' + struct.pack('<III', 1, 0, len(header)) + header)
for scheme in ('a', 'b'):
    qtd(draws / f'{scheme}.qtd', scheme, default)
    for mushaf in mushafs:
        qtd(draws / mushaf / f'{scheme}.qtd', scheme, mushaf)
subprocess.run(['tar', '-czf', str(npm / 'schemes.tgz'), '-C', str(npm), 'package'], check=True)
digest = base64.b64encode(hashlib.sha512((npm / 'schemes.tgz').read_bytes()).digest()).decode()
(npm / 'meta.json').write_text(json.dumps(
    {'version': version, 'dist': {'tarball': 'https://npm.test/schemes.tgz', 'integrity': 'sha512-' + digest}}))
PY
}

export CDN_LOG="$tree/log" NPM="$tree/npm" R2_ACCOUNT_ID=a R2_ACCESS_KEY_ID=b R2_SECRET_ACCESS_KEY=c R2_BUCKET=bucket
publish() { : > "$CDN_LOG"; PATH="$tree/bin:$PATH" bash "$tree/scripts/publish-cdn-tajweed.sh" "$1" >"$tree/out" 2>&1; }

release 9.9.9 "$MUSHAF_1441" "$MUSHAF_1405"
publish 9.9.9 || { cat "$tree/out" >&2; exit 1; }
for key in a.qtd b.qtd "$MUSHAF_1441/a.qtd" "$MUSHAF_1405/a.qtd" "$MUSHAF_1405/b.qtd" manifest.json; do
  grep -qxF "PUT tajweed/v9.9.9/$key" "$CDN_LOG" || { echo "FAIL: did not write $key" >&2; exit 1; }
done

refused() {
  if publish 9.9.9; then echo "FAIL: published a release $1" >&2; exit 1; fi
  if grep -q '^PUT' "$CDN_LOG"; then echo "FAIL: uploaded from a release $1" >&2; exit 1; fi
}
release 9.9.9 "$MUSHAF_1441"
refused "without $MUSHAF_1405"
release 9.9.9 "$MUSHAF_1441" "$MUSHAF_1405"
rm "$tree/npm/package/draws/$MUSHAF_1405/b.qtd"
tar -czf "$tree/npm/schemes.tgz" -C "$tree/npm" package
python3 - "$tree/npm" <<'PY'
import base64, hashlib, json, pathlib, sys
npm = pathlib.Path(sys.argv[1])
meta = json.loads((npm / 'meta.json').read_text())
meta['dist']['integrity'] = 'sha512-' + base64.b64encode(hashlib.sha512((npm / 'schemes.tgz').read_bytes()).digest()).decode()
(npm / 'meta.json').write_text(json.dumps(meta))
PY
refused "that lacks a scheme of $MUSHAF_1405"
release 0.5.0
publish 0.5.0 || { cat "$tree/out" >&2; exit 1; }
grep -qxF "PUT tajweed/v0.5.0/a.qtd" "$CDN_LOG" || { echo "FAIL: 0.5.0 has no folders and was not written" >&2; exit 1; }
echo "ok   publish-cdn-tajweed.sh: every mushaf's draws uploaded; a release that lacks one is refused"
