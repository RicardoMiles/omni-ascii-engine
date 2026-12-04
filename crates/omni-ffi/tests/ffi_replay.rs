//! Case B replay parity (B5): a pose-target script (`omni-pose-targets 1`,
//! written by `examples/case_b_follow.rs`) replayed through the public Rust
//! API and through the C ABI gives the same frame size, text and every cell
//! at every snapshot. `bindings/cpp/examples/replay_example.cpp` and
//! `bindings/python/examples/replay_targets.py` run the same stages;
//! `bindings/python/replay3.sh` compares all three.
//!
//! Stages (shared by all three languages):
//! 1. load the scene; snapshot `r00000`.
//! 2. for step k in 0..STEPS: set every target listed for k
//!    (`set_pose_target`), then `step()`; snapshot `rNNNNN` (N = k + 1) when
//!    N is a multiple of EVERY or N == STEPS. STEPS = last script step + 1.
//! 3. if `--lamp I X Y Z` is given: move unmounted light I to (X, Y, Z)
//!    (`omni_engine_light_set_pos`), render `lamp-moved`.
//! 4. errors, none of which changes the state: moving mounted light M
//!    (`--mounted M`) is `INVALID_ARG`; a pose target for non-driven
//!    object S (`--static S`) is `INVALID_ARG`; for object 1000000
//!    `NOT_FOUND`. Render `after-error`.
//! 5. destroy (C++: once; Python: `close()` twice, then a call raises).
//!
//! Environment (optional): `OMNI_REPLAY_SCENE`, `OMNI_REPLAY_TARGETS`
//! (default: the fixture in `tests/fixtures/replay/`), `OMNI_REPLAY_EVERY`
//! (default 60), `OMNI_REPLAY_DIR` (write the Rust frames as
//! `NAME.{txt,cells,size}` plus `params.txt` with the arguments for the C++
//! and Python examples).
#![allow(unsafe_code)]

use std::ffi::CString;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;

use omni_core::{
    render, Camera, Cell, CharacterFrame, EntityPose, LightId, Motion, ObjectId, PointLight,
    SimConfig, Simulation, Vec3,
};
use omni_ffi::*;

/// One target line: step, object, x, y, z, yaw.
type Target = (u64, u32, [f32; 4]);

fn parse_targets(text: &str) -> Vec<Target> {
    let mut lines = text.lines();
    assert_eq!(
        lines.next().map(str::trim),
        Some("omni-pose-targets 1"),
        "header"
    );
    let mut out = Vec::new();
    for line in lines {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(f.len(), 6, "bad line {line:?}");
        let num = |s: &str| s.parse::<f32>().expect("f32");
        out.push((
            f[0].parse().expect("step"),
            f[1].parse().expect("object"),
            [num(f[2]), num(f[3]), num(f[4]), num(f[5])],
        ));
    }
    out
}

#[derive(Debug, Clone, PartialEq)]
struct Snap {
    name: String,
    width: u16,
    height: u16,
    text: String,
    cells: Vec<OmniCell>,
}

impl Snap {
    fn cell_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.cells.len() * 16);
        for c in &self.cells {
            out.push(c.glyph);
            out.extend_from_slice(&c.fg);
            out.extend_from_slice(&c.bg);
            out.push(c.reserved);
            out.extend_from_slice(&c.object.to_le_bytes());
            out.extend_from_slice(&c.depth.to_bits().to_le_bytes());
        }
        out
    }
}

struct Replay {
    scene: PathBuf,
    targets: Vec<Target>,
    steps: u64,
    every: u64,
    /// Unmounted light to move and where.
    lamp: Option<(u32, [f32; 3])>,
    mounted: Option<u32>,
    static_obj: Option<u32>,
}

fn snapshot_at(r: &Replay, n: u64) -> bool {
    n.is_multiple_of(r.every) || n == r.steps
}

fn plan(scene: PathBuf, targets_path: &Path, every: u64) -> Replay {
    let targets = parse_targets(&std::fs::read_to_string(targets_path).expect("targets"));
    let steps = targets.iter().map(|t| t.0).max().map_or(0, |s| s + 1);
    let loaded = omni_scene::load_path(&scene).expect("scene loads");
    let w = &loaded.world;
    let lights = w.lights();
    // The last unmounted light (scene lamps come after the moon).
    let free = (0..lights.len())
        .rev()
        .find(|&i| w.light_mount(LightId(i as u16)).is_none());
    let lamp = free.map(|i| {
        let p = lights[i].pos + Vec3::new(2.0, -1.5, 0.0);
        (i as u32, [p.x, p.y, p.z])
    });
    let mounted = (0..lights.len())
        .find(|&i| w.light_mount(LightId(i as u16)).is_some())
        .map(|i| i as u32);
    let static_obj = w
        .entities()
        .iter()
        .position(|e| !matches!(e.motion, Motion::Driven { .. }))
        .map(|i| i as u32);
    Replay {
        scene,
        targets,
        steps,
        every,
        lamp,
        mounted,
        static_obj,
    }
}

fn run_rust(r: &Replay) -> Vec<Snap> {
    let loaded = omni_scene::load_path(&r.scene).expect("scene loads");
    let style = loaded.desc.background().expect("background");
    let palette = loaded.world.palette();
    let background = Cell {
        glyph: style.glyph,
        fg: palette.get(style.fg).unwrap_or_default(),
        bg: palette.get(style.bg).unwrap_or_default(),
        depth: f32::INFINITY,
        object: None,
    };
    let camera = Camera::new(loaded.desc.camera_desc()).expect("camera");
    let mut frame = CharacterFrame::new(loaded.desc.frame_size()).expect("frame");
    let mut sim = Simulation::new(
        loaded.world,
        SimConfig {
            seed: loaded.desc.seed,
        },
    );
    let mut snaps = Vec::new();
    let mut shot = |name: String, sim: &Simulation| {
        render(sim.world(), &camera, background, &mut frame);
        let size = frame.size();
        snaps.push(Snap {
            name,
            width: size.width,
            height: size.height,
            text: frame.to_text(),
            cells: frame
                .cells()
                .iter()
                .map(|c| OmniCell {
                    glyph: c.glyph,
                    fg: [c.fg.r, c.fg.g, c.fg.b],
                    bg: [c.bg.r, c.bg.g, c.bg.b],
                    reserved: 0,
                    object: c.object.map_or(u32::MAX, |id| id.0),
                    depth: c.depth,
                })
                .collect(),
        });
    };
    shot("r00000".into(), &sim);
    let mut next = 0;
    for k in 0..r.steps {
        while next < r.targets.len() && r.targets[next].0 == k {
            let (_, obj, [x, y, z, yaw]) = r.targets[next];
            let pose = EntityPose {
                pos: Vec3::new(x, y, z),
                yaw,
            };
            sim.set_pose_target(ObjectId(obj), pose).expect("driven");
            next += 1;
        }
        sim.step();
        if snapshot_at(r, k + 1) {
            shot(format!("r{:05}", k + 1), &sim);
        }
    }
    if let Some((i, [x, y, z])) = r.lamp {
        let id = LightId(u16::try_from(i).expect("light"));
        let light = PointLight {
            pos: Vec3::new(x, y, z),
            ..sim.world().lights()[i as usize]
        };
        sim.set_light(id, light).expect("light");
        shot("lamp-moved".into(), &sim);
    }
    let tick = sim.tick();
    if let Some(s) = r.static_obj {
        assert!(sim
            .set_pose_target(ObjectId(s), EntityPose::default())
            .is_err());
    }
    assert!(sim
        .set_pose_target(ObjectId(1_000_000), EntityPose::default())
        .is_err());
    assert_eq!(sim.tick(), tick);
    shot("after-error".into(), &sim);
    snaps
}

fn run_ffi(r: &Replay) -> Vec<Snap> {
    let path = CString::new(r.scene.to_str().expect("UTF-8")).expect("no NUL");
    let ok = |st: OmniStatus| assert_eq!(st, OMNI_OK);
    let mut snaps = Vec::new();
    // SAFETY (whole block): `e` is live from a successful load until the
    // single destroy at the end; out pointers are valid locals.
    unsafe {
        let mut e = null_mut();
        ok(omni_engine_load_scene_path(path.as_ptr(), &mut e));
        let mut shot = |name: String, e: *mut OmniEngine| {
            ok(omni_engine_render(e));
            let (mut w, mut h) = (0u16, 0u16);
            ok(omni_engine_frame_size(e, &mut w, &mut h));
            let mut n = usize::from(w) * usize::from(h);
            let mut cells = vec![OmniCell::default(); n];
            ok(omni_engine_frame_read_cells(
                e,
                cells.as_mut_ptr(),
                n,
                &mut n,
            ));
            let mut len = 0;
            omni_engine_frame_read_text(e, null_mut(), 0, &mut len);
            let mut text = vec![0u8; len];
            ok(omni_engine_frame_read_text(
                e,
                text.as_mut_ptr(),
                len,
                &mut len,
            ));
            snaps.push(Snap {
                name,
                width: w,
                height: h,
                text: String::from_utf8(text).expect("ASCII"),
                cells,
            });
        };
        shot("r00000".into(), e);
        let mut next = 0;
        for k in 0..r.steps {
            while next < r.targets.len() && r.targets[next].0 == k {
                let (_, obj, [x, y, z, yaw]) = r.targets[next];
                ok(omni_engine_set_pose_target(e, obj, x, y, z, yaw));
                next += 1;
            }
            ok(omni_engine_step(e, 1));
            if snapshot_at(r, k + 1) {
                shot(format!("r{:05}", k + 1), e);
            }
        }
        if let Some((i, [x, y, z])) = r.lamp {
            ok(omni_engine_light_set_pos(e, i, x, y, z));
            shot("lamp-moved".into(), e);
        }
        if let Some(m) = r.mounted {
            assert_eq!(
                omni_engine_light_set_pos(e, m, 0.0, 0.0, 0.0),
                OMNI_E_INVALID_ARG
            );
        }
        if let Some(s) = r.static_obj {
            assert_eq!(
                omni_engine_set_pose_target(e, s, 0.0, 0.0, 0.0, 0.0),
                OMNI_E_INVALID_ARG
            );
        }
        assert_eq!(
            omni_engine_set_pose_target(e, 1_000_000, 0.0, 0.0, 0.0, 0.0),
            OMNI_E_NOT_FOUND
        );
        shot("after-error".into(), e);
        omni_engine_destroy(e);
    }
    snaps
}

fn changed(a: &Snap, b: &Snap) -> usize {
    a.cells.iter().zip(&b.cells).filter(|(x, y)| x != y).count()
}

#[test]
fn pose_script_replay_is_identical_through_rust_and_the_c_abi() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/replay");
    let scene = env("OMNI_REPLAY_SCENE").map_or(fixture.join("drive.json"), PathBuf::from);
    let targets = env("OMNI_REPLAY_TARGETS").map_or(fixture.join("drive.targets"), PathBuf::from);
    let every = env("OMNI_REPLAY_EVERY").map_or(60, |v| v.parse().expect("every"));
    let r = plan(scene, &targets, every);
    assert!(r.steps > 0, "empty script");
    let rust = run_rust(&r);
    let ffi = run_ffi(&r);
    assert_eq!(rust.len(), ffi.len());
    for (a, b) in rust.iter().zip(&ffi) {
        assert_eq!(a.name, b.name);
        assert_eq!((a.width, a.height), (b.width, b.height), "{} size", a.name);
        assert_eq!(a.text, b.text, "{} text", a.name);
        assert_eq!(a.cell_bytes(), b.cell_bytes(), "{} cells", a.name);
    }
    // The replay really moves things; errors change nothing.
    let first = &rust[0];
    let last_step = rust
        .iter()
        .rfind(|s| s.name.starts_with('r'))
        .expect("step");
    assert!(changed(first, last_step) > 0, "nothing moved");
    let after = rust.last().expect("after-error");
    let before = &rust[rust.len() - 2];
    assert_eq!(after.cells, before.cells);
    if r.lamp.is_some() {
        assert!(changed(last_step, before) > 0, "lamp move shows");
    }
    let mut effects = format!(
        "scene {}\nsteps {} every {} lamp {:?} mounted {:?} static {:?}\n",
        r.scene.display(),
        r.steps,
        r.every,
        r.lamp,
        r.mounted,
        r.static_obj
    );
    for w in rust.windows(2) {
        let _ = writeln!(
            effects,
            "changed cells {} -> {}: {}",
            w[0].name,
            w[1].name,
            changed(&w[0], &w[1])
        );
    }
    eprint!("{effects}");
    if let Some(dir) = std::env::var_os("OMNI_REPLAY_DIR") {
        let dir = PathBuf::from(dir);
        std::fs::create_dir_all(&dir).expect("out dir");
        for s in &rust {
            let base = dir.join(&s.name);
            std::fs::write(base.with_extension("txt"), &s.text).expect("write");
            std::fs::write(base.with_extension("cells"), s.cell_bytes()).expect("write");
            std::fs::write(
                base.with_extension("size"),
                format!("{} {}\n", s.width, s.height),
            )
            .expect("write");
        }
        let mut params = format!("--every {}", r.every);
        if let Some((i, [x, y, z])) = r.lamp {
            let _ = write!(params, " --lamp {i} {x} {y} {z}");
        }
        if let Some(m) = r.mounted {
            let _ = write!(params, " --mounted {m}");
        }
        if let Some(s) = r.static_obj {
            let _ = write!(params, " --static {s}");
        }
        std::fs::write(dir.join("params.txt"), params + "\n").expect("write");
        std::fs::write(dir.join("effects.txt"), effects).expect("write");
    }
}
