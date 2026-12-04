//! Shared fixtures for the `visual_*` integration tests (core-visual worker).
#![allow(dead_code)]

use glam::Quat;
use omni_core::{
    Aabb, Anchor, CameraDesc, EntityDesc, EntityKind, FaceStyle, Limits, Material, MaterialId,
    Motion, ObjectId, Part, PartRole, Pattern, ProcMaterial, Rgb, Shape, SurfaceMaterialId, Vec3,
    VisualAsset, VisualInstance, World,
};

/// Flat-colour material with a distinct glyph so tests can tell parts apart.
pub fn flat(glyph: u8) -> ProcMaterial {
    ProcMaterial {
        ramp: vec![glyph],
        dark: Rgb::new(10, 10, 10),
        lit: Rgb::new(200, 200, 200),
        bg: Rgb::new(0, 0, 0),
        pattern: Pattern::Noise,
        feature: 1.0,
        variation: 0.0,
        seed: 1,
        anchor: Anchor::Object,
        emissive: 0.0,
    }
}

/// Textured material (ramp, pattern, variation) for shading tests.
pub fn textured(pattern: Pattern, anchor: Anchor) -> ProcMaterial {
    ProcMaterial {
        ramp: b" .:-=+*#%@".to_vec(),
        dark: Rgb::new(20, 24, 40),
        lit: Rgb::new(220, 210, 190),
        bg: Rgb::new(0, 0, 0),
        pattern,
        feature: 0.5,
        variation: 0.6,
        seed: 42,
        anchor,
        emissive: 0.0,
    }
}

pub fn solid(shape: Shape, material: SurfaceMaterialId, offset: Vec3) -> Part {
    Part {
        shape,
        material,
        offset,
        rotation: Quat::IDENTITY,
        role: PartRole::Solid,
    }
}

pub fn carve(shape: Shape, material: SurfaceMaterialId, offset: Vec3) -> Part {
    Part {
        role: PartRole::Carve,
        ..solid(shape, material, offset)
    }
}

/// Empty world spanning ±50 with one v1 face material (`MaterialId(0)`,
/// glyph `#`).
pub fn world() -> World {
    let bounds = Aabb::new(Vec3::splat(-50.0), Vec3::splat(50.0)).unwrap();
    let mut w = World::new(bounds, Limits::default()).unwrap();
    let fs = FaceStyle {
        glyph: b'#',
        fg: 1,
        bg: 0,
    };
    w.add_material(Material {
        top: fs,
        side_x: fs,
        side_y: fs,
        bottom: fs,
    })
    .unwrap();
    w
}

/// Adds a static solid entity with collision box `min..max`.
pub fn entity(w: &mut World, min: Vec3, max: Vec3) -> ObjectId {
    w.add_entity(EntityDesc {
        aabb: Aabb::new(min, max).unwrap(),
        material: MaterialId(0),
        motion: Motion::Static,
        kind: EntityKind::Solid,
        label: None,
    })
    .unwrap()
}

/// Adds an entity with collision box `min..max` drawn as `parts`.
pub fn visual_entity(w: &mut World, min: Vec3, max: Vec3, parts: Vec<Part>) -> ObjectId {
    let id = entity(w, min, max);
    let asset = w
        .add_visual(VisualAsset::new(parts, None).unwrap())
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
    id
}

/// Default oblique camera looking at `target`.
pub fn camera_at(target: Vec3, zoom: f32) -> CameraDesc {
    CameraDesc {
        target,
        zoom,
        ..CameraDesc::default()
    }
}
