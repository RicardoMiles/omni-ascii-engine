#!/usr/bin/env python3
"""Renders every named view of a views file through the real front ends.

    python3 assets/scenes/views/render.py assets/scenes/views/lantern-lane.views.json OUT [FRAME]

For each view: `omni-desktop --dump-sequence` (glyph PNG + text) of frame
FRAME (default 121, or the view's own `frame`; frame N = state after N fixed steps in both tools)
through a temporary copy of the scene with the view's camera, plus the same
frame as CharacterFrame JSON via `omni-cli render`. A follow view's PNG
uses the followed entity's centre at that frame as the target. Needs release builds of omni-desktop and omni-cli
(`cargo build --release -p omni-desktop -p omni-cli`). Standard library only.
"""

import json
import os
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
CLI = os.path.join(ROOT, "target", "release", "omni-cli")
DESKTOP = os.path.join(ROOT, "target", "release", "omni-desktop")


def main():
    views_path, out = sys.argv[1], sys.argv[2]
    frame = int(sys.argv[3]) if len(sys.argv) > 3 else 121
    views = json.load(open(views_path))
    scene_path = os.path.normpath(os.path.join(os.path.dirname(views_path), views["scene"]))
    scene = json.load(open(scene_path))
    os.makedirs(out, exist_ok=True)
    default_frame = frame
    for v in views["views"]:
        name = v["name"]
        # A view may pin its own frame (e.g. when the walker is in shot).
        frame = v.get("frame", default_frame)
        cli = [CLI, "render", scene_path, "--steps", str(frame), "--format", "json",
               "--out", os.path.join(out, f"{name}.json")]
        for key, flag in (("zoom", "--zoom"), ("follow", "--follow")):
            if key in v:
                cli += [flag, str(v[key])]
        if "target" in v:
            cli += ["--target", ",".join(str(c) for c in v["target"])]
        if "grid" in v:
            cli += ["--grid", f"{v['grid'][0]}x{v['grid'][1]}"]
        subprocess.run(cli, check=True)
        doc = json.load(open(os.path.join(out, f"{name}.json")))
        cam = json.loads(json.dumps(scene))
        if "zoom" in v:
            cam["camera"]["zoom"] = v["zoom"]
        if "target" in v:
            cam["camera"]["target"] = v["target"]
        if "grid" in v:
            cam["frame"]["width"], cam["frame"]["height"] = v["grid"]
        with tempfile.TemporaryDirectory() as tmp:
            # Scene copy next to the original so its relative `uses` resolve.
            copy = os.path.join(os.path.dirname(scene_path), f".view-{name}.json")
            if "follow" in v:
                cam["camera"]["target"] = follow_target(scene_path, v, frame)
            json.dump(cam, open(copy, "w"))
            try:
                subprocess.run([DESKTOP, copy, "--dump-sequence", tmp, "--frames", str(frame),
                                "--every", str(max(frame - 1, 1)), "--font-px", "10"], check=True)
                for ext in ("png", "txt"):
                    shutil.copy(os.path.join(tmp, f"frame_{frame:06d}.{ext}"),
                                os.path.join(out, f"{name}-f{frame}.{ext}"))
            finally:
                os.remove(copy)
        print(f"{name}: {doc['grid']['width']}x{doc['grid']['height']} -> {out}")


def follow_target(scene_path, v, frame):
    """Centre of the followed entity's box after `frame` steps, read from
    an `omni-cli sequence` manifest (its per-frame camera_target)."""
    with tempfile.TemporaryDirectory() as tmp:
        subprocess.run([CLI, "sequence", scene_path, "--out-dir", tmp, "--frames",
                        str(frame), "--every", str(max(frame - 1, 1)), "--follow", v["follow"],
                        "--zoom", str(v["zoom"]), "--grid", "8x4"], check=True,
                       stderr=subprocess.DEVNULL)
        written = json.load(open(os.path.join(tmp, "sequence.json")))["written"]
        return written[-1]["camera_target"]


if __name__ == "__main__":
    main()
