#!/usr/bin/env bash
# Find before a tag what release.yml's pub.dev step would refuse: a dry run of the Flutter
# package, staged as that step stages it, from a clean clone of HEAD. Any warning fails.
# pub reads .gitignore files with its own matcher, so only pub can say what it takes as
# ignored. Needs flutter and pub.dev. Publishes nothing.
set -euo pipefail
cd "$(dirname "$0")/.."
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
git clone --quiet . "$tmp/repo"
cd "$tmp/repo"
scripts/stage-flutter-apple.sh
git -c user.name=check -c user.email=check@localhost commit -qam "stage the Flutter package"
cd packages/flutter/qvp_flutter
flutter pub publish --dry-run
