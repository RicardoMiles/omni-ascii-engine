//! Fixed-step motion and 3D collision (A4) and determinism (A7).
//! Owner: W2 core-sim.

use omni_core::collision::{overlaps, CONTACT_EPSILON};
use omni_core::{
    Aabb, CoreError, EntityDesc, EntityKind, FaceStyle, Input, Limits, Material, MaterialId,
    Motion, ObjectId, SimConfig, Simulation, Vec3, World, FIXED_DT,
};

const TOL: f32 = 1e-3;

struct Builder {
    world: World,
    m: MaterialId,
}

impl Builder {
    fn new() -> Self {
        let bounds = Aabb::new(Vec3::new(-20.0, -20.0, 0.0), Vec3::new(20.0, 20.0, 10.0)).unwrap();
        let mut world = World::new(bounds, Limits::default()).unwrap();
        let s = FaceStyle {
            glyph: b'#',
            fg: 1,
            bg: 0,
        };
        let m = world
            .add_material(Material {
                top: s,
                side_x: s,
                side_y: s,
                bottom: s,
            })
            .unwrap();
        Self { world, m }
    }

    fn add(&mut self, min: [f32; 3], max: [f32; 3], motion: Motion, kind: EntityKind) -> ObjectId {
        self.world
            .add_entity(EntityDesc {
                aabb: Aabb::new(Vec3::from(min), Vec3::from(max)).unwrap(),
                material: self.m,
                motion,
                kind,
                label: None,
            })
            .unwrap()
    }

    fn wall(&mut self, min: [f32; 3], max: [f32; 3]) -> ObjectId {
        self.add(min, max, Motion::Static, EntityKind::Solid)
    }

    fn mover(&mut self, min: [f32; 3], max: [f32; 3], v: [f32; 3]) -> ObjectId {
        self.add(
            min,
            max,
            Motion::Linear {
                velocity: Vec3::from(v),
            },
            EntityKind::Solid,
        )
    }

    fn sim(self) -> Simulation {
        Simulation::new(self.world, SimConfig { seed: 7 })
    }
}

fn aabb(sim: &Simulation, id: ObjectId) -> Aabb {
    sim.world().entity(id).unwrap().aabb
}

fn run(sim: &mut Simulation, steps: u32) {
    for _ in 0..steps {
        sim.step();
        assert_no_solid_overlap(sim);
    }
}

/// Separation invariant: after every step no two solids overlap.
fn assert_no_solid_overlap(sim: &Simulation) {
    let es = sim.world().entities();
    for a in es.iter().filter(|e| e.kind == EntityKind::Solid) {
        for b in es
            .iter()
            .filter(|e| e.kind == EntityKind::Solid && e.id > a.id)
        {
            assert!(
                !overlaps(&a.aabb, &b.aabb),
                "tick {}: {:?} overlaps {:?}",
                sim.tick(),
                a,
                b
            );
        }
    }
}

#[test]
fn linear_moves_velocity_times_dt_per_tick() {
    let mut b = Builder::new();
    let id = b.mover([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [6.0, 0.0, 0.0]);
    let still = b.mover([5.0, 5.0, 0.0], [6.0, 6.0, 1.0], [0.0, 0.0, 0.0]);
    let mut sim = b.sim();
    run(&mut sim, 60);
    assert_eq!(sim.tick(), 60);
    assert!((aabb(&sim, id).min.x - 6.0).abs() < TOL);
    assert_eq!(aabb(&sim, id).min.y, 0.0);
    // Zero velocity: bit-identical box.
    assert_eq!(
        aabb(&sim, still),
        Aabb::new(Vec3::new(5.0, 5.0, 0.0), Vec3::new(6.0, 6.0, 1.0)).unwrap()
    );
}

#[test]
fn passes_under_a_raised_bridge_deck() {
    let mut b = Builder::new();
    // Deck at z 3..3.5 over x 0..10; footprint overlaps the mover's path.
    b.wall([0.0, -2.0, 3.0], [10.0, 2.0, 3.5]);
    let id = b.mover([-5.0, -0.5, 0.0], [-4.0, 0.5, 1.0], [6.0, 0.0, 0.0]);
    let mut sim = b.sim();
    run(&mut sim, 180); // 18 units
    assert!(aabb(&sim, id).min.x > 12.0, "{:?}", aabb(&sim, id));
}

#[test]
fn passes_on_top_of_a_deck_touching_its_surface() {
    let mut b = Builder::new();
    b.wall([0.0, -2.0, 3.0], [10.0, 2.0, 3.5]);
    // Rests exactly on the deck (shared face z = 3.5) and slides along it.
    let id = b.mover([1.0, -0.5, 3.5], [2.0, 0.5, 4.5], [6.0, 0.0, 0.0]);
    let mut sim = b.sim();
    run(&mut sim, 60);
    assert!((aabb(&sim, id).min.x - 7.0).abs() < TOL);
}

#[test]
fn passes_over_a_low_wall_but_a_same_height_wall_blocks() {
    let mut b = Builder::new();
    // Low wall z 0..1; mover flies at z 2..3 and passes.
    b.wall([5.0, -5.0, 0.0], [6.0, 5.0, 1.0]);
    let flyer = b.mover([0.0, -3.0, 2.0], [1.0, -2.0, 3.0], [6.0, 0.0, 0.0]);
    // Same-height walker at z 0..1 is blocked by the same wall.
    let walker = b.mover([0.0, 2.0, 0.0], [1.0, 3.0, 1.0], [6.0, 0.0, 0.0]);
    let mut sim = b.sim();
    run(&mut sim, 120);
    assert!(aabb(&sim, flyer).min.x > 10.0);
    let w = aabb(&sim, walker);
    assert!(w.max.x <= 5.0 + CONTACT_EPSILON, "{w:?}");
    assert!(w.max.x >= 5.0 - 6.0 * FIXED_DT - TOL, "{w:?}");
}

#[test]
fn sliding_along_a_touching_wall_is_not_blocked() {
    let mut b = Builder::new();
    b.wall([1.0, -10.0, 0.0], [2.0, 10.0, 1.0]);
    // Shares the face x = 1 with the wall and moves along +Y.
    let id = b.mover([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [0.0, 6.0, 0.0]);
    let mut sim = b.sim();
    run(&mut sim, 60);
    assert!((aabb(&sim, id).min.y - 6.0).abs() < TOL);
}

#[test]
fn diagonal_into_a_corner_is_blocked_on_both_axes_in_one_tick() {
    let mut b = Builder::new();
    b.wall([2.0, -5.0, 0.0], [3.0, 5.0, 1.0]); // blocks +X
    b.wall([-5.0, 2.0, 0.0], [2.0, 3.0, 1.0]); // blocks +Y
                                               // Corner gap 0.05 on both axes; one tick wants 0.1 on each.
    let id = b.mover([0.95, 0.95, 0.0], [1.95, 1.95, 1.0], [6.0, 6.0, 0.0]);
    let mut sim = b.sim();
    run(&mut sim, 1);
    // The swept move stops at contact on both axes in the same tick.
    let corner = Vec3::new(1.0, 1.0, 0.0);
    assert!((aabb(&sim, id).min - corner).abs().max_element() < 1e-5);
    run(&mut sim, 30);
    assert!((aabb(&sim, id).min - corner).abs().max_element() < 1e-5);
}

#[test]
fn blocked_axis_does_not_stop_the_free_axis() {
    let mut b = Builder::new();
    b.wall([2.0, -10.0, 0.0], [3.0, 10.0, 1.0]);
    let id = b.mover([0.95, 0.0, 0.0], [1.95, 1.0, 1.0], [6.0, 6.0, 0.0]);
    let mut sim = b.sim();
    run(&mut sim, 30);
    let a = aabb(&sim, id);
    assert!((a.min.x - 1.0).abs() < 1e-5, "stops touching the wall");
    assert!((a.min.y - 3.0).abs() < TOL);
}

#[test]
fn head_on_movers_never_overlap_and_lower_id_moves_first() {
    let mut b = Builder::new();
    let a = b.mover([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [6.0, 0.0, 0.0]);
    let c = b.mover([1.15, 0.0, 0.0], [2.15, 1.0, 1.0], [-6.0, 0.0, 0.0]);
    let mut sim = b.sim();
    run(&mut sim, 1);
    // id 0 takes the 0.1 step first, then id 1 closes the 0.05 gap to contact.
    assert!((aabb(&sim, a).max.x - 1.1).abs() < 1e-5);
    assert!((aabb(&sim, c).min.x - 1.1).abs() < 1e-5);
    run(&mut sim, 60);
}

#[test]
fn many_movers_stay_separated() {
    let mut b = Builder::new();
    b.wall([-20.0, -20.0, 0.0], [20.0, 20.0, 0.5]); // floor, touched by all
    for i in 0..6 {
        for j in 0..6 {
            let (x, y) = (-15.0 + 5.0 * i as f32, -15.0 + 5.0 * j as f32);
            let v = [
                ((i * 7 + j * 3) % 11) as f32 - 5.0,
                ((i * 5 + j * 9) % 13) as f32 - 6.0,
                0.0,
            ];
            b.mover([x, y, 0.5], [x + 1.5, y + 1.5, 1.5], v);
        }
    }
    let mut sim = b.sim();
    run(&mut sim, 600);
}

#[test]
fn decor_never_blocks_and_is_never_blocked() {
    let mut b = Builder::new();
    b.add(
        [3.0, -5.0, 0.0],
        [4.0, 5.0, 1.0],
        Motion::Static,
        EntityKind::Decor,
    );
    let solid = b.mover([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [6.0, 0.0, 0.0]);
    b.wall([0.0, 3.0, 0.0], [10.0, 4.0, 1.0]);
    let ghost = b.add(
        [0.0, 1.5, 0.0],
        [1.0, 2.5, 1.0],
        Motion::Linear {
            velocity: Vec3::new(0.0, 6.0, 0.0),
        },
        EntityKind::Decor,
    );
    let mut sim = b.sim();
    run(&mut sim, 60);
    assert!((aabb(&sim, solid).min.x - 6.0).abs() < TOL);
    assert!((aabb(&sim, ghost).min.y - 7.5).abs() < TOL);
}

#[test]
fn world_bounds_stop_motion_exactly_at_the_edge() {
    let mut b = Builder::new();
    let id = b.mover([17.0, 0.0, 0.0], [18.0, 1.0, 1.0], [100.0, 0.0, 50.0]);
    let decor = b.add(
        [-17.0, 0.0, 0.0],
        [-16.0, 1.0, 1.0],
        Motion::Linear {
            velocity: Vec3::new(-100.0, 0.0, -5.0),
        },
        EntityKind::Decor,
    );
    let mut sim = b.sim();
    run(&mut sim, 120);
    let bounds = sim.world().bounds();
    for e in sim.world().entities() {
        assert!(bounds.contains(&e.aabb), "{e:?}");
    }
    assert_eq!(aabb(&sim, id).max, Vec3::new(20.0, 1.0, 10.0));
    assert_eq!(aabb(&sim, decor).min, Vec3::new(-20.0, 0.0, 0.0));
}

#[test]
fn waypoints_stop_at_the_end_or_loop() {
    let pts = vec![Vec3::new(2.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 0.0)];
    let mut b = Builder::new();
    let once = b.add(
        [0.0, 0.0, 0.0],
        [1.0, 1.0, 1.0],
        Motion::Waypoints {
            points: pts.clone(),
            speed: 6.0,
            looped: false,
        },
        EntityKind::Solid,
    );
    let shifted: Vec<Vec3> = pts
        .iter()
        .map(|p| *p + Vec3::new(0.0, -10.0, 0.0))
        .collect();
    let looped = b.add(
        [0.0, -10.0, 0.0],
        [1.0, -9.0, 1.0],
        Motion::Waypoints {
            points: shifted.clone(),
            speed: 6.0,
            looped: true,
        },
        EntityKind::Solid,
    );
    let mut sim = b.sim();
    // 2 units at 6/s = 20 ticks per leg. Exactly on the first point after 20.
    run(&mut sim, 20);
    assert!((aabb(&sim, once).min - pts[0]).length() < TOL);
    run(&mut sim, 20);
    assert!((aabb(&sim, once).min - pts[1]).length() < TOL);
    // Non-looped: stays at the last point.
    run(&mut sim, 100);
    assert!((aabb(&sim, once).min - pts[1]).length() < TOL);
    // Looped: legs p0, p1, p0, p1, p0, p1, p0 take 7 × 20 = 140 ticks, so it
    // is back at the first point (a non-looped path would sit at p1).
    let at = aabb(&sim, looped).min;
    assert!((at - shifted[0]).length() < TOL, "{at:?}");
    // Mid-leg 10 ticks later: halfway to p1.
    run(&mut sim, 10);
    let at = aabb(&sim, looped).min;
    assert!((at - Vec3::new(2.0, -9.0, 0.0)).length() < TOL, "{at:?}");
}

#[test]
fn single_waypoint_at_start_and_zero_speed_do_not_move() {
    let mut b = Builder::new();
    let here = b.add(
        [0.0, 0.0, 0.0],
        [1.0, 1.0, 1.0],
        Motion::Waypoints {
            points: vec![Vec3::ZERO],
            speed: 3.0,
            looped: true,
        },
        EntityKind::Solid,
    );
    let frozen = b.add(
        [5.0, 0.0, 0.0],
        [6.0, 1.0, 1.0],
        Motion::Waypoints {
            points: vec![Vec3::new(9.0, 0.0, 0.0)],
            speed: 0.0,
            looped: false,
        },
        EntityKind::Solid,
    );
    let mut sim = b.sim();
    run(&mut sim, 30);
    assert_eq!(aabb(&sim, here).min, Vec3::ZERO);
    assert_eq!(aabb(&sim, frozen).min, Vec3::new(5.0, 0.0, 0.0));
}

#[test]
fn blocked_waypoint_follower_waits_then_resumes() {
    let mut b = Builder::new();
    let mover = b.add(
        [0.0, 0.0, 0.0],
        [1.0, 1.0, 1.0],
        Motion::Waypoints {
            points: vec![Vec3::new(4.0, 0.0, 0.0), Vec3::new(4.0, 4.0, 0.0)],
            speed: 6.0,
            looped: false,
        },
        EntityKind::Solid,
    );
    // A wall in the way; a controlled "door" that moves out of the way.
    let door = b.add(
        [3.0, -1.0, 0.0],
        [3.5, 2.0, 1.0],
        Motion::Controlled { speed: 6.0 },
        EntityKind::Solid,
    );
    let mut sim = b.sim();
    run(&mut sim, 60);
    assert!(aabb(&sim, mover).max.x <= 3.0 + CONTACT_EPSILON);
    sim.set_input(
        door,
        Input {
            move_dir: Vec3::new(0.0, -5.0, 0.0),
        },
    )
    .unwrap();
    run(&mut sim, 60); // door moves 6 units down, out of the path
    sim.set_input(door, Input::default()).unwrap();
    run(&mut sim, 120);
    assert!((aabb(&sim, mover).min - Vec3::new(4.0, 4.0, 0.0)).length() < TOL);
}

#[test]
fn controlled_input_is_normalised_validated_and_stops_on_zero() {
    let mut b = Builder::new();
    let p = b.add(
        [0.0, 0.0, 0.0],
        [1.0, 1.0, 1.0],
        Motion::Controlled { speed: 6.0 },
        EntityKind::Solid,
    );
    let wall = b.wall([10.0, 10.0, 0.0], [11.0, 11.0, 1.0]);
    let mut sim = b.sim();
    assert_eq!(
        sim.set_input(ObjectId(9), Input::default()),
        Err(CoreError::UnknownObject(ObjectId(9)))
    );
    assert_eq!(
        sim.set_input(wall, Input::default()),
        Err(CoreError::NotControllable(wall))
    );
    assert_eq!(
        sim.set_input(
            p,
            Input {
                move_dir: Vec3::new(f32::NAN, 0.0, 0.0)
            }
        ),
        Err(CoreError::NonFinite {
            field: "input.move_dir"
        })
    );
    // No input yet: does not move.
    run(&mut sim, 10);
    assert_eq!(aabb(&sim, p).min, Vec3::ZERO);
    // Length 1000 input still moves at `speed`.
    sim.set_input(
        p,
        Input {
            move_dir: Vec3::new(1000.0, 0.0, 0.0),
        },
    )
    .unwrap();
    run(&mut sim, 60);
    assert!((aabb(&sim, p).min.x - 6.0).abs() < TOL);
    sim.set_input(p, Input::default()).unwrap();
    let before = aabb(&sim, p);
    run(&mut sim, 30);
    assert_eq!(aabb(&sim, p), before);
}

#[test]
fn authored_overlap_can_separate() {
    let mut b = Builder::new();
    b.wall([0.0, 0.0, 0.0], [2.0, 2.0, 1.0]);
    let id = b.mover([1.0, 0.5, 0.0], [2.5, 1.5, 1.0], [6.0, 0.0, 0.0]);
    let mut sim = b.sim();
    for _ in 0..60 {
        sim.step();
    }
    let a = aabb(&sim, id);
    assert!(a.min.x > 2.0, "{a:?}");
}

fn scene() -> Simulation {
    let mut b = Builder::new();
    b.wall([-20.0, -20.0, 0.0], [20.0, 20.0, 0.5]);
    b.wall([0.0, -2.0, 3.0], [10.0, 2.0, 3.5]);
    for i in 0..8 {
        let x = -16.0 + 4.0 * i as f32;
        b.mover(
            [x, -10.0, 0.5],
            [x + 1.0, -9.0, 1.5],
            [3.0 - i as f32, 1.0 + 0.37 * i as f32, 0.0],
        );
    }
    b.add(
        [-1.0, -1.0, 0.5],
        [0.0, 0.0, 1.5],
        Motion::Waypoints {
            points: vec![
                Vec3::new(5.0, -1.0, 0.5),
                Vec3::new(5.0, 6.0, 4.0),
                Vec3::new(-1.0, -1.0, 0.5),
            ],
            speed: 2.5,
            looped: true,
        },
        EntityKind::Solid,
    );
    b.add(
        [8.0, 8.0, 0.5],
        [9.0, 9.0, 1.5],
        Motion::Controlled { speed: 4.0 },
        EntityKind::Solid,
    );
    b.sim()
}

fn drive(sim: &mut Simulation, steps: u32) {
    let player = ObjectId(sim.world().entities().len() as u32 - 1);
    for t in 0..steps {
        let dir = match (t / 40) % 4 {
            0 => Vec3::X,
            1 => Vec3::new(0.3, -1.0, 0.0),
            2 => Vec3::NEG_X,
            _ => Vec3::Y,
        };
        sim.set_input(player, Input { move_dir: dir }).unwrap();
        sim.step();
    }
}

#[test]
fn same_scene_seed_and_steps_give_bit_identical_state() {
    let mut a = scene();
    let mut b = scene();
    drive(&mut a, 500);
    drive(&mut b, 500);
    assert_eq!(a.tick(), 500);
    assert_eq!(a.tick(), b.tick());
    assert_eq!(a.world().revision(), b.world().revision());
    let bits = |s: &Simulation| -> Vec<u32> {
        s.world()
            .entities()
            .iter()
            .flat_map(|e| {
                e.aabb
                    .min
                    .to_array()
                    .into_iter()
                    .chain(e.aabb.max.to_array())
            })
            .map(f32::to_bits)
            .collect()
    };
    assert_eq!(bits(&a), bits(&b));
    // Something actually moved.
    assert_ne!(bits(&a), bits(&scene()));
    assert_no_solid_overlap(&a);
}

#[test]
fn static_world_steps_without_changing_revision() {
    let mut b = Builder::new();
    b.wall([0.0, 0.0, 0.0], [1.0, 1.0, 1.0]);
    let mut sim = b.sim();
    let r = sim.world().revision();
    run(&mut sim, 10);
    assert_eq!(sim.tick(), 10);
    assert_eq!(sim.world().revision(), r);
}

/// Regression for review finding D1: a fast mover must not pass through a
/// thin wall (the whole per-tick move used to be tested only at its end).
#[test]
fn fast_mover_does_not_tunnel_through_a_thin_wall() {
    let mut b = Builder::new();
    b.wall([1.2, -5.0, 0.0], [1.7, 5.0, 1.0]); // 0.5 thick
    let id = b.mover([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [120.0, 0.0, 0.0]); // 2 u/tick
    let mut sim = b.sim();
    run(&mut sim, 3);
    let a = aabb(&sim, id);
    assert!((a.max.x - 1.2).abs() < 1e-5, "stopped at the wall: {a:?}");
    // MAX_SPEED is the fastest valid motion: still blocked.
    let mut b = Builder::new();
    b.wall([1.2, -5.0, 0.0], [1.25, 5.0, 1.0]); // 0.05 thick
    let id = b.mover([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [1000.0, 0.0, 0.0]);
    let mut sim = b.sim();
    run(&mut sim, 5);
    assert!((aabb(&sim, id).max.x - 1.2).abs() < 1e-5);
}

/// Regression for review finding D1: a fast mover whose whole step would
/// land inside a wall must still advance to contact instead of freezing.
#[test]
fn fast_mover_reaches_the_wall_instead_of_stalling() {
    let mut b = Builder::new();
    b.wall([6.0, -5.0, 0.0], [16.0, 5.0, 1.0]); // 10 thick, 5 units away
    let id = b.mover([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [600.0, 0.0, 0.0]); // 10 u/tick
    let mut sim = b.sim();
    run(&mut sim, 30);
    assert!((aabb(&sim, id).max.x - 6.0).abs() < 1e-5);
}
