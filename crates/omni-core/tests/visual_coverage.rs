//! R5: bounded coverage samples for thin parts and edges, and texture that
//! stays put under sub-cell motion. Owner: core-visual worker.

mod visual_support;

use omni_core::{
    render, Ambient, Anchor, Camera, CameraDesc, Cell, CharacterFrame, GridSize, ObjectId, Pattern,
    Rgb, Shape, SurfaceHit, Vec3, World,
};
use visual_support::*;

fn bg() -> Cell {
    Cell::empty(Rgb::new(0, 0, 0), Rgb::new(0, 0, 0))
}

fn top_down(target: Vec3, zoom: f32) -> Camera {
    Camera::new(CameraDesc {
        target,
        yaw: std::f32::consts::FRAC_PI_2, // screen right = +X
        pitch: std::f32::consts::FRAC_PI_2,
        zoom,
        char_aspect: 2.0,
    })
    .unwrap()
}

/// A floor and one vertical bar `width` wide at x = `x`, seen from above.
fn bar_world(x: f32, width: f32) -> World {
    let mut w = world();
    w.set_ambient(Ambient {
        color: Rgb::new(255, 255, 255),
        intensity: 1.0,
    })
    .unwrap();
    let floor = w.add_surface_material(flat(b'.')).unwrap();
    let bar = w.add_surface_material(flat(b'|')).unwrap();
    visual_entity(
        &mut w,
        Vec3::new(-10.0, -10.0, -1.0),
        Vec3::new(10.0, 10.0, 0.0),
        vec![solid(
            Shape::Box {
                half: Vec3::new(10.0, 10.0, 0.5),
            },
            floor,
            Vec3::new(0.0, 0.0, 0.5),
        )],
    );
    visual_entity(
        &mut w,
        Vec3::new(x - 0.01, -3.0, 0.0),
        Vec3::new(x + 0.01, 3.0, 0.1),
        vec![solid(
            Shape::Box {
                half: Vec3::new(width * 0.5, 3.0, 0.05),
            },
            bar,
            Vec3::new(0.0, 0.0, 0.05),
        )],
    );
    w
}

/// Columns in the middle row showing the bar.
fn bar_columns(f: &CharacterFrame) -> usize {
    let row = f.size().height / 2;
    (0..f.size().width)
        .filter(|&c| f.cell(c, row).unwrap().object == Some(ObjectId(1)))
        .count()
}

#[test]
fn a_thin_bar_never_vanishes_while_it_slides_across_cells() {
    // Zoom 10: one cell is 0.1 units; the bar is 0.04 wide (0.4 cell), so a
    // single centre sample per cell misses it for ~60% of positions.
    let cam = top_down(Vec3::ZERO, 10.0);
    let grid = GridSize::new(40, 20);
    for i in 0..20 {
        let x = 0.01 + i as f32 * 0.005;
        let mut f = CharacterFrame::new(grid).unwrap();
        render(&bar_world(x, 0.04), &cam, bg(), &mut f);
        let n = bar_columns(&f);
        assert!(
            (1..=2).contains(&n),
            "x = {x}: bar covers {n} columns\n{}",
            f.to_text()
        );
    }
}

#[test]
fn drawn_width_changes_by_at_most_one_cell_per_one_percent_zoom() {
    // Thin bars (0.04 and 0.12 wide) and a post that is not thin (0.3),
    // centred on the zoom point (symmetric growth, the hard case) and off
    // it; zoom 10 → ~18 in 1 % steps.
    let grid = GridSize::new(80, 20);
    for (x, width) in [
        (0.0, 0.04),
        (0.0, 0.12),
        (0.0, 0.3),
        (0.37, 0.04),
        (0.37, 0.12),
        (-0.83, 0.3),
    ] {
        let w = bar_world(x, width);
        let mut last: Option<usize> = None;
        for k in 0..60 {
            let zoom = 10.0 * 1.01f32.powi(k);
            let mut f = CharacterFrame::new(grid).unwrap();
            render(&w, &top_down(Vec3::ZERO, zoom), bg(), &mut f);
            let n = bar_columns(&f);
            assert!(n > 0, "x {x} width {width} zoom {zoom}: vanished");
            if let Some(prev) = last {
                assert!(
                    n.abs_diff(prev) <= 1,
                    "x {x} width {width} zoom {zoom}: {prev} -> {n} columns"
                );
            }
            last = Some(n);
        }
    }
}

#[test]
fn a_wide_part_keeps_its_width_within_one_cell() {
    // 0.35 units = 3.5 cells: majority coverage, edges move by whole cells.
    let cam = top_down(Vec3::ZERO, 10.0);
    let grid = GridSize::new(40, 20);
    for i in 0..10 {
        let x = 0.01 + i as f32 * 0.01;
        let mut f = CharacterFrame::new(grid).unwrap();
        render(&bar_world(x, 0.35), &cam, bg(), &mut f);
        let n = bar_columns(&f);
        assert!((3..=4).contains(&n), "x = {x}: {n} columns");
    }
}

#[test]
fn coverage_rendering_is_deterministic() {
    let cam = top_down(Vec3::new(0.013, 0.0, 0.0), 10.0);
    let grid = GridSize::new(40, 20);
    let w = bar_world(0.02, 0.04);
    let mut a = CharacterFrame::new(grid).unwrap();
    let mut b = a.clone();
    render(&w, &cam, bg(), &mut a);
    render(&w, &cam, bg(), &mut b);
    assert_eq!(a, b);
}

/// Ground with a fine object-anchored texture on a moving slab.
fn slab_world(dx: f32, pattern: Pattern) -> World {
    let mut w = world();
    w.set_ambient(Ambient {
        color: Rgb::new(255, 255, 255),
        intensity: 0.6,
    })
    .unwrap();
    let mut m = textured(pattern, Anchor::Object);
    m.feature = 0.12;
    m.variation = 1.0;
    let mat = w.add_surface_material(m).unwrap();
    visual_entity(
        &mut w,
        Vec3::new(-3.0 + dx, -3.0, 0.0),
        Vec3::new(3.0 + dx, 3.0, 0.2),
        vec![solid(
            Shape::Box {
                half: Vec3::new(3.0, 3.0, 0.1),
            },
            mat,
            Vec3::new(0.0, 0.0, 0.1),
        )],
    );
    w
}

/// Share of slab cells whose glyph changes between two neighbouring
/// positions, after removing the whole-cell part of the shift.
fn churn(zoom: f32, pattern: Pattern) -> f32 {
    let cam = top_down(Vec3::ZERO, zoom);
    let grid = GridSize::new(40, 20);
    let (mut changed, mut total) = (0, 0);
    let step = 0.3 / zoom; // 0.3 cell per frame
    let mut prev: Option<CharacterFrame> = None;
    for i in 0..8 {
        let mut f = CharacterFrame::new(grid).unwrap();
        render(&slab_world(i as f32 * step, pattern), &cam, bg(), &mut f);
        if let Some(p) = &prev {
            for (a, b) in p.cells().iter().zip(f.cells()) {
                if a.object.is_some() && b.object.is_some() {
                    total += 1;
                    changed += usize::from(a.glyph != b.glyph);
                }
            }
        }
        prev = Some(f);
    }
    changed as f32 / total as f32
}

#[test]
fn sub_cell_detail_is_faded_so_slow_motion_does_not_boil() {
    // Feature 0.12 units: 0.6 cell at zoom 5 (cell height 0.4 world), far
    // below what a cell can show: filtered to near-flat, so it barely
    // changes as the slab moves 0.3 cell per frame.
    let low = churn(5.0, Pattern::Noise);
    assert!(low < 0.08, "zoom 5 churn {low}");
    // Same texture close up (feature 6 cells): it is shown, so it moves
    // coherently with the surface (some cells change, not most).
    let high = churn(50.0, Pattern::Noise);
    assert!(high < 0.5, "zoom 50 churn {high}");
    let rows = churn(5.0, Pattern::Rows { period: 0.1 });
    assert!(rows < 0.08, "zoom 5 rows churn {rows}");
}

#[test]
fn object_texture_does_not_switch_axis_when_the_object_turns() {
    // The same asset-local point seen through faces whose world normals
    // differ only by the object's yaw must shade identically.
    let mat = textured(Pattern::Rows { period: 0.2 }, Anchor::Object);
    let local = Vec3::new(0.37, 0.81, 0.53);
    let hit = |normal: Vec3| SurfaceHit {
        t: 0.0,
        pos: Vec3::new(5.0, 2.0, 0.53),
        normal,
        object: ObjectId(0),
        part: Some(0),
        material: None,
        local,
    };
    let light = Vec3::splat(0.6);
    let a = mat.shade(&hit(Vec3::X), light);
    let b = mat.shade(&hit(Vec3::Y), light);
    let c = mat.shade(&hit(Vec3::new(0.6, -0.8, 0.0)), light);
    assert_eq!(a, b);
    assert_eq!(a, c);
}
