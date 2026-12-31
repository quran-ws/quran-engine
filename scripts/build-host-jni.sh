#!/usr/bin/env bash
# Build libqvp_jni for the build machine, for the Android wrapper's JVM unit tests.
# Usage: scripts/build-host-jni.sh OUTPUT_DIR. Needs cargo, a C compiler and JAVA_HOME.
set -euo pipefail
cd "$(dirname "$0")/.."
out="${1:?usage: build-host-jni.sh OUTPUT_DIR}"
java_home="${JAVA_HOME:-$(dirname "$(dirname "$(readlink -f "$(command -v javac)")")")}"
case "$(uname -s)" in
  Darwin) os=darwin lib=libqvp_jni.dylib libs="" ;;
  *) os=linux lib=libqvp_jni.so libs="-lm -lpthread -ldl" ;;
esac
cargo build -q -p qvp-ffi --release
mkdir -p "$out"
cpp=packages/android/qvp/src/main/cpp
# shellcheck disable=SC2086
"${CC:-cc}" -shared -fPIC -O2 -I"$java_home/include" -I"$java_home/include/$os" -I"$cpp" \
  "$cpp/qvp_jni.c" "${CARGO_TARGET_DIR:-target}/release/libqvp_ffi.a" $libs -o "$out/$lib"
