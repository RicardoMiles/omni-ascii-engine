#!/usr/bin/env bash
# Reproduce the Python binding evidence (F5/F6) from a clean checkout.
# Usage: bindings/python/run_evidence.sh [scene.json ...]
# Default scenes: assets/scenes/spatial-test.json, every "version": 2 scene there,
# and the v2 `uses` + light fixture from omni-desktop tests.
# Writes docs/reports/engine-delivery/python/; needs cargo and python3 only
# (pip fetches setuptools once for the editable install).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"
OUT="docs/reports/engine-delivery/python"
VENV="${OMNI_PY_VENV:-$ROOT/.local/py-venv}"
mkdir -p "$OUT"
LOG="$OUT/commands.log"
: > "$LOG"
run() { echo "\$ $*" | tee -a "$LOG"; "$@" 2>&1 | tee -a "$LOG"; }

if [ "$#" -gt 0 ]; then SCENES=("$@"); else
  SCENES=(assets/scenes/spatial-test.json)
  while IFS= read -r s; do SCENES+=("$s"); done < <(
    python3 -c 'import json,glob
for p in sorted(glob.glob("assets/scenes/*.json")):
    try:
        if json.load(open(p)).get("version") == 2: print(p)
    except Exception: pass')
  FIX=crates/omni-desktop/tests/fixtures/v2-uses/scenes/lantern.json
  [ -f "$FIX" ] && SCENES+=("$FIX")
fi

{
  echo "date_utc: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "commit: $(git rev-parse HEAD)"
  echo "os: $(uname -srm)"
  echo "cpu: $(sysctl -n machdep.cpu.brand_string 2>/dev/null || uname -p)"
  echo "rustc: $(rustc --version)"
  echo "python: $(python3 --version)"
  echo "scenes: ${SCENES[*]}"
} > "$OUT/environment.txt"

run cargo build -p omni-ffi --release -j 4 --locked
run cargo build -p omni-cli --release -j 4 --locked
[ -x "$VENV/bin/python" ] || run python3 -m venv "$VENV"
run "$VENV/bin/pip" install -q -e bindings/python
PY="$VENV/bin/python"
# Import from outside the source tree to prove the installed package resolves.
run sh -c "cd /tmp && '$PY' -c 'import omni_ascii as o; print(o.__file__, \"abi\", o.abi_version(), o.library_path())'"
# Test failures are recorded, not fatal, so the scenario evidence still runs.
run sh -c "cd bindings/python && '$PY' -m unittest discover -s tests -v" || echo "UNITTEST FAILED (exit $?)" | tee -a "$LOG"

for scene in "${SCENES[@]}"; do
  name="$(basename "$scene" .json)"
  dir="$OUT/$name"
  rm -rf "$dir"; mkdir -p "$dir"
  run "$PY" bindings/python/examples/run_scene.py "$scene" --out "$dir" --steps 60 --move 1,0,0
  # Rust reference for the same scene, seed, input and steps (public Rust API via omni-cli).
  run target/release/omni-cli render "$scene" --steps 60 --move 1,0,0 --format json --out "$dir/rust-moved.json"
  run target/release/omni-cli render "$scene" --steps 60 --move 1,0,0 --format text --out "$dir/rust-moved.txt"
  run "$PY" -m omni_ascii.compare "$dir/rust-moved.json" "$dir/moved.cells"
  run cmp "$dir/rust-moved.txt" "$dir/moved.txt"
  echo "text identical: $dir/rust-moved.txt == $dir/moved.txt" | tee -a "$LOG"
  gzip -9nf "$dir/rust-moved.json"
  # Three-language parity (Rust API, C++ example, Python) on the shared scenario.
  obj="$(PYTHONPATH=bindings/python/examples "$PY" -c 'import sys; from pathlib import Path; from run_scene import controlled_ids; ids = controlled_ids(Path(sys.argv[1])); print(ids[0] if ids else "")' "$scene")"
  if [ -n "$obj" ]; then
    run bindings/python/parity3.sh "$scene" "$obj" 30 "$dir/parity3" "$PY"
    # Size control: C++/Python dumps are identical to Rust (sha256 in
    # parity3-result.txt); keep the Rust dumps gzipped.
    rm -f "$dir"/parity3/cpp-*.cells "$dir"/parity3/py-*.cells
    gzip -9nf "$dir"/parity3/rust-*.cells
  else
    echo "parity3 skipped for $scene: no controlled entity (the shared scenario needs one)" | tee -a "$LOG"
  fi
done
echo "OK" | tee -a "$LOG"
