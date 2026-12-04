#!/usr/bin/env bash
# Builds libomni_ffi (release) and the C++ example and tests against it,
# then runs the tests. Plain clang++, no CMake needed.
#
#   bindings/cpp/build.sh            # build + run tests
#   CXX=g++ bindings/cpp/build.sh    # another compiler (unverified)
#
# Outputs: $CARGO_TARGET_DIR (default <repo>/target)/release/libomni_ffi.*
#          <target>/cpp/{scene_example,replay_example,test_omni,c_smoke}
#          a frozen copy of the library in $OMNI_FROZEN_LIB_DIR (default
#          <target>/cpp/lib); the C++ programs link and load that copy, so a
#          later or concurrent `cargo build --release` that rewrites
#          target/release cannot change or remove the library they run on.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
target="${CARGO_TARGET_DIR:-$repo/target}"
lib_dir="$target/release"
out="$target/cpp"
cxx="${CXX:-clang++}"
cc="${CC:-clang}"
jobs="${CARGO_BUILD_JOBS:-4}"

case "$(uname -s)" in
    Darwin) lib=libomni_ffi.dylib ;;
    MINGW* | MSYS* | CYGWIN*) lib=omni_ffi.dll ;;
    *) lib=libomni_ffi.so ;;
esac
frozen="${OMNI_FROZEN_LIB_DIR:-$out/lib}"

(cd "$repo" && cargo build --release --locked -j "$jobs" -p omni-ffi)
mkdir -p "$out" "$frozen"
cp "$lib_dir/$lib" "$frozen/$lib.tmp"
if [ "$(uname -s)" = Darwin ]; then
    # cargo sets the install name to target/release/deps/...; point it at the
    # rpath so programs load this copy, then re-sign (arm64 needs a signature).
    install_name_tool -id "@rpath/$lib" "$frozen/$lib.tmp"
    codesign --force --sign - "$frozen/$lib.tmp" 2>/dev/null
fi
mv -f "$frozen/$lib.tmp" "$frozen/$lib"
echo "frozen library $frozen/$lib sha256 $(shasum -a 256 "$frozen/$lib" | cut -d' ' -f1)"

flags=(-std=c++17 -O2 -Wall -Wextra -Wpedantic -Werror -I"$here/include")
link=(-L"$frozen" -lomni_ffi -Wl,-rpath,"$frozen")

set -x
"$cxx" "${flags[@]}" "$here/examples/scene_example.cpp" "${link[@]}" -o "$out/scene_example"
"$cxx" "${flags[@]}" "$here/examples/replay_example.cpp" "${link[@]}" -o "$out/replay_example"
"$cxx" "${flags[@]}" "$here/tests/test_omni.cpp" "${link[@]}" -o "$out/test_omni"
"$cc" -std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -I"$here/include" "$here/tests/c_smoke.c" "${link[@]}" -o "$out/c_smoke"
"$out/test_omni" "$repo/assets/scenes/spatial-test.json"
"$out/c_smoke" "$repo/assets/scenes/spatial-test.json"
