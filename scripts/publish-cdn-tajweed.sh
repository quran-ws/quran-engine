#!/usr/bin/env bash
# Publish one version of the tajweed schemes to cdn.quran.ws/tajweed/, as
# publish-cdn.sh publishes the page data to cdn.quran.ws/qvp/.
#
# The schemes are built in quran-ws/quran-tajweed and released as the npm package
# @quran.ws/tajweed-schemes; each release carries draws/<scheme>.qtd (docs/FORMAT.md, QTD1).
# This script takes one release from npm, checks its integrity (scripts/sync-tajweed.sh), and
# puts its schemes under a folder named after the package version:
#
#   cdn.quran.ws/tajweed/v0.3.0/manifest.json
#   cdn.quran.ws/tajweed/v0.3.0/dar-al-maarifa.qtd
#   cdn.quran.ws/tajweed/latest.json
#
# From 0.6.0 a release holds the draws of each mushaf in a folder of its own, and every folder
# is published under its name, such as tajweed/v0.6.0/hafs-kfgqpc-1405/dar-al-maarifa.qtd. The
# files directly in the version folder stay where they were: they are those of hafs-kfgqpc-1441.
# The publisher stops when a mushaf of scripts/mushafs.sh has no folder, or a scheme is missing.
#
# A version folder is written once and served forever (scripts/cdn-put.sh). A scheme is a few
# hundred KiB and an app takes one, so there is no bundle.
#
#   scripts/publish-cdn-tajweed.sh 0.3.0               # publish that release
#   scripts/publish-cdn-tajweed.sh latest              # the newest release on npm
#   scripts/publish-cdn-tajweed.sh 0.3.0 --stage-only  # write the manifest, upload nothing
#
# Needs: curl (>= 7.75), jq, openssl, python3, sha256sum/shasum. Credentials: scripts/cdn-put.sh.
set -euo pipefail
shopt -s nullglob
cd "$(dirname "$0")/.."

WANT="${1:?usage: publish-cdn-tajweed.sh <version|latest> [--stage-only]}"; shift
STAGE_ONLY=0
for arg in "$@"; do
  case "$arg" in
    --stage-only) STAGE_ONLY=1 ;;
    *) echo "unknown option: $arg" >&2; exit 2 ;;
  esac
done
source scripts/cdn-put.sh
# shellcheck source=scripts/mushafs.sh
source scripts/mushafs.sh

# 1. The release, from npm, with its integrity checked.
QVP_TAJWEED_VERSION="${WANT#v}" scripts/sync-tajweed.sh
SRC=dist/tajweed
VERSION="v$(cat "$SRC/.version")"
FAMILY=tajweed
PREFIX="$FAMILY/$VERSION"
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
files=("$SRC"/*.qtd)
[ ${#files[@]} -gt 0 ] || { echo "error: no schemes in $SRC" >&2; exit 1; }
editions=("$SRC"/*/*.qtd)
required="$TAJWEED_EDITIONS"
case "$VERSION" in v0.[0-5].*) required="" ;; esac   # releases before the folders
if [ "$VERSION" = vlocal ] && [ "$STAGE_ONLY" = 0 ]; then
  echo "error: a local build is staged with --stage-only, never uploaded" >&2; exit 1
fi

# 2. A manifest: each file's size and digest, and from its header the scheme's id, its
#    names and its riwayah, so an app can offer a choice before it fetches a file.
python3 - "$VERSION" "https://$CDN_HOST/$PREFIX/" "$SRC" "$required" "$MUSHAF_1441" > "$STAGE/manifest.json" <<'PY'
import hashlib, json, pathlib, struct, sys
version, base, src, required, default = sys.argv[1:6]
src, required = pathlib.Path(src), required.split()

def read(p):
    b = p.read_bytes()
    if b[:4] != b'QTD1':
        raise SystemExit(f'error: {p}: not a QTD1 file')
    n = struct.unpack_from('<I', b, 12)[0]
    h = json.loads(b[16:16 + n].decode('utf-8'))
    name = p.relative_to(src).as_posix()
    return h, {'name': name, 'bytes': len(b), 'sha256': hashlib.sha256(b).hexdigest(),
               'scheme': h['scheme'], 'title': h.get('name', {}), 'shortName': h.get('shortName'),
               'riwayah': h.get('riwayah'), 'classes': len(h.get('classes', []))}

files = [read(p)[1] for p in sorted(src.glob('*.qtd'))]
schemes = {f['name'] for f in files}
editions = {}
for mushaf in sorted({p.parent.name for p in src.glob('*/*.qtd')} | set(required)):
    found = [read(p) for p in sorted((src / mushaf).glob('*.qtd'))]
    missing = schemes - {p.name for p in (src / mushaf).glob('*.qtd')}
    if missing:
        raise SystemExit(f'error: {mushaf} has no draws for: {", ".join(sorted(missing))}')
    for h, f in found:
        if (h.get('edition') or {}).get('id') != mushaf:
            raise SystemExit(f"error: {f['name']}: its header names {(h.get('edition') or {}).get('id')}")
    editions[mushaf] = [f for _, f in found]
if default in editions:
    # the files without a folder are the ones of the default mushaf, byte for byte
    same = {f['name'].split('/')[1]: f['sha256'] for f in editions[default]}
    for f in files:
        if same.get(f['name']) != f['sha256']:
            raise SystemExit(f"error: {f['name']} is not the file of {default}")
print(json.dumps({
    'version': version, 'base': base, 'encoding': 'identity',
    'release': {'package': '@quran.ws/tajweed-schemes', 'version': version[1:],
                'source': 'quran-ws/quran-tajweed', 'format': 'QTD1 (docs/FORMAT.md of quran-ws/quran-engine)'},
    'files': files, 'editions': editions}, ensure_ascii=False, indent=2))
PY
echo "== $PREFIX: ${#files[@]} schemes, ${#editions[@]} files of the mushafs + manifest, $(du -sh "$SRC" | cut -f1) raw"
if [ "$STAGE_ONLY" = 1 ]; then
  cat "$STAGE/manifest.json"
  exit 0
fi

# 3. Upload: the schemes, then the manifest, then the pointer.
cdn_init
cdn_guard "$PREFIX" || exit 1
for f in "${files[@]}" "${editions[@]}"; do cdn_put "$PREFIX/${f#"$SRC"/}" "$f"; done
cdn_put "$PREFIX/manifest.json" "$STAGE/manifest.json" "public, max-age=300"
cdn_latest "$FAMILY" "$VERSION"
echo "== published https://$CDN_HOST/$PREFIX/manifest.json"
