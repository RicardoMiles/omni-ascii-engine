#!/usr/bin/env bash
# Builds libomni_ffi (release) and the C++ example and tests against it,
# then runs the tests. Plain clang++, no CMake needed.
#
#   bindings/cpp/build.sh            # build + run tests
#   CXX=g++ bindings/cpp/build.sh    # another compiler (unverified)
#
# Outputs: $CARGO_TARGET_DIR (default <repo>/target)/release/libomni_ffi.*
#          <target>/cpp/{scene_example,test_omni,c_smoke}
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
target="${CARGO_TARGET_DIR:-$repo/target}"
lib_dir="$target/release"
out="$target/cpp"
cxx="${CXX:-clang++}"
cc="${CC:-clang}"
jobs="${CARGO_BUILD_JOBS:-4}"

(cd "$repo" && cargo build --release --locked -j "$jobs" -p omni-ffi)
mkdir -p "$out"

flags=(-std=c++17 -O2 -Wall -Wextra -Wpedantic -Werror -I"$here/include")
link=(-L"$lib_dir" -lomni_ffi -Wl,-rpath,"$lib_dir")

set -x
"$cxx" "${flags[@]}" "$here/examples/scene_example.cpp" "${link[@]}" -o "$out/scene_example"
"$cxx" "${flags[@]}" "$here/tests/test_omni.cpp" "${link[@]}" -o "$out/test_omni"
"$cc" -std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -I"$here/include" "$here/tests/c_smoke.c" "${link[@]}" -o "$out/c_smoke"
"$out/test_omni" "$repo/assets/scenes/spatial-test.json"
"$out/c_smoke" "$repo/assets/scenes/spatial-test.json"
