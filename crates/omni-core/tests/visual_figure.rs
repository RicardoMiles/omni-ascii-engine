//! R7: a walking figure keeps its glyphs under sub-cell motion, and a
//! compact held part (lantern) is not dilated like a thin bar.
//! Owner: core-visual worker.

mod visual_support;

use omni_core::{
    render, Ambient, Anchor, Camera, CameraDesc, Cell, CharacterFrame, GridSize, ObjectId, Pattern,
    Rgb, Shape, Vec3, VisualAsset, VisualInstance, WalkCycle, World,
};
use visual_support::*;

fn bg() -> Cell {
    Cell::empty(Rgb::new(0, 0, 0), Rgb::new(0, 0, 0))
}

fn floor(w: &mut World) {
    let m = w.add_surface_material(flat(b'.')).unwrap();
    visual_entity(
        w,
        Vec3::new(-10.0, -10.0, -1.0),
        Vec3::new(10.0, 10.0, 0.0),
        vec![solid(
            Shape::Box {
                half: Vec3::new(10.0, 10.0, 0.5),
            },
            m,
            Vec3::new(0.0, 0.0, 0.5),
        )],
    );
}

/// A rigged figure (cone coat, head, thin staff, compact lantern) whose
/// collision box is centred at `at`, on a floor, lit evenly.
fn figure_world(at: Vec3) -> World {
    let mut w = world();
    w.set_ambient(Ambient {
        color: Rgb::new(255, 255, 255),
        intensity: 0.7,
    })
    .unwrap();
    floor(&mut w);
    let mut coat = textured(Pattern::Rows { period: 0.14 }, Anchor::Object);
    coat.feature = 0.25;
    let coat = w.add_surface_material(coat).unwrap();
    let staff = w.add_surface_material(flat(b'|')).unwrap();
    let lantern = w.add_surface_material(flat(b'0')).unwrap();
    let id = entity(
        &mut w,
        Vec3::new(at.x - 0.2, at.y - 0.2, 0.0),
        Vec3::new(at.x + 0.2, at.y + 0.2, 1.6),
    );
    let parts = vec![
        solid(
            Shape::Cone {
                radius: 0.3,
                half_height: 0.6,
            },
            coat,
            Vec3::new(0.0, 0.0, 0.6),
        ),
        solid(
            Shape::Ellipsoid {
                radii: Vec3::splat(0.15),
            },
            coat,
            Vec3::new(0.0, 0.0, 1.35),
        ),
        solid(
            Shape::Cylinder {
                radius: 0.02,
                half_height: 0.8,
            },
            staff,
            Vec3::new(0.35, -0.1, 0.8),
        ),
        solid(
            Shape::Box {
                half: Vec3::new(0.08, 0.08, 0.1),
            },
            lantern,
            Vec3::new(0.35, -0.3, 0.9),
        ),
    ];
    let walk = WalkCycle {
        joints: vec![],
        stride: 1.0,
        bob: 0.0,
    };
    let asset = w
        .add_visual(VisualAsset::new(parts, Some(walk)).unwrap())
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
    w
}

/// (col, row, glyph) of every cell showing `object`.
fn cells_of(f: &CharacterFrame, object: ObjectId) -> Vec<(i32, i32, u8)> {
    let size = f.size();
    (0..size.height)
        .flat_map(|r| (0..size.width).map(move |c| (c, r)))
        .filter_map(|(c, r)| {
            let x = f.cell(c, r).unwrap();
            (x.object == Some(object)).then_some((i32::from(c), i32::from(r), x.glyph))
        })
        .collect()
}

#[test]
fn a_rigged_figure_moving_sub_cell_steps_by_whole_cells_without_reshuffling() {
    // Oblique camera at zoom 20; the figure walks 0.1 cell per frame along
    // screen-right (in the ground plane) for 20 frames. Every frame must
    // equal the first one shifted by whole cells, glyph for glyph.
    let cam = Camera::new(camera_at(Vec3::new(0.0, 0.0, 0.8), 20.0)).unwrap();
    let grid = GridSize::new(60, 30);
    let right = cam.basis().right;
    let figure = ObjectId(1);
    let frame_at = |cells: f32| {
        let mut f = CharacterFrame::new(grid).unwrap();
        render(&figure_world(right * (cells / 20.0)), &cam, bg(), &mut f);
        f
    };
    let base = cells_of(&frame_at(0.0), figure);
    assert!(base.len() > 100, "{}", base.len());
    for k in 1..20 {
        let now = cells_of(&frame_at(k as f32 * 0.1), figure);
        let best = (-3..=3)
            .flat_map(|dc| (-3..=3).map(move |dr| (dc, dr)))
            .map(|(dc, dr)| {
                let moved: std::collections::BTreeSet<_> =
                    base.iter().map(|&(c, r, g)| (c + dc, r + dr, g)).collect();
                now.iter().filter(|x| !moved.contains(x)).count()
            })
            .min()
            .unwrap();
        assert_eq!(
            best,
            0,
            "step {k}: {best} of {} figure cells differ",
            now.len()
        );
    }
}

#[test]
fn a_compact_part_is_not_dilated_like_a_thin_bar() {
    // A 0.16 × 0.4 box (a lantern, not elongated: 2.5 : 1) seen from above
    // at zoom 10: 1.6 columns wide, 2 rows tall.
    // It is compact, so majority coverage decides: 1–2 columns, never 3.
    let mut w = world();
    w.set_ambient(Ambient {
        color: Rgb::new(255, 255, 255),
        intensity: 1.0,
    })
    .unwrap();
    floor(&mut w);
    let m = w.add_surface_material(flat(b'0')).unwrap();
    let id = visual_entity(
        &mut w,
        Vec3::new(-0.08, -0.2, 0.0),
        Vec3::new(0.08, 0.2, 0.2),
        vec![solid(
            Shape::Box {
                half: Vec3::new(0.08, 0.2, 0.1),
            },
            m,
            Vec3::new(0.0, 0.0, 0.1),
        )],
    );
    let grid = GridSize::new(40, 20);
    for i in 0..20 {
        let cam = Camera::new(CameraDesc {
            target: Vec3::new(i as f32 * 0.005, 0.0, 0.0),
            yaw: std::f32::consts::FRAC_PI_2,
            pitch: std::f32::consts::FRAC_PI_2,
            zoom: 10.0,
            char_aspect: 2.0,
        })
        .unwrap();
        let mut f = CharacterFrame::new(grid).unwrap();
        render(&w, &cam, bg(), &mut f);
        let row = grid.height / 2;
        let n = (0..grid.width)
            .filter(|&c| f.cell(c, row).unwrap().object == Some(id))
            .count();
        assert!(
            (1..=2).contains(&n),
            "offset {i}: {n} columns\n{}",
            f.to_text()
        );
    }
}
