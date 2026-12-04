//! C ABI v1 behaviour through the exported symbols: happy path, invalid
//! input, buffer sizing, null-safe destroy, determinism and repeated
//! create/destroy.
#![allow(unsafe_code)]

use std::ffi::{CStr, CString};
use std::ptr::{null, null_mut};

use omni_ffi::*;

const SCENE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/scenes/spatial-test.json"
);
/// `player-on-deck`, the controlled entity of spatial-test.json.
const PLAYER: u32 = 4;

fn last_error() -> String {
    let mut needed = 0usize;
    // SAFETY: null buffer with len 0 is a documented size query.
    let s = unsafe { omni_last_error_message(null_mut(), 0, &mut needed) };
    assert_eq!(s, OMNI_E_BUFFER_TOO_SMALL);
    let mut buf = vec![0u8; needed];
    // SAFETY: `buf` is valid for `needed` bytes.
    let s = unsafe { omni_last_error_message(buf.as_mut_ptr().cast(), buf.len(), &mut needed) };
    assert_eq!(s, OMNI_OK);
    CStr::from_bytes_with_nul(&buf)
        .expect("NUL-terminated")
        .to_str()
        .expect("UTF-8")
        .to_owned()
}

struct Engine(*mut OmniEngine);

impl Engine {
    fn load(path: &str) -> Result<Self, (OmniStatus, String)> {
        let c = CString::new(path).expect("no NUL");
        let mut out = null_mut();
        // SAFETY: `c` is NUL-terminated, `out` is a valid pointer slot.
        let s = unsafe { omni_engine_load_scene_path(c.as_ptr(), &mut out) };
        if s == OMNI_OK {
            assert!(!out.is_null());
            Ok(Self(out))
        } else {
            assert!(out.is_null(), "out must be null on failure");
            Err((s, last_error()))
        }
    }

    fn text(&self) -> String {
        let mut needed = 0;
        // SAFETY: live handle, size query.
        let s = unsafe { omni_engine_frame_read_text(self.0, null_mut(), 0, &mut needed) };
        assert_eq!(s, OMNI_E_BUFFER_TOO_SMALL);
        let mut buf = vec![0u8; needed];
        // SAFETY: `buf` valid for `needed` bytes.
        let s =
            unsafe { omni_engine_frame_read_text(self.0, buf.as_mut_ptr(), needed, &mut needed) };
        assert_eq!(s, OMNI_OK);
        String::from_utf8(buf).expect("ASCII")
    }

    fn cells(&self) -> Vec<OmniCell> {
        let (mut w, mut h) = (0u16, 0u16);
        // SAFETY: live handle, valid out pointers.
        assert_eq!(
            unsafe { omni_engine_frame_size(self.0, &mut w, &mut h) },
            OMNI_OK
        );
        let n = usize::from(w) * usize::from(h);
        let mut cells = vec![OmniCell::default(); n];
        let mut written = 0;
        // SAFETY: `cells` valid for `n` writes.
        let s =
            unsafe { omni_engine_frame_read_cells(self.0, cells.as_mut_ptr(), n, &mut written) };
        assert_eq!(s, OMNI_OK);
        assert_eq!(written, n);
        cells
    }

    fn ok(&self, s: OmniStatus) {
        assert_eq!(s, OMNI_OK, "{}", last_error());
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        // SAFETY: handle from a load, destroyed once.
        unsafe { omni_engine_destroy(self.0) };
    }
}

#[test]
fn happy_path_matches_the_rust_api() {
    let e = Engine::load(SCENE).expect("loads");
    // SAFETY (all calls below): `e.0` is a live handle; out pointers are locals.
    e.ok(unsafe { omni_engine_step(e.0, 30) });
    e.ok(unsafe { omni_engine_set_input(e.0, PLAYER, 1.0, 0.0, 0.0) });
    e.ok(unsafe { omni_engine_step(e.0, 30) });
    let mut tick = 0;
    e.ok(unsafe { omni_engine_tick(e.0, &mut tick) });
    assert_eq!(tick, 60);
    let mut lights = 99;
    e.ok(unsafe { omni_engine_light_count(e.0, &mut lights) });
    assert_eq!(lights, 0, "spatial-test is a v1 scene without lights");
    e.ok(unsafe { omni_engine_render(e.0) });
    let text = e.text();
    let cells = e.cells();

    // Same steps through the public Rust API.
    let loaded = omni_scene::load_path(std::path::Path::new(SCENE)).expect("loads");
    let style = loaded.desc.background().expect("bg");
    let palette = loaded.world.palette();
    let bg = omni_core::Cell {
        glyph: style.glyph,
        fg: palette.get(style.fg).unwrap_or_default(),
        bg: palette.get(style.bg).unwrap_or_default(),
        depth: f32::INFINITY,
        object: None,
    };
    let mut sim = omni_core::Simulation::new(
        loaded.world.clone(),
        omni_core::SimConfig {
            seed: loaded.desc.seed,
        },
    );
    for _ in 0..30 {
        sim.step();
    }
    sim.set_input(
        omni_core::ObjectId(PLAYER),
        omni_core::Input {
            move_dir: omni_core::Vec3::X,
        },
    )
    .expect("controlled");
    for _ in 0..30 {
        sim.step();
    }
    let camera = omni_core::Camera::new(loaded.desc.camera_desc()).expect("camera");
    let mut frame = omni_core::CharacterFrame::new(loaded.desc.frame_size()).expect("frame");
    omni_core::render(sim.world(), &camera, bg, &mut frame);
    assert_eq!(text, frame.to_text());
    let expected: Vec<OmniCell> = frame.cells().iter().map(OmniCell::from).collect();
    assert_eq!(cells.len(), expected.len());
    for (i, (a, b)) in cells.iter().zip(&expected).enumerate() {
        assert_eq!(a.depth.to_bits(), b.depth.to_bits(), "cell {i} depth");
        assert_eq!(a, b, "cell {i}");
    }
    assert!(
        cells.iter().any(|c| c.object == PLAYER),
        "player is visible"
    );
}

#[test]
fn load_reports_io_scene_and_argument_errors() {
    let (s, msg) = Engine::load("/no/such/dir/scene.json")
        .err()
        .expect("fails");
    assert_eq!(s, OMNI_E_IO);
    assert!(msg.contains("/no/such/dir/scene.json"), "{msg}");

    let (s, _) = Engine::load("").err().expect("fails");
    assert_eq!(s, OMNI_E_INVALID_ARG);

    let mut out = null_mut();
    // SAFETY: null path is a documented error.
    assert_eq!(
        unsafe { omni_engine_load_scene_path(null(), &mut out) },
        OMNI_E_NULL
    );
    assert!(out.is_null());
    let c = CString::new(SCENE).expect("no NUL");
    // SAFETY: null out is a documented error.
    assert_eq!(
        unsafe { omni_engine_load_scene_path(c.as_ptr(), null_mut()) },
        OMNI_E_NULL
    );

    let bad_utf8 = [0x66u8, 0xff, 0x00];
    // SAFETY: NUL-terminated byte string.
    let s = unsafe { omni_engine_load_scene_path(bad_utf8.as_ptr().cast(), &mut out) };
    assert_eq!(s, OMNI_E_INVALID_ARG);

    for (json, want) in [
        (&b"{not json"[..], OMNI_E_SCENE),
        (&br#"{"schema":"nope","version":1}"#[..], OMNI_E_SCENE),
        (&[0xc3u8, 0x28][..], OMNI_E_INVALID_ARG),
    ] {
        // SAFETY: `json` valid for its length.
        let s = unsafe { omni_engine_load_scene_json(json.as_ptr(), json.len(), &mut out) };
        assert_eq!(s, want, "{}", last_error());
        assert!(out.is_null());
        assert!(!last_error().is_empty());
    }
    // SAFETY: null json is a documented error.
    assert_eq!(
        unsafe { omni_engine_load_scene_json(null(), 0, &mut out) },
        OMNI_E_NULL
    );
}

#[test]
fn load_from_json_equals_load_from_path() {
    let text = std::fs::read(SCENE).expect("read");
    let mut out = null_mut();
    // SAFETY: `text` valid for its length, `out` a valid slot.
    let s = unsafe { omni_engine_load_scene_json(text.as_ptr(), text.len(), &mut out) };
    assert_eq!(s, OMNI_OK, "{}", last_error());
    let a = Engine(out);
    let b = Engine::load(SCENE).expect("loads");
    assert_eq!(a.text(), b.text());
    assert_eq!(a.cells(), b.cells());
}

#[test]
fn bad_arguments_are_rejected_and_the_engine_recovers() {
    let e = Engine::load(SCENE).expect("loads");
    let before = e.text();
    // SAFETY (all calls): live handle.
    let s = unsafe { omni_engine_set_input(e.0, 9999, 1.0, 0.0, 0.0) };
    assert_eq!(s, OMNI_E_NOT_FOUND);
    assert!(last_error().contains("unknown object"), "{}", last_error());
    assert_eq!(
        unsafe { omni_engine_set_input(e.0, 0, 1.0, 0.0, 0.0) },
        OMNI_E_INVALID_ARG
    );
    assert_eq!(
        unsafe { omni_engine_set_input(e.0, PLAYER, f32::NAN, 0.0, 0.0) },
        OMNI_E_INVALID_ARG
    );
    assert_eq!(
        unsafe { omni_engine_camera_pan(e.0, f32::INFINITY, 0.0) },
        OMNI_E_INVALID_ARG
    );
    assert_eq!(
        unsafe { omni_engine_camera_zoom(e.0, f32::NAN) },
        OMNI_E_INVALID_ARG
    );
    assert_eq!(
        unsafe { omni_engine_camera_zoom(e.0, 0.0) },
        OMNI_E_INVALID_ARG
    );
    assert_eq!(
        unsafe { omni_engine_light_set(e.0, 0, 1, 1.0) },
        OMNI_E_NOT_FOUND
    );
    assert_eq!(
        unsafe { omni_engine_light_set(e.0, u32::MAX, 1, 1.0) },
        OMNI_E_NOT_FOUND
    );
    // Recovery: nothing changed, the engine still works.
    e.ok(unsafe { omni_engine_render(e.0) });
    assert_eq!(e.text(), before);
    e.ok(unsafe { omni_engine_set_input(e.0, PLAYER, 0.0, 1.0, 0.0) });
}

#[test]
fn null_engine_is_reported_everywhere() {
    let mut u = 0u64;
    let mut c = 0u32;
    let (mut w, mut h) = (0u16, 0u16);
    let mut n = 0usize;
    // SAFETY: a null handle is a documented error for every function.
    unsafe {
        assert_eq!(omni_engine_step(null_mut(), 1), OMNI_E_NULL);
        assert_eq!(omni_engine_tick(null(), &mut u), OMNI_E_NULL);
        assert_eq!(
            omni_engine_set_input(null_mut(), 0, 0.0, 0.0, 0.0),
            OMNI_E_NULL
        );
        assert_eq!(omni_engine_camera_pan(null_mut(), 0.0, 0.0), OMNI_E_NULL);
        assert_eq!(omni_engine_camera_zoom(null_mut(), 1.0), OMNI_E_NULL);
        assert_eq!(omni_engine_camera_reset(null_mut()), OMNI_E_NULL);
        assert_eq!(omni_engine_light_count(null(), &mut c), OMNI_E_NULL);
        assert_eq!(omni_engine_light_set(null_mut(), 0, 1, 1.0), OMNI_E_NULL);
        assert_eq!(omni_engine_render(null_mut()), OMNI_E_NULL);
        assert_eq!(omni_engine_frame_size(null(), &mut w, &mut h), OMNI_E_NULL);
        assert_eq!(
            omni_engine_frame_read_cells(null(), null_mut(), 0, &mut n),
            OMNI_E_NULL
        );
        assert_eq!(
            omni_engine_frame_read_text(null(), null_mut(), 0, &mut n),
            OMNI_E_NULL
        );
        omni_engine_destroy(null_mut());
        omni_engine_destroy(null_mut());
    }
    assert_eq!(last_error(), "engine is null");
    let e = Engine::load(SCENE).expect("loads");
    // SAFETY: live handle, null out pointers are documented errors.
    unsafe {
        assert_eq!(omni_engine_tick(e.0, null_mut()), OMNI_E_NULL);
        assert_eq!(omni_engine_light_count(e.0, null_mut()), OMNI_E_NULL);
        assert_eq!(omni_engine_frame_size(e.0, null_mut(), &mut h), OMNI_E_NULL);
        assert_eq!(
            omni_engine_frame_read_text(e.0, null_mut(), 10, &mut n),
            OMNI_E_BUFFER_TOO_SMALL
        );
        let mut big = vec![0u8; n];
        assert_eq!(
            omni_engine_frame_read_text(e.0, null_mut(), big.len(), &mut n),
            OMNI_E_NULL
        );
        assert_eq!(
            omni_engine_frame_read_text(e.0, big.as_mut_ptr(), big.len(), null_mut()),
            OMNI_OK
        );
    }
}

#[test]
fn too_small_buffers_report_size_and_write_nothing() {
    let e = Engine::load(SCENE).expect("loads");
    let full = e.text();
    assert_eq!(full.len(), 160 * 90 + 90);
    let mut buf = vec![0xAAu8; full.len() - 1];
    let mut needed = 0;
    // SAFETY: `buf` valid for its length.
    let s = unsafe { omni_engine_frame_read_text(e.0, buf.as_mut_ptr(), buf.len(), &mut needed) };
    assert_eq!(s, OMNI_E_BUFFER_TOO_SMALL);
    assert_eq!(needed, full.len());
    assert!(buf.iter().all(|&b| b == 0xAA), "nothing written");
    assert!(last_error().contains("needed"));

    let sentinel = OmniCell {
        glyph: b'#',
        object: 77,
        ..OmniCell::default()
    };
    let mut cells = vec![sentinel; 100];
    let mut written = 0;
    // SAFETY: `cells` valid for 100 writes.
    let s = unsafe { omni_engine_frame_read_cells(e.0, cells.as_mut_ptr(), 100, &mut written) };
    assert_eq!(s, OMNI_E_BUFFER_TOO_SMALL);
    assert_eq!(written, 160 * 90);
    assert!(cells.iter().all(|c| *c == sentinel), "nothing written");

    // A too-small last-error buffer keeps the stored message.
    let before = last_error();
    let mut tiny = [0x55u8; 2];
    let mut need = 0;
    // SAFETY: `tiny` valid for 2 bytes.
    let s = unsafe { omni_last_error_message(tiny.as_mut_ptr().cast(), 2, &mut need) };
    assert_eq!(s, OMNI_E_BUFFER_TOO_SMALL);
    assert_eq!(need, before.len() + 1);
    assert_eq!(tiny, [0x55, 0x55]);
    assert_eq!(last_error(), before);
}

#[test]
fn camera_pan_zoom_reset_change_and_restore_the_frame() {
    let e = Engine::load(SCENE).expect("loads");
    let start = e.cells();
    // SAFETY (all calls): live handle.
    e.ok(unsafe { omni_engine_camera_pan(e.0, 6.0, -3.0) });
    e.ok(unsafe { omni_engine_render(e.0) });
    let panned = e.cells();
    assert_ne!(panned, start);
    e.ok(unsafe { omni_engine_camera_zoom(e.0, 1.5) });
    e.ok(unsafe { omni_engine_render(e.0) });
    assert_ne!(e.cells(), panned);
    e.ok(unsafe { omni_engine_camera_reset(e.0) });
    e.ok(unsafe { omni_engine_render(e.0) });
    assert_eq!(e.cells(), start);
}

#[test]
fn same_steps_give_the_same_frame() {
    let run = || {
        let e = Engine::load(SCENE).expect("loads");
        // SAFETY (all calls): live handle.
        e.ok(unsafe { omni_engine_set_input(e.0, PLAYER, 1.0, 0.5, 0.0) });
        e.ok(unsafe { omni_engine_step(e.0, 90) });
        e.ok(unsafe { omni_engine_render(e.0) });
        (e.text(), e.cells())
    };
    let a = run();
    let b = run();
    assert_eq!(a.0, b.0);
    assert_eq!(a.1, b.1);
    let start = Engine::load(SCENE).expect("loads").text();
    assert_ne!(a.0, start, "stepping moved something");
}

#[test]
fn repeated_create_render_destroy() {
    for _ in 0..50 {
        let e = Engine::load(SCENE).expect("loads");
        // SAFETY: live handle.
        e.ok(unsafe { omni_engine_step(e.0, 2) });
        e.ok(unsafe { omni_engine_render(e.0) });
        drop(e);
    }
}

#[test]
fn errors_are_per_thread() {
    let _ = Engine::load("/no/such/file.json");
    let here = last_error();
    let there = std::thread::spawn(last_error).join().expect("thread");
    assert!(here.contains("/no/such/file.json"));
    assert_eq!(there, "");
}

/// A v3 scene with one driven car (entity 1) and a mounted spot lamp.
const DRIVEN_SCENE: &str = r##"{
  "schema": "omni-scene", "version": 3, "name": "abi-r1",
  "world": { "min": [-20, -20, -1], "max": [20, 20, 6] },
  "palette": ["#000000", "#ffffff"],
  "materials": [ { "id": "m", "top": { "glyph": "#", "fg": 1, "bg": 0 },
    "side_x": { "glyph": "|", "fg": 1, "bg": 0 }, "side_y": { "glyph": "-", "fg": 1, "bg": 0 } } ],
  "entities": [
    { "id": "ground", "material": "m", "min": [-20, -20, -1], "max": [20, 20, 0], "kind": "decor" },
    { "id": "car", "material": "m", "min": [-2, -1, 0], "max": [2, 1, 1],
      "motion": { "type": "driven", "speed": 3, "turn_rate_deg": 90 } } ],
  "lights": [ { "id": "lamp", "pos": [0, 0, 0], "color": "#ffffff", "intensity": 4, "radius": 9,
    "mount": { "entity": "car", "offset": [2, 0, 0.5] },
    "spot": { "dir": [1, 0, -0.3], "inner_deg": 15, "outer_deg": 30 } },
    { "id": "free", "pos": [5, 5, 3], "color": "#ffffff", "intensity": 1, "radius": 6 } ]
}"##;

#[test]
fn revision_1_pose_calls() {
    assert_eq!(omni_abi_version(), 1);
    assert_eq!(omni_abi_revision(), 1);
    assert_eq!(std::mem::size_of::<OmniPose>(), 16);
    let mut out = null_mut();
    // SAFETY: valid UTF-8 buffer and length, valid out slot.
    let s =
        unsafe { omni_engine_load_scene_json(DRIVEN_SCENE.as_ptr(), DRIVEN_SCENE.len(), &mut out) };
    assert_eq!(s, OMNI_OK, "{}", last_error());
    let e = Engine(out);
    let mut p = OmniPose::default();
    // SAFETY: live handle, valid out pointer.
    e.ok(unsafe { omni_engine_entity_pose(e.0, 1, &mut p) });
    assert_eq!((p.x, p.y, p.z, p.yaw), (0.0, 0.0, 0.0, 0.0));
    let start = e.text();
    // SAFETY: live handle.
    e.ok(unsafe {
        omni_engine_set_pose_target(e.0, 1, 0.0, 3.0, 0.0, std::f32::consts::FRAC_PI_2)
    });
    // SAFETY: live handle.
    e.ok(unsafe { omni_engine_step(e.0, 120) });
    // SAFETY: live handle, valid out pointer.
    e.ok(unsafe { omni_engine_entity_pose(e.0, 1, &mut p) });
    assert!(
        (p.y - 3.0).abs() < 1e-3 && (p.yaw - std::f32::consts::FRAC_PI_2).abs() < 1e-3,
        "{p:?}"
    );
    // SAFETY: live handle.
    e.ok(unsafe { omni_engine_render(e.0) });
    assert_ne!(e.text(), start);
    // Errors: static entity, unknown entity, non-finite, null out.
    // SAFETY: live handle; null out is reported, not written.
    unsafe {
        assert_eq!(
            omni_engine_set_pose_target(e.0, 0, 0.0, 0.0, 0.0, 0.0),
            OMNI_E_INVALID_ARG
        );
        assert!(last_error().contains("not driven"));
        assert_eq!(
            omni_engine_set_pose_target(e.0, 9, 0.0, 0.0, 0.0, 0.0),
            OMNI_E_NOT_FOUND
        );
        assert_eq!(
            omni_engine_set_pose_target(e.0, 1, f32::NAN, 0.0, 0.0, 0.0),
            OMNI_E_INVALID_ARG
        );
        assert_eq!(omni_engine_entity_pose(e.0, 9, &mut p), OMNI_E_NOT_FOUND);
        assert_eq!(omni_engine_entity_pose(e.0, 1, null_mut()), OMNI_E_NULL);
        assert_eq!(omni_engine_entity_pose(null(), 1, &mut p), OMNI_E_NULL);
        assert_eq!(
            omni_engine_set_pose_target(null_mut(), 1, 0.0, 0.0, 0.0, 0.0),
            OMNI_E_NULL
        );
        // Light position: a free light moves; a mounted light follows its car.
        assert_eq!(omni_engine_light_set_pos(e.0, 1, -5.0, 2.0, 3.0), OMNI_OK);
        assert_eq!(
            omni_engine_light_set_pos(e.0, 0, 0.0, 0.0, 0.0),
            OMNI_E_INVALID_ARG
        );
        assert!(last_error().contains("mounted"));
        assert_eq!(
            omni_engine_light_set_pos(e.0, 7, 0.0, 0.0, 0.0),
            OMNI_E_NOT_FOUND
        );
        assert_eq!(
            omni_engine_light_set_pos(e.0, 1, f32::INFINITY, 0.0, 0.0),
            OMNI_E_INVALID_ARG
        );
    }
}
