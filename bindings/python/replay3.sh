#!/usr/bin/env bash
# B5 three-language replay parity: one pose-target script (`omni-pose-targets
# 1`, from examples/case_b_follow.rs) replayed through the Rust public API
# (crates/omni-ffi/tests/ffi_replay.rs, which also checks the C ABI
# in-process), the C++ example (bindings/cpp/examples/replay_example.cpp) and
# the Python example (examples/replay_targets.py). Every snapshot's NAME.txt,
# NAME.size and NAME.cells (glyph, fg, bg, object, depth bits) must be
# byte-identical.
#
#   bindings/python/replay3.sh <scene.json> <targets> <out-dir> [every] [python]
#
# C++ and Python load one frozen copy of the library in <out>/lib (made by
# bindings/cpp/build.sh), never target/release.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
scene="$1" targets="$2" out="$3" every="${4:-60}" py="${5:-python3}"
mkdir -p "$out/rust" "$out/cpp" "$out/py"
out="$(cd "$out" && pwd)"
abs() { echo "$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"; }
scene="$(abs "$scene")" targets="$(abs "$targets")"
target="${CARGO_TARGET_DIR:-$repo/target}"
case "$(uname -s)" in
    Darwin) lib=libomni_ffi.dylib ;;
    MINGW* | MSYS* | CYGWIN*) lib=omni_ffi.dll ;;
    *) lib=libomni_ffi.so ;;
esac
export OMNI_FROZEN_LIB_DIR="$out/lib"
export OMNI_FFI_LIB="$OMNI_FROZEN_LIB_DIR/$lib"

"$repo/bindings/cpp/build.sh" > "$out/cpp-build.log" 2>&1
(cd "$repo" && OMNI_REPLAY_SCENE="$scene" OMNI_REPLAY_TARGETS="$targets" \
    OMNI_REPLAY_EVERY="$every" OMNI_REPLAY_DIR="$out/rust" \
    cargo test --locked -j "${CARGO_BUILD_JOBS:-4}" -p omni-ffi --test ffi_replay -- --nocapture) \
    > "$out/rust-replay.log" 2>&1
read -r -a params < "$out/rust/params.txt"
echo "+ replay_example $scene $targets $out/cpp ${params[*]}"
"$target/cpp/replay_example" "$scene" "$targets" "$out/cpp" "${params[@]}" | tee "$out/cpp-stdout.txt"
echo "+ replay_targets.py $scene $targets $out/py ${params[*]}"
"$py" "$here/examples/replay_targets.py" "$scene" "$targets" "$out/py" "${params[@]}" | tee "$out/py-stdout.txt"

result="$out/replay3-result.txt"
{
    echo "scene $scene"
    echo "targets $targets sha256 $(shasum -a 256 "$targets" | cut -d' ' -f1)"
    echo "params ${params[*]}"
    echo "library $OMNI_FFI_LIB sha256 $(shasum -a 256 "$OMNI_FFI_LIB" | cut -d' ' -f1)"
    status=0
    n=0
    for f in "$out"/rust/*.txt "$out"/rust/*.size "$out"/rust/*.cells; do
        name="$(basename "$f")"
        case "$name" in params.txt | effects.txt) continue ;; esac
        for lang in cpp py; do
            if cmp -s "$f" "$out/$lang/$name"; then
                echo "IDENTICAL rust/$name $lang/$name sha256 $(shasum -a 256 "$f" | cut -d' ' -f1)"
            else
                echo "DIFFERENT rust/$name $lang/$name"
                status=1
            fi
        done
        n=$((n + 1))
    done
    for lang in cpp py; do
        for f in "$out/$lang"/*.txt "$out/$lang"/*.size "$out/$lang"/*.cells; do
            [ -e "$out/rust/$(basename "$f")" ] || { echo "ONLY-$lang $(basename "$f")"; status=1; }
        done
    done
    [ "$n" -gt 0 ] || { echo "no Rust frames"; status=1; }
    if [ $status -eq 0 ]; then echo "RESULT: all $n files identical in Rust, C++ and Python"; else echo "RESULT: frames differ"; fi
} | tee "$result"
grep -q "^RESULT: all" "$result"
