//! F6 parity: one fixed scenario run through the public Rust API
//! (omni_scene + omni_core, no FFI) and through the C ABI must give the
//! same frame size, text and every cell (glyph, fg, bg, object, depth bits)
//! at every stage. The stages are the ones of
//! `bindings/cpp/examples/scene_example.cpp`.
//!
//! Environment (all optional):
//! - `OMNI_PARITY_SCENE`  scene path (default `assets/scenes/spatial-test.json`)
//! - `OMNI_PARITY_OBJECT` controlled entity id (default 4)
//! - `OMNI_PARITY_STEPS`  steps per move phase (default 30)
//! - `OMNI_PARITY_DIR`    if set, writes `rust-<stage>.{txt,cells}` there in
//!   the same format as the C++ example, for byte comparison.
#![allow(unsafe_code)]

use std::ffi::CString;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;

use omni_core::{
    render, Camera, Cell, CharacterFrame, Input, LightId, ObjectId, PointLight, SimConfig,
    Simulation, Vec3,
};
use omni_ffi::*;

const STAGES: [&str; 6] = [
    "0-start",
    "1-moved",
    "2-lamp-off",
    "3-lamp-on",
    "4-panzoom",
    "5-reset",
];

/// A frame reduced to what the C ABI exposes.
#[derive(Debug, Clone, PartialEq)]
struct Snap {
    width: u16,
    height: u16,
    text: String,
    cells: Vec<OmniCell>,
}

impl Snap {
    fn of(frame: &CharacterFrame) -> Self {
        let size = frame.size();
        Self {
            width: size.width,
            height: size.height,
            text: frame.to_text(),
            // Straight from omni_core::Cell, independent of the FFI copy path.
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
        }
    }

    /// Same bytes as `write_frame` in scene_example.cpp.
    fn cells_dump(&self) -> String {
        let mut s = format!("omni-cells v1 {} {}\n", self.width, self.height);
        for c in &self.cells {
            let _ = writeln!(
                s,
                "{} {:02x}{:02x}{:02x} {:02x}{:02x}{:02x} {} {:08x}",
                c.glyph,
                c.fg[0],
                c.fg[1],
                c.fg[2],
                c.bg[0],
                c.bg[1],
                c.bg[2],
                c.object,
                c.depth.to_bits()
            );
        }
        s
    }
}

struct Params {
    scene: PathBuf,
    object: u32,
    steps: u32,
}

fn params() -> Params {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    Params {
        scene: env("OMNI_PARITY_SCENE").map_or_else(
            || repo.join("assets/scenes/spatial-test.json"),
            PathBuf::from,
        ),
        object: env("OMNI_PARITY_OBJECT").map_or(4, |v| v.parse().expect("object id")),
        steps: env("OMNI_PARITY_STEPS").map_or(30, |v| v.parse().expect("steps")),
    }
}

/// The scenario through the public Rust API only.
fn run_rust(p: &Params) -> Vec<Snap> {
    let loaded = omni_scene::load_path(&p.scene).expect("scene loads");
    let style = loaded.desc.background().expect("background");
    let palette = loaded.world.palette();
    let background = Cell {
        glyph: style.glyph,
        fg: palette.get(style.fg).unwrap_or_default(),
        bg: palette.get(style.bg).unwrap_or_default(),
        depth: f32::INFINITY,
        object: None,
    };
    let mut camera = Camera::new(loaded.desc.camera_desc()).expect("camera");
    let mut frame = CharacterFrame::new(loaded.desc.frame_size()).expect("frame");
    let mut sim = Simulation::new(
        loaded.world,
        SimConfig {
            seed: loaded.desc.seed,
        },
    );
    let mut snaps = Vec::new();
    let mut shot = |sim: &Simulation, camera: &Camera, snaps: &mut Vec<Snap>| {
        render(sim.world(), camera, background, &mut frame);
        snaps.push(Snap::of(&frame));
    };
    let lights = sim.world().lights().len();
    let set_light = |sim: &mut Simulation, enabled: bool, intensity: f32| {
        if lights > 0 {
            let light = PointLight {
                enabled,
                intensity,
                ..sim.world().lights()[0]
            };
            sim.set_light(LightId(0), light).expect("light");
        }
    };

    shot(&sim, &camera, &mut snaps);
    for _ in 0..p.steps {
        sim.step();
    }
    sim.set_input(
        ObjectId(p.object),
        Input {
            move_dir: Vec3::new(1.0, 0.5, 0.0),
        },
    )
    .expect("controlled object");
    for _ in 0..p.steps {
        sim.step();
    }
    shot(&sim, &camera, &mut snaps);
    set_light(&mut sim, false, 1.0);
    shot(&sim, &camera, &mut snaps);
    set_light(&mut sim, true, 2.0);
    shot(&sim, &camera, &mut snaps);
    camera.pan(4.0, -2.0);
    camera.zoom(1.25);
    shot(&sim, &camera, &mut snaps);
    camera.reset();
    shot(&sim, &camera, &mut snaps);
    snaps
}

/// The scenario through the C ABI.
fn run_ffi(p: &Params) -> Vec<Snap> {
    let path = CString::new(p.scene.to_str().expect("UTF-8 path")).expect("no NUL");
    let mut e = null_mut();
    let ok = |s: OmniStatus| assert_eq!(s, OMNI_OK);
    // SAFETY (whole block): `e` is a live handle from a successful load,
    // destroyed once at the end; all out pointers are valid locals.
    unsafe {
        ok(omni_engine_load_scene_path(path.as_ptr(), &mut e));
        let snap = |e: *mut OmniEngine| {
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
            assert_eq!(
                omni_engine_frame_read_text(e, null_mut(), 0, &mut len),
                OMNI_E_BUFFER_TOO_SMALL
            );
            let mut text = vec![0u8; len];
            ok(omni_engine_frame_read_text(
                e,
                text.as_mut_ptr(),
                len,
                &mut len,
            ));
            Snap {
                width: w,
                height: h,
                text: String::from_utf8(text).expect("ASCII"),
                cells,
            }
        };
        let mut lights = 0;
        ok(omni_engine_light_count(e, &mut lights));
        let mut snaps = vec![snap(e)];
        ok(omni_engine_step(e, p.steps));
        ok(omni_engine_set_input(e, p.object, 1.0, 0.5, 0.0));
        ok(omni_engine_step(e, p.steps));
        ok(omni_engine_render(e));
        snaps.push(snap(e));
        if lights > 0 {
            ok(omni_engine_light_set(e, 0, 0, 1.0));
        }
        ok(omni_engine_render(e));
        snaps.push(snap(e));
        if lights > 0 {
            ok(omni_engine_light_set(e, 0, 1, 2.0));
        }
        ok(omni_engine_render(e));
        snaps.push(snap(e));
        ok(omni_engine_camera_pan(e, 4.0, -2.0));
        ok(omni_engine_camera_zoom(e, 1.25));
        ok(omni_engine_render(e));
        snaps.push(snap(e));
        ok(omni_engine_camera_reset(e));
        ok(omni_engine_render(e));
        snaps.push(snap(e));
        omni_engine_destroy(e);
        snaps
    }
}

fn changed_cells(a: &Snap, b: &Snap) -> usize {
    a.cells.iter().zip(&b.cells).filter(|(x, y)| x != y).count()
}

#[test]
fn rust_api_and_c_abi_give_identical_frames() {
    let p = params();
    let rust = run_rust(&p);
    let ffi = run_ffi(&p);
    assert_eq!(rust.len(), STAGES.len());
    for ((stage, r), f) in STAGES.iter().zip(&rust).zip(&ffi) {
        assert_eq!((r.width, r.height), (f.width, f.height), "{stage} size");
        assert_eq!(r.text, f.text, "{stage} text");
        assert_eq!(r.cells.len(), f.cells.len(), "{stage} cell count");
        for (i, (a, b)) in r.cells.iter().zip(&f.cells).enumerate() {
            assert_eq!(
                a.depth.to_bits(),
                b.depth.to_bits(),
                "{stage} cell {i} depth"
            );
            assert_eq!(a, b, "{stage} cell {i}");
        }
        assert_eq!(r.cells_dump(), f.cells_dump(), "{stage} dump");
    }

    // The scenario really exercises movement and the camera.
    assert!(
        changed_cells(&rust[0], &rust[1]) > 0,
        "movement changes the frame"
    );
    assert!(
        changed_cells(&rust[3], &rust[4]) > 0,
        "pan/zoom changes the frame"
    );
    assert_eq!(rust[5], rust[3], "reset restores the pre-pan view");

    let mut summary = format!(
        "scene {}\nobject {} steps {}\n",
        p.scene.display(),
        p.object,
        p.steps
    );
    for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 4), (3, 5)] {
        let _ = writeln!(
            summary,
            "changed cells {} -> {}: {}",
            STAGES[a],
            STAGES[b],
            changed_cells(&rust[a], &rust[b])
        );
    }
    eprint!("{summary}");

    if let Some(dir) = std::env::var_os("OMNI_PARITY_DIR") {
        let dir = PathBuf::from(dir);
        std::fs::create_dir_all(&dir).expect("out dir");
        for (stage, r) in STAGES.iter().zip(&rust) {
            std::fs::write(dir.join(format!("rust-{stage}.txt")), &r.text).expect("write");
            std::fs::write(dir.join(format!("rust-{stage}.cells")), r.cells_dump()).expect("write");
        }
        std::fs::write(dir.join("rust-effects.txt"), summary).expect("write");
    }
}
