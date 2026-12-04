//! core8 (R14-1): a car-like asset (curved wheels, a belt thinner than a
//! cell, a trim bar) turning 1° per step must not blink between two glyphs
//! from step to step ("A-B-A"). Owner: core-visual worker.

mod visual_support;

use glam::Quat;
use omni_core::{
    render, Anchor, Camera, Cell, CharacterFrame, GridSize, ObjectId, Part, PartRole, Pattern,
    ProcMaterial, Rgb, Shape, Vec3, VisualAsset, VisualInstance,
};
use visual_support::*;

fn paint(pattern: Pattern, ramp: &[u8], seed: u64) -> ProcMaterial {
    ProcMaterial {
        ramp: ramp.to_vec(),
        dark: Rgb::new(30, 20, 10),
        lit: Rgb::new(240, 150, 50),
        bg: Rgb::new(20, 12, 6),
        pattern,
        feature: 0.2,
        variation: 0.3,
        seed,
        anchor: Anchor::Object,
        emissive: 0.3,
    }
}

fn car_frames(steps: usize) -> Vec<CharacterFrame> {
    let mut w = world();
    let body = w
        .add_surface_material(paint(Pattern::Rows { period: 0.16 }, b".:-=", 1))
        .unwrap();
    let tyre = w
        .add_surface_material(paint(Pattern::Noise, b".:oO", 2))
        .unwrap();
    let trim = w
        .add_surface_material(paint(Pattern::Rows { period: 0.05 }, b"._-=", 3))
        .unwrap();
    let mut parts = vec![
        solid(
            Shape::Box {
                half: Vec3::new(2.0, 1.0, 0.35),
            },
            body,
            Vec3::new(0.0, 0.0, 0.75),
        ),
        // Belt line: a plate far thinner than a cell.
        solid(
            Shape::Box {
                half: Vec3::new(1.9, 1.005, 0.02),
            },
            trim,
            Vec3::new(0.0, 0.0, 1.1),
        ),
        // Roof rail: a bar.
        solid(
            Shape::Box {
                half: Vec3::new(0.8, 0.025, 0.025),
            },
            trim,
            Vec3::new(-0.5, 0.66, 1.9),
        ),
    ];
    for (x, y) in [(1.4, 0.98), (1.4, -0.98), (-1.4, 0.98), (-1.4, -0.98)] {
        parts.push(Part {
            shape: Shape::Cylinder {
                radius: 0.42,
                half_height: 0.14,
            },
            material: tyre,
            offset: Vec3::new(x, y, 0.42),
            rotation: Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            role: PartRole::Solid,
        });
    }
    let id = visual_entity(
        &mut w,
        Vec3::new(-2.0, -2.0, 0.0),
        Vec3::new(2.0, 2.0, 2.0),
        parts.clone(),
    );
    let asset = w
        .add_visual(VisualAsset::new(parts, None).unwrap())
        .unwrap();
    let cam = Camera::new(camera_at(Vec3::new(0.0, 0.0, 1.0), 15.0)).unwrap();
    let grid = GridSize::new(120, 60);
    (0..steps)
        .map(|k| {
            w.attach_visual(
                id,
                VisualInstance {
                    asset,
                    offset: Vec3::ZERO,
                    yaw: (20.0 + k as f32).to_radians(),
                },
            )
            .unwrap();
            let mut f = CharacterFrame::new(grid).unwrap();
            render(
                &w,
                &cam,
                Cell::empty(Rgb::new(0, 0, 0), Rgb::new(0, 0, 0)),
                &mut f,
            );
            f
        })
        .collect()
}

#[test]
fn a_turning_car_does_not_blink_between_glyphs() {
    let frames = car_frames(60);
    let car = Some(ObjectId(0));
    let mut per_step = Vec::new();
    for t in frames.windows(3) {
        let n = (0..t[0].cells().len())
            .filter(|&i| {
                let (a, b, c) = (t[0].cells()[i], t[1].cells()[i], t[2].cells()[i]);
                a.object == car
                    && b.object == car
                    && c.object == car
                    && a.glyph == c.glyph
                    && a.glyph != b.glyph
            })
            .count();
        per_step.push(n);
    }
    let mean = per_step.iter().sum::<usize>() as f32 / per_step.len() as f32;
    let max = *per_step.iter().max().unwrap();
    eprintln!("A-B-A per step: mean {mean:.1} max {max}");
    assert!(mean < MEAN_LIMIT, "mean {mean}");
    assert!(max <= MAX_LIMIT, "max {max}");
}

// Measured: before core8 mean 2.6, max 8; after mean 1.2, max 5.
const MEAN_LIMIT: f32 = 2.0;
const MAX_LIMIT: usize = 6;
