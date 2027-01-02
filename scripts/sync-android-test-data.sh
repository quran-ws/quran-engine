#!/usr/bin/env bash
# Fetch the pages and the scenario files the Android instrumentation tests read. Page data is
# not part of the SDK. Input: QVP_PAGES, dist/pages or the data release named by QVP_DATA_TAG.
# Output: packages/android/qvp/src/androidTest/assets/{NNN.qvp, passage.json, zoom.json, hit.json, ink-band.json,
# dress.json, qvo2-dress.hex, letters.json, signs.json, qvp1-letters*.hex, qvl1-letters*.hex}. The letter files are synthetic pages and
# letter layers from conformance/, not page data. The ornament files (page-frames.qvo and the
# other small files of hafs-kfgqpc-1441) come from the same release.
set -euo pipefail
cd "$(dirname "$0")/.."

tag="${QVP_DATA_TAG:-data-v1.2.0}"
destination="packages/android/qvp/src/androidTest/assets"
mkdir -p "$destination"

# 001, 042 and 604 carry the page tests. The rest are what conformance/scenarios/passage.json loads,
# read from the file so a new scenario on a new page is picked up here.
# Not mapfile: the bash 3.2 that macOS ships has no mapfile. The list goes through a variable
# because bash 3.2 rejects a here-document inside a process substitution.
page_list="$(python3 - <<'PY'
import json
pages = {1, 42, 604}
for case in json.load(open("conformance/scenarios/passage.json"))["cases"]:
    pages.update(case["pages"])
for p in sorted(pages):
    print(f"{p:03d}")
PY
)"
pages=()
while IFS= read -r page; do
  pages+=("$page")
done <<< "$page_list"

have_all() {
  for p in "${pages[@]}"; do [ -f "$1/$p.qvp" ] || return 1; done
}

# The tajweed tests colour 042 with its letter layer, which must come from the same build as
# the page: it is taken from wherever 042.qvp is, and left out when that has none.
rm -f "$destination/042.qvl"
if [ -n "${QVP_PAGES:-}" ] && have_all "$QVP_PAGES"; then
  for p in "${pages[@]}"; do cp "$QVP_PAGES/$p.qvp" "$destination/"; done
  if [ -f "$QVP_PAGES/042.qvl" ]; then cp "$QVP_PAGES/042.qvl" "$destination/"; fi
elif have_all dist/pages; then
  for p in "${pages[@]}"; do cp "dist/pages/$p.qvp" "$destination/"; done
  if [ -f dist/pages/042.qvl ]; then cp dist/pages/042.qvl "$destination/"; fi
else
  archive="$(mktemp -t qvp-pages.XXXXXX)"
  trap 'rm -f "$archive"' EXIT
  . scripts/mushafs.sh
  packed="quran-engine-pages-$(pages_name "$tag")"
  curl --fail --location --retry 3 \
    "https://github.com/quran-ws/quran-engine/releases/download/$tag/$packed.tar.gz" \
    --output "$archive"
  for p in "${pages[@]}"; do
    tar -xOf "$archive" "$packed/$p.qvp" > "$destination/$p.qvp"
  done
  tar -xOf "$archive" "$packed/042.qvl" > "$destination/042.qvl" 2>/dev/null || rm -f "$destination/042.qvl"
fi
# one tajweed scheme (scripts/sync-tajweed.sh); the tests that need it skip without it
rm -f "$destination"/*.qtd
if [ -f dist/tajweed/dar-al-maarifa.qtd ]; then cp dist/tajweed/dar-al-maarifa.qtd "$destination/"; fi
# The view tests wear the frames of the 1441 mushaf: its small files, from dist/ornaments when
# that holds this tag, else from the release. Releases before data-v1.1.0 have none.
rm -f "$destination"/*.qvo
case "$tag" in
  data-v0.*|data-v1.0.*) ;;
  *)
    ornaments=dist/ornaments
    if [ "$(cat $ornaments/.tag 2>/dev/null)" != "$tag" ]; then
      small=quran-engine-ornaments.tar.gz
      url="https://github.com/quran-ws/quran-engine/releases/download/$tag"
      mkdir -p dist
      curl --fail --location --retry 3 "$url/$small" --output "dist/$small"
      curl --fail --location --retry 3 "$url/$small.sha256" --output "dist/$small.sha256"
      (cd dist && shasum -a 256 -c "$small.sha256" >/dev/null)
      rm -rf $ornaments && mkdir -p $ornaments
      tar -xzf "dist/$small" -C $ornaments --strip-components=1
      echo "$tag" > $ornaments/.tag
    fi
    for f in page-frames ayah-markers surah-headers labels opening-frames; do
      cp "$ornaments/hafs-kfgqpc-1441/$f.qvo" "$destination/"
    done ;;
esac
cp conformance/scenarios/passage.json "$destination/passage.json"
cp conformance/scenarios/zoom.json "$destination/zoom.json"
cp conformance/scenarios/hit.json "$destination/hit.json"
cp conformance/scenarios/ink-band.json "$destination/ink-band.json"
cp conformance/scenarios/dress.json "$destination/dress.json"
rm -f "$destination"/qvo*-dress.hex
cp conformance/qvo2-dress.hex "$destination/"
cp conformance/scenarios/letters.json "$destination/letters.json"
cp conformance/scenarios/signs.json "$destination/signs.json"
cp conformance/qvp1-letters*.hex conformance/qvl1-letters*.hex "$destination/"

python3 - "$destination" "$tag" <<'PY'
import hashlib
import pathlib
import sys

root = pathlib.Path(sys.argv[1])
v05 = {
    "001.qvp": "2792ceab5f3cfaa0d86d09a8ca11c80e49b2692de384705b57225c9e3899940a",
    "002.qvp": "2d6b34293a3884739001de8d89b9ae2a89779095992d1ba5cc2031687d142e08",
    "003.qvp": "c3a9db527d962203b993097ac307ae123d2af524edf2af7a16b6771139eafca5",
    "042.qvp": "0fc141ceb6b3f555a2590332bfe153a17ec185a76f81be05cdfc0b0d4bccadb2",
    "048.qvp": "a70705c9dd50df427dbe5c194b85d9d62f0da5a6c1e75b69226c81caaa1db6c2",
    "272.qvp": "52eb2585f4f888c7b0d91ceb97bdb98602d588bf60e260320e47dfaf63ad0860",
    "598.qvp": "e381d05d13f3e374f4148d8c5a5b6a610e3b9f2576e9cb255191a2af0cfe7fdf",
    "604.qvp": "3c4cab0889bd6a850a403b1e41a58f0e2546f0da41376880f6a35229cd053ec3",
}
v08 = {
    "001.qvp": "2792ceab5f3cfaa0d86d09a8ca11c80e49b2692de384705b57225c9e3899940a",
    "002.qvp": "6da1553c73b27e59c4889078e96e24d5c190ff9821ca28cb897ae7f0a1f9e242",
    "003.qvp": "e5be1a17b663be1ad6f3a052b1d4b5926b8566bbebef68656433c0eab5e73a7a",
    "042.qvp": "0d83138ce6e92119da1b3e2ba4f8edc98c2bae91541d0dc7dd9a6d1a204c238e",
    "048.qvp": "7b94e3822ebb2bdfb9be4cb4bde8663e7a9ab40ee0ccbb29b1652a8cf5ca3a83",
    "272.qvp": "4bfa53d34e212be03e907ff9a14c179ed77737ed44c4105e9084b9a49af40e48",
    "598.qvp": "3193acea2c32f99362d120110c6526ed07d5c9d59ef3f4b7d9a645e9757249a1",
    "604.qvp": "3c4cab0889bd6a850a403b1e41a58f0e2546f0da41376880f6a35229cd053ec3",
}
v10 = {
    "001.qvp": "e5770da076375645f4aa0e0a56755734de360eec53a48eb3d363cee1dbee0137",
    "002.qvp": "14277c870857ae70c27bdc68fe2fbd118898c3036dcc1db2f418057e705b9c6a",
    "003.qvp": "4fef6988250a740ff3c76830d85e89fbaa2e77bb60726d23ae334c09f38554f9",
    "042.qvp": "2aa6a01a9a3177a7609237d37906a43bc516d1ab4accedd906726f6432bd0aaf",
    "048.qvp": "c43bbea5e57d34bd8f5fc1ed728492939fb5ca363ee184250410f17174503313",
    "272.qvp": "d334070db4bc2d16c1890047094d71e624e8e1f0065bebbd9f0ae46853eb9c52",
    "598.qvp": "ff7c9cfe4070770e6672fd6ac033bec6611de9aaa9c23bad15aec0e69f44a55e",
    "604.qvp": "a5a76c455175154696e6d5d1c716bfde5d3d7655ec2dde179640baa1fab65ebc",
}
v12 = {
    "001.qvp": "4ce11fe8889b0ab6b1fa9f8d426adcfbc999668d2e702abab882e808837634d9",
    "002.qvp": "a1dbca97ba286ca76d85f2770876af7e4221e5cab9f5cc3fd51bb422be22af68",
    "003.qvp": "3bb8b6a586b82a0e69d45ea54ee609b0ed718691fe82654aeadf1c0fd813a6b6",
    "042.qvp": "42c6f52039131f72afee52a9cee8e84fcdfdbe7e46111dbcfdf4cbfcc6842584",
    "048.qvp": "05148b12c0ee76153af079e1132152878bcf65fd48d71538799c88d2c83bd505",
    "272.qvp": "49654df1e9c5826583f5f09b598e0f6e4cea541db4dedda70499af168e2ddbd2",
    "598.qvp": "c99a04d041acb4711a00f10b8a3580e05badf9124ac0bf33977725942dc69c1a",
    "604.qvp": "1a8a03b541a81a86d49e274a4e8695f3aadc808976a3ac17e877c4e7746adba0",
}
# v05 has the digests of data-v0.4.0 and data-v0.5.0, whose pages are byte-identical.
# 001 and 042 are byte-identical in the two releases before them.
# Nobody checked the other pages there.
# v08 has the digests of data-v0.8.0 and data-v0.9.0, whose pages are byte-identical.
# v10 has the digests of data-v1.0.0 and data-v1.1.0, whose pages are byte-identical.
# v12 has the digests of data-v1.2.0.
# A page the table does not list is copied unchecked.
expected, checked = {
    "data-v1.2.0": (v12, set(v12)),
    "data-v1.1.0": (v10, set(v10)),
    "data-v1.0.0": (v10, set(v10)),
    "data-v0.9.0": (v08, set(v08)),
    "data-v0.8.0": (v08, set(v08)),
    "data-v0.5.0": (v05, set(v05)),
    "data-v0.4.0": (v05, set(v05)),
    "data-v0.3.0": (v05, {"001.qvp", "042.qvp"}),
    "data-v0.2.0": (v05, {"001.qvp", "042.qvp"}),
}.get(sys.argv[2], ({}, set()))
for name in sorted(checked):
    if not (root / name).exists():
        continue
    actual = hashlib.sha256((root / name).read_bytes()).hexdigest()
    if actual != expected[name]:
        raise SystemExit(f"{name} checksum mismatch: {actual}")
PY
echo "Android test data ready: $destination/{$(IFS=,; echo "${pages[*]}")}.qvp, passage.json, zoom.json, hit.json, ink-band.json, dress.json, qvo2-dress.hex, letters.json, signs.json and the letter fixtures, and 042.qvl and dar-al-maarifa.qtd when there"
