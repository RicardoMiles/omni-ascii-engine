//! Loading the shipped spatial test field and the scene → world mapping.
//! Owner: W3 scene. No render or simulation calls.

use std::path::PathBuf;

use omni_core::{Camera, EntityKind, FaceStyle, GridSize, Motion, ObjectId, Rgb, Vec3, World};
use omni_scene::{build_world, load};

fn scene_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/scenes")
        .join(name)
}

fn load_world(name: &str) -> (omni_scene::SceneDesc, World) {
    let text = std::fs::read_to_string(scene_path(name)).expect("scene file readable");
    let scene = load(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
    let world = build_world(&scene).unwrap_or_else(|e| panic!("{name}: {e}"));
    (scene, world)
}

fn by_label<'a>(world: &'a World, label: &str) -> &'a omni_core::Entity {
    world
        .entities()
        .iter()
        .find(|e| e.label.as_deref() == Some(label))
        .unwrap_or_else(|| panic!("no entity {label}"))
}

#[test]
fn spatial_test_loads_in_array_order() {
    let (scene, world) = load_world("spatial-test.json");
    assert_eq!(world.entities().len(), scene.entities.len());
    assert_eq!(world.materials().len(), scene.materials.len());
    assert_eq!(world.palette().colors().len(), scene.palette.len());
    for (i, (e, spec)) in world.entities().iter().zip(&scene.entities).enumerate() {
        assert_eq!(e.id, ObjectId(i as u32));
        assert_eq!(e.label.as_deref(), Some(spec.id.as_str()));
        assert_eq!(e.aabb.min, Vec3::from_array(spec.min));
        assert_eq!(e.aabb.max, Vec3::from_array(spec.max));
    }
    assert_eq!(world.palette().get(0), Some(Rgb::new(0x0b, 0x0d, 0x12)));
}

#[test]
fn spatial_test_has_the_required_spatial_cases() {
    let (_, world) = load_world("spatial-test.json");
    let deck = by_label(&world, "bridge-deck").aabb;
    let cart = by_label(&world, "cart-under-deck");
    // The cart's path crosses the deck's footprint below it.
    let Motion::Waypoints { points, .. } = &cart.motion else {
        panic!("cart must use waypoints");
    };
    let ys: Vec<f32> = points.iter().map(|p| p.y).collect();
    assert!(ys.iter().any(|&y| y < deck.min.y) && ys.iter().any(|&y| y > deck.max.y));
    assert!(cart.aabb.max.z < deck.min.z);
    assert!(cart.aabb.min.x > deck.min.x && cart.aabb.max.x < deck.max.x);

    let player = by_label(&world, "player-on-deck");
    assert!(matches!(player.motion, Motion::Controlled { .. }));
    assert_eq!(player.aabb.min.z, deck.max.z);

    // Same XY, different Z.
    let low = by_label(&world, "column-low").aabb;
    let high = by_label(&world, "column-floating").aabb;
    assert_eq!((low.min.x, low.min.y), (high.min.x, high.min.y));
    assert!(high.min.z > low.max.z);

    // Stacked heights.
    for h in 1..=4 {
        let step = by_label(&world, &format!("step-h{h}")).aabb;
        assert_eq!(step.max.z, h as f32);
    }

    // Intersecting boxes really intersect in 3D.
    let a = by_label(&world, "overlap-a").aabb;
    let b = by_label(&world, "overlap-b").aabb;
    assert!(a.min.cmplt(b.max).all() && b.min.cmplt(a.max).all());
    assert_eq!(by_label(&world, "overlap-b").kind, EntityKind::Decor);
}

#[test]
fn spatial_test_view_settings() {
    let (scene, _) = load_world("spatial-test.json");
    assert_eq!(scene.frame_size(), GridSize::new(160, 90));
    assert_eq!(
        scene.background().unwrap(),
        FaceStyle {
            glyph: b' ',
            fg: 0,
            bg: 0
        }
    );
    let desc = scene.camera_desc();
    assert_eq!(desc.target, Vec3::new(12.0, 12.0, 2.0));
    assert!((desc.yaw - std::f32::consts::FRAC_PI_4).abs() < 1e-6);
    assert!((desc.pitch - 35.264_f32.to_radians()).abs() < 1e-6);
    Camera::new(desc).expect("valid camera");
}

#[test]
fn defaults_apply_when_optional_fields_are_missing() {
    let text = r##"{
        "schema": "omni-scene", "version": 1, "name": "minimal",
        "world": { "min": [0, 0, 0], "max": [10, 4, 2] },
        "palette": ["#000000", "#FFFFFF"],
        "materials": [ { "id": "m", "top": { "glyph": "#", "fg": 1, "bg": 0 },
                         "side_x": { "glyph": "|", "fg": 1, "bg": 0 },
                         "side_y": { "glyph": "-", "fg": 1, "bg": 0 } } ],
        "entities": [ { "id": "box", "material": "m", "min": [1, 1, 0], "max": [2, 2, 1] } ]
    }"##;
    let scene = load(text).unwrap();
    assert_eq!(scene.seed, 0);
    assert_eq!(scene.frame_size(), GridSize::DEFAULT);
    assert_eq!(scene.background().unwrap().glyph, b' ');
    let desc = scene.camera_desc();
    let d = omni_core::CameraDesc::default();
    assert_eq!(desc.target, Vec3::new(5.0, 2.0, 1.0));
    assert_eq!((desc.yaw, desc.pitch, desc.zoom), (d.yaw, d.pitch, d.zoom));
    let world = build_world(&scene).unwrap();
    let e = &world.entities()[0];
    assert_eq!(e.kind, EntityKind::Solid);
    assert_eq!(e.motion, Motion::Static);
    // Missing bottom face = top face.
    assert_eq!(world.materials()[0].bottom, world.materials()[0].top);
    assert_eq!(world.palette().get(1), Some(Rgb::new(255, 255, 255)));
}
