//! Shared helpers for the `render_*` tests: small worlds built through the
//! public World API, and a brute-force oracle (every cell ray against every
//! box) to check the binned renderer against.

#![allow(dead_code)]

use omni_core::render::{DEPTH_EPSILON, HIT_EPSILON};

/// Mirrors the renderer's private near-parallel threshold.
const PARALLEL_EPSILON: f32 = 1e-6;
use omni_core::{
    Aabb, Camera, CameraDesc, Cell, CharacterFrame, EntityDesc, EntityKind, FaceStyle, GridSize,
    Limits, Material, MaterialId, Motion, ObjectId, Palette, Rgb, Vec3, World,
};

pub const BLACK: Rgb = Rgb::new(0, 0, 0);

/// Palette: 0 black, 1 white, 2 grey, 3 red, 4 green, 5 blue.
pub fn palette() -> Palette {
    Palette::new(vec![
        BLACK,
        Rgb::new(255, 255, 255),
        Rgb::new(128, 128, 128),
        Rgb::new(200, 40, 40),
        Rgb::new(40, 200, 40),
        Rgb::new(40, 40, 200),
    ])
    .unwrap()
}

pub fn style(glyph: u8, fg: u8) -> FaceStyle {
    FaceStyle { glyph, fg, bg: 0 }
}

/// Material whose four faces use four different glyphs.
pub fn faces(top: u8, side_x: u8, side_y: u8, bottom: u8, fg: u8) -> Material {
    Material {
        top: style(top, fg),
        side_x: style(side_x, fg),
        side_y: style(side_y, fg),
        bottom: style(bottom, fg),
    }
}

/// Material with one glyph on every face.
pub fn solid(glyph: u8, fg: u8) -> Material {
    faces(glyph, glyph, glyph, glyph, fg)
}

pub fn empty_world() -> World {
    let bounds = Aabb::new(Vec3::splat(-200.0), Vec3::splat(200.0)).unwrap();
    let mut world = World::new(bounds, Limits::default()).unwrap();
    world.set_palette(palette()).unwrap();
    world
}

/// One box entry: corners and material.
pub type BoxSpec = ([f32; 3], [f32; 3], Material);

/// World of the given boxes, inserted (ids assigned) in the given order.
pub fn world_of(boxes: &[BoxSpec]) -> World {
    let mut world = empty_world();
    for (min, max, mat) in boxes {
        // Equal materials share one id (worlds hold at most 256).
        let m: MaterialId = match world.materials().iter().position(|x| x == mat) {
            Some(i) => MaterialId(i as u16),
            None => world.add_material(*mat).unwrap(),
        };
        world
            .add_entity(EntityDesc {
                aabb: Aabb::new(Vec3::from_array(*min), Vec3::from_array(*max)).unwrap(),
                material: m,
                motion: Motion::Static,
                kind: EntityKind::Solid,
                label: None,
            })
            .unwrap();
    }
    world
}

pub fn background() -> Cell {
    Cell::empty(BLACK, BLACK)
}

pub fn default_camera() -> Camera {
    Camera::new(CameraDesc::default()).unwrap()
}

/// Straight-down camera, 1 column per unit, square cells, screen right = +X
/// and screen up = +Y (yaw −90°): cell (c, r) centre is at world
/// x = c + 0.5 − W/2, y = −(r + 0.5 − H/2).
pub fn top_down_camera() -> Camera {
    Camera::new(CameraDesc {
        yaw: -std::f32::consts::FRAC_PI_2,
        pitch: std::f32::consts::FRAC_PI_2,
        zoom: 1.0,
        char_aspect: 1.0,
        ..CameraDesc::default()
    })
    .unwrap()
}

pub fn render_new(world: &World, camera: &Camera, grid: GridSize) -> CharacterFrame {
    let mut frame = CharacterFrame::new(grid).unwrap();
    omni_core::render(world, camera, background(), &mut frame);
    frame
}

/// Brute-force reference: each cell ray against every box, nearest entry wins,
/// depth ties within `DEPTH_EPSILON` to the lower id. Returns (object, depth).
pub fn oracle(world: &World, camera: &Camera, grid: GridSize) -> Vec<(Option<ObjectId>, f32)> {
    let mut out = Vec::with_capacity(grid.cell_count());
    for row in 0..grid.height {
        for col in 0..grid.width {
            let ray = camera.cell_ray(col, row, grid);
            let mut best: (Option<ObjectId>, f32) = (None, f32::INFINITY);
            for e in world.entities() {
                let Some(t) = entry(ray.origin, ray.dir, &e.aabb) else {
                    continue;
                };
                let better = t < best.1 - DEPTH_EPSILON
                    || ((t - best.1).abs() <= DEPTH_EPSILON && best.0.is_none_or(|b| e.id < b));
                if better {
                    best = (Some(e.id), t);
                }
            }
            out.push(best);
        }
    }
    out
}

fn entry(o: Vec3, d: Vec3, b: &Aabb) -> Option<f32> {
    let (mut tn, mut tf) = (f32::NEG_INFINITY, f32::INFINITY);
    for a in 0..3 {
        if d[a].abs() < PARALLEL_EPSILON {
            if o[a] < b.min[a] - HIT_EPSILON || o[a] > b.max[a] + HIT_EPSILON {
                return None;
            }
            continue;
        }
        let inv = 1.0 / d[a];
        let (t1, t2) = ((b.min[a] - o[a]) * inv, (b.max[a] - o[a]) * inv);
        tn = tn.max(t1.min(t2));
        tf = tf.min(t1.max(t2));
    }
    (tn <= tf + HIT_EPSILON).then_some(tn)
}

/// Asserts the renderer agrees with the oracle on every cell.
pub fn assert_matches_oracle(world: &World, camera: &Camera, grid: GridSize) {
    let frame = render_new(world, camera, grid);
    let want = oracle(world, camera, grid);
    for (i, (cell, (obj, t))) in frame.cells().iter().zip(want).enumerate() {
        assert_eq!(cell.object, obj, "cell {i}");
        if obj.is_some() {
            assert!(
                (cell.depth - t).abs() <= 1e-6,
                "cell {i}: {} vs {t}",
                cell.depth
            );
        }
    }
}

/// Glyph at (col, row).
pub fn glyph(frame: &CharacterFrame, col: u16, row: u16) -> u8 {
    frame.cell(col, row).unwrap().glyph
}

/// Cells owned by `id`.
pub fn count_of(frame: &CharacterFrame, id: u32) -> usize {
    frame
        .cells()
        .iter()
        .filter(|c| c.object == Some(ObjectId(id)))
        .count()
}
