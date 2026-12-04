//! Scene schema v3 (ADR 0007): driven motion, mounted and spot lights;
//! version gating so v1/v2 files build as before. Owner: integrator.

use std::f32::consts::FRAC_PI_2;

use omni_core::{EntityPose, LightId, Motion, ObjectId, SimConfig, Simulation, Vec3};
use omni_scene::{build_world, load, SceneError};
use serde_json::{json, Value};

fn v3_base() -> Value {
    json!({
        "schema": "omni-scene",
        "version": 3,
        "name": "v3-test",
        "world": { "min": [-20, -20, -1], "max": [20, 20, 6] },
        "palette": ["#000000", "#ffffff"],
        "materials": [
            { "id": "m", "top": { "glyph": "#", "fg": 1, "bg": 0 },
              "side_x": { "glyph": "|", "fg": 1, "bg": 0 },
              "side_y": { "glyph": "-", "fg": 1, "bg": 0 } }
        ],
        "entities": [
            { "id": "ground", "material": "m", "min": [-20, -20, -1], "max": [20, 20, 0],
              "kind": "decor" },
            { "id": "car", "material": "m", "min": [-2, -1, 0], "max": [2, 1, 1],
              "motion": { "type": "driven", "speed": 3, "turn_rate_deg": 90 } }
        ],
        "lights": [
            { "id": "moon", "pos": [0, 0, 5], "color": "#8090ff", "intensity": 0.5, "radius": 30 },
            { "id": "lamp-l", "pos": [0, 0, 0], "color": "#ffe0a0", "intensity": 4, "radius": 9,
              "mount": { "entity": "car", "offset": [2.1, 0.6, 0.5] },
              "spot": { "dir": [1, 0, -0.25], "inner_deg": 15, "outer_deg": 30 } }
        ],
        "ambient": { "color": "#203040", "intensity": 0.2 }
    })
}

fn build(v: &Value) -> Result<omni_core::World, SceneError> {
    build_world(&load(&v.to_string())?)
}

#[test]
fn v3_fields_map_to_core_types() {
    let w = build(&v3_base()).unwrap();
    let car = ObjectId(1);
    match w.entity(car).unwrap().motion {
        Motion::Driven { speed, turn_rate } => {
            assert_eq!(speed, 3.0);
            assert!((turn_rate - FRAC_PI_2).abs() < 1e-6);
        }
        ref m => panic!("{m:?}"),
    }
    let lamp = LightId(1);
    let mount = w.light_mount(lamp).unwrap();
    assert_eq!(mount.parent, car);
    assert_eq!(mount.offset, Vec3::new(2.1, 0.6, 0.5));
    // Mounted: position comes from the car, not from `pos`.
    assert!((w.lights()[1].pos - Vec3::new(2.1, 0.6, 0.5)).length() < 1e-5);
    let spot = w.light_spot(lamp).unwrap();
    assert!((spot.outer - 30f32.to_radians()).abs() < 1e-6);
    assert!(w.light_mount(LightId(0)).is_none() && w.light_spot(LightId(0)).is_none());
}

#[test]
fn a_v3_car_drives_and_its_lamp_follows() {
    let mut sim = Simulation::new(build(&v3_base()).unwrap(), SimConfig::default());
    let car = ObjectId(1);
    sim.set_pose_target(
        car,
        EntityPose {
            pos: Vec3::new(0.0, 0.0, 0.0),
            yaw: FRAC_PI_2,
        },
    )
    .unwrap();
    for _ in 0..60 {
        sim.step();
    }
    let lp = sim.world().lights()[1].pos;
    // Facing +Y: forward 2.1 → +Y, left 0.6 → −X.
    assert!((lp - Vec3::new(-0.6, 2.1, 0.5)).length() < 1e-3, "{lp:?}");
}

#[test]
fn v2_and_v1_files_using_v3_fields_need_v3() {
    for version in [1, 2] {
        let mut v = v3_base();
        v["version"] = json!(version);
        if version == 1 {
            // Strip v2 content so only the v3 field is wrong.
            v.as_object_mut().unwrap().remove("lights");
            v.as_object_mut().unwrap().remove("ambient");
        } else {
            v["lights"][1].as_object_mut().unwrap().remove("mount");
            v["lights"][1].as_object_mut().unwrap().remove("spot");
        }
        assert_eq!(
            build(&v).err(),
            Some(SceneError::NeedsV3("entities[].motion driven")),
            "v{version}"
        );
    }
    let mut v = v3_base();
    v["version"] = json!(2);
    v["entities"][1].as_object_mut().unwrap().remove("motion");
    assert_eq!(build(&v).err(), Some(SceneError::NeedsV3("lights[].mount")));
    v["lights"][1].as_object_mut().unwrap().remove("mount");
    assert_eq!(build(&v).err(), Some(SceneError::NeedsV3("lights[].spot")));
    v["lights"][1].as_object_mut().unwrap().remove("spot");
    assert!(build(&v).is_ok());
}

#[test]
fn bad_v3_values_are_errors() {
    let mut v = v3_base();
    v["lights"][1]["mount"]["entity"] = json!("nobody");
    assert!(matches!(
        build(&v),
        Err(SceneError::UnknownRef { what: "entity", .. })
    ));
    let mut v = v3_base();
    v["lights"][1]["spot"]["outer_deg"] = json!(120);
    assert!(build(&v).is_err());
    let mut v = v3_base();
    v["entities"][1]["motion"]["turn_rate_deg"] = json!(5000);
    assert!(build(&v).is_err());
}
