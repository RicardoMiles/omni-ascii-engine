//! core7 P2: Case B render paths (drawn car with shadowed, mounted spot
//! headlamps; pools on the ground while the car turns at run time).
//! Owner: core-visual worker.

mod visual_support;

use std::f32::consts::FRAC_PI_2;

use omni_core::{
    irradiance, render, Aabb, Ambient, Anchor, Camera, Cell, CharacterFrame, EntityDesc,
    EntityKind, EntityPose, GridSize, LightId, LightMount, MaterialId, Motion, ObjectId, Pattern,
    PointLight, Rgb, Shape, SimConfig, Simulation, Spot, SurfaceHit, Vec3, VisualInstance, World,
};
use visual_support::*;

/// Ground slab plus a 4 × 2 × 1 drawn car centred on the origin, facing
/// +X, with two shadowed spot headlamps mounted just inside its nose.
fn drive_world(nose: f32) -> (World, ObjectId, [LightId; 2]) {
    let mut w = world();
    w.set_ambient(Ambient {
        color: Rgb::new(40, 50, 90),
        intensity: 0.15,
    })
    .unwrap();
    let ground = w
        .add_surface_material(textured(Pattern::Noise, Anchor::World))
        .unwrap();
    let body = w.add_surface_material(flat(b'H')).unwrap();
    visual_entity(
        &mut w,
        Vec3::new(-15.0, -15.0, -0.5),
        Vec3::new(15.0, 15.0, 0.0),
        vec![solid(
            Shape::Box {
                half: Vec3::new(15.0, 15.0, 0.25),
            },
            ground,
            Vec3::new(0.0, 0.0, 0.25),
        )],
    );
    let car = w
        .add_entity(EntityDesc {
            aabb: Aabb::new(Vec3::new(-2.0, -1.0, 0.0), Vec3::new(2.0, 1.0, 1.0)).unwrap(),
            material: MaterialId(0),
            motion: Motion::Driven {
                speed: 2.0,
                turn_rate: 90f32.to_radians(),
            },
            kind: EntityKind::Solid,
            label: None,
        })
        .unwrap();
    let asset = w
        .add_visual(
            omni_core::VisualAsset::new(
                vec![solid(
                    Shape::Box {
                        half: Vec3::new(2.0, 1.0, 0.5),
                    },
                    body,
                    Vec3::new(0.0, 0.0, 0.5),
                )],
                None,
            )
            .unwrap(),
        )
        .unwrap();
    w.attach_visual(
        car,
        VisualInstance {
            asset,
            offset: Vec3::ZERO,
            yaw: 0.0,
        },
    )
    .unwrap();
    let lamps = [-0.6f32, 0.6].map(|y| {
        let l = w
            .add_light(PointLight {
                pos: Vec3::ZERO,
                color: Rgb::new(255, 240, 200),
                intensity: 3.0,
                radius: 9.0,
                shadows: true,
                enabled: true,
            })
            .unwrap();
        w.set_light_mount(
            l,
            Some(LightMount {
                parent: car,
                offset: Vec3::new(nose, y, 0.6),
            }),
        )
        .unwrap();
        w.set_light_spot(
            l,
            Some(Spot {
                dir: Vec3::new(1.0, 0.0, -0.35),
                inner: 12f32.to_radians(),
                outer: 28f32.to_radians(),
            }),
        )
        .unwrap();
        l
    });
    (w, car, lamps)
}

fn ground_hit(x: f32, y: f32) -> SurfaceHit {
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

fn direct(w: &World, x: f32, y: f32) -> f32 {
    // Ambient alone on an upward ground point far from the lamps.
    let amb = irradiance(w, &ground_hit(-12.0, 12.0)).x;
    irradiance(w, &ground_hit(x, y)).x - amb
}

#[test]
fn headlamps_inside_the_nose_still_light_the_ground_ahead() {
    // Lamps set 0.05 and 0.3 into the body (bulb radius 0.1): before core7
    // the deeper pair lit nothing because the car's own body blocked them.
    for nose in [1.95f32, 1.7] {
        let (mut w, car, lamps) = drive_world(nose);
        let ahead = direct(&w, 5.0, 0.0);
        let behind = direct(&w, -5.0, 0.0);
        assert!(ahead > 0.1, "nose {nose}: pool ahead {ahead}");
        assert!(behind.abs() < 1e-6, "nose {nose}: behind {behind}");
        // Other geometry still shadows the pool: a post right ahead.
        let post = entity(&mut w, Vec3::new(3.0, -1.5, 0.0), Vec3::new(3.4, 1.5, 2.0));
        assert!(direct(&w, 5.0, 0.0) < ahead * 0.05, "post must shadow");
        let _ = (car, lamps, post);
    }
}

fn frame_of(w: &World, cam: &Camera, grid: GridSize) -> CharacterFrame {
    let mut f = CharacterFrame::new(grid).unwrap();
    let stats = render(
        w,
        cam,
        Cell::empty(Rgb::new(0, 0, 0), Rgb::new(0, 0, 0)),
        &mut f,
    );
    assert!(!stats.truncated);
    f
}

/// Brightness-weighted centroid (world XY) of ground cells lit by the
/// headlamps: cells whose fg is brighter than with the lamps off.
fn pool_centroid(
    on: &CharacterFrame,
    off: &CharacterFrame,
    cam: &Camera,
    grid: GridSize,
) -> (Vec3, usize) {
    let mut sum = Vec3::ZERO;
    let mut weight = 0.0;
    let mut cells = 0;
    let width = usize::from(grid.width);
    for (i, (a, b)) in on.cells().iter().zip(off.cells()).enumerate() {
        if a.object != Some(ObjectId(0)) {
            continue;
        }
        let gain = f32::from(a.fg.g) - f32::from(b.fg.g);
        if gain <= 8.0 {
            continue;
        }
        let (col, row) = ((i % width) as u16, (i / width) as u16);
        let ray = cam.cell_ray(col, row, grid);
        // Ground plane z = 0.
        let t = -ray.origin.z / ray.dir.z;
        sum += (ray.origin + ray.dir * t) * gain;
        weight += gain;
        cells += 1;
    }
    (sum / weight.max(1e-6), cells)
}

#[test]
fn the_headlamp_pool_is_drawn_ahead_and_follows_a_run_time_turn() {
    let (w, car, lamps) = drive_world(1.7);
    let grid = GridSize::new(120, 60);
    let cam = Camera::new(camera_at(Vec3::new(0.0, 2.0, 0.0), 6.0)).unwrap();
    let mut sim = Simulation::new(w, SimConfig::default());
    sim.set_pose_target(
        car,
        EntityPose {
            pos: Vec3::ZERO,
            yaw: FRAC_PI_2,
        },
    )
    .unwrap();
    let mut last_angle = -0.1f32;
    for step in 0..=60 {
        if step > 0 {
            sim.step();
        }
        if step % 10 != 0 {
            continue;
        }
        let on = frame_of(sim.world(), &cam, grid);
        let mut dark = sim.world().clone();
        for l in lamps {
            let mut p = dark.lights()[usize::from(l.0)];
            p.enabled = false;
            dark.set_light(l, p).unwrap();
        }
        let off = frame_of(&dark, &cam, grid);
        let (c, cells) = pool_centroid(&on, &off, &cam, grid);
        let yaw = sim.world().heading(car).unwrap();
        let angle = c.y.atan2(c.x);
        eprintln!("step {step}: yaw {yaw:.3} pool {angle:.3} cells {cells}");
        assert!(cells > 40, "step {step}: pool cells {cells}");
        // The pool lies ahead of the car, along its current heading.
        assert!(
            (angle - yaw).abs() < 0.05,
            "step {step}: pool at {angle} rad, heading {yaw}"
        );
        assert!(angle >= last_angle - 1e-3, "pool turns one way");
        last_angle = angle;
    }
    assert!((sim.world().heading(car).unwrap() - FRAC_PI_2).abs() < 1e-3);
}
