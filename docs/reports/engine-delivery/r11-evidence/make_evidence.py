#!/usr/bin/env python3
"""Render the R11 evidence set from the current build (engine output only).

Close-up views are camera-only variants of the shipped scenes: the scene
JSON is copied unchanged except `camera` (and `uses` paths rebased to the
variant's directory). Every image is `omni-desktop --dump-png` or
`--dump-sequence` output of the real CharacterFrame; nothing is retouched.

    python3 docs/reports/engine-delivery/r11-evidence/make_evidence.py <out-dir>

Variants are written to .local/integ/views/ (reproducible from this file).
"""
import json
import os
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../../.."))
DESK = os.path.join(ROOT, "target/release/omni-desktop")
VIEWS = os.path.join(ROOT, ".local/integ/views")

# name: (scene, camera override or None, frame for --dump-png)
STILLS = {
    "full-lantern-lane": ("lantern-lane", None, 120),
    "full-hill-corner": ("hill-corner", None, 120),
    "lamp-on": ("lantern-lane", None, 120),
    "lamp-off": ("lantern-lane-lamp-off", None, 120),
    "lamp-blocked": ("lantern-lane-lamp-blocked", None, 120),
}
# Close-ups: content's named views (assets/scenes/views/*.views.json), rendered
# with content's own assets/scenes/views/render.py into out/views-<scene>/.
VIEW_FILES = ["lantern-lane", "hill-corner"]
# Consecutive-frame tiles: name: (sequence, first frame); six raw frames, 2x3,
# unscaled. Phases of PAN_ZOOM: 241-300 pan x, 301-330 pan y, 331-420 zoom in,
# 421-510 zoom out (R6 review asks for pan y and both zoom phases).
CONSECUTIVE = {
    "consecutive-walk-100-105": ("dense-lantern-lane", 100),
    "consecutive-panx-270-275": ("dense-lantern-lane", 270),
    "consecutive-pany-310-315": ("dense-lantern-lane", 310),
    "consecutive-zoomin-400-405": ("dense-lantern-lane", 400),
    "consecutive-zoomout-460-465": ("dense-lantern-lane", 460),
    "consecutive-close-60-65": ("dense-character-close", 60),
}
# Dense sequences: name: (scene, camera override, frames, input script)
def _steps(cmd, n):
    # One camera command per frame: the desktop ScriptRunner runs every command
    # up to the next `wait`/`dump` in a single frame, so each step needs its
    # own `wait 1` (R4 review F7-1).
    return "; ".join(["%s; wait 1" % cmd] * n)


PAN_ZOOM = "; ".join([
    "wait 240",                 # 4 s static camera, walker loop
    _steps("pan 1,0", 60),      # 1 s pan right, one cell per frame
    _steps("pan 0,1", 30),      # 0.5 s pan down
    _steps("zoom 1.005", 90),   # 1.5 s slow zoom in (x1.57 total)
    _steps("zoom 0.995", 90),   # 1.5 s slow zoom out
    "wait 30",
    "reset",
    "wait 1",
])
SEQUENCES = {
    # 12 s at 1/60 s, every frame: 4 s walker loop, then one-cell pans and
    # slow zoom steps, one per frame, then reset.
    "dense-lantern-lane": ("lantern-lane", None, 720, PAN_ZOOM),
    # Fixed close camera on the door path: content's "lamp-door" view, where
    # the walker walks through the lamp pool in frames ~1-150 (gait), 3 s.
    "dense-character-close": (
        "lantern-lane",
        {"target": [6.9, 6.4, 1.3], "zoom": 30.0},
        180,
        None,
    ),
}


def variant(scene, cam):
    src = os.path.join(ROOT, "assets/scenes", scene + ".json")
    if cam is None:
        return src
    with open(src) as f:
        s = json.load(f)
    s["camera"].update(cam)
    s["uses"] = [os.path.relpath(os.path.join(ROOT, "assets/scenes", u), VIEWS) for u in s["uses"]]
    os.makedirs(VIEWS, exist_ok=True)
    name = "%s--%s.json" % (scene, "-".join("%s%s" % (k, v) for k, v in sorted(cam.items())).replace(" ", "").replace(",", "_").replace("[", "").replace("]", ""))
    path = os.path.join(VIEWS, name)
    with open(path, "w") as f:
        json.dump(s, f)
    return path


def run(args, log):
    r = subprocess.run(args, capture_output=True, text=True)
    log.write("$ %s\n%s%s(exit %d)\n" % (" ".join(args), r.stdout, r.stderr, r.returncode))
    if r.returncode != 0:
        sys.exit("failed: %s\n%s" % (" ".join(args), r.stderr))


def main(out):
    os.makedirs(out, exist_ok=True)
    meta = {}
    with open(os.path.join(out, "commands.log"), "w") as log:
        for name, (scene, cam, frame) in STILLS.items():
            path = variant(scene, cam)
            png = os.path.join(out, name + ".png")
            run([DESK, path, "--dump-png", png, "--after-frames", str(frame)], log)
            meta[name] = {"scene": scene, "camera_override": cam, "frame": frame}
        for scene in VIEW_FILES:
            vf = os.path.join(ROOT, "assets/scenes/views", scene + ".views.json")
            run([sys.executable, os.path.join(ROOT, "assets/scenes/views/render.py"), vf,
                 os.path.join(out, "views-" + scene)], log)
            with open(vf) as f:
                meta["views-" + scene] = json.load(f)
        for name, (scene, cam, frames, script) in SEQUENCES.items():
            path = variant(scene, cam)
            d = os.path.join(ROOT, ".local/integ/seq-r11", name)
            args = [DESK, path, "--dump-sequence", d, "--frames", str(frames), "--every", "1", "--font-px", "8"]
            if script:
                args += ["--input-script", script]
            run(args, log)
            mp4 = os.path.join(out, name + ".mp4")
            run(["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-framerate", "60",
                 "-i", os.path.join(d, "frame_%06d.png"), "-vf", "pad=ceil(iw/2)*2:ceil(ih/2)*2",
                 "-c:v", "libx264", "-crf", "20", "-preset", "slow", "-pix_fmt", "yuv420p",
                 "-movflags", "+faststart", mp4], log)
            sheet = os.path.join(out, name + "-sheet.png")
            step = max(1, frames // 12)
            run(["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-i", os.path.join(d, "frame_%06d.png"),
                 "-vf", "select='not(mod(n\\,%d))',scale=iw/2:-1,tile=3x4" % step, "-frames:v", "1", sheet], log)
            with open(os.path.join(d, "sequence.json")) as f:
                meta[name] = {"scene": scene, "camera_override": cam, "frames": frames,
                              "script": script, "sequence": json.load(f)}
        tiles_and_diffs(out, log, meta)
    with open(os.path.join(out, "views.json"), "w") as f:
        json.dump(meta, f, indent=1)


def tiles_and_diffs(out, log, meta):
    """Consecutive-frame tiles and per-frame glyph diffs from the raw sequences."""
    for name, (seq, first) in CONSECUTIVE.items():
        d = os.path.join(ROOT, ".local/integ/seq-r11", seq)
        # tile=2x3 turns six input frames into one output image.
        run(["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-start_number", str(first),
             "-i", os.path.join(d, "frame_%06d.png"), "-vf", "tile=2x3", "-frames:v", "1",
             "-update", "1", os.path.join(out, name + ".png")], log)
        meta[name] = {"sequence": seq, "frames": [first, first + 5]}
    with open(os.path.join(out, "frame-diffs.tsv"), "w") as tsv:
        tsv.write("sequence\tframe\tchanged_glyphs_vs_previous\n")
        for seq in SEQUENCES:
            d = os.path.join(ROOT, ".local/integ/seq-r11", seq)
            prev = None
            for i in range(1, SEQUENCES[seq][2] + 1):
                with open(os.path.join(d, "frame_%06d.txt" % i)) as f:
                    cur = f.read()
                if prev is not None:
                    n = sum(a != b for a, b in zip(prev, cur)) + abs(len(prev) - len(cur))
                    tsv.write("%s\t%d\t%d\n" % (seq, i, n))
                prev = cur


if __name__ == "__main__":
    main(os.path.abspath(sys.argv[1]))
