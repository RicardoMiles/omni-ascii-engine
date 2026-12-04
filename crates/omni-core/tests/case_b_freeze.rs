//! Case B freeze (ADR 0007): driven pose with speed and turn-rate limits,
//! the collision box turning with the heading, mounted and spot lights.
//! Owner: integrator (freeze); the core motion/lights item extends it.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use omni_core::{
    irradiance, Aabb, Ambient, CoreError, EntityDesc, EntityKind, EntityPose, FaceStyle, Input,
    LightId, LightMount, Limits, Material, MaterialId, Motion, ObjectId, PointLight, Rgb,
    SimConfig, Simulation, Spot, SurfaceHit, Vec3, World, FIXED_DT,
};

const TOL: f32 = 1e-3;

fn world() -> (World, MaterialId) {
    let bounds = Aabb::new(Vec3::new(-20.0, -20.0, 0.0), Vec3::new(20.0, 20.0, 10.0)).unwrap();
    let mut w = World::new(bounds, Limits::default()).unwrap();
    let s = FaceStyle {
        glyph: b'#',
        fg: 1,
        bg: 0,
    };
    let m = w
        .add_material(Material {
            top: s,
            side_x: s,
            side_y: s,
            bottom: s,
        })
        .unwrap();
    (w, m)
}

fn add(w: &mut World, m: MaterialId, min: [f32; 3], max: [f32; 3], motion: Motion) -> ObjectId {
    w.add_entity(EntityDesc {
        aabb: Aabb::new(Vec3::from(min), Vec3::from(max)).unwrap(),
        material: m,
        motion,
        kind: EntityKind::Solid,
        label: None,
    })
    .unwrap()
}

/// A 4 × 2 × 1 car centred on the origin, facing +X.
fn car(w: &mut World, m: MaterialId, speed: f32, turn_deg: f32) -> ObjectId {
    add(
        w,
        m,
        [-2.0, -1.0, 0.0],
        [2.0, 1.0, 1.0],
        Motion::Driven {
            speed,
            turn_rate: turn_deg.to_radians(),
        },
    )
}

fn pose(x: f32, y: f32, yaw: f32) -> EntityPose {
    EntityPose {
        pos: Vec3::new(x, y, 0.0),
        yaw,
    }
}

#[test]
fn driven_entity_moves_at_most_speed_per_step_and_stops_at_the_target() {
    let (mut w, m) = world();
    let id = car(&mut w, m, 3.0, 90.0);
    let mut sim = Simulation::new(w, SimConfig::default());
    sim.set_pose_target(id, pose(5.0, 0.0, 0.0)).unwrap();
    sim.step();
    let p = sim.entity_pose(id).unwrap();
    assert!((p.pos.x - 3.0 * FIXED_DT).abs() < TOL, "{p:?}");
    for _ in 0..200 {
        sim.step();
    }
    let p = sim.entity_pose(id).unwrap();
    assert!((p.pos - Vec3::new(5.0, 0.0, 0.0)).length() < TOL, "{p:?}");
    assert!(p.yaw.abs() < TOL);
}

#[test]
fn no_target_means_standing_still() {
    let (mut w, m) = world();
    let id = car(&mut w, m, 3.0, 90.0);
    let mut sim = Simulation::new(w, SimConfig::default());
    let before = sim.entity_pose(id).unwrap();
    for _ in 0..10 {
        sim.step();
    }
    assert_eq!(sim.entity_pose(id).unwrap(), before);
}

#[test]
fn heading_turns_at_most_turn_rate_and_takes_the_shortest_arc() {
    let (mut w, m) = world();
    let id = car(&mut w, m, 0.0, 90.0);
    let mut sim = Simulation::new(w, SimConfig::default());
    // Target yaw -90° from 0: turn clockwise, 1.5° per step.
    sim.set_pose_target(id, pose(0.0, 0.0, -FRAC_PI_2)).unwrap();
    sim.step();
    let yaw = sim.entity_pose(id).unwrap().yaw;
    assert!((yaw + 90f32.to_radians() * FIXED_DT).abs() < 1e-5, "{yaw}");
    for _ in 0..59 {
        sim.step();
    }
    assert!((sim.entity_pose(id).unwrap().yaw + FRAC_PI_2).abs() < 1e-4);
    // From -90° to +170°: shortest arc goes through ±180° (100°, not 260°).
    sim.set_pose_target(id, pose(0.0, 0.0, 170f32.to_radians()))
        .unwrap();
    for _ in 0..66 {
        sim.step();
    }
    let yaw = sim.entity_pose(id).unwrap().yaw.to_degrees();
    assert!(!(-170.0..=170.0).contains(&yaw), "went the long way: {yaw}");
}

#[test]
fn collision_box_is_the_bound_of_the_turned_footprint() {
    let (mut w, m) = world();
    let id = car(&mut w, m, 0.0, 720.0);
    let mut sim = Simulation::new(w, SimConfig::default());
    sim.set_pose_target(id, pose(0.0, 0.0, FRAC_PI_4)).unwrap();
    for _ in 0..10 {
        sim.step();
    }
    let b = sim.world().entity(id).unwrap().aabb;
    // 4 × 2 turned 45°: half-extent (2 + 1) / √2 on both axes.
    let h = 3.0 / 2f32.sqrt();
    assert!(
        (b.max.x - h).abs() < TOL && (b.min.y + h).abs() < TOL,
        "{b:?}"
    );
    assert!((b.max.z - 1.0).abs() < TOL);
    sim.set_pose_target(id, pose(0.0, 0.0, FRAC_PI_2)).unwrap();
    for _ in 0..10 {
        sim.step();
    }
    let b = sim.world().entity(id).unwrap().aabb;
    assert!(
        (b.max.x - 1.0).abs() < TOL && (b.max.y - 2.0).abs() < TOL,
        "{b:?}"
    );
}

#[test]
fn a_turn_into_a_wall_is_refused_and_the_heading_kept() {
    let (mut w, m) = world();
    let id = car(&mut w, m, 0.0, 720.0);
    // Wall 0.2 above the car's side: turning would swing the box into it.
    add(&mut w, m, [-3.0, 1.2, 0.0], [3.0, 2.0, 1.0], Motion::Static);
    let mut sim = Simulation::new(w, SimConfig::default());
    sim.set_pose_target(id, pose(0.0, 0.0, FRAC_PI_2)).unwrap();
    for _ in 0..30 {
        sim.step();
    }
    let p = sim.entity_pose(id).unwrap();
    assert!(p.yaw.abs() < TOL, "turned into the wall: {p:?}");
    assert!((sim.world().entity(id).unwrap().aabb.max.y - 1.0).abs() < TOL);
}

#[test]
fn set_pose_target_errors() {
    let (mut w, m) = world();
    let car_id = car(&mut w, m, 1.0, 90.0);
    let wall = add(&mut w, m, [5.0, 5.0, 0.0], [6.0, 6.0, 1.0], Motion::Static);
    let mut sim = Simulation::new(w, SimConfig::default());
    assert!(matches!(
        sim.set_pose_target(wall, pose(0.0, 0.0, 0.0)),
        Err(CoreError::NotDriven(_))
    ));
    assert!(matches!(
        sim.set_pose_target(ObjectId(99), pose(0.0, 0.0, 0.0)),
        Err(CoreError::UnknownObject(_))
    ));
    assert!(matches!(
        sim.set_pose_target(car_id, pose(f32::NAN, 0.0, 0.0)),
        Err(CoreError::NonFinite { .. })
    ));
    // A driven entity does not take move input.
    assert!(matches!(
        sim.set_input(car_id, Input { move_dir: Vec3::X }),
        Err(CoreError::NotControllable(_))
    ));
    // Turn rate above the limit is refused at build time.
    let (mut w, m) = world();
    assert!(w
        .add_entity(EntityDesc {
            aabb: Aabb::new(Vec3::ZERO, Vec3::ONE).unwrap(),
            material: m,
            motion: Motion::Driven {
                speed: 1.0,
                turn_rate: 100.0,
            },
            kind: EntityKind::Solid,
            label: None,
        })
        .is_err());
}

fn headlamp(w: &mut World) -> LightId {
    w.add_light(PointLight {
        pos: Vec3::ZERO,
        color: Rgb::new(255, 255, 255),
        intensity: 4.0,
        radius: 8.0,
        shadows: false,
        enabled: true,
    })
    .unwrap()
}

#[test]
fn a_mounted_light_follows_position_and_heading() {
    let (mut w, m) = world();
    let id = car(&mut w, m, 2.0, 90.0);
    let l = headlamp(&mut w);
    let offset = Vec3::new(2.2, 0.0, 0.5);
    w.set_light_mount(l, Some(LightMount { parent: id, offset }))
        .unwrap();
    assert!((w.lights()[0].pos - offset).length() < TOL);
    let mut sim = Simulation::new(w, SimConfig::default());
    sim.set_pose_target(id, pose(0.0, 0.0, FRAC_PI_2)).unwrap();
    for _ in 0..60 {
        sim.step();
    }
    // Facing +Y now: the lamp is 2.2 ahead along +Y.
    let lp = sim.world().lights()[0].pos;
    assert!((lp - Vec3::new(0.0, 2.2, 0.5)).length() < TOL, "{lp:?}");
    sim.set_pose_target(id, pose(0.0, 4.0, FRAC_PI_2)).unwrap();
    for _ in 0..120 {
        sim.step();
    }
    let lp = sim.world().lights()[0].pos;
    assert!((lp - Vec3::new(0.0, 6.2, 0.5)).length() < TOL, "{lp:?}");
}

fn ground(x: f32, y: f32) -> SurfaceHit {
    SurfaceHit {
        t: 0.0,
        pos: Vec3::new(x, y, 0.0),
        normal: Vec3::Z,
        object: ObjectId(0),
        part: Some(0),
        material: None,
        local: Vec3::ZERO,
    }
}

#[test]
fn a_spot_lights_the_ground_ahead_and_not_behind_and_turns_with_its_parent() {
    let (mut w, m) = world();
    w.set_ambient(Ambient {
        color: Rgb::new(0, 0, 0),
        intensity: 0.0,
    })
    .unwrap();
    let id = car(&mut w, m, 0.0, 720.0);
    let l = headlamp(&mut w);
    w.set_light_mount(
        l,
        Some(LightMount {
            parent: id,
            offset: Vec3::new(2.0, 0.0, 0.6),
        }),
    )
    .unwrap();
    w.set_light_spot(
        l,
        Some(Spot {
            dir: Vec3::new(1.0, 0.0, -0.3),
            inner: 15f32.to_radians(),
            outer: 30f32.to_radians(),
        }),
    )
    .unwrap();
    let ahead = irradiance(&w, &ground(4.0, 0.0)).x;
    let side = irradiance(&w, &ground(2.0, 3.0)).x;
    let behind = irradiance(&w, &ground(0.0, 0.0)).x;
    assert!(ahead > 0.1, "{ahead}");
    assert!(side < 1e-6 && behind < 1e-6, "{side} {behind}");
    // Turn the car to face +Y: the pool moves to +Y.
    let mut sim = Simulation::new(w, SimConfig::default());
    sim.set_pose_target(id, pose(0.0, 0.0, FRAC_PI_2)).unwrap();
    for _ in 0..10 {
        sim.step();
    }
    let w = sim.world();
    assert!(irradiance(w, &ground(0.0, 4.0)).x > 0.1);
    assert!(irradiance(w, &ground(4.0, 0.0)).x < 1e-6);
}

#[test]
fn spot_and_mount_validation() {
    let (mut w, m) = world();
    let l = headlamp(&mut w);
    let bad = [
        Spot {
            dir: Vec3::ZERO,
            inner: 0.2,
            outer: 0.4,
        },
        Spot {
            dir: Vec3::X,
            inner: 0.5,
            outer: 0.4,
        },
        Spot {
            dir: Vec3::X,
            inner: 0.2,
            outer: PI,
        },
    ];
    for s in bad {
        assert!(w.set_light_spot(l, Some(s)).is_err(), "{s:?}");
    }
    assert!(matches!(
        w.set_light_mount(
            l,
            Some(LightMount {
                parent: ObjectId(7),
                offset: Vec3::ZERO
            })
        ),
        Err(CoreError::UnknownObject(_))
    ));
    assert!(matches!(
        w.set_light_spot(LightId(3), None),
        Err(CoreError::UnknownLight(_))
    ));
    let id = car(&mut w, m, 0.0, 0.0);
    w.set_light_mount(
        l,
        Some(LightMount {
            parent: id,
            offset: Vec3::X,
        }),
    )
    .unwrap();
    assert_eq!(w.light_mount(l).unwrap().parent, id);
    assert!(w.light_spot(l).is_none());
}

#[test]
fn same_targets_same_steps_same_state() {
    let run = || {
        let (mut w, m) = world();
        let id = car(&mut w, m, 2.5, 90.0);
        let mut sim = Simulation::new(w, SimConfig { seed: 7 });
        let mut out = Vec::new();
        for k in 0..240u32 {
            if k % 60 == 0 {
                let a = k as f32 * 0.01;
                sim.set_pose_target(id, pose(3.0 * a.cos(), 3.0 * a.sin(), a * 2.0))
                    .unwrap();
            }
            sim.step();
            out.push(sim.entity_pose(id).unwrap());
        }
        out
    };
    assert_eq!(run(), run());
}
