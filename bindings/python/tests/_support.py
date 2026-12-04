"""Shared test helpers: repo paths, library availability, scene discovery."""

from __future__ import annotations

import functools
import json
import sys
import unittest
from pathlib import Path

PY_ROOT = Path(__file__).resolve().parents[1]
REPO = PY_ROOT.parents[1]
SCENES = REPO / "assets" / "scenes"
V1_SCENE = SCENES / "spatial-test.json"
# v2 fixture with an external `uses` asset library and one point light
# (owned by omni-desktop tests; read only here).
V2_FIXTURES = REPO / "crates" / "omni-desktop" / "tests" / "fixtures" / "v2-uses" / "scenes"
V2_USES_SCENE = V2_FIXTURES / "lantern.json"
V2_MISSING_LIB_SCENE = V2_FIXTURES / "missing-lib.json"

sys.path.insert(0, str(PY_ROOT))
sys.path.insert(0, str(PY_ROOT / "examples"))

import omni_ascii  # noqa: E402


@functools.cache
def library_state() -> str:
    """"missing", "skeleton" (ABI stubs only) or "implemented"."""
    try:
        omni_ascii.load_library()
    except omni_ascii.LibraryNotFoundError:
        return "missing"
    try:
        omni_ascii.Engine.load_path(V1_SCENE).close()
    except omni_ascii.UnimplementedError:
        return "skeleton"
    return "implemented"


def needs_library(cls):
    """Skip when no library file is built."""
    return unittest.skipIf(library_state() == "missing", "omni-ffi library not built")(cls)


def needs_engine(cls):
    """Skip unless the library implements the ABI (not the skeleton)."""
    state = library_state()
    return unittest.skipIf(state != "implemented", f"omni-ffi library is {state}")(cls)


def v2_scenes() -> list[Path]:
    """Scene files under assets/scenes with "version": 2."""
    out = []
    for p in sorted(SCENES.glob("*.json")):
        try:
            if json.loads(p.read_text(encoding="utf-8")).get("version") == 2:
                out.append(p)
        except (OSError, ValueError):
            continue
    return out


def scenes() -> list[Path]:
    """v1 smoke scene, every v2 scene in assets/scenes, and the v2 `uses` fixture."""
    extra = [V2_USES_SCENE] if V2_USES_SCENE.is_file() else []
    return [V1_SCENE, *v2_scenes(), *extra]
