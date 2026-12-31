#!/usr/bin/env bash
# One file to hand an iOS developer: the SDK, the prebuilt engine, the complete mushaf and the
# demo app. They need Xcode and nothing else — no Rust, no page-data pipeline, no repo access.
#
# Layout inside the zip (example and QvpKit stay siblings, as the demo project expects):
#   README.md  QvpKit/  example/(+pages)  docs/{reference/,guides/ios.md,qvp.h}
#
# Needs: scripts/build-engine-ios.sh run first (for QvpEngine.xcframework).
# Page data is fetched by example/sync-pages.sh — which needs `gh auth login` while the release is private.
# Output: dist/qvp-ios-demo.zip
set -euo pipefail
cd "$(dirname "$0")/.."

[ -d packages/ios/QvpKit/QvpEngine.xcframework ] || { echo "error: no QvpEngine.xcframework — run scripts/build-engine-ios.sh" >&2; exit 1; }
packages/ios/example/sync-pages.sh
(cd packages/ios/example && xcodegen generate >/dev/null)   # Demo.xcodeproj is generated, not committed

STAGE=$(mktemp -d)/qvp-ios-demo
trap 'rm -rf "$(dirname "$STAGE")"' EXIT
mkdir -p "$STAGE/docs/guides"

rsync -a --exclude 'build/' --exclude '.build/' --exclude '.swiftpm/' --exclude 'xcuserdata/' \
      --exclude '.DS_Store' packages/ios/QvpKit "$STAGE/"
rsync -a --exclude 'build/' --exclude 'xcuserdata/' --exclude '.DS_Store' packages/ios/example "$STAGE/"
cp scripts/package-ios-demo.README.md "$STAGE/README.md"
cp -R docs/reference "$STAGE/docs/reference"
cp crates/qvp-ffi/include/qvp.h "$STAGE/docs/qvp.h"
cp docs/guides/ios.md "$STAGE/docs/guides/ios.md"

[ -f "$STAGE/example/pages/atlas.qva" ] || { echo "error: no page data staged — example/sync-pages.sh did not run" >&2; exit 1; }
[ -d "$STAGE/QvpKit/QvpEngine.xcframework" ] || { echo "error: the engine did not make it into the bundle" >&2; exit 1; }

OUT=$PWD/dist/qvp-ios-demo.zip
mkdir -p dist; rm -f "$OUT"
python3 scripts/pack.py zip "$OUT" "$(dirname "$STAGE")" qvp-ios-demo
python3 scripts/pack.py check "$OUT"
echo "packaged: dist/qvp-ios-demo.zip ($(du -h "$OUT" | cut -f1)) — $(find "$STAGE/example/pages" -name '*.qvp' | wc -l | tr -d ' ') pages, engine + SDK + docs"
