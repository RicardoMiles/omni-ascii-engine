//! World validation and limits (A8). Owner: W2 core-sim.
//!
//! Every bad input must come back as a `CoreError` value, leave the world
//! unchanged and never panic or allocate past the limits.

use omni_core::world::{MAX_LABEL_BYTES, MAX_SPEED, MAX_WAYPOINTS};
use omni_core::{
    Aabb, CoreError, EntityDesc, EntityKind, FaceStyle, Limits, Material, MaterialId, Motion,
    ObjectId, Vec3, World,
};

fn material() -> Material {
    let s = FaceStyle {
        glyph: b'#',
        fg: 1,
        bg: 0,
    };
    Material {
        top: s,
        side_x: s,
        side_y: s,
        bottom: s,
    }
}

fn world(limits: Limits) -> (World, MaterialId) {
    let bounds = Aabb::new(Vec3::splat(-10.0), Vec3::splat(10.0)).unwrap();
    let mut w = World::new(bounds, limits).unwrap();
    let m = w.add_material(material()).unwrap();
    (w, m)
}

fn desc(m: MaterialId, min: Vec3, max: Vec3) -> EntityDesc {
    EntityDesc {
        aabb: Aabb { min, max },
        material: m,
        motion: Motion::Static,
        kind: EntityKind::Solid,
        label: None,
    }
}

/// Adds `d` expecting `err`, and checks the world did not change.
fn rejects(w: &mut World, d: EntityDesc, err: CoreError) {
    let (rev, len) = (w.revision(), w.entities().len());
    assert_eq!(w.add_entity(d), Err(err));
    assert_eq!(w.revision(), rev);
    assert_eq!(w.entities().len(), len);
}

#[test]
fn ids_follow_insertion_order_and_revision_bumps() {
    let (mut w, m) = world(Limits::default());
    let r0 = w.revision();
    let a = w.add_entity(desc(m, Vec3::ZERO, Vec3::ONE)).unwrap();
    let b = w.add_entity(desc(m, Vec3::ONE, Vec3::splat(2.0))).unwrap();
    assert_eq!((a, b), (ObjectId(0), ObjectId(1)));
    assert_eq!(w.revision(), r0 + 2);
    assert_eq!(w.entity(b).unwrap().id, b);
    assert!(w.entity(ObjectId(2)).is_none());
}

#[test]
fn non_finite_and_huge_numbers_are_errors() {
    let (mut w, m) = world(Limits::default());
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let min = Vec3::new(bad, 0.0, 0.0);
        rejects(
            &mut w,
            desc(m, min, Vec3::ONE),
            CoreError::NonFinite { field: "aabb" },
        );
    }
    rejects(
        &mut w,
        desc(m, Vec3::ZERO, Vec3::new(0.0, 2.0e5, 0.0)),
        CoreError::OutOfRange { field: "aabb" },
    );
    assert_eq!(
        World::new(
            Aabb {
                min: Vec3::ZERO,
                max: Vec3::splat(f32::NAN)
            },
            Limits::default()
        )
        .err(),
        Some(CoreError::NonFinite { field: "aabb" })
    );
}

#[test]
fn inverted_and_outside_boxes_are_errors() {
    let (mut w, m) = world(Limits::default());
    rejects(
        &mut w,
        desc(m, Vec3::ONE, Vec3::ZERO),
        CoreError::InvalidAabb,
    );
    rejects(
        &mut w,
        desc(m, Vec3::splat(9.5), Vec3::splat(10.5)),
        CoreError::OutsideWorld,
    );
    // Exactly on the bounds is inside.
    w.add_entity(desc(m, Vec3::splat(9.0), Vec3::splat(10.0)))
        .unwrap();
}

#[test]
fn unknown_material_is_an_error() {
    let (mut w, _) = world(Limits::default());
    rejects(
        &mut w,
        desc(MaterialId(1), Vec3::ZERO, Vec3::ONE),
        CoreError::UnknownMaterial(MaterialId(1)),
    );
}

#[test]
fn label_length_is_limited() {
    let (mut w, m) = world(Limits::default());
    let mut d = desc(m, Vec3::ZERO, Vec3::ONE);
    d.label = Some("x".repeat(MAX_LABEL_BYTES));
    w.add_entity(d.clone()).unwrap();
    // Multi-byte characters count in bytes: 33 × 2 bytes = 66 > 64.
    d.label = Some("é".repeat(33));
    rejects(
        &mut w,
        d,
        CoreError::LimitExceeded {
            what: "label bytes",
            limit: MAX_LABEL_BYTES,
        },
    );
}

#[test]
fn entity_and_material_limits_are_enforced() {
    let limits = Limits {
        max_entities: 2,
        max_materials: 1,
    };
    let (mut w, m) = world(limits);
    w.add_entity(desc(m, Vec3::ZERO, Vec3::ONE)).unwrap();
    w.add_entity(desc(m, Vec3::ZERO, Vec3::ONE)).unwrap();
    rejects(
        &mut w,
        desc(m, Vec3::ZERO, Vec3::ONE),
        CoreError::LimitExceeded {
            what: "entities",
            limit: 2,
        },
    );
    assert_eq!(
        w.add_material(material()),
        Err(CoreError::LimitExceeded {
            what: "materials",
            limit: 1
        })
    );
}

#[test]
fn limits_above_hard_caps_are_errors() {
    let bounds = Aabb::new(Vec3::ZERO, Vec3::ONE).unwrap();
    let too_many = Limits {
        max_entities: Limits::HARD.max_entities + 1,
        ..Limits::HARD
    };
    assert!(matches!(
        World::new(bounds, too_many),
        Err(CoreError::LimitExceeded {
            what: "max_entities",
            ..
        })
    ));
    let too_many = Limits {
        max_materials: usize::MAX,
        ..Limits::HARD
    };
    assert!(matches!(
        World::new(bounds, too_many),
        Err(CoreError::LimitExceeded {
            what: "max_materials",
            ..
        })
    ));
}

#[test]
fn bad_motions_are_errors() {
    let (mut w, m) = world(Limits::default());
    let with = |motion: Motion| EntityDesc {
        motion,
        ..desc(m, Vec3::ZERO, Vec3::ONE)
    };
    let cases = [
        (
            Motion::Linear {
                velocity: Vec3::new(0.0, f32::NAN, 0.0),
            },
            CoreError::NonFinite {
                field: "motion.velocity",
            },
        ),
        (
            Motion::Linear {
                velocity: Vec3::new(MAX_SPEED + 1.0, 0.0, 0.0),
            },
            CoreError::OutOfRange {
                field: "motion.velocity",
            },
        ),
        (
            Motion::Controlled { speed: -1.0 },
            CoreError::OutOfRange {
                field: "motion.speed",
            },
        ),
        (
            Motion::Controlled {
                speed: f32::INFINITY,
            },
            CoreError::NonFinite {
                field: "motion.speed",
            },
        ),
        (
            Motion::Waypoints {
                points: vec![],
                speed: 1.0,
                looped: false,
            },
            CoreError::InvalidMotion {
                reason: "waypoints list is empty",
            },
        ),
        (
            Motion::Waypoints {
                points: vec![Vec3::ZERO; MAX_WAYPOINTS + 1],
                speed: 1.0,
                looped: false,
            },
            CoreError::LimitExceeded {
                what: "waypoints",
                limit: MAX_WAYPOINTS,
            },
        ),
        (
            Motion::Waypoints {
                points: vec![Vec3::new(f32::NAN, 0.0, 0.0)],
                speed: 1.0,
                looped: true,
            },
            CoreError::NonFinite {
                field: "motion.points",
            },
        ),
        // The 1×1×1 box would stick out of the world at this waypoint.
        (
            Motion::Waypoints {
                points: vec![Vec3::new(9.5, 0.0, 0.0)],
                speed: 1.0,
                looped: true,
            },
            CoreError::OutsideWorld,
        ),
    ];
    for (motion, err) in cases {
        rejects(&mut w, with(motion), err);
    }
    // Boundary values are accepted.
    w.add_entity(with(Motion::Waypoints {
        points: vec![Vec3::splat(9.0); MAX_WAYPOINTS],
        speed: MAX_SPEED,
        looped: false,
    }))
    .unwrap();
    w.add_entity(with(Motion::Controlled { speed: 0.0 }))
        .unwrap();
}
