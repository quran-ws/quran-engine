# The ids of the mushafs, <riwayah>-kfgqpc-<year> as quran-ws/quran-text names them, the ids that
# earlier releases published, and the names that archives carry. This is the one place that states
# them: the other scripts source this file.
# shellcheck shell=bash
# shellcheck disable=SC2034

MUSHAF_1441=hafs-kfgqpc-1441     # the default
MUSHAF_1405=hafs-kfgqpc-1405

# The versions of the CDN folders that the example apps read, qvp/<version>/ and tajweed/<version>/.
DATA_VERSION=v1.1.0
TAJWEED_VERSION=v0.6.0

# The mushafs that a release of @quran.ws/tajweed-schemes must have draws for, from 0.6.0 on.
TAJWEED_EDITIONS="$MUSHAF_1441 $MUSHAF_1405"

# The commit of quran-ws/quran-text that the data follows. VERSION.json records it.
QURAN_TEXT_COMMIT=${QURAN_TEXT_COMMIT:-75bbdd2bf28743194502b7fe2c778e048f3d6e15}

# The releases that the 1.0 data is built from: the pages of quran-ws/quran-svg and the words and
# letters of quran-ws/quran-svg-elements.
SOURCE_SVG_TAG=${SOURCE_SVG_TAG:-v3.0.0}
SOURCE_ELEMENTS_TAG=${SOURCE_ELEMENTS_TAG:-v5.0.0}

# The publisher as quran-svg and quran-svg-elements write it in their folders and archives.
SOURCE_PUBLISHER=${SOURCE_PUBLISHER:-kfgqpc}

# The aliases: the id of a mushaf, from the id or from a name that a release published before 1.0.
mushaf_id() {
  case "$1" in
    "$MUSHAF_1441"|hafs-kfgqpc|hafs-1441) echo "$MUSHAF_1441" ;;
    "$MUSHAF_1405"|hafs-1405) echo "$MUSHAF_1405" ;;
    *) return 1 ;;
  esac
}

# The name in the archives of quran-ws/quran-svg-elements at tag $1. The ids with a year came with
# v3.0.0, whose releases wrote the publisher as kfqc.
svg_name() {
  case "$1" in
    v0|v0.*|v1|v1.*|v2|v2.*) echo hafs-kfgqpc ;;
    v3|v3.*) echo hafs-kfqc-1441 ;;
    *) echo "hafs-$SOURCE_PUBLISHER-1441" ;;
  esac
}

# The name in the page archive of the engine's data release $1. The ids came with 1.0.0.
pages_name() {
  case "${1#data-}" in
    v0|v0.*) echo hafs-kfgqpc ;;
    *) echo "$MUSHAF_1441" ;;
  esac
}
