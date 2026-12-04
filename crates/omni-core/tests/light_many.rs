//! core7 (R13-5): many overlapping lights. Every light reaching a point is
//! evaluated (no per-hit cut below `MAX_LIGHTS`), so adding a light never
//! removes light, equal lights add up, and a moving light cannot reorder
//! other lights in or out of the sum. Owner: core-visual worker.

mod visual_support;

use omni_core::{
    irradiance, raycast, render, Ambient, Anchor, Camera, Cell, CharacterFrame, GridSize, LightId,
    ObjectId, Pattern, PointLight, Rgb, Shape, SurfaceHit, Vec3, World, MAX_LIGHTS,
    MAX_LIGHTS_PER_HIT,
};
use visual_support::*;

const DARK: Ambient = Ambient {
    color: Rgb::new(0, 0, 0),
    intensity: 0.0,
};

fn bulb(pos: Vec3, intensity: f32) -> PointLight {
    PointLight {
        pos,
        color: Rgb::new(255, 255, 255),
        intensity,
        radius: 20.0,
        shadows: true,
        enabled: true,
    }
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

/// Unshadowed direct light of one white bulb on an upward ground point.
fn analytic(l: &PointLight, p: Vec3) -> f32 {
    let to = l.pos - p;
    let d = to.length();
    if d >= l.radius {
        return 0.0;
    }
    let ndotl = (to.z / d).max(0.0);
    let x = d / l.radius;
    l.intensity * (1.0 - x * x).powi(2) * ndotl
}

#[test]
fn every_light_is_evaluated() {
    assert_eq!(MAX_LIGHTS_PER_HIT, MAX_LIGHTS);
}

#[test]
fn equal_lights_at_one_place_add_up() {
    // 9 (one past the old cut of 8), 12 (Case A) and 32 equal lights at the
    // same place give exactly N times one light: none fades or drops out.
    let p = ground_hit(0.5, -0.3);
    let one = {
        let mut w = world();
        w.set_ambient(DARK).unwrap();
        w.add_light(bulb(Vec3::new(0.0, 0.0, 2.0), 0.4)).unwrap();
        irradiance(&w, &p).x
    };
    assert!(one > 0.1);
    for n in [1usize, 8, 9, 12, 32] {
        let mut w = world();
        w.set_ambient(DARK).unwrap();
        for _ in 0..n {
            w.add_light(bulb(Vec3::new(0.0, 0.0, 2.0), 0.4)).unwrap();
        }
        let got = irradiance(&w, &p).x;
        let want = one * n as f32;
        assert!(
            (got - want).abs() <= want * 1e-5,
            "{n} lights: {got} vs {want}"
        );
    }
}

#[test]
fn near_equal_lights_add_up() {
    // 12 lights within 3 % of each other in strength, close together.
    let mut w = world();
    w.set_ambient(DARK).unwrap();
    let lights: Vec<PointLight> = (0..12)
        .map(|k| {
            let kf = k as f32;
            bulb(
                Vec3::new(0.01 * kf, -0.01 * kf, 2.0 + 0.002 * kf),
                0.3 * (1.0 + 0.0025 * kf),
            )
        })
        .collect();
    for l in &lights {
        w.add_light(*l).unwrap();
    }
    for (x, y) in [(0.0, 0.0), (1.0, 0.5), (-2.0, 1.5)] {
        let h = ground_hit(x, y);
        let want: f32 = lights.iter().map(|l| analytic(l, h.pos)).sum();
        let got = irradiance(&w, &h).x;
        assert!(
            (got - want).abs() <= want * 1e-5,
            "({x},{y}): {got} vs {want}"
        );
    }
}

/// Ground slab with a wall, so some lights are shadowed.
fn walled() -> World {
    let mut w = world();
    w.set_ambient(Ambient {
        color: Rgb::new(60, 80, 140),
        intensity: 0.2,
    })
    .unwrap();
    let ground = w
        .add_surface_material(textured(Pattern::Noise, Anchor::World))
        .unwrap();
    visual_entity(
        &mut w,
        Vec3::new(-10.0, -10.0, -0.5),
        Vec3::new(10.0, 10.0, 0.0),
        vec![solid(
            Shape::Box {
                half: Vec3::new(10.0, 10.0, 0.25),
            },
            ground,
            Vec3::new(0.0, 0.0, 0.25),
        )],
    );
    visual_entity(
        &mut w,
        Vec3::new(-3.0, 1.0, 0.0),
        Vec3::new(3.0, 1.5, 2.5),
        vec![solid(
            Shape::Box {
                half: Vec3::new(3.0, 0.25, 1.25),
            },
            ground,
            Vec3::new(0.0, 0.0, 1.25),
        )],
    );
    w
}

fn spread_light(k: usize) -> PointLight {
    let kf = k as f32;
    PointLight {
        pos: Vec3::new(
            4.0 * (kf * 2.399).cos(),
            4.0 * (kf * 2.399).sin(),
            0.8 + 0.25 * (k % 5) as f32,
        ),
        color: [
            Rgb::new(255, 176, 96),
            Rgb::new(96, 160, 255),
            Rgb::new(160, 255, 120),
            Rgb::new(255, 255, 255),
        ][k % 4],
        intensity: 0.5 + 0.05 * (k % 7) as f32,
        radius: 8.0,
        shadows: true,
        enabled: true,
    }
}

#[test]
fn adding_a_light_never_lowers_irradiance() {
    // 32 shadowed lights added one by one over a walled yard: at every
    // sampled surface point each channel only grows (tolerance 1e-6).
    let mut w = walled();
    let points: Vec<SurfaceHit> = (0..15)
        .flat_map(|i| (0..15).map(move |j| (i, j)))
        .filter_map(|(i, j)| {
            let target = Vec3::new(-7.0 + i as f32, -7.0 + j as f32, 0.5);
            let dir = Vec3::new(0.3, 0.4, -1.0).normalize();
            raycast(
                &w,
                &omni_core::Ray {
                    origin: target - dir * 20.0,
                    dir,
                },
                f32::NEG_INFINITY,
                f32::INFINITY,
            )
        })
        .collect();
    assert!(points.len() > 200);
    let mut last: Vec<Vec3> = points.iter().map(|h| irradiance(&w, h)).collect();
    let mut grew = 0;
    for k in 0..MAX_LIGHTS {
        w.add_light(spread_light(k)).unwrap();
        for (h, prev) in points.iter().zip(last.iter_mut()) {
            let now = irradiance(&w, h);
            assert!(
                now.cmpge(*prev - Vec3::splat(1e-6)).all(),
                "light {k} lowered {:?}: {prev:?} -> {now:?}",
                h.pos
            );
            grew += usize::from(now.x > prev.x + 1e-4);
            *prev = now;
        }
    }
    assert!(grew > 1000, "lights must reach the points: {grew}");
}

#[test]
fn a_moving_light_changes_only_its_own_share() {
    // 16 unshadowed lights reach one point; light 0 sweeps through the
    // ranking over 120 steps. Each step's irradiance equals the analytic
    // sum, so no other light enters or leaves the sum as it moves.
    let mut w = world();
    w.set_ambient(DARK).unwrap();
    let mut lights: Vec<PointLight> = (0..16)
        .map(|k| PointLight {
            shadows: false,
            ..bulb(
                Vec3::new(0.3 * k as f32 - 2.0, 0.2, 2.0),
                0.2 + 0.01 * k as f32,
            )
        })
        .collect();
    for l in &lights {
        w.add_light(*l).unwrap();
    }
    let h = ground_hit(0.0, 0.0);
    for step in 0..=120 {
        lights[0].pos = Vec3::new(-6.0 + 0.1 * step as f32, 0.0, 1.5);
        w.set_light(LightId(0), lights[0]).unwrap();
        let want: f32 = lights.iter().map(|l| analytic(l, h.pos)).sum();
        let got = irradiance(&w, &h).x;
        assert!(
            (got - want).abs() <= want * 1e-5,
            "step {step}: {got} vs {want}"
        );
    }
}

const MAX_STEP_LUMA: f32 = 6.0;
const MAX_STEP_JUMPS: usize = 40;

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

#[test]
fn many_moving_lights_render_deterministically_and_stay_continuous_under_pan() {
    // Unshadowed: a light sweeping behind the wall would otherwise move
    // whole shadows between steps and hide pops in that noise.
    // All 16 sit close together, so most lit cells have more than 8 lights
    // of similar strength and a moving one keeps changing the ranking.
    let lamp = |k: usize| {
        let a = k as f32 * 2.399;
        PointLight {
            pos: Vec3::new(1.5 * a.cos(), 1.5 * a.sin(), 1.5),
            intensity: 0.25 + 0.02 * k as f32,
            radius: 8.0,
            shadows: false,
            ..spread_light(k)
        }
    };
    let mut w = walled();
    for k in 0..16 {
        w.add_light(lamp(k)).unwrap();
    }
    let grid = GridSize::new(100, 50);
    let mut cam = Camera::new(camera_at(Vec3::new(0.0, 0.0, 0.5), 16.0)).unwrap();
    // Moving lights: two runs give the same frames.
    let run = |w: &mut World| -> Vec<CharacterFrame> {
        (0..30)
            .map(|step| {
                for k in 0..4 {
                    let mut l = lamp(k);
                    let t = step as f32 * 0.1 + k as f32;
                    l.pos = Vec3::new(2.5 * t.cos(), 2.5 * t.sin(), 1.5);
                    w.set_light(LightId(k as u16), l).unwrap();
                }
                frame_of(w, &cam, grid)
            })
            .collect()
    };
    let a = run(&mut w);
    let b = run(&mut w);
    assert!(a.iter().zip(&b).all(|(x, y)| x.cells() == y.cells()));
    // Pop guard (R14-8; fails with MAX_LIGHTS_PER_HIT = 8: 27 vs up to 69
    // cells per step). The lights move 0.1 rad per step, so between two
    // frames only cells near a moving light may change much. A light
    // entering or leaving a per-hit cut would jump a whole lit area.
    let luma = |c: &Cell| {
        0.2126 * f32::from(c.fg.r) + 0.7152 * f32::from(c.fg.g) + 0.0722 * f32::from(c.fg.b)
    };
    let jumps: Vec<usize> = a
        .windows(2)
        .map(|p| {
            p[0].cells()
                .iter()
                .zip(p[1].cells())
                .filter(|(x, y)| (luma(x) - luma(y)).abs() > MAX_STEP_LUMA)
                .count()
        })
        .collect();
    assert!(
        jumps.iter().all(|&n| n <= MAX_STEP_JUMPS),
        "luma jumps per step {jumps:?}"
    );
    // Pan by whole cells: the image shifts by that many cells, with no
    // lighting change on the cells seen in both frames.
    let before = frame_of(&w, &cam, grid);
    cam.pan(1.0, 0.0);
    let after = frame_of(&w, &cam, grid);
    let width = usize::from(grid.width);
    let at = |f: &CharacterFrame, c: usize, r: usize| f.cells()[r * width + c];
    let mut best = 0usize;
    for shift in [-1isize, 1] {
        let mut same = 0;
        for r in 0..usize::from(grid.height) {
            for c in 1..width - 1 {
                let c2 = (c as isize + shift) as usize;
                let (x, y) = (at(&after, c, r), at(&before, c2, r));
                same += usize::from(x.glyph == y.glyph && x.fg == y.fg);
            }
        }
        best = best.max(same);
    }
    let total = (width - 2) * usize::from(grid.height);
    assert!(
        best * 100 >= total * 99,
        "pan: {best} of {total} cells match"
    );
}
