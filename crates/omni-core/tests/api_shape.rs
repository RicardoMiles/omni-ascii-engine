//! API-shape test for the frozen P0 interface. Owner: integrator.
//!
//! Signatures implemented by workers are only *referenced* (coerced to fn
//! pointers), never called, so this test passes before W1/W2 land and fails
//! to compile if anyone changes a frozen signature. The world construction
//! path, which is real in P0, is exercised for real.

use omni_core::camera::{Camera, CameraDesc};
use omni_core::collision::overlaps;
use omni_core::frame::{Cell, CharacterFrame};
use omni_core::material::{FaceStyle, Material, Palette};
use omni_core::render::{render, RenderStats};
use omni_core::simulation::{Input, SimConfig, Simulation};
use omni_core::types::{Aabb, GridSize, MaterialId, ObjectId, Ray, Rgb, Vec3};
use omni_core::world::{EntityDesc, EntityKind, Limits, Motion, World};
use omni_core::CoreError;

#[test]
fn frozen_signatures_compile() {
    let _: fn(&World, &Camera, Cell, &mut CharacterFrame) -> RenderStats = render;
    let _: fn(&mut Simulation) = Simulation::step;
    let _: fn(&mut Simulation, ObjectId, Input) -> Result<(), CoreError> = Simulation::set_input;
    let _: fn(&Aabb, &Aabb) -> bool = overlaps;
    let _: fn(&Camera, u16, u16, GridSize) -> Ray = Camera::cell_ray;
    let _: fn(&Camera, Vec3, GridSize) -> Vec3 = Camera::project;
    let _: fn(&CharacterFrame) -> String = CharacterFrame::to_text;
    let _: fn(Aabb, Limits) -> Result<World, CoreError> = World::new;
    let _: fn(&mut World, Material) -> Result<MaterialId, CoreError> = World::add_material;
    let _: fn(&mut World, EntityDesc) -> Result<ObjectId, CoreError> = World::add_entity;
    let _: fn(&World) -> u64 = World::revision;
    let _: fn(CameraDesc) -> Result<Camera, CoreError> = Camera::new;
    let _: fn(&mut Camera, f32, f32) = Camera::pan;
    let _: fn(&mut Camera, f32) = Camera::zoom;
    let _: fn(&mut Camera) = Camera::reset;
}

fn style(glyph: u8) -> FaceStyle {
    FaceStyle {
        glyph,
        fg: 1,
        bg: 0,
    }
}

fn test_world() -> (World, MaterialId) {
    let bounds = Aabb::new(Vec3::splat(-10.0), Vec3::splat(10.0)).unwrap();
    let mut world = World::new(bounds, Limits::default()).unwrap();
    world
        .set_palette(Palette::new(vec![Rgb::new(0, 0, 0), Rgb::new(255, 255, 255)]).unwrap())
        .unwrap();
    let m = world
        .add_material(Material {
            top: style(b'#'),
            side_x: style(b'|'),
            side_y: style(b'='),
            bottom: style(b'.'),
        })
        .unwrap();
    (world, m)
}

fn unit_box(material: MaterialId) -> EntityDesc {
    EntityDesc {
        aabb: Aabb::new(Vec3::ZERO, Vec3::ONE).unwrap(),
        material,
        motion: Motion::Static,
        kind: EntityKind::Solid,
        label: Some("box".into()),
    }
}

#[test]
fn world_assigns_dense_ids_and_bumps_revision() {
    let (mut world, m) = test_world();
    let r0 = world.revision();
    let a = world.add_entity(unit_box(m)).unwrap();
    let b = world.add_entity(unit_box(m)).unwrap();
    assert_eq!((a, b), (ObjectId(0), ObjectId(1)));
    assert_eq!(world.entities().len(), 2);
    assert_eq!(world.entity(b).unwrap().id, b);
    assert!(world.revision() > r0);
}

#[test]
fn world_rejects_bad_input_without_panicking() {
    let (mut world, m) = test_world();
    let mut nan = unit_box(m);
    nan.aabb.max.x = f32::NAN;
    assert!(matches!(
        world.add_entity(nan),
        Err(CoreError::NonFinite { .. })
    ));
    let mut outside = unit_box(m);
    outside.aabb = Aabb::new(Vec3::ZERO, Vec3::splat(20.0)).unwrap();
    assert_eq!(world.add_entity(outside), Err(CoreError::OutsideWorld));
    let mut bad_mat = unit_box(m);
    bad_mat.material = MaterialId(9);
    assert_eq!(
        world.add_entity(bad_mat),
        Err(CoreError::UnknownMaterial(MaterialId(9)))
    );
    let mut bad_glyph = Material {
        top: style(b'#'),
        side_x: style(b'#'),
        side_y: style(b'#'),
        bottom: style(b'#'),
    };
    bad_glyph.top.glyph = 0x7F;
    assert_eq!(
        world.add_material(bad_glyph),
        Err(CoreError::InvalidGlyph(0x7F))
    );
    assert!(world.entities().is_empty());
}

#[test]
fn entity_limit_is_enforced() {
    let bounds = Aabb::new(Vec3::splat(-10.0), Vec3::splat(10.0)).unwrap();
    let limits = Limits {
        max_entities: 1,
        max_materials: 4,
    };
    let mut world = World::new(bounds, limits).unwrap();
    let m = world
        .add_material(Material {
            top: style(b'#'),
            side_x: style(b'#'),
            side_y: style(b'#'),
            bottom: style(b'#'),
        })
        .unwrap();
    world.add_entity(unit_box(m)).unwrap();
    assert!(matches!(
        world.add_entity(unit_box(m)),
        Err(CoreError::LimitExceeded { .. })
    ));
}

#[test]
fn frame_size_is_validated_and_camera_resets() {
    assert!(CharacterFrame::new(GridSize::new(0, 90)).is_err());
    assert!(CharacterFrame::new(GridSize::new(2000, 90)).is_err());
    let frame = CharacterFrame::new(GridSize::DEFAULT).unwrap();
    assert_eq!(frame.cells().len(), 160 * 90);
    assert_eq!(frame.cell(159, 89).unwrap().object, None);
    assert!(frame.cell(160, 0).is_none());

    let mut cam = Camera::new(CameraDesc::default()).unwrap();
    let home = cam.desc();
    cam.pan(3.0, -2.0);
    cam.zoom(2.0);
    assert_ne!(cam.desc(), home);
    cam.reset();
    assert_eq!(cam.desc(), home);
    let bad = CameraDesc {
        zoom: f32::NAN,
        ..CameraDesc::default()
    };
    assert!(Camera::new(bad).is_err());
}

#[test]
fn default_basis_is_right_handed_and_looks_down() {
    let b = Camera::new(CameraDesc::default()).unwrap().basis();
    assert!(b.forward.z < 0.0);
    assert!((b.right.cross(b.up) - (-b.forward)).length() < 1e-5);
    assert!(b.right.z.abs() < 1e-6);
}

#[test]
fn simulation_wraps_world_at_tick_zero() {
    let (world, _) = test_world();
    let sim = Simulation::new(world, SimConfig { seed: 7 });
    assert_eq!(sim.tick(), 0);
    assert_eq!(sim.config().seed, 7);
}
