#!/usr/bin/env bash
# F6 three-language parity: Rust public API, C++ example and Python binding
# run the same scenario (see examples/parity_scenario.py) on one scene and
# every stage's text and omni-cells v1 dump must be byte-identical.
#
#   bindings/python/parity3.sh <scene.json> <object-id> <steps> <out-dir> [python]
#
# Uses bindings/cpp/build.sh and bindings/cpp/parity.sh for the Rust and C++
# sides (unchanged), then adds py-* dumps and compares all three.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
scene="$1" object="$2" steps="$3" out="$4" py="${5:-python3}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"

"$repo/bindings/cpp/build.sh" > "$out/cpp-build.log" 2>&1
"$repo/bindings/cpp/parity.sh" "$scene" "$object" "$steps" "$out" > "$out/rust-cpp-parity.log" 2>&1
"$py" "$here/examples/parity_scenario.py" "$scene" "$object" "$steps" "$out" | tee "$out/py-stdout.txt"

result="$out/parity3-result.txt"
{
    echo "scene $scene object $object steps $steps"
    status=0
    n=0
    for f in "$out"/rust-*.txt "$out"/rust-*.cells; do
        name="$(basename "$f")"
        [ "$name" = rust-effects.txt ] && continue
        stage="${name#rust-}"
        for lang in cpp py; do
            other="$out/$lang-$stage"
            if cmp -s "$f" "$other"; then
                echo "IDENTICAL rust-$stage $lang-$stage $(shasum -a 256 "$f" | cut -d' ' -f1)"
            else
                echo "DIFFERENT rust-$stage $lang-$stage"
                status=1
            fi
        done
        n=$((n + 1))
    done
    [ "$n" -gt 0 ] || { echo "no rust-* dumps"; status=1; }
    if [ $status -eq 0 ]; then echo "RESULT: all $n files identical in Rust, C++ and Python"; else echo "RESULT: frames differ"; fi
} | tee "$result"
grep -q "^RESULT: all" "$result"
