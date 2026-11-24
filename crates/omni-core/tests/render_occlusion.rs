//! Per-cell 3D occlusion fixtures (A2) and determinism (A7).
//!
//! Every fixture is also checked cell by cell against a brute-force oracle
//! (each cell ray against every box), so the projected-rectangle binning can
//! never drop or add a hit.

mod render_support;

use omni_core::{render, Camera, CameraDesc, CharacterFrame, GridSize, ObjectId, Vec3};
use render_support::*;

const G20: GridSize = GridSize::new(20, 20);

/// Top-down grid G20: column of world x, row of world y (cell centres).
fn cell_at(x: f32, y: f32) -> (u16, u16) {
    ((x + 9.5) as u16, (9.5 - y) as u16)
}

fn low_angle_along_y() -> Camera {
    Camera::new(CameraDesc {
        target: Vec3::new(0.0, 0.0, 1.5),
        yaw: std::f32::consts::FRAC_PI_2,
        pitch: 0.1,
        zoom: 4.0,
        char_aspect: 2.0,
    })
    .unwrap()
}

fn cameras() -> Vec<Camera> {
    let mut panned = Camera::new(CameraDesc {
        yaw: 2.0,
        pitch: 0.4,
        zoom: 2.3,
        ..CameraDesc::default()
    })
    .unwrap();
    panned.pan(-7.0, 3.0);
    vec![
        default_camera(),
        top_down_camera(),
        low_angle_along_y(),
        panned,
    ]
}

#[test]
fn top_down_helper_camera_is_axis_aligned() {
    let b = top_down_camera().basis();
    assert!((b.right - Vec3::X).length() < 1e-6, "{:?}", b.right);
    assert!((b.up - Vec3::Y).length() < 1e-6, "{:?}", b.up);
}

#[test]
fn swapping_insertion_order_gives_identical_frame() {
    let front = (
        [0.0, 0.0, 0.0],
        [2.0, 2.0, 2.0],
        faces(b'A', b'a', b'b', b'_', 1),
    );
    let back = (
        [2.5, 2.5, 0.0],
        [4.5, 4.5, 3.0],
        faces(b'B', b'c', b'd', b'_', 3),
    );
    let tall_behind = ([-1.0, 3.0, 0.0], [0.0, 4.0, 5.0], solid(b'T', 4));
    for cam in cameras() {
        let grid = GridSize::new(48, 32);
        let f1 = render_new(&world_of(&[front, back, tall_behind]), &cam, grid);
        let f2 = render_new(&world_of(&[tall_behind, back, front]), &cam, grid);
        assert_eq!(f1.to_text(), f2.to_text());
        for (a, b) in f1.cells().iter().zip(f2.cells()) {
            assert_eq!((a.glyph, a.fg, a.bg), (b.glyph, b.fg, b.bg));
            assert!(a.depth == b.depth || (a.depth.is_infinite() && b.depth.is_infinite()));
            // Ids are insertion indices: 0 <-> 2 swap, 1 stays.
            let remap = a.object.map(|ObjectId(i)| ObjectId(2 - i));
            assert_eq!(remap, b.object);
        }
    }
    // The default view really occludes: the back box loses cells to the front one.
    let cam = default_camera();
    let grid = GridSize::new(48, 32);
    let alone = count_of(&render_new(&world_of(&[back]), &cam, grid), 0);
    let both = count_of(&render_new(&world_of(&[front, back]), &cam, grid), 1);
    assert!(both < alone && both > 0, "{both} vs {alone}");
    // ... even when the back box is inserted (drawn) last.
    let last = count_of(&render_new(&world_of(&[back, front]), &cam, grid), 0);
    assert_eq!(last, both);
}

#[test]
fn same_xy_different_z() {
    let low = ([0.0, 0.0, 0.0], [2.0, 2.0, 1.0], solid(b'L', 1));
    let high = ([0.0, 0.0, 3.0], [2.0, 2.0, 4.0], solid(b'H', 3));
    for boxes in [[low, high], [high, low]] {
        let world = world_of(&boxes);
        let mut frame = CharacterFrame::new(G20).unwrap();
        let stats = render(&world, &top_down_camera(), background(), &mut frame);
        // From above only the higher box shows, over its whole footprint.
        for (x, y) in [(0.5, 0.5), (1.5, 0.5), (0.5, 1.5), (1.5, 1.5)] {
            let (c, r) = cell_at(x, y);
            assert_eq!(glyph(&frame, c, r), b'H');
        }
        assert_eq!(stats.visible_objects, 1);
        assert_eq!(stats.cells_hit, 4);
        // At an oblique angle the low box shows through the gap.
        let oblique = render_new(&world, &default_camera(), GridSize::new(40, 40));
        let text = oblique.to_text();
        assert!(text.contains('L') && text.contains('H'));
        for cam in cameras() {
            assert_matches_oracle(&world, &cam, GridSize::new(40, 40));
        }
    }
}

fn bridge() -> Vec<BoxSpec> {
    vec![
        ([-4.0, -1.0, 2.0], [4.0, 1.0, 2.5], solid(b'=', 2)), // deck
        ([-4.0, -1.0, 0.0], [-3.0, 1.0, 2.0], solid(b'#', 2)), // pillar
        ([3.0, -1.0, 0.0], [4.0, 1.0, 2.0], solid(b'#', 2)),  // pillar
        ([-0.5, -0.5, 0.0], [0.5, 0.5, 1.0], solid(b'u', 3)), // under the deck
        ([-0.5, -0.5, 2.5], [0.5, 0.5, 3.5], solid(b'o', 4)), // on the deck
    ]
}

#[test]
fn bridge_deck_hides_object_below_from_above_but_not_from_the_side() {
    let mut boxes = bridge();
    for _ in 0..2 {
        let world = world_of(&boxes);
        let top = render_new(&world, &top_down_camera(), G20);
        let text = top.to_text();
        assert!(
            !text.contains('u'),
            "under-deck object visible from above:\n{text}"
        );
        assert!(text.contains('o') && text.contains('='));
        let (c, r) = cell_at(0.0, 0.0);
        assert_eq!(glyph(&top, c, r), b'o');
        let (c, r) = cell_at(2.0, 0.0);
        assert_eq!(glyph(&top, c, r), b'=');

        // Low camera looking along +Y through the passage: one screen column
        // reads, top to bottom, object on deck, deck, object under deck.
        let side = render_new(&world, &low_angle_along_y(), GridSize::new(48, 32));
        let side_text = side.to_text();
        let rows: Vec<&[u8]> = side_text.lines().map(str::as_bytes).collect();
        let found = (0..48).any(|col| {
            let column: String = rows.iter().map(|r| r[col] as char).collect();
            let (o, d, u) = (column.find('o'), column.rfind('='), column.find('u'));
            matches!((o, d, u), (Some(o), Some(d), Some(u)) if o < d && d < u)
        });
        assert!(
            found,
            "no column shows o / = / u in order:\n{}",
            side.to_text()
        );

        for cam in cameras() {
            assert_matches_oracle(&world, &cam, GridSize::new(48, 32));
        }
        boxes.reverse();
    }
}

#[test]
fn intersecting_boxes_show_the_nearest_surface_per_cell() {
    let a = ([0.0, 0.0, 0.0], [2.0, 2.0, 2.0], solid(b'A', 1));
    let b = ([1.0, 1.0, 1.0], [3.0, 3.0, 1.5], solid(b'B', 3));
    for boxes in [[a, b], [b, a]] {
        let world = world_of(&boxes);
        let top = render_new(&world, &top_down_camera(), G20);
        let (c, r) = cell_at(1.5, 1.5);
        assert_eq!(glyph(&top, c, r), b'A'); // A's top (z=2) is above B's (1.5)
        let (c, r) = cell_at(2.5, 2.5);
        assert_eq!(glyph(&top, c, r), b'B');
        for cam in cameras() {
            assert_matches_oracle(&world, &cam, GridSize::new(40, 40));
        }
    }
}

#[test]
fn coplanar_tie_goes_to_lower_object_id() {
    let a = ([0.0, 0.0, 0.0], [2.0, 2.0, 1.0], solid(b'A', 1));
    let b = ([1.0, 0.0, 0.0], [3.0, 2.0, 1.0], solid(b'B', 3));
    let (c, r) = cell_at(1.5, 0.5);
    for (boxes, winner) in [([a, b], b'A'), ([b, a], b'B')] {
        let world = world_of(&boxes);
        let frame = render_new(&world, &top_down_camera(), G20);
        assert_eq!(glyph(&frame, c, r), winner);
        assert_eq!(frame.cell(c, r).unwrap().object, Some(ObjectId(0)));
        for cam in cameras() {
            assert_matches_oracle(&world, &cam, GridSize::new(40, 40));
        }
    }
}

#[test]
fn rays_exactly_on_box_edges_hit_inclusively() {
    // Cell centres are at x = c - 9.5, so x = 0.5 and 2.5 are centre lines.
    let world = world_of(&[([0.5, 0.5, 0.0], [2.5, 2.5, 1.0], solid(b'E', 1))]);
    let frame = render_new(&world, &top_down_camera(), G20);
    assert_eq!(count_of(&frame, 0), 9);
    for (x, y) in [(0.5, 0.5), (2.5, 2.5), (0.5, 2.5), (1.5, 1.5)] {
        let (c, r) = cell_at(x, y);
        assert_eq!(glyph(&frame, c, r), b'E', "({x},{y})");
    }
    // Just beyond HIT_EPSILON outside a centre line: that column is missed.
    let world = world_of(&[([0.5 + 3e-5, 0.0, 0.0], [1.4, 1.0, 1.0], solid(b'E', 1))]);
    let frame = render_new(&world, &top_down_camera(), G20);
    let (c, r) = cell_at(0.5, 0.5);
    assert_eq!(glyph(&frame, c, r), b' ');
    assert_eq!(count_of(&frame, 0), 0);
}

#[test]
fn touching_boxes_share_the_edge_ray_by_lower_id() {
    let a = ([-2.0, 0.0, 0.0], [0.5, 1.0, 1.0], solid(b'A', 1));
    let b = ([0.5, 0.0, 0.0], [3.0, 1.0, 1.0], solid(b'B', 3));
    let (c, r) = cell_at(0.5, 0.5);
    for (boxes, winner) in [([a, b], b'A'), ([b, a], b'B')] {
        let world = world_of(&boxes);
        let frame = render_new(&world, &top_down_camera(), G20);
        assert_eq!(glyph(&frame, c, r), winner);
        assert_eq!(glyph(&frame, c - 1, r), b'A');
        assert_eq!(glyph(&frame, c + 1, r), b'B');
        for cam in cameras() {
            assert_matches_oracle(&world, &cam, GridSize::new(40, 40));
        }
    }
}

#[test]
fn off_grid_partial_flat_and_point_boxes() {
    let off = ([100.0, 100.0, 0.0], [101.0, 101.0, 1.0], solid(b'X', 1));
    let world = world_of(&[off]);
    let mut frame = CharacterFrame::new(G20).unwrap();
    let stats = render(&world, &top_down_camera(), background(), &mut frame);
    assert_eq!(stats.ray_tests, 0);
    assert_eq!(stats.visible_objects, 0);
    assert!(frame.cells().iter().all(|c| *c == background()));

    let partial = ([-15.0, -1.0, 0.0], [-8.0, 1.0, 1.0], solid(b'P', 1));
    let flat = ([0.0, 0.0, 1.0], [2.0, 2.0, 1.0], solid(b'F', 3));
    let point = ([5.0, 5.0, 0.0], [5.0, 5.0, 0.0], solid(b'.', 4));
    let world = world_of(&[partial, flat, point]);
    let frame = render_new(&world, &top_down_camera(), G20);
    let (c, r) = cell_at(-8.5, 0.5);
    assert_eq!(glyph(&frame, c, r), b'P');
    assert_eq!(glyph(&frame, 0, r), b'P');
    let (c, r) = cell_at(1.5, 1.5);
    assert_eq!(glyph(&frame, c, r), b'F');
    for cam in cameras() {
        assert_matches_oracle(&world, &cam, G20);
    }
}

#[test]
fn boxes_on_both_sides_of_the_camera_plane_use_signed_depth() {
    // Target at z = 0; the high box lies "behind" the camera plane (t < 0)
    // and must still occlude the low one: orthographic, no near plane.
    let high = ([0.0, 0.0, 5.0], [2.0, 2.0, 6.0], solid(b'H', 1));
    let low = ([0.0, 0.0, -3.0], [2.0, 2.0, -2.0], solid(b'L', 3));
    let world = world_of(&[low, high]);
    let frame = render_new(&world, &top_down_camera(), G20);
    let (c, r) = cell_at(1.5, 1.5);
    let cell = frame.cell(c, r).unwrap();
    assert_eq!(cell.glyph, b'H');
    assert!((cell.depth + 6.0).abs() < 1e-4, "{}", cell.depth);
}

/// Deterministic pseudo-random boxes (SplitMix64), insertion order = id order.
fn random_boxes(n: usize, seed: u64, spread: f32) -> Vec<BoxSpec> {
    let mut s = seed;
    let mut next = move || {
        s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = s;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    };
    (0..n)
        .map(|i| {
            let (x, y, z) = (
                next() * spread - spread / 2.0,
                next() * spread - spread / 2.0,
                next() * 4.0,
            );
            let (w, d, h) = (0.5 + next() * 3.0, 0.5 + next() * 3.0, 0.25 + next() * 4.0);
            let g = b'A' + (i % 26) as u8;
            (
                [x, y, z],
                [x + w, y + d, z + h],
                faces(g, g + 32, b'|', b'_', 1 + (i % 5) as u8),
            )
        })
        .collect()
}

#[test]
fn random_worlds_match_the_brute_force_oracle() {
    for seed in [1, 7, 42] {
        let world = world_of(&random_boxes(60, seed, 30.0));
        for cam in cameras() {
            assert_matches_oracle(&world, &cam, GridSize::new(80, 45));
        }
    }
}

#[test]
fn rendering_is_deterministic_and_reuses_the_frame() {
    let world = world_of(&random_boxes(200, 9, 30.0));
    let cam = default_camera();
    let mut a = CharacterFrame::new(GridSize::DEFAULT).unwrap();
    let mut b = CharacterFrame::new(GridSize::DEFAULT).unwrap();
    // Dirty `b` first: render must fully overwrite it.
    for c in b.cells_mut() {
        c.glyph = b'!';
        c.depth = -1e9;
        c.object = Some(ObjectId(99_999));
    }
    let sa = render(&world, &cam, background(), &mut a);
    let sb = render(&world, &cam, background(), &mut b);
    let sb2 = render(&world, &cam, background(), &mut b);
    assert_eq!(a, b);
    assert_eq!(sa, sb);
    assert_eq!(sb, sb2);
}

#[test]
fn stats_count_cells_objects_and_tests() {
    let world = world_of(&bridge());
    let mut frame = CharacterFrame::new(G20).unwrap();
    let stats = render(&world, &top_down_camera(), background(), &mut frame);
    let owned = frame.cells().iter().filter(|c| c.object.is_some()).count();
    assert_eq!(stats.cells_hit as usize, owned);
    // From above only the deck and the object on it show: the pillars and
    // the under-deck object are hidden below the deck.
    assert_eq!(stats.visible_objects, 2);
    assert!(stats.ray_tests >= u64::from(stats.cells_hit));

    let empty = empty_world();
    let stats = render(&empty, &default_camera(), background(), &mut frame);
    assert_eq!(stats, omni_core::RenderStats::default());
    assert_eq!(frame.to_text(), format!("{}\n", " ".repeat(20)).repeat(20));
}

#[test]
fn background_cell_is_used_with_infinite_depth_and_no_object() {
    let world = empty_world();
    let mut frame = CharacterFrame::new(GridSize::new(3, 1)).unwrap();
    let mut bg = background();
    bg.glyph = b'.';
    bg.depth = 0.0;
    bg.object = Some(ObjectId(3));
    render(&world, &default_camera(), bg, &mut frame);
    for c in frame.cells() {
        assert_eq!(c.glyph, b'.');
        assert!(c.depth.is_infinite() && c.object.is_none());
    }
}

#[test]
fn panning_and_zooming_change_the_view_not_the_world() {
    let world = world_of(&bridge());
    let before = world.entities().to_vec();
    let mut cam = default_camera();
    let a = render_new(&world, &cam, GridSize::new(40, 20));
    cam.pan(4.0, 0.0);
    let b = render_new(&world, &cam, GridSize::new(40, 20));
    assert_ne!(a.to_text(), b.to_text());
    // A whole-cell pan shifts the picture by exactly that many columns.
    for row in 0..20 {
        for col in 0..36 {
            assert_eq!(glyph(&a, col + 4, row), glyph(&b, col, row));
        }
    }
    cam.zoom(0.25);
    let c = render_new(&world, &cam, GridSize::new(40, 20));
    assert!(count_of(&c, 0) < count_of(&a, 0));
    cam.reset();
    assert_eq!(render_new(&world, &cam, GridSize::new(40, 20)), a);
    assert_eq!(world.entities(), &before[..]);
}

/// Golden text frame of the bridge fixture from the default camera.
/// Regenerate with `OMNI_BLESS=1 cargo test -p omni-core --test render_occlusion`.
#[test]
fn bridge_default_view_matches_fixture() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/render/bridge-default.txt"
    );
    let mut cam = default_camera();
    cam.zoom(1.5);
    let frame = render_new(&world_of(&bridge()), &cam, GridSize::new(64, 24));
    let text = frame.to_text();
    if std::env::var_os("OMNI_BLESS").is_some() {
        std::fs::write(path, &text).unwrap();
    }
    let want = std::fs::read_to_string(path).expect("fixture missing; run with OMNI_BLESS=1");
    assert_eq!(text, want, "\n{text}");
}

/// Release timing data point (A9 is measured by omni-cli bench):
/// `cargo test --release -p omni-core --test render_occlusion -- --ignored --nocapture`.
#[test]
#[ignore = "timing; run in release with --ignored"]
fn bench_render_1000_boxes_160x90() {
    let world = world_of(&random_boxes(1000, 2026, 60.0));
    // zoom 2.5: 64 x 72 world units visible, so the boxes fill the grid.
    let mut cam = default_camera();
    cam.zoom(2.5 / 4.0);
    let mut frame = CharacterFrame::new(GridSize::DEFAULT).unwrap();
    let mut stats = omni_core::RenderStats::default();
    for _ in 0..100 {
        stats = render(&world, &cam, background(), &mut frame);
    }
    let mut samples: Vec<f64> = (0..1000)
        .map(|_| {
            let t = std::time::Instant::now();
            stats = render(&world, &cam, background(), &mut frame);
            t.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    samples.sort_by(f64::total_cmp);
    println!(
        "render 1000 boxes 160x90: median {:.3} ms, p95 {:.3} ms, max {:.3} ms; {stats:?}",
        samples[500], samples[950], samples[999]
    );
}
