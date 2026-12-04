//! R2b: irradiance (ambient, point lights, falloff, N·L, shadows),
//! occlusion with the frozen self-shadow rule, and procedural material
//! shading (anchored texture, no swim). Owner: core-visual worker.

mod visual_support;

use omni_core::{
    irradiance, occluded, raycast, render, Ambient, Anchor, Camera, Cell, CharacterFrame, GridSize,
    ObjectId, Pattern, PointLight, Ray, Rgb, Shape, SurfaceHit, Vec3, World,
};
use visual_support::*;

const AMBIENT: Ambient = Ambient {
    color: Rgb::new(255, 255, 255),
    intensity: 0.1,
};

fn lamp(pos: Vec3) -> PointLight {
    PointLight {
        pos,
        color: Rgb::new(255, 255, 255),
        intensity: 1.0,
        radius: 10.0,
        shadows: true,
        enabled: true,
    }
}

/// Surface hit by a ray toward `target` from `dir`'s opposite side.
fn hit_at(w: &World, target: Vec3, dir: Vec3) -> SurfaceHit {
    let dir = dir.normalize();
    raycast(
        w,
        &Ray {
            origin: target - dir * 20.0,
            dir,
        },
        f32::NEG_INFINITY,
        f32::INFINITY,
    )
    .expect("surface")
}

/// Ambient reaching a surface with normal `n`: full from above, 45 % from
/// below (sky ambient, light.rs `HEMI_FLOOR`).
fn sky_ambient(n: Vec3) -> f32 {
    AMBIENT.intensity * (0.45 + 0.55 * (0.5 + 0.5 * n.z))
}

fn direct(w: &World, h: &SurfaceHit) -> f32 {
    irradiance(w, h).x - sky_ambient(h.normal)
}

#[test]
fn ambient_light_is_brighter_on_upward_faces_than_on_walls_and_undersides() {
    // Sky ambient gives curved and tilted parts form under ambient light
    // alone: top > wall > underside, by a fixed ratio.
    let mut w = world();
    w.set_ambient(AMBIENT).unwrap();
    let hit = |normal: Vec3| SurfaceHit {
        t: 0.0,
        pos: Vec3::ZERO,
        normal,
        object: omni_core::ObjectId(0),
        part: Some(0),
        material: None,
        local: Vec3::ZERO,
    };
    let top = irradiance(&w, &hit(Vec3::Z)).x;
    let wall = irradiance(&w, &hit(Vec3::X)).x;
    let tilted = irradiance(&w, &hit(Vec3::new(0.6, 0.0, 0.8))).x;
    let under = irradiance(&w, &hit(Vec3::NEG_Z)).x;
    assert!((top - AMBIENT.intensity).abs() < 1e-6);
    assert!(
        top > tilted && tilted > wall && wall > under,
        "{top} {tilted} {wall} {under}"
    );
    assert!((under / top - 0.45).abs() < 1e-4);
}

/// One composite shed: wall box (y −1..1, z 0..2) and a roof slab
/// overhanging the −Y wall to y = −2 at z 2..2.2.
fn shed(with_roof: bool) -> (World, ObjectId) {
    let mut w = world();
    w.set_ambient(AMBIENT).unwrap();
    let m = w.add_surface_material(flat(b'#')).unwrap();
    let mut parts = vec![solid(
        Shape::Box {
            half: Vec3::new(1.5, 1.0, 1.0),
        },
        m,
        Vec3::new(0.0, 0.0, 1.0),
    )];
    if with_roof {
        parts.push(solid(
            Shape::Box {
                half: Vec3::new(1.8, 1.5, 0.1),
            },
            m,
            Vec3::new(0.0, -0.5, 2.1),
        ));
    }
    let id = visual_entity(
        &mut w,
        Vec3::new(-1.5, -1.0, 0.0),
        Vec3::new(1.5, 1.0, 2.0),
        parts,
    );
    w.add_light(lamp(Vec3::new(0.0, -5.0, 4.0))).unwrap();
    (w, id)
}

#[test]
fn roof_overhang_shadows_its_own_wall_and_a_control_spot_is_lit() {
    let (w, id) = shed(true);
    let high = hit_at(&w, Vec3::new(0.0, -1.0, 1.7), Vec3::Y);
    let low = hit_at(&w, Vec3::new(0.0, -1.0, 0.2), Vec3::Y);
    assert_eq!((high.object, low.object), (id, id));
    assert_eq!((high.part, low.part), (Some(0), Some(0)));
    // The eave (part 1 of the same asset) blocks the light at the top.
    assert!(
        direct(&w, &high).abs() < 1e-6,
        "{:?}",
        irradiance(&w, &high)
    );
    // Lower wall: the segment passes below the eave edge.
    assert!(direct(&w, &low) > 0.05, "{:?}", irradiance(&w, &low));
    // Same spot with the overhang removed is lit.
    let (bare, _) = shed(false);
    let high_bare = hit_at(&bare, Vec3::new(0.0, -1.0, 1.7), Vec3::Y);
    assert!(direct(&bare, &high_bare) > 0.05);
    // The rule itself: the offset start is not blocked by its own surface.
    let start = low.pos + low.normal * omni_core::SHADOW_EPSILON;
    assert!(!occluded(&w, start, w.lights()[0].pos, None));
    assert!(occluded(
        &w,
        high.pos + high.normal * omni_core::SHADOW_EPSILON,
        w.lights()[0].pos,
        None
    ));
    // `ignore` skips the whole entity (for lamp housings), so it would
    // wrongly light the shadowed spot; lighting never uses it.
    assert!(!occluded(
        &w,
        high.pos + high.normal * omni_core::SHADOW_EPSILON,
        w.lights()[0].pos,
        Some(id)
    ));
}

fn yard(blocker: bool, lamp_on: bool) -> World {
    let mut w = world();
    w.set_ambient(AMBIENT).unwrap();
    let ground = w
        .add_surface_material(textured(Pattern::Noise, Anchor::World))
        .unwrap();
    let wall = w
        .add_surface_material(textured(
            Pattern::Bricks {
                width: 0.6,
                height: 0.3,
            },
            Anchor::Object,
        ))
        .unwrap();
    visual_entity(
        &mut w,
        Vec3::new(-8.0, -8.0, -0.5),
        Vec3::new(8.0, 8.0, 0.0),
        vec![solid(
            Shape::Box {
                half: Vec3::new(8.0, 8.0, 0.25),
            },
            ground,
            Vec3::new(0.0, 0.0, 0.25),
        )],
    );
    visual_entity(
        &mut w,
        Vec3::new(-3.0, 1.0, 0.0),
        Vec3::new(3.0, 1.5, 2.5),
        vec![solid(
            Shape::Box {
                half: Vec3::new(3.0, 0.25, 1.25),
            },
            wall,
            Vec3::new(0.0, 0.0, 1.25),
        )],
    );
    if blocker {
        // A plain v1 box (no visual) also blocks light.
        entity(&mut w, Vec3::new(1.0, -0.5, 0.0), Vec3::new(1.6, 0.1, 1.5));
    }
    w.add_light(PointLight {
        radius: 4.0,
        intensity: 2.0,
        color: Rgb::new(255, 170, 80),
        enabled: lamp_on,
        ..lamp(Vec3::new(0.0, 0.0, 1.0))
    })
    .unwrap();
    w
}

fn frame_of(w: &World, cam: &Camera, grid: GridSize) -> CharacterFrame {
    let mut f = CharacterFrame::new(grid).unwrap();
    let stats = render(
        w,
        cam,
        Cell::empty(Rgb::new(0, 0, 0), Rgb::new(0, 0, 0)),
        &mut f,
    );
    assert!(!stats.truncated);
    f
}

#[test]
fn lamp_on_off_changes_nearby_ground_and_wall_cells_only() {
    let cam = Camera::new(camera_at(Vec3::new(0.0, 0.0, 0.5), 6.0)).unwrap();
    let grid = GridSize::new(100, 50);
    let on = frame_of(&yard(false, true), &cam, grid);
    let off = frame_of(&yard(false, false), &cam, grid);
    let changed = |id: u32| {
        on.cells()
            .iter()
            .zip(off.cells())
            .filter(|(a, b)| a.object == Some(ObjectId(id)) && (a.glyph != b.glyph || a.fg != b.fg))
            .count()
    };
    assert!(changed(0) > 100, "ground cells changed: {}", changed(0));
    assert!(changed(1) > 30, "wall cells changed: {}", changed(1));
    // Lit cells are brighter and warmer than unlit ones.
    let warm = on
        .cells()
        .iter()
        .zip(off.cells())
        .filter(|(a, b)| a.fg != b.fg)
        .all(|(a, b)| a.fg.r >= b.fg.r);
    assert!(warm);
    // Ground beyond the 4-unit radius is unchanged.
    for row in 0..grid.height {
        for col in 0..grid.width {
            let ray = cam.cell_ray(col, row, grid);
            let Some(h) = raycast(&yard(false, true), &ray, f32::NEG_INFINITY, f32::INFINITY)
            else {
                continue;
            };
            let i = usize::from(row) * usize::from(grid.width) + usize::from(col);
            // Edge cells may show a surface seen by a sub-sample, not the
            // centre ray; judge only cells showing the centre's object.
            let centre_shown = on.cells()[i].object == Some(h.object);
            if centre_shown && (h.pos - Vec3::new(0.0, 0.0, 1.0)).length() > 4.05 {
                assert_eq!(on.cells()[i], off.cells()[i], "cell {col},{row}");
            }
        }
    }
}

#[test]
fn a_solid_blocker_stops_the_light() {
    let open = yard(false, true);
    let blocked = yard(true, true);
    // Ground point behind the blocker, seen from the lamp at (0, 0, 1).
    let behind = Vec3::new(2.4, -0.3, 0.0);
    let h_open = hit_at(&open, behind, Vec3::NEG_Z);
    let h_blocked = hit_at(&blocked, behind, Vec3::NEG_Z);
    assert!(direct(&open, &h_open) > 0.05);
    assert!(direct(&blocked, &h_blocked).abs() < 1e-6);
    // A ground point on the other side stays lit.
    let side = hit_at(&blocked, Vec3::new(-2.0, -0.3, 0.0), Vec3::NEG_Z);
    assert!(direct(&blocked, &side) > 0.05);
    // Rendered: some cells darker with the blocker present.
    let cam = Camera::new(camera_at(Vec3::new(1.0, 0.0, 0.5), 6.0)).unwrap();
    let grid = GridSize::new(80, 40);
    let a = frame_of(&open, &cam, grid);
    let b = frame_of(&blocked, &cam, grid);
    let darker = a
        .cells()
        .iter()
        .zip(b.cells())
        .filter(|(x, y)| x.object == Some(ObjectId(0)) && y.object == Some(ObjectId(0)))
        .filter(|(x, y)| y.fg.r < x.fg.r)
        .count();
    assert!(darker > 20, "shadowed ground cells: {darker}");
}

#[test]
fn falloff_reaches_zero_at_the_radius_and_follows_n_dot_l() {
    let mut w = world();
    w.set_ambient(AMBIENT).unwrap();
    let m = w.add_surface_material(flat(b'#')).unwrap();
    visual_entity(
        &mut w,
        Vec3::new(-8.0, -8.0, -1.0),
        Vec3::new(8.0, 8.0, 0.0),
        vec![solid(
            Shape::Box {
                half: Vec3::new(8.0, 8.0, 0.5),
            },
            m,
            Vec3::new(0.0, 0.0, 0.5),
        )],
    );
    w.add_light(PointLight {
        radius: 5.0,
        ..lamp(Vec3::new(0.0, 0.0, 1.0))
    })
    .unwrap();
    let at = |x: f32| direct(&w, &hit_at(&w, Vec3::new(x, 0.0, 0.0), Vec3::NEG_Z));
    let samples: Vec<f32> = [0.0, 0.5, 1.0, 2.0, 3.0, 4.0, 4.8, 4.95, 6.0]
        .iter()
        .map(|&x| at(x))
        .collect();
    assert!(
        (samples[0] - 1.0 * (1.0 - 0.04f32).powi(2)).abs() < 1e-3,
        "{samples:?}"
    );
    for pair in samples.windows(2) {
        assert!(pair[1] <= pair[0] + 1e-6, "{samples:?}");
    }
    assert!(samples[7] < 1e-2 && samples[7] >= 0.0);
    assert_eq!(samples[8], 0.0);
    // Facing away: the slab's bottom face gets no direct light.
    let under = hit_at(&w, Vec3::new(0.0, 0.0, -1.0), Vec3::Z);
    assert!(under.normal.z < -0.99);
    assert_eq!(direct(&w, &under), 0.0);
    // Ambient alone when the light is disabled.
    let mut off = w.clone();
    off.set_light(
        omni_core::LightId(0),
        PointLight {
            enabled: false,
            ..off.lights()[0]
        },
    )
    .unwrap();
    let h = hit_at(&off, Vec3::ZERO, Vec3::NEG_Z);
    assert_eq!(irradiance(&off, &h), Vec3::splat(AMBIENT.intensity));
}

#[test]
fn emissive_glass_does_not_block_its_own_light_but_housing_does() {
    let mut w = world();
    w.set_ambient(AMBIENT).unwrap();
    let m = w.add_surface_material(flat(b'#')).unwrap();
    let glass = w
        .add_surface_material(omni_core::ProcMaterial {
            emissive: 1.0,
            ..flat(b'O')
        })
        .unwrap();
    let floor = visual_entity(
        &mut w,
        Vec3::new(-5.0, -5.0, -1.0),
        Vec3::new(5.0, 5.0, 0.0),
        vec![solid(
            Shape::Box {
                half: Vec3::new(5.0, 5.0, 0.5),
            },
            m,
            Vec3::new(0.0, 0.0, 0.5),
        )],
    );
    // Lamp: glass box with the light inside, opaque cap above.
    visual_entity(
        &mut w,
        Vec3::new(-0.3, -0.3, 1.7),
        Vec3::new(0.3, 0.3, 2.3),
        vec![
            solid(
                Shape::Box {
                    half: Vec3::splat(0.3),
                },
                glass,
                Vec3::new(0.0, 0.0, 0.3),
            ),
            solid(
                Shape::Cylinder {
                    radius: 1.0,
                    half_height: 0.05,
                },
                m,
                Vec3::new(0.0, 0.0, 0.7),
            ),
        ],
    );
    w.add_light(lamp(Vec3::new(0.0, 0.0, 2.0))).unwrap();
    let ground = hit_at(&w, Vec3::new(1.5, 0.0, 0.0), Vec3::NEG_Z);
    assert_eq!(ground.object, floor);
    assert!(direct(&w, &ground) > 0.05);
    // Above the cap: shadowed by the opaque part.
    let mut roofed = w.clone();
    let probe = visual_entity(
        &mut roofed,
        Vec3::new(-0.2, -0.2, 3.0),
        Vec3::new(0.2, 0.2, 3.2),
        vec![solid(
            Shape::Box {
                half: Vec3::new(0.2, 0.2, 0.1),
            },
            m,
            Vec3::new(0.0, 0.0, 0.1),
        )],
    );
    // Ray from just below the probe, so the floor and lamp are not in the way.
    let bottom = raycast(
        &roofed,
        &Ray {
            origin: Vec3::new(0.0, 0.0, 2.9),
            dir: Vec3::Z,
        },
        0.0,
        f32::INFINITY,
    )
    .unwrap();
    assert_eq!(bottom.object, probe);
    assert!(bottom.normal.z < -0.99);
    assert_eq!(direct(&roofed, &bottom), 0.0);
}

/// Textured ground under even light, camera panned by one whole cell.
fn swim_world(anchor: Anchor) -> World {
    let mut w = world();
    let ground = w
        .add_surface_material(textured(Pattern::Noise, anchor))
        .unwrap();
    let wall = w
        .add_surface_material(textured(Pattern::Rows { period: 0.4 }, Anchor::Object))
        .unwrap();
    visual_entity(
        &mut w,
        Vec3::new(-10.0, -10.0, -0.5),
        Vec3::new(10.0, 10.0, 0.0),
        vec![solid(
            Shape::Box {
                half: Vec3::new(10.0, 10.0, 0.25),
            },
            ground,
            Vec3::new(0.0, 0.0, 0.25),
        )],
    );
    visual_entity(
        &mut w,
        Vec3::new(-1.0, -1.0, 0.0),
        Vec3::new(1.0, 1.0, 2.0),
        vec![solid(
            Shape::Ellipsoid {
                radii: Vec3::new(1.0, 1.0, 1.0),
            },
            wall,
            Vec3::new(0.0, 0.0, 1.0),
        )],
    );
    w.set_ambient(Ambient {
        color: Rgb::new(255, 255, 255),
        intensity: 0.6,
    })
    .unwrap();
    w
}

/// Cells of `b` that differ from `a` shifted by (`dc`, `dr`) cells: glyph
/// and object exact, colour within one 8-bit step. Returns (changed, total).
fn shifted_diff(a: &CharacterFrame, b: &CharacterFrame, dc: i32, dr: i32) -> (usize, usize) {
    let size = a.size();
    let (mut changed, mut total) = (0, 0);
    for row in 0..i32::from(size.height) {
        for col in 0..i32::from(size.width) {
            let (sc, sr) = (col + dc, row + dr);
            if sc < 0 || sr < 0 || sc >= i32::from(size.width) || sr >= i32::from(size.height) {
                continue;
            }
            let before = a.cell(sc as u16, sr as u16).unwrap();
            let after = b.cell(col as u16, row as u16).unwrap();
            if before.object.is_none() {
                continue;
            }
            total += 1;
            let near = |x: u8, y: u8| x.abs_diff(y) <= 1;
            let same = (before.glyph, before.object) == (after.glyph, after.object)
                && near(before.fg.r, after.fg.r)
                && near(before.fg.g, after.fg.g)
                && near(before.fg.b, after.fg.b);
            changed += usize::from(!same);
        }
    }
    (changed, total)
}

#[test]
fn one_row_pan_shifts_world_ground_texture_by_exactly_one_row() {
    // World-anchored ground whose top face sits exactly on a texture
    // lattice plane (z = 0), seen through 30 successive dy = +1 pans (the
    // R6 review's pan-y phase). Every pan must be an exact one-row shift.
    for pattern in [Pattern::Noise, Pattern::Strands] {
        let mut w = world();
        let mut m = textured(pattern, Anchor::World);
        m.ramp = b" .,'`\";:".to_vec();
        m.feature = 0.35;
        m.variation = 0.85;
        let ground = w.add_surface_material(m).unwrap();
        visual_entity(
            &mut w,
            Vec3::new(-20.0, -20.0, -0.5),
            Vec3::new(20.0, 20.0, 0.0),
            vec![solid(
                Shape::Box {
                    half: Vec3::new(20.0, 20.0, 0.25),
                },
                ground,
                Vec3::new(0.0, 0.0, 0.25),
            )],
        );
        w.set_ambient(Ambient {
            color: Rgb::new(255, 255, 255),
            intensity: 0.5,
        })
        .unwrap();
        let grid = GridSize::new(120, 48);
        let mut cam = Camera::new(camera_at(Vec3::new(3.0, 2.0, 0.0), 20.0)).unwrap();
        let mut prev = frame_of(&w, &cam, grid);
        let mut worst = 0;
        for _ in 0..30 {
            // dy = +1: the view moves down, the scene shifts one row up.
            cam.pan(0.0, 1.0);
            let next = frame_of(&w, &cam, grid);
            let (changed, total) = shifted_diff(&prev, &next, 0, 1);
            assert!(total > 4000, "{total}");
            worst = worst.max(changed);
            prev = next;
        }
        assert_eq!(
            worst, 0,
            "{pattern:?}: up to {worst} cells changed after a one-row pan"
        );
    }
}

#[test]
fn one_row_pan_keeps_thin_post_edges_steady() {
    // A lamp post with a cage of thin iron bars (radius 0.02) beside its
    // light, built like the R8 review case (lantern-lane west lamp, same
    // parts, light, camera and grid), seen through 30 successive dy = +1
    // pans. A bar's edge cell must keep its glyph: before the fix its
    // curved-side normal turned with 1e-6 ray rounding and flipped `!` <->
    // `|` (R8-7: 3 flips in 30 pans on this post).
    let mut w = world();
    let iron = w
        .add_surface_material(omni_core::ProcMaterial {
            ramp: b".:!|I".to_vec(),
            dark: Rgb::new(0x0a, 0x0c, 0x12),
            lit: Rgb::new(0x6a, 0x70, 0x80),
            bg: Rgb::new(0x0f, 0x10, 0x13),
            pattern: Pattern::Noise,
            feature: 0.2,
            variation: 0.3,
            seed: 31,
            anchor: Anchor::Object,
            emissive: 0.0,
        })
        .unwrap();
    let glass = w
        .add_surface_material(omni_core::ProcMaterial {
            emissive: 1.0,
            ..flat(b'0')
        })
        .unwrap();
    // Flat ground: this test is about the post; ground texture on one-row
    // pans has its own test above.
    let ground = w.add_surface_material(flat(b'.')).unwrap();
    visual_entity(
        &mut w,
        Vec3::new(-20.0, -20.0, -0.5),
        Vec3::new(20.0, 20.0, 0.0),
        vec![solid(
            Shape::Box {
                half: Vec3::new(20.0, 20.0, 0.25),
            },
            ground,
            Vec3::new(0.0, 0.0, 0.25),
        )],
    );
    let cyl = |radius, half_height| Shape::Cylinder {
        radius,
        half_height,
    };
    let post = vec![
        solid(cyl(0.18, 0.12), iron, Vec3::new(0.0, 0.0, 0.12)),
        solid(cyl(0.05, 1.2), iron, Vec3::new(0.0, 0.0, 1.4)),
        solid(cyl(0.09, 0.05), iron, Vec3::new(0.0, 0.0, 2.2)),
        solid(
            Shape::Box {
                half: Vec3::new(0.17, 0.17, 0.02),
            },
            iron,
            Vec3::new(0.0, 0.0, 2.27),
        ),
        solid(
            Shape::Box {
                half: Vec3::new(0.13, 0.13, 0.24),
            },
            glass,
            Vec3::new(0.0, 0.0, 2.52),
        ),
        solid(cyl(0.02, 0.25), iron, Vec3::new(-0.15, -0.15, 2.52)),
        solid(cyl(0.02, 0.25), iron, Vec3::new(0.15, -0.15, 2.52)),
        solid(cyl(0.02, 0.25), iron, Vec3::new(-0.15, 0.15, 2.52)),
        solid(
            Shape::Cone {
                radius: 0.24,
                half_height: 0.13,
            },
            iron,
            Vec3::new(0.0, 0.0, 2.9),
        ),
    ];
    visual_entity(
        &mut w,
        Vec3::new(2.22, 4.22, 0.0),
        Vec3::new(2.58, 4.58, 3.1),
        post,
    );
    w.add_light(PointLight {
        pos: Vec3::new(2.54, 4.26, 2.2),
        color: Rgb::new(0xff, 0xb0, 0x60),
        intensity: 1.4,
        radius: 5.0,
        shadows: true,
        enabled: true,
    })
    .unwrap();
    w.add_light(PointLight {
        pos: Vec3::new(-14.0, -6.0, 26.0),
        color: Rgb::new(0x8a, 0xa4, 0xff),
        intensity: 0.95,
        radius: 70.0,
        shadows: true,
        enabled: true,
    })
    .unwrap();
    w.set_ambient(Ambient {
        color: Rgb::new(0x4e, 0x66, 0xb4),
        intensity: 0.24,
    })
    .unwrap();
    let grid = GridSize::new(240, 96);
    for zoom in [17.5, 20.0, 23.0] {
        let mut cam = Camera::new(camera_at(Vec3::new(6.8, 7.5, 2.45), zoom)).unwrap();
        if zoom != 17.5 {
            // Other zooms: near the post, off its axis. (Exactly on it, the
            // pole's edges fall on the cell-boundary sample column, where
            // any point sample is decided by 1e-7 rounding: a coverage
            // edge case, not the shading flip this test is about.)
            cam = Camera::new(camera_at(Vec3::new(2.4137, 4.3871, 2.0), zoom)).unwrap();
        }
        let mut prev = frame_of(&w, &cam, grid);
        let mut worst = 0;
        for _ in 0..30 {
            cam.pan(0.0, 1.0);
            let next = frame_of(&w, &cam, grid);
            // Glyph and object exact. Colour is not compared here: a cell
            // right under a bulb whose rim samples graze a bar can move one
            // or two 8-bit steps in a saturated channel, with the same glyph.
            let size = prev.size();
            let changed = (0..size.height - 1)
                .flat_map(|r| (0..size.width).map(move |c| (c, r)))
                .filter(|&(c, r)| {
                    let a = prev.cell(c, r + 1).unwrap();
                    let b = next.cell(c, r).unwrap();
                    a.object.is_some() && (a.glyph, a.object) != (b.glyph, b.object)
                })
                .count();
            worst = worst.max(changed);
            prev = next;
        }
        assert_eq!(
            worst, 0,
            "zoom {zoom}: up to {worst} glyphs changed after a one-row pan"
        );
    }
}

#[test]
fn one_cell_pan_shifts_the_texture_by_exactly_one_cell() {
    for anchor in [Anchor::World, Anchor::Object] {
        let w = swim_world(anchor);
        let grid = GridSize::new(80, 40);
        let mut cam = Camera::new(camera_at(Vec3::new(0.0, 0.0, 0.5), 8.0)).unwrap();
        let a = frame_of(&w, &cam, grid);
        // dx = +1: the view moves right, the scene shifts one column left.
        cam.pan(1.0, 0.0);
        let b = frame_of(&w, &cam, grid);
        let (mut same, mut total) = (0, 0);
        for row in 0..grid.height {
            for col in 0..grid.width - 1 {
                let before = a.cell(col + 1, row).unwrap();
                let after = b.cell(col, row).unwrap();
                if before.object.is_none() {
                    continue;
                }
                total += 1;
                // Glyph and object must match exactly; colour within one
                // 8-bit step (the panned ray origin differs by ~1e-7, which
                // can round a channel the other way).
                let near = |a: u8, b: u8| a.abs_diff(b) <= 1;
                let fg_close = near(before.fg.r, after.fg.r)
                    && near(before.fg.g, after.fg.g)
                    && near(before.fg.b, after.fg.b);
                if (before.glyph, before.object) == (after.glyph, after.object) && fg_close {
                    same += 1;
                }
            }
        }
        assert!(total > 1500, "{total}");
        assert_eq!(
            same,
            total,
            "{anchor:?}: {} of {total} cells changed after a one-cell pan",
            total - same
        );
        // The vertical pan is one row.
        cam.pan(-1.0, 1.0);
        let c = frame_of(&w, &cam, grid);
        let moved = (0..grid.height - 1)
            .flat_map(|r| (0..grid.width).map(move |col| (col, r)))
            .filter(|&(col, r)| {
                let x = a.cell(col, r + 1).unwrap();
                x.object.is_some() && x.glyph != c.cell(col, r).unwrap().glyph
            })
            .count();
        assert!(
            moved * 200 <= total,
            "{anchor:?}: vertical pan changed {moved}"
        );
    }
}

#[test]
fn texture_varies_over_a_surface_and_stays_glued_to_moving_objects() {
    let w = swim_world(Anchor::World);
    let grid = GridSize::new(80, 40);
    let cam = Camera::new(camera_at(Vec3::new(0.0, 0.0, 0.5), 8.0)).unwrap();
    let f = frame_of(&w, &cam, grid);
    let glyphs: std::collections::BTreeSet<u8> = f
        .cells()
        .iter()
        .filter(|c| c.object == Some(ObjectId(0)))
        .map(|c| c.glyph)
        .collect();
    assert!(glyphs.len() >= 3, "evenly lit ground uses {glyphs:?}");
    // Object anchor: the same local spot shades the same after moving.
    let mut mat = textured(Pattern::Noise, Anchor::Object);
    mat.variation = 1.0;
    let hit = |pos: Vec3, local: Vec3| SurfaceHit {
        t: 0.0,
        pos,
        normal: Vec3::Z,
        object: ObjectId(1),
        part: Some(0),
        material: None,
        local,
    };
    let light = Vec3::splat(0.6);
    let l = Vec3::new(0.3, 0.7, 1.0);
    assert_eq!(
        mat.shade(&hit(Vec3::ZERO, l), light),
        mat.shade(&hit(Vec3::new(5.0, 3.0, 0.0), l), light)
    );
    // World anchor: depends on the world position instead.
    mat.anchor = Anchor::World;
    let samples: std::collections::BTreeSet<u8> = (0..40)
        .map(|i| {
            mat.shade(&hit(Vec3::new(i as f32 * 0.37, 0.0, 0.0), l), light)
                .0
        })
        .collect();
    assert!(samples.len() >= 3, "{samples:?}");
}

#[test]
fn shade_uses_the_ramp_and_brighter_light_means_denser_glyphs() {
    let mut mat = textured(Pattern::Rows { period: 0.5 }, Anchor::Object);
    mat.variation = 0.0;
    let h = SurfaceHit {
        t: 0.0,
        pos: Vec3::ZERO,
        normal: Vec3::NEG_Y,
        object: ObjectId(0),
        part: Some(0),
        material: None,
        local: Vec3::new(0.1, 0.0, 0.3),
    };
    let rank = |g: u8| mat.ramp.iter().position(|&r| r == g).expect("ramp glyph");
    let mut last = 0;
    // Up to 1 fills the ramp below the highlight shoulder; the top glyph
    // needs light near a lamp (here 3).
    for i in 0..=30 {
        let (g, fg, _) = mat.shade(&h, Vec3::splat(i as f32 / 10.0));
        assert!(rank(g) >= last);
        last = rank(g);
        if i == 0 {
            assert_eq!((g, fg), (mat.ramp[0], mat.dark));
        }
    }
    assert_eq!(last, mat.ramp.len() - 1);
    // Warm light tints the foreground; emissive surfaces glow in the dark.
    let (_, warm, _) = mat.shade(&h, Vec3::new(1.0, 0.6, 0.3));
    assert!(warm.r > warm.b);
    mat.emissive = 1.0;
    let (g, fg, _) = mat.shade(&h, Vec3::ZERO);
    assert_eq!((g, fg), (*mat.ramp.last().unwrap(), mat.lit));
    // Non-finite light never panics or leaves the ramp.
    mat.emissive = 0.0;
    for v in [f32::NAN, f32::INFINITY, -1.0] {
        let (g, _, _) = mat.shade(&h, Vec3::splat(v));
        assert!(mat.ramp.contains(&g));
    }
}

#[test]
fn lit_frames_are_deterministic_and_seed_dependent() {
    let cam = Camera::new(camera_at(Vec3::new(0.0, 0.0, 0.5), 6.0)).unwrap();
    let grid = GridSize::new(80, 40);
    let a = frame_of(&yard(true, true), &cam, grid);
    let b = frame_of(&yard(true, true), &cam, grid);
    assert_eq!(a, b);
    assert_eq!(a.to_text(), b.to_text());
    let mut mat = textured(Pattern::Noise, Anchor::World);
    let h = SurfaceHit {
        t: 0.0,
        pos: Vec3::ZERO,
        normal: Vec3::Z,
        object: ObjectId(0),
        part: Some(0),
        material: None,
        local: Vec3::ZERO,
    };
    let with_seed = |m: &omni_core::ProcMaterial| -> Vec<u8> {
        (0..64)
            .map(|i| {
                let p = Vec3::new(i as f32 * 0.29, (i / 8) as f32 * 0.31, 0.0);
                m.shade(&SurfaceHit { pos: p, ..h }, Vec3::splat(0.6)).0
            })
            .collect()
    };
    let first = with_seed(&mat);
    assert_eq!(first, with_seed(&mat));
    mat.seed = 43;
    assert_ne!(first, with_seed(&mat));
}
