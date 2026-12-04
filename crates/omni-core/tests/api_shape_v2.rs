//! API-shape test for the T1 (round 2) visual contracts. Owner: integrator.
//!
//! Worker-owned bodies (`Shape::intersect`, `raycast`, `occluded`,
//! `irradiance`, `ProcMaterial::shade`, `WalkCycle::pose`) are only
//! referenced as fn pointers. The storage, validation and bounds paths are
//! real in T1 and are exercised for real.

use glam::Quat;
use omni_core::{
    irradiance, occluded, raycast, Aabb, Ambient, Anchor, CoreError, EntityDesc, EntityKind,
    FaceStyle, Joint, LightId, Limits, Material, MaterialId, Motion, ObjectId, Part, PartRole,
    Pattern, PointLight, Pose, ProcMaterial, Ray, Rgb, Shape, Simulation, Span, SurfaceHit,
    SurfaceMaterialId, Vec3, VisualAsset, VisualId, VisualInstance, WalkCycle, World,
};

#[test]
fn frozen_visual_signatures_compile() {
    let _: fn(&Shape, Vec3, Vec3) -> Option<Span> = Shape::intersect;
    let _: fn(&World, &Ray, f32, f32) -> Option<SurfaceHit> = raycast;
    let _: fn(&World, Vec3, Vec3, Option<ObjectId>) -> bool = occluded;
    let _: fn(&World, &SurfaceHit) -> Vec3 = irradiance;
    let _: fn(&ProcMaterial, &SurfaceHit, Vec3) -> (u8, Rgb, Rgb) = ProcMaterial::shade;
    let _: fn(&WalkCycle, f32) -> Pose = WalkCycle::pose;
    let _: fn(&World, ObjectId) -> Option<Aabb> = World::visual_bounds;
    let _: fn(&mut Simulation, LightId, PointLight) -> Result<(), CoreError> =
        Simulation::set_light;
}

fn surface() -> ProcMaterial {
    ProcMaterial {
        ramp: b".:-=+*#%@".to_vec(),
        dark: Rgb::new(20, 24, 40),
        lit: Rgb::new(200, 190, 170),
        bg: Rgb::new(0, 0, 0),
        pattern: Pattern::Rows { period: 0.5 },
        feature: 1.0,
        variation: 0.5,
        seed: 7,
        anchor: Anchor::Object,
        emissive: 0.0,
    }
}

fn part(shape: Shape, material: SurfaceMaterialId, offset: Vec3) -> Part {
    Part {
        shape,
        material,
        offset,
        rotation: Quat::IDENTITY,
        role: PartRole::Solid,
    }
}

fn world_with_entity() -> (World, ObjectId) {
    let bounds = Aabb::new(Vec3::splat(-20.0), Vec3::splat(20.0)).unwrap();
    let mut w = World::new(bounds, Limits::default()).unwrap();
    let fs = FaceStyle {
        glyph: b'#',
        fg: 1,
        bg: 0,
    };
    let m = w
        .add_material(Material {
            top: fs,
            side_x: fs,
            side_y: fs,
            bottom: fs,
        })
        .unwrap();
    let id = w
        .add_entity(EntityDesc {
            aabb: Aabb::new(Vec3::ZERO, Vec3::new(2.0, 2.0, 1.0)).unwrap(),
            material: m,
            motion: Motion::Static,
            kind: EntityKind::Solid,
            label: None,
        })
        .unwrap();
    (w, id)
}

#[test]
fn visual_bounds_use_the_visual_not_the_collision_box() {
    let (mut w, id) = world_with_entity();
    assert_eq!(w.visual_bounds(id), Some(w.entity(id).unwrap().aabb));
    let s = w.add_surface_material(surface()).unwrap();
    // A roof wider than the 2×2 collision box: an overhang the renderer must not clip.
    let roof = part(
        Shape::Wedge {
            half: Vec3::new(2.0, 2.0, 1.0),
        },
        s,
        Vec3::new(0.0, 0.0, 2.0),
    );
    let asset = w
        .add_visual(VisualAsset::new(vec![roof], None).unwrap())
        .unwrap();
    w.attach_visual(
        id,
        VisualInstance {
            asset,
            offset: Vec3::ZERO,
            yaw: 0.0,
        },
    )
    .unwrap();
    let b = w.visual_bounds(id).unwrap();
    assert_eq!(b.min, Vec3::new(-1.0, -1.0, 1.0));
    assert_eq!(b.max, Vec3::new(3.0, 3.0, 3.0));
    // Collision proxy unchanged.
    assert_eq!(w.entity(id).unwrap().aabb.max, Vec3::new(2.0, 2.0, 1.0));
}

#[test]
fn visual_contracts_validate_inputs() {
    let (mut w, id) = world_with_entity();
    assert_eq!(
        w.add_visual(
            VisualAsset::new(
                vec![part(
                    Shape::Box { half: Vec3::ONE },
                    SurfaceMaterialId(3),
                    Vec3::ZERO
                )],
                None
            )
            .unwrap()
        ),
        Err(CoreError::UnknownSurfaceMaterial(SurfaceMaterialId(3)))
    );
    assert!(matches!(
        Shape::Cylinder {
            radius: 0.0,
            half_height: 1.0
        }
        .validate(),
        Err(CoreError::InvalidShape { .. })
    ));
    let s = w.add_surface_material(surface()).unwrap();
    let carve_only = Part {
        role: PartRole::Carve,
        ..part(Shape::Box { half: Vec3::ONE }, s, Vec3::ZERO)
    };
    assert!(matches!(
        VisualAsset::new(vec![carve_only], None),
        Err(CoreError::InvalidShape { .. })
    ));
    let bad_walk = WalkCycle {
        joints: vec![Joint {
            parts: vec![5],
            pivot: Vec3::ZERO,
            axis: Vec3::Y,
            amplitude: 0.5,
            phase: 0.0,
        }],
        stride: 1.0,
        bob: 0.0,
    };
    let leg = part(Shape::Box { half: Vec3::ONE }, s, Vec3::ZERO);
    assert!(matches!(
        VisualAsset::new(vec![leg], Some(bad_walk)),
        Err(CoreError::InvalidRig { .. })
    ));
    assert_eq!(
        w.attach_visual(
            id,
            VisualInstance {
                asset: VisualId(9),
                offset: Vec3::ZERO,
                yaw: 0.0
            }
        ),
        Err(CoreError::UnknownVisual(VisualId(9)))
    );
    let lamp = PointLight {
        pos: Vec3::new(0.0, 0.0, 3.0),
        color: Rgb::new(255, 176, 96),
        intensity: 2.0,
        radius: 8.0,
        shadows: true,
        enabled: true,
    };
    let l = w.add_light(lamp).unwrap();
    assert_eq!(
        w.set_light(LightId(1), lamp),
        Err(CoreError::UnknownLight(LightId(1)))
    );
    w.set_light(
        l,
        PointLight {
            enabled: false,
            ..lamp
        },
    )
    .unwrap();
    assert!(!w.lights()[0].enabled);
    for _ in 1..omni_core::MAX_LIGHTS {
        w.add_light(lamp).unwrap();
    }
    assert!(matches!(
        w.add_light(lamp),
        Err(CoreError::LimitExceeded { .. })
    ));
    assert!(w
        .set_ambient(Ambient {
            color: Rgb::new(64, 96, 160),
            intensity: 0.3
        })
        .is_ok());
    let _ = MaterialId(0);
}
