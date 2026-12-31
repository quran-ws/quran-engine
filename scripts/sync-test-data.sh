#!/usr/bin/env bash
# Fetch the test data that the gates need, into the gitignored paths the tests read.
#
#   dist/pages/   the built page data (NNN.qvp, atlas.qva) from the data
#                 release on GitHub; needed by the ABI test and every wrapper test.
#                 Each directory records its tag, and a tag that does not match is refetched.
#                 A locally built dist/pages records no tag, so set QVP_KEEP_PAGES=1 to keep it.
#   pages/ index/ the words archive of the quran-svg-elements release (scripts/mushafs.sh states its name);
#                 needed by the identity gate.
#   pages-letters/ the letters archive of the same release: NNN.svg, index/ and
#                 schema/FORMAT.md. It unpacks to 614 MB. Only QVP_SYNC=letters fetches it.
#
# Environment:
#   QVP_DATA_TAG   data release tag (default data-v1.1.0)
#   QVP_ORNAMENTS_TAG  data release that dist/pages/ornaments.qvo comes from (default
#                  data-v1.1.0). An ornament set does
#                  not depend on the page files, so its release can be newer than theirs.
#                  dist/ornaments/, the small ornament files, comes from the same release.
#   QVP_ASSETS_COMMIT  commit of quran-ws/quran-assets to build the ornament set from, in place
#                  of the released one. It needs cargo. For ornaments that no release has yet.
#   QVP_SVG_TAG    quran-svg-elements release tag (default v5.0.0)
#   QVP_KEEP_PAGES keep dist/pages as it is, whatever built it
#   QVP_SYNC       what to fetch: `all` (default), `pages` or `letters`. `pages` fetches the
#                  data release and leaves pages/ and index/ alone. A job that reads dist/pages
#                  only, such as a wrapper build, has no use for the 440 MB the SVG bundle
#                  unpacks to. `letters` does what `all` does and then fetches pages-letters/.
#                  A tag before v2.0.0 has no letters archive.
# Output: the directories above; a line per artifact saying fetched, kept or skipped.
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/mushafs.sh
. scripts/mushafs.sh

sync="${QVP_SYNC:-all}"
case "$sync" in
  all|pages|letters) ;;
  *) echo "error: QVP_SYNC must be all, pages or letters, not '$sync'" >&2; exit 2 ;;
esac

svg_tag="${QVP_SVG_TAG:-v5.0.0}"
# Stop before a download when the letters archive cannot exist.
if [ "$sync" = letters ]; then
  case "$svg_tag" in
    v0|v0.*|v1|v1.*) echo "error: $svg_tag has no letters archive" >&2; exit 1 ;;
  esac
fi

tag="${QVP_DATA_TAG:-data-v1.1.0}"
asset="quran-engine-pages-$(pages_name "$tag").tar.gz"
base="https://github.com/quran-ws/quran-engine/releases/download/$tag"

if [ -n "${QVP_KEEP_PAGES:-}" ] && [ -f dist/pages/atlas.qva ]; then
  echo "skipped  dist/pages (QVP_KEEP_PAGES is set)"
elif [ -f dist/pages/atlas.qva ] && [ "$(find dist/pages -maxdepth 1 -name '*.qvp' 2>/dev/null | wc -l)" -ge 604 ] \
   && [ "$(cat dist/pages/.tag 2>/dev/null)" = "$tag" ]; then
  echo "kept     dist/pages ($tag, 604 pages present)"
else
  mkdir -p dist
  curl --fail --location --retry 3 --silent --show-error "$base/$asset" --output "dist/$asset"
  curl --fail --location --retry 3 --silent --show-error "$base/$asset.sha256" --output "dist/$asset.sha256"
  (cd dist && shasum -a 256 -c "$asset.sha256" >/dev/null)
  rm -rf dist/pages && mkdir -p dist/pages
  tar -xzf "dist/$asset" -C dist/pages --strip-components=1
  echo "$tag" > dist/pages/.tag
  echo "fetched  dist/pages ($tag, checksum verified)"
fi

# The ornament set, from its own source. It replaces the copy in the data tarball.
orn_tag="${QVP_ORNAMENTS_TAG:-data-v1.1.0}"
assets_commit="${QVP_ASSETS_COMMIT:-}"
if [ -n "$assets_commit" ]; then orn_source="quran-assets@$assets_commit"; else orn_source="$orn_tag"; fi
if [ -n "${QVP_KEEP_PAGES:-}" ] && [ -f dist/pages/atlas.qva ]; then
  echo "skipped  dist/pages/ornaments.qvo (QVP_KEEP_PAGES is set)"
elif [ -f dist/pages/ornaments.qvo ] && [ "$(cat dist/pages/.ornaments-tag 2>/dev/null)" = "$orn_source" ]; then
  echo "kept     dist/pages/ornaments.qvo ($orn_source)"
else
  work="$(mktemp -d)"
  trap 'rm -rf "$work"' EXIT
  if [ -z "$assets_commit" ]; then
    orn_url="https://github.com/quran-ws/quran-engine/releases/download/$orn_tag/ornaments.qvo"
    orn_file="$work/ornaments.qvo"
  else
    orn_url="https://github.com/quran-ws/quran-assets/archive/$assets_commit.tar.gz"
    orn_file="$work/assets.tar.gz"
  fi
  curl --fail --location --retry 3 --silent --show-error "$orn_url" --output "$orn_file" || {
    echo "error: could not fetch $orn_url" >&2
    exit 1
  }
  if [ -n "$assets_commit" ]; then
    mkdir "$work/assets"
    tar -xzf "$orn_file" -C "$work/assets" --strip-components=1
    cargo run --quiet -p qvp-convert --release -- ornaments "$work/assets" "$work/ornaments.qvo" --redistributable >/dev/null
  fi
  mv "$work/ornaments.qvo" dist/pages/ornaments.qvo
  echo "$orn_source" > dist/pages/.ornaments-tag
  if [ -z "$assets_commit" ]; then how=fetched; else how="built   "; fi
  echo "${how}  dist/pages/ornaments.qvo ($orn_source)"
fi

# The small ornament files, one for each kind of each style. Releases before data-v1.1.0 have none.
case "$orn_tag" in
  data-v0.*|data-v1.0.*) echo "skipped  dist/ornaments ($orn_tag has no small ornament files)" ;;
  *)
    if [ -f dist/ornaments/manifest.json ] && [ "$(cat dist/ornaments/.tag 2>/dev/null)" = "$orn_tag" ]; then
      echo "kept     dist/ornaments ($orn_tag)"
    else
      small=quran-engine-ornaments.tar.gz
      url="https://github.com/quran-ws/quran-engine/releases/download/$orn_tag"
      mkdir -p dist
      curl --fail --location --retry 3 --silent --show-error "$url/$small" --output "dist/$small"
      curl --fail --location --retry 3 --silent --show-error "$url/$small.sha256" --output "dist/$small.sha256"
      (cd dist && shasum -a 256 -c "$small.sha256" >/dev/null)
      rm -rf dist/ornaments && mkdir -p dist/ornaments
      tar -xzf "dist/$small" -C dist/ornaments --strip-components=1
      echo "$orn_tag" > dist/ornaments/.tag
      echo "fetched  dist/ornaments ($orn_tag, checksum verified)"
    fi ;;
esac

if [ "$sync" = pages ]; then
  echo "skipped  pages/ and index/ (QVP_SYNC=pages)"
  exit 0
fi

# From v2.0.0 a release holds two archives, words and letters. The pages are built from
# the words archive. A release before v2.0.0 holds one archive, which has word pages.
case "$svg_tag" in
  v0|v0.*|v1|v1.*) svg_asset="quran-svg-elements-$(svg_name "$svg_tag").tar.gz" ;;
  *)                svg_asset="quran-svg-elements-$(svg_name "$svg_tag")-words.tar.gz" ;;
esac
svg_base="https://github.com/quran-ws/quran-svg-elements/releases/download/$svg_tag"

if [ -f pages/001.svg ] && [ -d index/by-page ] && [ "$(cat pages/.tag 2>/dev/null)" = "$svg_tag" ]; then
  echo "kept     pages/ and index/ ($svg_tag)"
else
  mkdir -p dist
  curl --fail --location --retry 3 --silent --show-error "$svg_base/$svg_asset" --output "dist/$svg_asset"
  curl --fail --location --retry 3 --silent --show-error "$svg_base/$svg_asset.sha256" --output "dist/$svg_asset.sha256"
  (cd dist && shasum -a 256 -c "$svg_asset.sha256" >/dev/null)
  rm -rf pages index
  tar -xzf "dist/$svg_asset" -C . --strip-components=1 --include='*/pages/*' --include='*/index/*' 2>/dev/null \
    || tar -xzf "dist/$svg_asset" -C . --strip-components=1 --wildcards '*/pages/*' '*/index/*'
  [ -f pages/001.svg ] || { echo "error: the bundle did not contain pages/001.svg" >&2; exit 1; }
  echo "$svg_tag" > pages/.tag
  echo "fetched  pages/ and index/ ($svg_tag, checksum verified)"
fi

[ "$sync" = letters ] || exit 0

# The letters archive. Its pages/ goes to pages-letters/, its index/ to
# pages-letters/index/. A later step reads schema/FORMAT.md, so keep it too.
letters_asset="quran-svg-elements-$(svg_name "$svg_tag")-letters.tar.gz"
if [ -f pages-letters/001.svg ] && [ -d pages-letters/index/by-page ] \
   && [ "$(cat pages-letters/.tag 2>/dev/null)" = "$svg_tag" ]; then
  echo "kept     pages-letters/ ($svg_tag)"
else
  mkdir -p dist
  # The archive is large. Give the download up to one hour.
  curl --fail --location --retry 3 --max-time 3600 --silent --show-error \
    "$svg_base/$letters_asset" --output "dist/$letters_asset"
  curl --fail --location --retry 3 --silent --show-error \
    "$svg_base/$letters_asset.sha256" --output "dist/$letters_asset.sha256"
  (cd dist && shasum -a 256 -c "$letters_asset.sha256" >/dev/null)
  rm -rf pages-letters && mkdir -p pages-letters
  tar -xzf "dist/$letters_asset" -C pages-letters --strip-components=1 \
    --include='*/pages/*' --include='*/index/*' --include='*/schema/FORMAT.md' 2>/dev/null \
    || tar -xzf "dist/$letters_asset" -C pages-letters --strip-components=1 \
      --wildcards '*/pages/*' '*/index/*' '*/schema/FORMAT.md'
  [ -f pages-letters/pages/001.svg ] || {
    echo "error: the letters archive did not contain pages/001.svg" >&2; exit 1; }
  # Move the pages up one level, so that a page is pages-letters/NNN.svg.
  find pages-letters/pages -maxdepth 1 -name '*.svg' -exec mv {} pages-letters/ \;
  rmdir pages-letters/pages
  echo "$svg_tag" > pages-letters/.tag
  echo "fetched  pages-letters/ ($svg_tag, checksum verified)"
fi
