#!/usr/bin/env bash
# F6 parity: run the shared binding scenario through the public Rust API
# (crates/omni-ffi/tests/ffi_parity.rs, which also checks the C ABI
# in-process) and through the C++ example, then byte-compare every frame:
# text (.txt), size (.size) and every cell record (.cells: glyph, fg, bg,
# object, depth bits).
#
#   bindings/cpp/parity.sh [--light <index|id>] <scene.json> <out-dir> [steps]
#
# --light picks the light the lamp stages switch: an index or a scene light
# id such as lamp-door (default 0; light 0 is the moon in lantern-lane and
# hill-corner). The Rust side resolves it and passes the index on.
#
# Needs bindings/cpp/build.sh to have run (it builds scene_example).
# Writes <out>/rust/*, <out>/cpp/*, <out>/cpp-stdout.txt and
# <out>/diff-result.txt; exits non-zero on any difference.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
target="${CARGO_TARGET_DIR:-$repo/target}"
light=""
if [ "${1:-}" = "--light" ]; then light="$2"; shift 2; fi
scene="$1" out="$2" steps="${3:-60}"
mkdir -p "$out/rust" "$out/cpp"
out="$(cd "$out" && pwd)"
# cargo test runs in the crate directory: pass an absolute scene path.
scene="$(cd "$(dirname "$scene")" && pwd)/$(basename "$scene")"

(cd "$repo" && OMNI_PARITY_SCENE="$scene" OMNI_PARITY_STEPS="$steps" OMNI_PARITY_LIGHT="$light" \
    OMNI_PARITY_DIR="$out/rust" \
    cargo test --locked -j "${CARGO_BUILD_JOBS:-4}" -p omni-ffi --test ffi_parity -- --nocapture)
# Controlled ids, the light index and its intensity come from the Rust run (ABI v1 has
# no getter for either).
read -r -a params < "$out/rust/params.txt"
echo "+ scene_example $scene $out/cpp ${params[*]}"
"$target/cpp/scene_example" "$scene" "$out/cpp" "${params[@]}" | tee "$out/cpp-stdout.txt"

result="$out/diff-result.txt"
{
    echo "scene $scene"
    echo "params ${params[*]}"
    status=0
    for f in "$out"/rust/*.txt "$out"/rust/*.size "$out"/rust/*.cells; do
        name="$(basename "$f")"
        case "$name" in params.txt | effects.txt) continue ;; esac
        if cmp -s "$f" "$out/cpp/$name"; then
            echo "IDENTICAL rust/$name cpp/$name sha256 $(shasum -a 256 "$f" | cut -d' ' -f1)"
        else
            echo "DIFFERENT rust/$name cpp/$name"
            status=1
        fi
    done
    for f in "$out"/cpp/*; do
        [ -e "$out/rust/$(basename "$f")" ] || { echo "ONLY-CPP cpp/$(basename "$f")"; status=1; }
    done
    if [ $status -eq 0 ]; then echo "RESULT: all frames identical"; else echo "RESULT: frames differ"; fi
} | tee "$result"
grep -q "RESULT: all frames identical" "$result"
