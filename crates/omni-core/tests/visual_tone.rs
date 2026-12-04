//! R3 core visual repair: tone curve, warm spill in colours, bulb-radius
//! shadow ends and calm ground cover. Owner: core-visual worker.

mod visual_support;

use omni_core::{
    irradiance, raycast, Ambient, Anchor, ObjectId, Pattern, PointLight, Ray, Rgb, Shape,
    SurfaceHit, Vec3,
};
use visual_support::*;

fn hit(normal: Vec3, local: Vec3) -> SurfaceHit {
    SurfaceHit {
        t: 0.0,
        pos: local,
        normal,
        object: ObjectId(0),
        part: Some(0),
        material: None,
        local,
    }
}

fn rank(ramp: &[u8], g: u8) -> usize {
    ramp.iter().position(|&r| r == g).expect("ramp glyph")
}

#[test]
fn dim_ambient_is_readable_and_full_light_reaches_the_top_glyph() {
    let mut mat = textured(Pattern::Noise, Anchor::Object);
    mat.variation = 0.0;
    let last = mat.ramp.len() - 1;
    let h = hit(Vec3::Z, Vec3::new(0.2, 0.3, 0.0));
    // Cold night ambient (#4a5a8c × 0.32 → max channel ≈ 0.18).
    let night = Vec3::new(0.093, 0.113, 0.176);
    let (g, fg, _) = mat.shade(&h, night);
    assert!(
        rank(&mat.ramp, g) * 10 >= last * 3,
        "night glyph {}",
        g as char
    );
    assert!(rank(&mat.ramp, g) * 10 <= last * 6);
    assert!(fg.b > fg.r, "night stays cold: {fg:?}");
    // Full light sits one level under the top (highlight shoulder); a
    // light of 3 reaches the top glyph.
    assert_eq!(rank(&mat.ramp, mat.shade(&h, Vec3::ONE).0), last - 1);
    assert_eq!(rank(&mat.ramp, mat.shade(&h, Vec3::splat(3.0)).0), last);
    assert_eq!(mat.shade(&h, Vec3::ZERO).0, mat.ramp[0]);
}

#[test]
fn strong_warm_light_tints_fg_and_spills_into_bg() {
    let mut mat = textured(Pattern::Noise, Anchor::Object);
    mat.variation = 0.0;
    mat.bg = Rgb::new(0, 0, 0);
    let h = hit(Vec3::Z, Vec3::ZERO);
    let warm = Vec3::new(1.6, 1.1, 0.6);
    let (_, fg, bg) = mat.shade(&h, warm);
    assert!(
        fg.r > mat.lit.r.saturating_sub(1) && fg.r > fg.b + 60,
        "{fg:?}"
    );
    assert!(
        bg.r > 20 && bg.r > bg.b,
        "warm pool in the background: {bg:?}"
    );
    // Ambient-level light leaves a black background black.
    let (_, _, dark_bg) = mat.shade(&h, Vec3::splat(0.2));
    assert_eq!(dark_bg, Rgb::new(0, 0, 0));
    // Emissive surfaces keep their own colours (no over-exposure, no spill).
    mat.emissive = 1.0;
    let (_, fg, bg) = mat.shade(&h, warm);
    assert_eq!((fg, bg), (mat.lit, Rgb::new(0, 0, 0)));
}

#[test]
fn a_thin_pole_reaching_into_the_light_does_not_swallow_it() {
    let mut w = world();
    w.set_ambient(Ambient {
        color: Rgb::new(255, 255, 255),
        intensity: 0.1,
    })
    .unwrap();
    let m = w.add_surface_material(flat(b'#')).unwrap();
    visual_entity(
        &mut w,
        Vec3::new(-6.0, -6.0, -0.5),
        Vec3::new(6.0, 6.0, 0.0),
        vec![solid(
            Shape::Box {
                half: Vec3::new(6.0, 6.0, 0.25),
            },
            m,
            Vec3::new(0.0, 0.0, 0.25),
        )],
    );
    // Lamp post whose pole runs up through the light position.
    visual_entity(
        &mut w,
        Vec3::new(-0.1, -0.1, 0.0),
        Vec3::new(0.1, 0.1, 2.7),
        vec![solid(
            Shape::Cylinder {
                radius: 0.05,
                half_height: 1.3,
            },
            m,
            Vec3::new(0.0, 0.0, 1.3),
        )],
    );
    w.add_light(PointLight {
        pos: Vec3::new(0.0, 0.0, 2.5),
        color: Rgb::new(255, 255, 255),
        intensity: 1.0,
        radius: 8.0,
        shadows: true,
        enabled: true,
    })
    .unwrap();
    let ground = |x: f32| {
        let h = raycast(
            &w,
            &Ray {
                origin: Vec3::new(x, 0.3, 10.0),
                dir: Vec3::NEG_Z,
            },
            f32::NEG_INFINITY,
            f32::INFINITY,
        )
        .unwrap();
        irradiance(&w, &h).x - 0.1
    };
    for x in [1.0, 2.0, 4.0, -3.0] {
        assert!(ground(x) > 0.05, "ground at x = {x} unlit");
    }
    // A thick opaque block around the light still blocks it.
    let mut buried = w.clone();
    visual_entity(
        &mut buried,
        Vec3::new(-0.5, -0.5, 2.0),
        Vec3::new(0.5, 0.5, 3.0),
        vec![solid(
            Shape::Box {
                half: Vec3::splat(0.5),
            },
            m,
            Vec3::new(0.0, 0.0, 0.5),
        )],
    );
    let h = raycast(
        &buried,
        &Ray {
            origin: Vec3::new(2.0, 0.3, 10.0),
            dir: Vec3::NEG_Z,
        },
        f32::NEG_INFINITY,
        f32::INFINITY,
    )
    .unwrap();
    assert_eq!(irradiance(&buried, &h).x, 0.1);
}

#[test]
fn flat_ground_cover_is_calm_with_sparse_blades() {
    let mut mat = textured(Pattern::Strands, Anchor::World);
    mat.feature = 0.35;
    mat.variation = 0.85;
    let light = Vec3::splat(0.5);
    let step = 0.1; // about one cell at zoom 10
    let row: Vec<u8> = (0..400)
        .map(|i| {
            let p = Vec3::new(i as f32 * step, 1.3, 0.0);
            mat.shade(&hit(Vec3::Z, p), light).0
        })
        .collect();
    let changes = row.windows(2).filter(|w| w[0] != w[1]).count();
    let distinct: std::collections::BTreeSet<u8> = row.iter().copied().collect();
    // Varied (not one glyph), but neighbours mostly agree: no per-cell speckle.
    assert!(distinct.len() >= 3, "{distinct:?}");
    assert!(
        changes * 2 < row.len(),
        "{changes} glyph changes in {} cells",
        row.len()
    );
}
