//! Regression for review finding D2: render work is bounded for valid but
//! oversized worlds. Owner: integrator.

use omni_core::render::MAX_RAY_TESTS;
use omni_core::{
    render, Aabb, Camera, CameraDesc, Cell, CharacterFrame, EntityDesc, EntityKind, FaceStyle,
    GridSize, Limits, Material, Motion, Rgb, Vec3, World,
};

#[test]
fn oversized_world_is_cut_at_the_ray_test_budget() {
    let bounds = Aabb::new(Vec3::splat(-1000.0), Vec3::splat(1000.0)).unwrap();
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
    // Each box covers the whole 1024x1024 grid: 25 boxes need 2.6e7 tests.
    for i in 0..25 {
        let z = i as f32 * 0.01;
        world
            .add_entity(EntityDesc {
                aabb: Aabb::new(
                    Vec3::new(-900.0, -900.0, z),
                    Vec3::new(900.0, 900.0, z + 1.0),
                )
                .unwrap(),
                material: m,
                motion: Motion::Static,
                kind: EntityKind::Decor,
                label: None,
            })
            .unwrap();
    }
    let camera = Camera::new(CameraDesc {
        zoom: 64.0,
        ..CameraDesc::default()
    })
    .unwrap();
    let mut frame = CharacterFrame::new(GridSize::new(1024, 1024)).unwrap();
    let start = std::time::Instant::now();
    let stats = render(
        &world,
        &camera,
        Cell::empty(Rgb::default(), Rgb::default()),
        &mut frame,
    );
    eprintln!("budget render took {:?}: {stats:?}", start.elapsed());
    assert!(stats.truncated);
    assert!(stats.ray_tests <= MAX_RAY_TESTS);
    assert!(stats.cells_hit > 0, "entities before the cut are drawn");
}
