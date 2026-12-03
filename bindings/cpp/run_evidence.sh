#!/usr/bin/env bash
# Rebuilds and reruns the C++ binding evidence into
# docs/reports/engine-delivery/ffi-cpp/: build + C++/C tests, example and
# Rust/C++ parity on the v1 scene and the v2 `uses` + light fixture, and,
# when python3 is available, the Python example on the same library for a
# three-way comparison. Every command and its output goes to commands.log.
#
#   bindings/cpp/run_evidence.sh
set -uo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
target="${CARGO_TARGET_DIR:-$repo/target}"
ev="$repo/docs/reports/engine-delivery/ffi-cpp"
work="$repo/.local/ffi-cpp-evidence"
log="$ev/commands.log"
scenes=(
    "assets/scenes/spatial-test.json"
    "crates/omni-desktop/tests/fixtures/v2-uses/scenes/lantern.json"
)
mkdir -p "$ev"
rm -rf "$work"
mkdir -p "$work"
: > "$log"

run() {
    echo "\$ $*" >> "$log"
    "$@" >> "$log" 2>&1
    local s=$?
    echo "[exit $s]" >> "$log"
    echo >> "$log"
    return $s
}

cd "$repo" || exit 1
{
    echo "date_utc: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
    echo "commit: $(git rev-parse HEAD)$(git diff --quiet HEAD -- crates bindings || echo ' (+uncommitted changes)')"
    echo "os: $(sw_vers -productName 2>/dev/null) $(sw_vers -productVersion 2>/dev/null) ($(uname -s) $(uname -r) $(uname -m))"
    echo "cpu: $(sysctl -n machdep.cpu.brand_string 2>/dev/null || uname -p)"
    echo "rustc: $(rustc --version)"
    echo "cxx: $(${CXX:-clang++} --version | head -1)"
    echo "cc: $(${CC:-clang} --version | head -1)"
    echo "python: $(python3 --version 2>&1 || echo none)"
    echo "library: $target/release/libomni_ffi.dylib"
} > "$ev/environment.txt"

status=0
run bindings/cpp/build.sh || status=1
for sc in "${scenes[@]}"; do
    name="$(basename "$sc" .json)"
    run bindings/cpp/parity.sh "$sc" "$work/$name" || status=1
    if command -v python3 > /dev/null; then
        run env OMNI_FFI_LIB="$target/release/libomni_ffi.dylib" PYTHONPATH=bindings/python \
            python3 bindings/python/examples/run_scene.py "$sc" --out "$work/$name/python" || status=1
    fi
    dst="$ev/$name"
    rm -rf "$dst"
    mkdir -p "$dst/rust" "$dst/cpp"
    # Frames: text and size for both; cell records for C++ only (the Rust
    # ones are byte-identical, see the sha256 lines in diff-result.txt).
    cp "$work/$name"/rust/*.txt "$work/$name"/rust/*.size "$dst/rust/"
    cp "$work/$name"/cpp/*.txt "$work/$name"/cpp/*.size "$work/$name"/cpp/*.cells "$dst/cpp/"
    cp "$work/$name/diff-result.txt" "$work/$name/cpp-stdout.txt" "$work/$name/rust/effects.txt" "$work/$name/rust/params.txt" "$dst/"
    if [ -d "$work/$name/python" ]; then
        {
            echo "python (same library) vs cpp, byte comparison"
            for f in "$work/$name"/python/*.txt "$work/$name"/python/*.size "$work/$name"/python/*.cells; do
                b="$(basename "$f")"
                [ "$b" = run.json ] && continue
                if cmp -s "$f" "$work/$name/cpp/$b"; then echo "IDENTICAL python/$b cpp/$b"; else echo "DIFFERENT python/$b cpp/$b"; status=1; fi
            done
        } > "$dst/python-vs-cpp.txt"
    fi
done
echo "evidence status: $status" >> "$log"
exit $status
