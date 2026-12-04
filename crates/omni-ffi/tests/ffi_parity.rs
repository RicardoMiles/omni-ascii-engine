//! F6 parity: the shared binding scenario (stages of
//! `bindings/cpp/examples/scene_example.cpp` and
//! `bindings/python/examples/run_scene.py`) run through the public Rust API
//! (omni_scene + omni_core, no FFI) and through the C ABI must give the
//! same frame size, text and every cell (glyph, fg, bg, object, depth bits)
//! at every stage.
//!
//! Environment (all optional):
//! - `OMNI_PARITY_SCENE` scene path (default: both `assets/scenes/spatial-test.json`
//!   and the v2 `uses` + light fixture `crates/omni-desktop/tests/fixtures/v2-uses/scenes/lantern.json`)
//! - `OMNI_PARITY_STEPS` steps (default 60)
//! - `OMNI_PARITY_LIGHT` light switched off and on in the lamp stages: an
//!   index or a scene light `id` such as `lamp-door` (default 0, which is
//!   `moon` in lantern-lane and hill-corner)
//! - `OMNI_PARITY_DIR`   if set (with one scene), writes the Rust frames as
//!   `NAME.{txt,cells,size}` there, plus `params.txt` (arguments for the C++
//!   example: controlled ids, light index and its intensity) and `effects.txt`.
#![allow(unsafe_code)]

use std::ffi::CString;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;

use omni_core::{
    render, Camera, Cell, CharacterFrame, Input, LightId, Motion, ObjectId, PointLight, SimConfig,
    Simulation, Vec3,
};
use omni_ffi::*;

const MOVE: [f32; 3] = [1.0, 0.0, 0.0];
const PAN: [f32; 2] = [4.0, -2.0];
const ZOOM: f32 = 1.5;

/// A frame reduced to what the C ABI exposes.
#[derive(Debug, Clone, PartialEq)]
struct Snap {
    name: &'static str,
    width: u16,
    height: u16,
    text: String,
    cells: Vec<OmniCell>,
}

impl Snap {
    fn of(name: &'static str, frame: &CharacterFrame) -> Self {
        let size = frame.size();
        Self {
            name,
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

    /// Canonical record bytes (little-endian, 16 per cell), the format of
    /// the C++ and Python `.cells` files.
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

struct Scenario {
    scene: PathBuf,
    steps: u32,
    ids: Vec<u32>,
    /// Light index switched in the lamp stages.
    light: u32,
    intensity: Option<f32>,
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `light` is an index or a scene light id; ids are looked up in the
/// scene's own `lights` array, whose order is the ABI light index.
fn light_index(loaded: &omni_scene::LoadedScene, light: Option<&str>) -> u32 {
    let Some(light) = light else { return 0 };
    if let Ok(i) = light.parse::<u32>() {
        return i;
    }
    let i = loaded
        .desc
        .lights
        .iter()
        .position(|l| l.id.as_deref() == Some(light))
        .unwrap_or_else(|| panic!("no light with id {light:?}"));
    u32::try_from(i).expect("index")
}

fn scenario(scene: PathBuf, steps: u32, light: Option<&str>) -> Scenario {
    let loaded = omni_scene::load_path(&scene).expect("scene loads");
    let ids = loaded
        .world
        .entities()
        .iter()
        .enumerate()
        .filter(|(_, e)| matches!(e.motion, Motion::Controlled { .. }))
        .map(|(i, _)| u32::try_from(i).expect("id"))
        .collect();
    let light = light_index(&loaded, light);
    let lights = loaded.world.lights();
    assert!(
        lights.is_empty() || (light as usize) < lights.len(),
        "light {light} out of range ({} lights)",
        lights.len()
    );
    let intensity = lights.get(light as usize).map(|l| l.intensity);
    Scenario {
        scene,
        steps,
        ids,
        light,
        intensity,
    }
}

/// The scenario through the public Rust API only. Also returns the start
/// frame for the movement check.
fn run_rust(s: &Scenario) -> (Snap, Vec<Snap>) {
    let loaded = omni_scene::load_path(&s.scene).expect("scene loads");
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
    let mut shot = |name, sim: &Simulation, camera: &Camera| {
        render(sim.world(), camera, background, &mut frame);
        Snap::of(name, &frame)
    };
    let start = shot("start", &sim, &camera);
    let mut snaps = Vec::new();
    for &id in &s.ids {
        let input = Input {
            move_dir: Vec3::from(MOVE),
        };
        sim.set_input(ObjectId(id), input).expect("controlled");
    }
    for _ in 0..s.steps {
        sim.step();
    }
    snaps.push(shot("moved", &sim, &camera));
    if let Some(intensity) = s.intensity {
        let set = |sim: &mut Simulation, enabled| {
            let light = PointLight {
                enabled,
                intensity,
                ..sim.world().lights()[s.light as usize]
            };
            sim.set_light(LightId(u16::try_from(s.light).expect("light index")), light)
                .expect("light");
        };
        set(&mut sim, false);
        snaps.push(shot("lamp-off", &sim, &camera));
        set(&mut sim, true);
        snaps.push(shot("lamp-on", &sim, &camera));
    }
    camera.pan(PAN[0], PAN[1]);
    snaps.push(shot("pan", &sim, &camera));
    camera.zoom(ZOOM);
    snaps.push(shot("zoom", &sim, &camera));
    camera.reset();
    snaps.push(shot("reset", &sim, &camera));
    // The unknown-id error changes nothing in the Rust API either.
    assert!(sim
        .set_input(ObjectId(1_000_000), Input::default())
        .is_err());
    snaps.push(shot("after-error", &sim, &camera));
    (start, snaps)
}

/// The scenario through the C ABI.
fn run_ffi(s: &Scenario) -> Vec<Snap> {
    let path = CString::new(s.scene.to_str().expect("UTF-8 path")).expect("no NUL");
    let mut e = null_mut();
    let ok = |st: OmniStatus| assert_eq!(st, OMNI_OK);
    // SAFETY (whole block): `e` is a live handle from a successful load,
    // destroyed once at the end; all out pointers are valid locals.
    unsafe {
        ok(omni_engine_load_scene_path(path.as_ptr(), &mut e));
        let snap = |name, e: *mut OmniEngine| {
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
                name,
                width: w,
                height: h,
                text: String::from_utf8(text).expect("ASCII"),
                cells,
            }
        };
        let mut snaps = Vec::new();
        for &id in &s.ids {
            ok(omni_engine_set_input(e, id, MOVE[0], MOVE[1], MOVE[2]));
        }
        ok(omni_engine_step(e, s.steps));
        snaps.push(snap("moved", e));
        if let Some(intensity) = s.intensity {
            ok(omni_engine_light_set(e, s.light, 0, intensity));
            snaps.push(snap("lamp-off", e));
            ok(omni_engine_light_set(e, s.light, 1, intensity));
            snaps.push(snap("lamp-on", e));
        }
        ok(omni_engine_camera_pan(e, PAN[0], PAN[1]));
        snaps.push(snap("pan", e));
        ok(omni_engine_camera_zoom(e, ZOOM));
        snaps.push(snap("zoom", e));
        ok(omni_engine_camera_reset(e));
        snaps.push(snap("reset", e));
        assert_eq!(
            omni_engine_set_input(e, 1_000_000, 1.0, 0.0, 0.0),
            OMNI_E_NOT_FOUND
        );
        snaps.push(snap("after-error", e));
        omni_engine_destroy(e);
        snaps
    }
}

fn changed(a: &Snap, b: &Snap) -> usize {
    a.cells.iter().zip(&b.cells).filter(|(x, y)| x != y).count()
}

fn find<'a>(snaps: &'a [Snap], name: &str) -> &'a Snap {
    snaps.iter().find(|s| s.name == name).expect("stage")
}

fn check(s: &Scenario) -> (Vec<Snap>, String) {
    let (start, rust) = run_rust(s);
    let ffi = run_ffi(s);
    assert_eq!(rust.len(), ffi.len());
    for (r, f) in rust.iter().zip(&ffi) {
        let stage = r.name;
        assert_eq!(stage, f.name);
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
        assert_eq!(r.cell_bytes(), f.cell_bytes(), "{stage} bytes");
    }

    // The scenario really exercises the camera, and reset/after-error restore.
    let before_pan = if s.intensity.is_some() {
        "lamp-on"
    } else {
        "moved"
    };
    assert!(changed(find(&rust, before_pan), find(&rust, "pan")) > 0);
    assert!(changed(find(&rust, "pan"), find(&rust, "zoom")) > 0);
    assert_eq!(find(&rust, "reset").cells, find(&rust, before_pan).cells);
    assert_eq!(find(&rust, "after-error").cells, find(&rust, "reset").cells);
    if !s.ids.is_empty() {
        assert!(changed(&start, find(&rust, "moved")) > 0, "movement shows");
    }

    let mut effects = format!(
        "scene {}\nsteps {} move {MOVE:?} pan {PAN:?} zoom {ZOOM} ids {:?} light{} intensity {:?}\n",
        s.scene.display(),
        s.steps,
        s.ids,
        s.light,
        s.intensity
    );
    let mut line = |a: &Snap, b: &Snap| {
        let _ = writeln!(
            effects,
            "changed cells {} -> {}: {}",
            a.name,
            b.name,
            changed(a, b)
        );
    };
    line(&start, find(&rust, "moved"));
    if s.intensity.is_some() {
        line(find(&rust, "moved"), find(&rust, "lamp-off"));
        line(find(&rust, "lamp-off"), find(&rust, "lamp-on"));
    }
    line(find(&rust, before_pan), find(&rust, "pan"));
    line(find(&rust, "pan"), find(&rust, "zoom"));
    line(find(&rust, before_pan), find(&rust, "reset"));
    line(find(&rust, "reset"), find(&rust, "after-error"));
    (rust, effects)
}

#[test]
fn rust_api_and_c_abi_give_identical_frames() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let steps = env("OMNI_PARITY_STEPS").map_or(60, |v| v.parse().expect("steps"));
    let scenes = match env("OMNI_PARITY_SCENE") {
        Some(p) => vec![PathBuf::from(p)],
        None => vec![
            repo().join("assets/scenes/spatial-test.json"),
            repo().join("crates/omni-desktop/tests/fixtures/v2-uses/scenes/lantern.json"),
        ],
    };
    let light = env("OMNI_PARITY_LIGHT");
    for scene in scenes {
        let s = scenario(scene, steps, light.as_deref());
        let (rust, effects) = check(&s);
        eprint!("{effects}");
        if let Some(dir) = std::env::var_os("OMNI_PARITY_DIR") {
            let dir = PathBuf::from(dir);
            std::fs::create_dir_all(&dir).expect("out dir");
            for r in &rust {
                let base = dir.join(r.name);
                std::fs::write(base.with_extension("txt"), &r.text).expect("write");
                std::fs::write(base.with_extension("cells"), r.cell_bytes()).expect("write");
                std::fs::write(
                    base.with_extension("size"),
                    format!("{} {}\n", r.width, r.height),
                )
                .expect("write");
            }
            let ids: Vec<String> = s.ids.iter().map(u32::to_string).collect();
            let mut params = format!("--steps {}", s.steps);
            if !ids.is_empty() {
                let _ = write!(params, " --ids {}", ids.join(","));
            }
            if s.light != 0 {
                let _ = write!(params, " --light {}", s.light);
            }
            if let Some(i) = s.intensity {
                let _ = write!(params, " --intensity {i}");
            }
            std::fs::write(dir.join("params.txt"), params + "\n").expect("write");
            std::fs::write(dir.join("effects.txt"), effects).expect("write");
        }
    }
}
