#!/usr/bin/env bash
# F6 three-language parity on the shared binding scenario: the Rust public
# API (crates/omni-ffi/tests/ffi_parity.rs), the C++ example and the Python
# example (examples/run_scene.py) must write byte-identical NAME.txt,
# NAME.size and NAME.cells (raw OmniCell records: glyph, fg, bg, object,
# depth bits) for every stage.
#
#   bindings/python/parity3.sh [--light <index|id>] <scene.json> <out-dir> [steps] [python]
#
# --light picks the light the lamp stages switch (default 0, the moon in
# lantern-lane and hill-corner; e.g. --light lamp-door).
#
# Runs bindings/cpp/build.sh and bindings/cpp/parity.sh unchanged for the
# Rust and C++ sides, then Python with the same params.txt arguments.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
light=()
if [ "${1:-}" = "--light" ]; then light=(--light "$2"); shift 2; fi
scene="$1" out="$2" steps="${3:-60}" py="${4:-python3}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"

# C++ and Python load one frozen copy of the library in this run's own
# <out>/lib (build.sh makes it), never target/release, which a concurrent
# release build may rewrite or remove mid-run.
case "$(uname -s)" in
    Darwin) lib=libomni_ffi.dylib ;;
    MINGW* | MSYS* | CYGWIN*) lib=omni_ffi.dll ;;
    *) lib=libomni_ffi.so ;;
esac
export OMNI_FROZEN_LIB_DIR="$out/lib"
export OMNI_FFI_LIB="$OMNI_FROZEN_LIB_DIR/$lib"

"$repo/bindings/cpp/build.sh" > "$out/cpp-build.log" 2>&1
"$repo/bindings/cpp/parity.sh" ${light[@]+"${light[@]}"} "$scene" "$out" "$steps" > "$out/rust-cpp-parity.log" 2>&1
read -r -a params < "$out/rust/params.txt"
echo "+ run_scene.py $scene --out $out/py ${params[*]}"
"$py" "$here/examples/run_scene.py" "$scene" --out "$out/py" "${params[@]}" | tee "$out/py-stdout.txt"

result="$out/parity3-result.txt"
{
    echo "scene $scene"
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
    for f in "$out"/py/*.txt "$out"/py/*.size "$out"/py/*.cells; do
        [ -e "$out/rust/$(basename "$f")" ] || { echo "ONLY-PY py/$(basename "$f")"; status=1; }
    done
    [ "$n" -gt 0 ] || { echo "no Rust frames"; status=1; }
    if [ $status -eq 0 ]; then echo "RESULT: all $n files identical in Rust, C++ and Python"; else echo "RESULT: frames differ"; fi
} | tee "$result"
grep -q "^RESULT: all" "$result"
