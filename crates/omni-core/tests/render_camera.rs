//! Camera projection tests (A3): orthographic oblique basis, cell rays,
//! exact inverse projection, pan/zoom/reset only touching the camera.

use omni_core::camera::{Camera, CameraDesc, MAX_ZOOM, MIN_ZOOM};
use omni_core::{
    Aabb, EntityDesc, EntityKind, FaceStyle, GridSize, Limits, Material, Motion, Vec3, World,
};

const TOL: f32 = 1e-3;

fn close(a: Vec3, b: Vec3, tol: f32) -> bool {
    (a - b).abs().max_element() <= tol
}

fn cameras() -> Vec<Camera> {
    let mut v = vec![Camera::new(CameraDesc::default()).unwrap()];
    for (yaw, pitch, zoom, aspect, target) in [
        (
            0.3_f32,
            0.2_f32,
            1.0_f32,
            1.0_f32,
            Vec3::new(3.0, -2.0, 1.0),
        ),
        (2.5, 1.2, 9.5, 2.5, Vec3::new(-40.0, 12.5, 7.0)),
        (-1.0, std::f32::consts::FRAC_PI_2, 0.25, 0.5, Vec3::ZERO),
        (4.0, 0.9, 64.0, 4.0, Vec3::new(100.0, 100.0, -3.0)),
    ] {
        v.push(
            Camera::new(CameraDesc {
                target,
                yaw,
                pitch,
                zoom,
                char_aspect: aspect,
            })
            .unwrap(),
        );
    }
    v
}

#[test]
fn default_basis_is_orthonormal_and_looks_down_toward_plus_x_plus_y() {
    let b = Camera::new(CameraDesc::default()).unwrap().basis();
    for (a, c) in [(b.right, b.up), (b.right, b.forward), (b.up, b.forward)] {
        assert!(a.dot(c).abs() < 1e-6);
    }
    for v in [b.right, b.up, b.forward] {
        assert!((v.length() - 1.0).abs() < 1e-6);
    }
    assert!(b.forward.z < 0.0 && b.forward.x > 0.0 && b.forward.y > 0.0);
    // Screen up has a positive world Z component; right is horizontal.
    assert!(b.up.z > 0.0);
    assert!(b.right.z.abs() < 1e-6);
    // Isometric default: all three axes foreshortened equally.
    let f = b.forward.abs();
    assert!((f.x - f.y).abs() < 1e-6 && (f.x - f.z).abs() < 1e-6);
}

#[test]
fn project_inverts_cell_ray_origin_for_every_camera() {
    for grid in [GridSize::DEFAULT, GridSize::new(7, 3), GridSize::new(1, 1)] {
        for cam in cameras() {
            for (col, row) in [
                (0, 0),
                (grid.width - 1, grid.height - 1),
                (grid.width / 2, 0),
            ] {
                let ray = cam.cell_ray(col, row, grid);
                let want = Vec3::new(f32::from(col) + 0.5, f32::from(row) + 0.5, 0.0);
                let got = cam.project(ray.origin, grid);
                assert!(
                    close(got, want, TOL),
                    "{cam:?} {col},{row}: {got} vs {want}"
                );
                // Moving along the ray changes only depth, by exactly t.
                let along = cam.project(ray.origin + ray.dir * 5.25, grid);
                assert!(close(along, Vec3::new(want.x, want.y, 5.25), TOL));
                assert!((ray.dir - cam.basis().forward).length() < 1e-6);
            }
        }
    }
}

#[test]
fn grid_centre_ray_passes_through_target() {
    // Even grid: the target sits on the corner between the four centre cells.
    let cam = Camera::new(CameraDesc::default()).unwrap();
    let p = cam.project(cam.desc().target, GridSize::DEFAULT);
    assert!(close(p, Vec3::new(80.0, 45.0, 0.0), 1e-5));
}

#[test]
fn pan_by_whole_cells_shifts_projection_by_whole_cells() {
    let grid = GridSize::DEFAULT;
    let p = Vec3::new(2.0, -1.5, 0.75);
    for mut cam in cameras() {
        let before = cam.project(p, grid);
        cam.pan(3.0, -2.0);
        let after = cam.project(p, grid);
        // View moved right 3 and up 2 cells, so the point moves left 3, down 2.
        assert!(close(
            after - before,
            Vec3::new(-3.0, 2.0, after.z - before.z),
            TOL
        ));
        cam.pan(-3.0, 2.0);
        assert!(close(cam.project(p, grid), before, TOL));
    }
}

#[test]
fn zoom_scales_screen_offsets_and_visible_extent_only() {
    let grid = GridSize::DEFAULT;
    let mut cam = Camera::new(CameraDesc::default()).unwrap();
    let (a, b) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 3.0, 2.0));
    let d0 = cam.project(b, grid) - cam.project(a, grid);
    cam.zoom(2.0);
    let d1 = cam.project(b, grid) - cam.project(a, grid);
    assert!((d1.x - 2.0 * d0.x).abs() < TOL && (d1.y - 2.0 * d0.y).abs() < TOL);
    // Depth is a world distance and does not scale with zoom.
    assert!((d1.z - d0.z).abs() < 1e-5);
    // Visible horizontal extent is W / zoom world units.
    let left = cam.cell_ray(0, 0, grid).origin;
    let right = cam.cell_ray(grid.width - 1, 0, grid).origin;
    let span = (right - left).length() + 1.0 / cam.desc().zoom;
    assert!((span - f32::from(grid.width) / cam.desc().zoom).abs() < TOL);
}

#[test]
fn zoom_clamps_and_ignores_bad_factors() {
    let mut cam = Camera::new(CameraDesc::default()).unwrap();
    cam.zoom(1e9);
    assert_eq!(cam.desc().zoom, MAX_ZOOM);
    cam.zoom(1e-9);
    assert_eq!(cam.desc().zoom, MIN_ZOOM);
    let z = cam.desc().zoom;
    for f in [0.0, -2.0, f32::NAN, f32::INFINITY] {
        cam.zoom(f);
        assert_eq!(cam.desc().zoom, z);
    }
    let t = cam.desc().target;
    cam.pan(f32::NAN, 1.0);
    cam.pan(1.0, f32::INFINITY);
    assert_eq!(cam.desc().target, t);
}

#[test]
fn char_aspect_scales_rows_only() {
    let grid = GridSize::DEFAULT;
    let mk = |aspect| {
        Camera::new(CameraDesc {
            char_aspect: aspect,
            ..CameraDesc::default()
        })
        .unwrap()
    };
    let p = Vec3::new(1.0, 2.0, 3.0);
    let (a1, a2) = (mk(1.0).project(p, grid), mk(2.0).project(p, grid));
    assert!((a1.x - a2.x).abs() < 1e-5);
    let (dy1, dy2) = (a1.y - 45.0, a2.y - 45.0);
    assert!((dy1 - 2.0 * dy2).abs() < 1e-4);
}

#[test]
fn top_down_pitch_looks_straight_down() {
    let cam = Camera::new(CameraDesc {
        pitch: std::f32::consts::FRAC_PI_2,
        ..CameraDesc::default()
    })
    .unwrap();
    let f = cam.basis().forward;
    assert!(close(f, Vec3::new(0.0, 0.0, -1.0), 1e-6));
}

#[test]
fn reset_restores_construction_state() {
    let grid = GridSize::new(40, 20);
    for mut cam in cameras() {
        let home = cam.desc();
        let ray = cam.cell_ray(5, 7, grid);
        cam.pan(11.0, -4.0);
        cam.zoom(0.5);
        cam.reset();
        assert_eq!(cam.desc(), home);
        assert_eq!(cam.cell_ray(5, 7, grid), ray);
    }
}

#[test]
fn camera_rejects_invalid_descs() {
    let d = CameraDesc::default();
    for bad in [
        CameraDesc { pitch: 0.0, ..d },
        CameraDesc { pitch: 2.0, ..d },
        CameraDesc { zoom: 0.0, ..d },
        CameraDesc {
            char_aspect: 8.0,
            ..d
        },
        CameraDesc { yaw: f32::NAN, ..d },
        CameraDesc {
            target: Vec3::splat(f32::INFINITY),
            ..d
        },
    ] {
        assert!(Camera::new(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn camera_operations_never_change_world_coordinates() {
    let bounds = Aabb::new(Vec3::splat(-10.0), Vec3::splat(10.0)).unwrap();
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
    world
        .add_entity(EntityDesc {
            aabb: Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 2.0, 3.0)).unwrap(),
            material: m,
            motion: Motion::Static,
            kind: EntityKind::Solid,
            label: None,
        })
        .unwrap();
    let before = (world.entities().to_vec(), world.bounds(), world.revision());
    let mut cam = Camera::new(CameraDesc::default()).unwrap();
    cam.pan(5.0, 5.0);
    cam.zoom(3.0);
    let _ = cam.project(world.entities()[0].aabb.max, GridSize::DEFAULT);
    let _ = cam.cell_ray(1, 1, GridSize::DEFAULT);
    cam.reset();
    assert_eq!(
        (world.entities().to_vec(), world.bounds(), world.revision()),
        before
    );
}
