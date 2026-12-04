//! R2a: primitive spans, carve subtraction, raycast and visual-bounds
//! rendering. Owner: core-visual worker (wt/vq-core).

mod visual_support;

use glam::Quat;
use omni_core::{
    raycast, render, Camera, Cell, CharacterFrame, GridSize, ObjectId, Ray, Rgb, Shape, Span, Vec3,
};
use visual_support::*;

const EPS: f32 = 1e-4;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < EPS
}

fn vclose(a: Vec3, b: Vec3) -> bool {
    (a - b).length() < 1e-3
}

fn down(x: f32, y: f32) -> (Vec3, Vec3) {
    (Vec3::new(x, y, 10.0), Vec3::NEG_Z)
}

fn span(s: Shape, (o, d): (Vec3, Vec3)) -> Option<Span> {
    s.intersect(o, d)
}

#[test]
fn box_span_reports_entry_exit_and_normals() {
    let s = Shape::Box {
        half: Vec3::new(1.0, 2.0, 3.0),
    };
    let sp = span(s, down(0.5, 1.5)).unwrap();
    assert!(close(sp.t_in, 7.0) && close(sp.t_out, 13.0));
    assert_eq!((sp.n_in, sp.n_out), (Vec3::Z, Vec3::NEG_Z));
    let side = s.intersect(Vec3::new(-5.0, 0.0, 0.0), Vec3::X).unwrap();
    assert!(close(side.t_in, 4.0) && close(side.t_out, 6.0));
    assert_eq!(side.n_in, Vec3::NEG_X);
    assert!(span(s, down(1.01, 0.0)).is_none());
    // Edge ray: top face wins the entry tie (fixed plane order).
    let d = Vec3::new(1.0, 0.0, -1.0).normalize();
    let edge = s.intersect(Vec3::new(-1.0, 0.0, 3.0) - d * 2.0, d).unwrap();
    assert_eq!(edge.n_in, Vec3::Z);
}

#[test]
fn wedge_has_sloped_roof_faces_and_a_ridge() {
    let s = Shape::Wedge {
        half: Vec3::new(2.0, 1.0, 1.0),
    };
    // Ridge at y = 0 is at z = +1; half-way down the slope (y = 0.5) z = 0.
    let ridge = span(s, down(0.0, 0.0)).unwrap();
    assert!(close(ridge.t_in, 9.0) && close(ridge.t_out, 11.0));
    let mid = span(s, down(1.5, 0.5)).unwrap();
    assert!(close(mid.t_in, 10.0));
    let n = Vec3::new(0.0, 2.0, 1.0).normalize();
    assert!(vclose(mid.n_in, n), "{:?}", mid.n_in);
    let neg = span(s, down(0.0, -0.5)).unwrap();
    assert!(vclose(neg.n_in, Vec3::new(0.0, -n.y, n.z)));
    assert_eq!(neg.n_out, Vec3::NEG_Z);
    // Outside the eaves or the gable ends: miss.
    assert!(span(s, down(0.0, 1.01)).is_none());
    assert!(span(s, down(2.01, 0.0)).is_none());
    // Gable end seen from +X is a triangle: miss above the slope.
    assert!(s.intersect(Vec3::new(5.0, 0.6, 0.5), Vec3::NEG_X).is_none());
    let end = s.intersect(Vec3::new(5.0, 0.2, 0.5), Vec3::NEG_X).unwrap();
    assert!(close(end.t_in, 3.0) && end.n_in == Vec3::X);
}

#[test]
fn ellipsoid_span_follows_semi_axes() {
    let s = Shape::Ellipsoid {
        radii: Vec3::new(2.0, 1.0, 3.0),
    };
    let top = span(s, down(0.0, 0.0)).unwrap();
    assert!(close(top.t_in, 7.0) && close(top.t_out, 13.0));
    assert!(vclose(top.n_in, Vec3::Z));
    let side = s.intersect(Vec3::new(-10.0, 0.0, 0.0), Vec3::X).unwrap();
    assert!(close(side.t_in, 8.0) && vclose(side.n_in, Vec3::NEG_X));
    // x = 1 on the x-radius-2 ellipsoid: z = 3·sqrt(1 − 1/4).
    let off = span(s, down(1.0, 0.0)).unwrap();
    assert!(close(10.0 - off.t_in, 3.0 * 0.75_f32.sqrt()));
    assert!(span(s, down(2.01, 0.0)).is_none());
}

#[test]
fn cylinder_has_caps_and_round_side() {
    let s = Shape::Cylinder {
        radius: 1.0,
        half_height: 2.0,
    };
    let cap = span(s, down(0.5, 0.5)).unwrap();
    assert!(close(cap.t_in, 8.0) && close(cap.t_out, 12.0));
    assert_eq!((cap.n_in, cap.n_out), (Vec3::Z, Vec3::NEG_Z));
    let side = s.intersect(Vec3::new(-5.0, 0.6, 1.0), Vec3::X).unwrap();
    let x = (1.0_f32 - 0.36).sqrt();
    assert!(close(side.t_in, 5.0 - x) && close(side.t_out, 5.0 + x));
    assert!(vclose(side.n_in, Vec3::new(-x, 0.6, 0.0)));
    // Square corner of the bounding box is outside the round side.
    assert!(span(s, down(0.8, 0.8)).is_none());
    assert!(s.intersect(Vec3::new(-5.0, 0.0, 2.01), Vec3::X).is_none());
    // Slanted ray through cap and side.
    let d = Vec3::new(1.0, 0.0, -1.0).normalize();
    let sl = s.intersect(Vec3::new(0.0, 0.0, 2.0) - d, d).unwrap();
    assert!(close(sl.t_in, 1.0) && sl.n_in == Vec3::Z);
    assert!(vclose(sl.n_out, Vec3::X));
}

#[test]
fn cone_narrows_to_its_apex() {
    let s = Shape::Cone {
        radius: 1.0,
        half_height: 1.0,
    };
    // Radius at z is (1 − z)/2: at r = 0.5 the side is at z = 0.
    let side = span(s, down(0.5, 0.0)).unwrap();
    assert!(close(side.t_in, 10.0), "{side:?}");
    assert_eq!(side.n_out, Vec3::NEG_Z);
    assert!(vclose(side.n_in, Vec3::new(1.0, 0.0, 0.5).normalize()));
    let apex = span(s, down(0.0, 0.0)).unwrap();
    assert!(close(apex.t_in, 9.0) && close(apex.t_out, 11.0));
    assert!(span(s, down(1.01, 0.0)).is_none());
    // Horizontal line just under the apex is short; above the apex misses
    // (the upper nappe of the double cone is not part of the shape).
    let h = s.intersect(Vec3::new(-5.0, 0.0, 0.9), Vec3::X).unwrap();
    assert!(close(h.t_out - h.t_in, 0.1));
    assert!(s.intersect(Vec3::new(-5.0, 0.0, 1.5), Vec3::X).is_none());
    // Upward ray from below the base enters through the base disk.
    let up = s.intersect(Vec3::new(0.2, 0.0, -5.0), Vec3::Z).unwrap();
    assert!(close(up.t_in, 4.0) && up.n_in == Vec3::NEG_Z);
    // Line along the surface generator direction (parallel to one side).
    let d = Vec3::new(1.0, 0.0, -2.0).normalize();
    let g = s.intersect(Vec3::new(-0.2, 0.0, 1.0) - d * 3.0, d).unwrap();
    assert!(g.t_out > g.t_in);
}

#[test]
fn spans_are_deterministic() {
    let shapes = [
        Shape::Box { half: Vec3::ONE },
        Shape::Wedge { half: Vec3::ONE },
        Shape::Ellipsoid { radii: Vec3::ONE },
        Shape::Cylinder {
            radius: 1.0,
            half_height: 1.0,
        },
        Shape::Cone {
            radius: 1.0,
            half_height: 1.0,
        },
    ];
    let d = Vec3::new(0.3, 0.5, -0.8).normalize();
    for s in shapes {
        let o = Vec3::new(-0.1, -0.2, 0.0) - d * 3.0;
        assert_eq!(s.intersect(o, d), s.intersect(o, d));
        let sp = s.intersect(o, d).unwrap();
        assert!(sp.t_in <= sp.t_out);
        assert!((sp.n_in.length() - 1.0).abs() < 1e-5);
    }
}

fn ray_down(x: f32, y: f32) -> Ray {
    Ray {
        origin: Vec3::new(x, y, 20.0),
        dir: Vec3::NEG_Z,
    }
}

#[test]
fn carve_cuts_a_hole_and_exposes_the_cavity_wall() {
    let mut w = world();
    let wall = w.add_surface_material(flat(b'W')).unwrap();
    let inner = w.add_surface_material(flat(b'C')).unwrap();
    let floor = entity(
        &mut w,
        Vec3::new(-5.0, -5.0, -1.0),
        Vec3::new(5.0, 5.0, 0.0),
    );
    // 4×4×2 slab (asset origin at bottom centre of the box = (0,0,0)).
    let slab = solid(
        Shape::Box {
            half: Vec3::new(2.0, 2.0, 1.0),
        },
        wall,
        Vec3::new(0.0, 0.0, 1.0),
    );
    // Through hole at x < -0.5 (carve taller than the slab).
    let hole = carve(
        Shape::Box {
            half: Vec3::new(0.5, 0.5, 2.0),
        },
        inner,
        Vec3::new(-1.0, 0.0, 1.0),
    );
    // Recess from the top at x > 0.5, depth 1 of 2.
    let recess = carve(
        Shape::Cylinder {
            radius: 0.5,
            half_height: 0.5,
        },
        inner,
        Vec3::new(1.0, 0.0, 2.0),
    );
    let id = visual_entity(
        &mut w,
        Vec3::new(-1.0, -1.0, 0.0),
        Vec3::new(1.0, 1.0, 1.0),
        vec![slab, hole, recess],
    );
    let top = raycast(&w, &ray_down(0.0, 1.5), f32::NEG_INFINITY, f32::INFINITY).unwrap();
    assert_eq!((top.object, top.part), (id, Some(0)));
    assert!(close(top.pos.z, 2.0) && vclose(top.normal, Vec3::Z));
    // Through the hole: the floor below shows.
    let through = raycast(&w, &ray_down(-1.0, 0.0), f32::NEG_INFINITY, f32::INFINITY).unwrap();
    assert_eq!(through.object, floor);
    assert!(close(through.pos.z, 0.0));
    // Into the recess: its flat bottom at z = 1.5 is the carve's cap,
    // facing up into the cavity, with the carve material.
    let pit = raycast(&w, &ray_down(1.0, 0.0), f32::NEG_INFINITY, f32::INFINITY).unwrap();
    assert_eq!(
        (pit.object, pit.part, pit.material),
        (id, Some(2), Some(inner))
    );
    assert!(close(pit.pos.z, 1.5) && vclose(pit.normal, Vec3::Z));
    // A slanted ray into the recess meets its round wall, facing inward.
    let d = Vec3::new(1.0, 0.0, -1.0).normalize();
    let side = raycast(
        &w,
        &Ray {
            origin: Vec3::new(1.2, 0.0, 2.0) - d * 5.0,
            dir: d,
        },
        f32::NEG_INFINITY,
        f32::INFINITY,
    )
    .unwrap();
    assert_eq!(side.part, Some(2));
    assert!(close(side.pos.x, 1.5) && side.normal.x < -0.99, "{side:?}");
}

#[test]
fn raycast_takes_the_nearest_and_breaks_ties_by_id_then_part() {
    let mut w = world();
    let a = w.add_surface_material(flat(b'A')).unwrap();
    let b = w.add_surface_material(flat(b'B')).unwrap();
    let half = Vec3::new(1.0, 1.0, 0.5);
    // Two coplanar entities and one with two coincident parts.
    let first = visual_entity(
        &mut w,
        Vec3::new(-1.0, -1.0, 0.0),
        Vec3::new(1.0, 1.0, 1.0),
        vec![solid(Shape::Box { half }, b, Vec3::new(0.0, 0.0, 0.5))],
    );
    let second = visual_entity(
        &mut w,
        Vec3::new(-1.0, -1.0, 0.0),
        Vec3::new(1.0, 1.0, 1.0),
        vec![solid(Shape::Box { half }, a, Vec3::new(0.0, 0.0, 0.5))],
    );
    let h = raycast(&w, &ray_down(0.0, 0.0), f32::NEG_INFINITY, f32::INFINITY).unwrap();
    assert_eq!(h.object, first);
    let parts = visual_entity(
        &mut w,
        Vec3::new(10.0, 0.0, 0.0),
        Vec3::new(11.0, 1.0, 1.0),
        vec![
            solid(Shape::Box { half }, a, Vec3::new(0.0, 0.0, 0.5)),
            solid(
                Shape::Ellipsoid { radii: half },
                b,
                Vec3::new(0.0, 0.0, 0.5),
            ),
        ],
    );
    let h = raycast(&w, &ray_down(10.5, 0.5), f32::NEG_INFINITY, f32::INFINITY).unwrap();
    assert_eq!((h.object, h.part), (parts, Some(0)));
    // A higher entity is nearer than both coplanar ones.
    let high = visual_entity(
        &mut w,
        Vec3::new(-0.5, -0.5, 3.0),
        Vec3::new(0.5, 0.5, 4.0),
        vec![solid(Shape::Box { half }, b, Vec3::new(0.0, 0.0, 0.5))],
    );
    let h = raycast(&w, &ray_down(0.0, 0.0), f32::NEG_INFINITY, f32::INFINITY).unwrap();
    assert_eq!(h.object, high);
    // t window excludes it.
    let h = raycast(&w, &ray_down(0.0, 0.0), 17.0, f32::INFINITY).unwrap();
    assert_eq!(h.object, first);
    assert!(raycast(&w, &ray_down(0.0, 0.0), f32::NEG_INFINITY, 10.0).is_none());
    let _ = second;
}

#[test]
fn raycast_hits_v1_boxes_with_face_normals() {
    let mut w = world();
    let id = entity(&mut w, Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 2.0, 1.0));
    let h = raycast(&w, &ray_down(0.5, 0.5), f32::NEG_INFINITY, f32::INFINITY).unwrap();
    assert_eq!((h.object, h.part, h.material), (id, None, None));
    assert_eq!(h.normal, Vec3::Z);
    assert!(vclose(h.local, Vec3::new(0.5, 0.5, 1.0)));
}

#[test]
fn rotated_and_yawed_parts_are_hit_in_their_own_frame() {
    let mut w = world();
    let m = w.add_surface_material(flat(b'R')).unwrap();
    // A long thin box rotated 90° about Z lies along world Y.
    let mut p = solid(
        Shape::Box {
            half: Vec3::new(3.0, 0.2, 0.2),
        },
        m,
        Vec3::new(0.0, 0.0, 0.2),
    );
    p.rotation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    let id = visual_entity(
        &mut w,
        Vec3::new(-0.5, -0.5, 0.0),
        Vec3::new(0.5, 0.5, 1.0),
        vec![p],
    );
    assert!(raycast(&w, &ray_down(0.0, 2.5), f32::NEG_INFINITY, f32::INFINITY).is_some());
    assert!(raycast(&w, &ray_down(2.5, 0.0), f32::NEG_INFINITY, f32::INFINITY).is_none());
    // Yaw the instance back by −90°: it lies along X again.
    let mut inst = *w.visual(id).unwrap();
    inst.yaw = -std::f32::consts::FRAC_PI_2;
    w.attach_visual(id, inst).unwrap();
    let h = raycast(&w, &ray_down(2.5, 0.0), f32::NEG_INFINITY, f32::INFINITY).unwrap();
    assert!(close(h.pos.z, 0.4) && vclose(h.normal, Vec3::Z));
    // Texture anchor is asset-local, independent of the world position.
    assert!(vclose(h.local, Vec3::new(0.0, 2.5, 0.4)), "{:?}", h.local);
}

fn bg() -> Cell {
    Cell::empty(Rgb::new(0, 0, 0), Rgb::new(0, 0, 0))
}

#[test]
fn render_draws_overhangs_outside_the_collision_box() {
    let mut w = world();
    let roof = w.add_surface_material(flat(b'^')).unwrap();
    let wall = w.add_surface_material(flat(b'H')).unwrap();
    // Collision box 2×2×2; roof wedge 4×4 overhangs by 1 on every side.
    let id = visual_entity(
        &mut w,
        Vec3::new(-1.0, -1.0, 0.0),
        Vec3::new(1.0, 1.0, 2.0),
        vec![
            solid(
                Shape::Box {
                    half: Vec3::new(1.0, 1.0, 1.0),
                },
                wall,
                Vec3::new(0.0, 0.0, 1.0),
            ),
            solid(
                Shape::Wedge {
                    half: Vec3::new(2.0, 2.0, 1.0),
                },
                roof,
                Vec3::new(0.0, 0.0, 3.0),
            ),
        ],
    );
    let cam = Camera::new(camera_at(Vec3::new(0.0, 0.0, 1.5), 4.0)).unwrap();
    let grid = GridSize::new(48, 24);
    let mut f = CharacterFrame::new(grid).unwrap();
    let stats = render(&w, &cam, bg(), &mut f);
    assert!(!stats.truncated);
    let text = f.to_text();
    assert!(text.contains('^') && text.contains('H'), "{text}");
    // Some roof cells lie outside the projected collision box.
    let coll = w.entity(id).unwrap().aabb;
    let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
    for c in coll.corners() {
        let p = cam.project(c, grid);
        lo = lo.min(p);
        hi = hi.max(p);
    }
    let outside = (0..grid.height)
        .flat_map(|r| (0..grid.width).map(move |c| (c, r)))
        .filter(|&(c, r)| {
            let cell = f.cell(c, r).unwrap();
            let (x, y) = (f32::from(c) + 0.5, f32::from(r) + 0.5);
            cell.glyph == b'^' && (x < lo.x || x > hi.x || y < lo.y || y > hi.y)
        })
        .count();
    assert!(outside > 10, "only {outside} overhang cells\n{text}");
}

#[test]
fn render_agrees_with_raycast_on_every_cell() {
    let mut w = world();
    let m = w.add_surface_material(flat(b'o')).unwrap();
    let c = w.add_surface_material(flat(b'c')).unwrap();
    let ground = entity(
        &mut w,
        Vec3::new(-6.0, -6.0, -1.0),
        Vec3::new(6.0, 6.0, 0.0),
    );
    let _tree = visual_entity(
        &mut w,
        Vec3::new(-0.3, -0.3, 0.0),
        Vec3::new(0.3, 0.3, 1.0),
        vec![
            solid(
                Shape::Cylinder {
                    radius: 0.2,
                    half_height: 0.75,
                },
                m,
                Vec3::new(0.0, 0.0, 0.75),
            ),
            solid(
                Shape::Ellipsoid {
                    radii: Vec3::new(1.2, 1.0, 0.9),
                },
                m,
                Vec3::new(0.0, 0.0, 2.2),
            ),
            solid(
                Shape::Cone {
                    radius: 0.8,
                    half_height: 0.6,
                },
                m,
                Vec3::new(0.3, 0.2, 3.0),
            ),
            carve(
                Shape::Ellipsoid {
                    radii: Vec3::splat(0.5),
                },
                c,
                Vec3::new(-0.9, -0.6, 2.4),
            ),
        ],
    );
    let _box = visual_entity(
        &mut w,
        Vec3::new(2.0, -2.0, 0.0),
        Vec3::new(3.0, -1.0, 1.0),
        vec![solid(
            Shape::Wedge {
                half: Vec3::new(0.8, 0.5, 0.6),
            },
            m,
            Vec3::new(0.0, 0.0, 0.6),
        )],
    );
    let cam = Camera::new(camera_at(Vec3::new(0.5, 0.0, 1.0), 5.0)).unwrap();
    let grid = GridSize::new(60, 30);
    let mut f = CharacterFrame::new(grid).unwrap();
    render(&w, &cam, bg(), &mut f);
    // Every cell shows what raycast sees at its centre or, on edges and
    // near thin parts (coverage samples), at one of its sub-sample points.
    let (b, d) = (cam.basis(), cam.desc());
    let offsets = [-0.5, -0.375, -0.25, -0.125, 0.0, 0.125, 0.25, 0.375];
    let mut centre_agrees = 0;
    for r in 0..grid.height {
        for col in 0..grid.width {
            let centre = cam.cell_ray(col, r, grid);
            let cell = f.cell(col, r).unwrap();
            let seen: Vec<_> = offsets
                .iter()
                .flat_map(|&dx| offsets.iter().map(move |&dy| (dx, dy)))
                .map(|(dx, dy)| Ray {
                    origin: centre.origin + b.right * (dx / d.zoom)
                        - b.up * (dy * d.char_aspect / d.zoom),
                    dir: centre.dir,
                })
                .map(|ray| raycast(&w, &ray, f32::NEG_INFINITY, f32::INFINITY))
                .collect();
            let ok = seen.iter().any(|h| {
                h.map(|h| h.object) == cell.object
                    && h.is_none_or(|h| (cell.depth - h.t).abs() < 1e-3)
            });
            assert!(ok, "cell {col},{r}: {:?}", cell.object);
            let want = raycast(&w, &centre, f32::NEG_INFINITY, f32::INFINITY);
            centre_agrees += usize::from(want.map(|h| h.object) == cell.object);
        }
    }
    // Coverage only touches edge cells: nearly every cell matches its centre.
    assert!(
        centre_agrees * 100 >= grid.cell_count() * 97,
        "{centre_agrees}"
    );
    assert!(f.cells().iter().any(|c| c.object == Some(ground)));
    assert!(
        f.to_text().contains('c'),
        "carve wall visible:\n{}",
        f.to_text()
    );
}

#[test]
fn render_is_deterministic_with_visuals() {
    let mut w = world();
    let m = w.add_surface_material(flat(b'o')).unwrap();
    visual_entity(
        &mut w,
        Vec3::new(-1.0, -1.0, 0.0),
        Vec3::new(1.0, 1.0, 1.0),
        vec![solid(
            Shape::Ellipsoid {
                radii: Vec3::new(1.5, 1.0, 1.0),
            },
            m,
            Vec3::new(0.0, 0.0, 1.0),
        )],
    );
    let cam = Camera::new(camera_at(Vec3::ZERO, 6.0)).unwrap();
    let mut a = CharacterFrame::new(GridSize::new(40, 20)).unwrap();
    let mut b = a.clone();
    render(&w, &cam, bg(), &mut a);
    render(&w, &cam, bg(), &mut b);
    assert_eq!(a, b);
    assert!(a.cells().iter().any(|c| c.object == Some(ObjectId(0))));
}
