#!/usr/bin/env bash
# F6 parity: run one scenario through the public Rust API and through the
# C++ example (C ABI) and compare every frame byte for byte, text and cells.
#
#   bindings/cpp/parity.sh <scene.json> <controlled-object-id> <steps> <out-dir>
#
# Needs bindings/cpp/build.sh to have run (it builds scene_example).
# Writes <out>/{rust,cpp}-<stage>.{txt,cells}, <out>/cpp-stdout.txt,
# <out>/rust-effects.txt and <out>/diff-result.txt; exits non-zero on any
# difference.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
target="${CARGO_TARGET_DIR:-$repo/target}"
scene="$1" object="$2" steps="$3" out="$4"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
# cargo test runs in the crate directory: pass an absolute scene path.
scene="$(cd "$(dirname "$scene")" && pwd)/$(basename "$scene")"

(cd "$repo" && OMNI_PARITY_SCENE="$scene" OMNI_PARITY_OBJECT="$object" \
    OMNI_PARITY_STEPS="$steps" OMNI_PARITY_DIR="$out" \
    cargo test --locked -j "${CARGO_BUILD_JOBS:-4}" -p omni-ffi --test ffi_parity -- --nocapture)
"$target/cpp/scene_example" "$scene" "$object" "$steps" "$out" | tee "$out/cpp-stdout.txt"

result="$out/diff-result.txt"
{
    echo "scene $scene object $object steps $steps"
    status=0
    for f in "$out"/rust-*.txt "$out"/rust-*.cells; do
        name="$(basename "$f")"
        [ "$name" = rust-effects.txt ] && continue
        other="$out/cpp-${name#rust-}"
        if cmp -s "$f" "$other"; then
            echo "IDENTICAL $name cpp-${name#rust-} $(shasum -a 256 "$f" | cut -d' ' -f1)"
        else
            echo "DIFFERENT $name cpp-${name#rust-}"
            status=1
        fi
    done
    [ $status -eq 0 ] && echo "RESULT: all frames identical" || echo "RESULT: frames differ"
} | tee "$result"
grep -q "RESULT: all frames identical" "$result"
