//! Face-based material selection and printable-ASCII output (A6).

mod render_support;

use omni_core::material::is_printable_ascii;
use omni_core::{
    Aabb, Camera, CameraDesc, CharacterFrame, CoreError, EntityDesc, EntityKind, FaceStyle,
    GridSize, Material, MaterialId, Motion, Rgb, Vec3,
};
use render_support::*;

/// Unit cube at the origin with glyphs T(op) X(side_x) Y(side_y) B(ottom).
fn cube() -> Vec<BoxSpec> {
    vec![(
        [0.0, 0.0, 0.0],
        [2.0, 2.0, 2.0],
        faces(b'T', b'X', b'Y', b'B', 1),
    )]
}

fn glyphs(frame: &CharacterFrame) -> String {
    frame
        .to_text()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect()
}

fn camera(yaw_deg: f32, pitch_deg: f32) -> Camera {
    Camera::new(CameraDesc {
        target: Vec3::new(1.0, 1.0, 1.0),
        yaw: yaw_deg.to_radians(),
        pitch: pitch_deg.to_radians(),
        ..CameraDesc::default()
    })
    .unwrap()
}

#[test]
fn default_oblique_view_shows_top_and_both_side_classes_never_bottom() {
    let frame = render_new(&world_of(&cube()), &default_camera(), GridSize::new(40, 30));
    let g = glyphs(&frame);
    for want in ['T', 'X', 'Y'] {
        assert!(g.contains(want), "missing {want}:\n{}", frame.to_text());
    }
    assert!(!g.contains('B'));
}

#[test]
fn face_follows_the_view_direction() {
    let world = world_of(&cube());
    let grid = GridSize::new(40, 30);
    // Straight down: only the top.
    let top = glyphs(&render_new(&world, &top_down_camera(), grid));
    assert!(!top.is_empty() && top.chars().all(|c| c == 'T'), "{top}");
    // Looking along +X at a low angle: top and the -X face (side_x) only.
    let along_x = glyphs(&render_new(&world, &camera(0.0, 25.0), grid));
    assert!(along_x.contains('X') && along_x.contains('T'));
    assert!(!along_x.contains('Y') && !along_x.contains('B'));
    // Looking along +Y: top and the -Y face (side_y) only.
    let along_y = glyphs(&render_new(&world, &camera(90.0, 25.0), grid));
    assert!(along_y.contains('Y') && along_y.contains('T'));
    assert!(!along_y.contains('X') && !along_y.contains('B'));
    // Looking toward -X -Y: the +X and +Y faces still use side_x / side_y.
    let back = glyphs(&render_new(&world, &camera(225.0, 35.0), grid));
    for want in ['T', 'X', 'Y'] {
        assert!(back.contains(want));
    }
}

#[test]
fn cells_store_the_face_colours_from_the_palette() {
    let mat = Material {
        top: FaceStyle {
            glyph: b'#',
            fg: 3,
            bg: 5,
        },
        side_x: FaceStyle {
            glyph: b'|',
            fg: 4,
            bg: 0,
        },
        side_y: FaceStyle {
            glyph: b'=',
            fg: 2,
            bg: 1,
        },
        bottom: FaceStyle {
            glyph: b'.',
            fg: 1,
            bg: 1,
        },
    };
    let world = world_of(&[([0.0, 0.0, 0.0], [2.0, 2.0, 2.0], mat)]);
    let frame = render_new(&world, &default_camera(), GridSize::new(40, 30));
    let p = palette();
    let colours = |i: u8| p.get(i).unwrap();
    let mut seen = [false; 3];
    for c in frame.cells().iter().filter(|c| c.object.is_some()) {
        let (i, fg, bg) = match c.glyph {
            b'#' => (0, 3, 5),
            b'|' => (1, 4, 0),
            b'=' => (2, 2, 1),
            g => panic!("unexpected glyph {g}"),
        };
        assert_eq!((c.fg, c.bg), (colours(fg), colours(bg)));
        seen[i] = true;
    }
    assert_eq!(seen, [true; 3]);
    // Empty cells keep the background colours.
    for c in frame.cells().iter().filter(|c| c.object.is_none()) {
        assert_eq!((c.glyph, c.fg, c.bg), (b' ', BLACK, BLACK));
    }
}

#[test]
fn printable_ascii_range_is_exactly_0x20_to_0x7e() {
    for g in 0u8..=255 {
        assert_eq!(is_printable_ascii(g), (0x20..=0x7E).contains(&g), "{g:#x}");
    }
}

#[test]
fn materials_with_bad_glyphs_or_palette_indices_are_rejected() {
    let mut world = empty_world();
    for g in [0x00, 0x09, 0x1F, 0x7F, 0x80, 0xFF] {
        let r = world.add_material(solid(g, 1));
        assert_eq!(r, Err(CoreError::InvalidGlyph(g)));
    }
    for g in [0x20, b'~', b'#'] {
        assert!(world.add_material(solid(g, 1)).is_ok());
    }
    let bad_fg = FaceStyle {
        glyph: b'#',
        fg: 6,
        bg: 0,
    };
    let r = world.add_material(Material {
        top: bad_fg,
        ..solid(b'#', 1)
    });
    assert_eq!(r, Err(CoreError::InvalidPaletteIndex(6)));
    // Shrinking the palette under existing materials is refused too.
    let tiny = omni_core::Palette::new(vec![Rgb::new(0, 0, 0)]).unwrap();
    assert!(world.set_palette(tiny).is_err());
    // An unknown material id cannot reach the renderer.
    let r = world.add_entity(EntityDesc {
        aabb: Aabb::new(Vec3::ZERO, Vec3::ONE).unwrap(),
        material: MaterialId(200),
        motion: Motion::Static,
        kind: EntityKind::Decor,
        label: None,
    });
    assert_eq!(r, Err(CoreError::UnknownMaterial(MaterialId(200))));
}

#[test]
fn rendered_frames_contain_only_printable_ascii() {
    // Every printable glyph as some face of some box.
    let boxes: Vec<BoxSpec> = (0x20u8..=0x7E)
        .map(|g| {
            let x = f32::from(g - 0x20) % 10.0 * 2.5 - 12.0;
            let y = f32::from((g - 0x20) / 10) * 2.5 - 12.0;
            let next = if g == 0x7E { 0x20 } else { g + 1 };
            (
                [x, y, 0.0],
                [x + 2.0, y + 2.0, 1.0 + f32::from(g % 3)],
                faces(g, next, g, g, 1),
            )
        })
        .collect();
    let world = world_of(&boxes);
    for cam in [default_camera(), top_down_camera(), camera(200.0, 50.0)] {
        let frame = render_new(&world, &cam, GridSize::DEFAULT);
        assert!(frame.cells().iter().all(|c| is_printable_ascii(c.glyph)));
        let text = frame.to_text();
        assert!(text.bytes().all(|b| b == b'\n' || is_printable_ascii(b)));
    }
}
