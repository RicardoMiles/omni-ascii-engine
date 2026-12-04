//! R12: glyph marks follow surface orientation in object space, figure
//! outlines, sky ambient, and the light cap. Owner: core-visual worker.

mod visual_support;

use omni_core::{
    irradiance, render, Ambient, Anchor, Camera, CameraDesc, Cell, CharacterFrame, GridSize,
    ObjectId, Pattern, PointLight, Rgb, Shape, SurfaceHit, Vec3, VisualAsset, VisualInstance,
    World, MAX_LIGHTS, MAX_LIGHTS_PER_HIT,
};
use visual_support::*;

fn bg() -> Cell {
    Cell::empty(Rgb::new(0, 0, 0), Rgb::new(0, 0, 0))
}

/// A house-like asset (box walls + steep wedge roof + cone turret) with an
/// object-anchored rows material, placed with `yaw`, under ambient only.
fn house(yaw: f32) -> World {
    let mut w = world();
    w.set_ambient(Ambient {
        color: Rgb::new(255, 255, 255),
        intensity: 0.5,
    })
    .unwrap();
    let mut m = textured(Pattern::Rows { period: 0.3 }, Anchor::Object);
    m.feature = 0.2;
    let m = w.add_surface_material(m).unwrap();
    let id = entity(&mut w, Vec3::new(-1.0, -1.0, 0.0), Vec3::new(1.0, 1.0, 1.0));
    let parts = vec![
        solid(
            Shape::Box {
                half: Vec3::new(1.4, 0.9, 0.6),
            },
            m,
            Vec3::new(0.0, 0.0, 0.6),
        ),
        solid(
            Shape::Wedge {
                half: Vec3::new(1.5, 1.0, 0.9),
            },
            m,
            Vec3::new(0.0, 0.0, 2.1),
        ),
        solid(
            Shape::Cone {
                radius: 0.4,
                half_height: 0.6,
            },
            m,
            Vec3::new(0.9, 0.4, 3.0),
        ),
    ];
    let asset = w
        .add_visual(VisualAsset::new(parts, None).unwrap())
        .unwrap();
    w.attach_visual(
        id,
        VisualInstance {
            asset,
            offset: Vec3::ZERO,
            yaw,
        },
    )
    .unwrap();
    w
}

fn view(cam_yaw: f32) -> Camera {
    Camera::new(CameraDesc {
        target: Vec3::new(0.0, 0.0, 1.6),
        yaw: cam_yaw,
        zoom: 14.0,
        ..CameraDesc::default()
    })
    .unwrap()
}

#[test]
fn object_marks_turn_with_the_object() {
    // The asset turned by 90° and the camera turned by 90° with it show the
    // same surfaces from the same side: every glyph on the asset must match.
    // Texture point and texture normal are both asset-local (rest pose).
    let grid = GridSize::new(80, 50);
    for turn in [std::f32::consts::FRAC_PI_2, 1.1, std::f32::consts::PI] {
        let base = std::f32::consts::FRAC_PI_4;
        let mut a = CharacterFrame::new(grid).unwrap();
        let mut b = CharacterFrame::new(grid).unwrap();
        render(&house(0.0), &view(base), bg(), &mut a);
        render(&house(turn), &view(base + turn), bg(), &mut b);
        let (mut same, mut total) = (0, 0);
        for (x, y) in a.cells().iter().zip(b.cells()) {
            if x.object == Some(ObjectId(0)) || y.object == Some(ObjectId(0)) {
                total += 1;
                same += usize::from(x.glyph == y.glyph && x.object == y.object);
            }
        }
        assert!(total > 600, "{total}");
        // Allow a few cells on silhouettes, where turned rays round
        // differently.
        assert!(
            same * 100 >= total * 98,
            "turn {turn}: {} of {total} asset cells differ",
            total - same
        );
    }
}

#[test]
fn marks_mix_two_glyphs_on_an_evenly_lit_face_and_follow_its_slope() {
    // Even light on a sloped roof: the cells use the two ramp levels around
    // the tone (not one glyph), and the pattern runs along the slope, so
    // cells at one height along the roof share their glyph more often than
    // cells at one position across it.
    let mut mat = textured(Pattern::Noise, Anchor::Object);
    mat.variation = 0.0;
    mat.feature = 0.1;
    let n = Vec3::new(0.0, -0.6, 0.8);
    let shade = |p: Vec3| {
        let h = SurfaceHit {
            t: 0.0,
            pos: p,
            normal: n,
            object: ObjectId(0),
            part: Some(0),
            material: None,
            local: p,
        };
        mat.shade(&h, Vec3::splat(0.45)).0
    };
    let glyphs: std::collections::BTreeSet<u8> = (0..400)
        .map(|i| {
            shade(Vec3::new(
                (i % 20) as f32 * 0.05,
                (i / 20) as f32 * 0.04,
                0.0,
            ))
        })
        .collect();
    assert_eq!(glyphs.len(), 2, "{glyphs:?}");
    // Along the ridge (x) at fixed height vs up the slope at fixed x.
    let slope_dir = Vec3::new(0.0, 0.8, 0.6);
    let along: usize = (0..60)
        .filter(|&i| shade(Vec3::X * (i as f32 * 0.03)) == shade(Vec3::X * ((i + 1) as f32 * 0.03)))
        .count();
    let up: usize = (0..60)
        .filter(|&i| {
            shade(slope_dir * (i as f32 * 0.03)) == shade(slope_dir * ((i + 1) as f32 * 0.03))
        })
        .count();
    assert!(along > up, "along the ridge {along}, up the slope {up}");
}

#[test]
fn a_figure_outline_is_lighter_and_its_backdrop_darker() {
    // A lit post (not thin: 0.6 wide) in front of a far wall, same
    // material. Outline cells of the post (depth break behind them) are
    // brighter than its inner cells; wall cells just beside the post are
    // darker than the open wall.
    let mut w = world();
    w.set_ambient(Ambient {
        color: Rgb::new(255, 255, 255),
        intensity: 0.6,
    })
    .unwrap();
    let mut m = flat(b'#');
    m.ramp = b".:-=+*#%@".to_vec();
    let m = w.add_surface_material(m).unwrap();
    visual_entity(
        &mut w,
        Vec3::new(-6.0, 4.0, 0.0),
        Vec3::new(6.0, 4.5, 4.0),
        vec![solid(
            Shape::Box {
                half: Vec3::new(6.0, 0.25, 2.0),
            },
            m,
            Vec3::new(0.0, 0.0, 2.0),
        )],
    );
    let post = visual_entity(
        &mut w,
        Vec3::new(-0.3, -0.3, 0.0),
        Vec3::new(0.3, 0.3, 3.0),
        vec![solid(
            Shape::Box {
                half: Vec3::new(0.3, 0.3, 1.5),
            },
            m,
            Vec3::new(0.0, 0.0, 1.5),
        )],
    );
    let cam = Camera::new(CameraDesc {
        target: Vec3::new(0.0, 0.0, 1.5),
        yaw: std::f32::consts::FRAC_PI_2,
        pitch: 0.3,
        zoom: 10.0,
        char_aspect: 2.0,
    })
    .unwrap();
    let grid = GridSize::new(60, 30);
    let mut f = CharacterFrame::new(grid).unwrap();
    render(&w, &cam, bg(), &mut f);
    let row = 15;
    let cols: Vec<u16> = (0..grid.width)
        .filter(|&c| f.cell(c, row).unwrap().object == Some(post))
        .collect();
    assert!(cols.len() >= 4, "{cols:?}");
    let lum = |c: u16| {
        let x = f.cell(c, row).unwrap().fg;
        u32::from(x.r) + u32::from(x.g) + u32::from(x.b)
    };
    let (l, r) = (cols[0], *cols.last().unwrap());
    let inner = lum(cols[cols.len() / 2]);
    assert!(
        lum(l) > inner && lum(r) > inner,
        "outline {} {} inner {inner}",
        lum(l),
        lum(r)
    );
    let open = lum(5);
    assert!(
        lum(l - 1) < open && lum(r + 1) < open,
        "halo {} {} open {open}",
        lum(l - 1),
        lum(r + 1)
    );
}

#[test]
fn more_than_eight_lights_and_each_reaches_its_own_corner() {
    // 20 lights in a row; a point beside the last one gets its colour.
    // Each point evaluates at most MAX_LIGHTS_PER_HIT lights, the strongest.
    const { assert!(MAX_LIGHTS >= 20) };
    let mut w = world();
    w.set_ambient(Ambient {
        color: Rgb::new(0, 0, 0),
        intensity: 0.0,
    })
    .unwrap();
    for i in 0..20 {
        let color = if i == 19 {
            Rgb::new(255, 0, 0)
        } else {
            Rgb::new(0, 0, 255)
        };
        w.add_light(PointLight {
            pos: Vec3::new(i as f32 * 2.0 - 19.0, 0.0, 1.0),
            color,
            intensity: 1.0,
            radius: 1.5,
            shadows: false,
            enabled: true,
        })
        .unwrap();
    }
    let hit = |x: f32| SurfaceHit {
        t: 0.0,
        pos: Vec3::new(x, 0.0, 0.0),
        normal: Vec3::Z,
        object: ObjectId(0),
        part: Some(0),
        material: None,
        local: Vec3::ZERO,
    };
    let last = irradiance(&w, &hit(19.0));
    assert!(last.x > 0.1 && last.z == 0.0, "{last:?}");
    // Ten lights all reaching one point: only the 8 strongest count, the
    // weakest two are dropped, deterministically.
    let mut w2 = world();
    w2.set_ambient(Ambient {
        color: Rgb::new(0, 0, 0),
        intensity: 0.0,
    })
    .unwrap();
    for i in 0..10 {
        w2.add_light(PointLight {
            pos: Vec3::new(0.0, 0.0, 1.0 + i as f32 * 0.1),
            color: Rgb::new(255, 255, 255),
            intensity: 1.0,
            radius: 50.0,
            shadows: false,
            enabled: true,
        })
        .unwrap();
    }
    let all = irradiance(&w2, &hit(0.0)).x;
    let falloff = |d: f32| (1.0 - (d / 50.0).powi(2)).powi(2);
    let want: f32 = (0..MAX_LIGHTS_PER_HIT)
        .map(|i| falloff(1.0 + i as f32 * 0.1))
        .sum();
    assert!((all - want).abs() < 1e-4, "{all} vs {want}");
    assert_eq!(irradiance(&w2, &hit(0.0)), irradiance(&w2, &hit(0.0)));
}
