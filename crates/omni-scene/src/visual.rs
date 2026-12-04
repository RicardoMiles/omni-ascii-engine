//! Schema v2 → core visual content: surfaces, assets (parts, carve roles,
//! walk joints by part name), entity visuals, lights and ambient.
//!
//! Owner: content worker (wt/vq-content). Frozen: `build_visuals` signature
//! and the rule that a scene without v2 content leaves the world untouched,
//! so v1 scenes and round-1 goldens stay byte-identical.
//!
//! Name resolution: surface and asset names are global across the scene's
//! libraries (in `uses` order) and the scene's inline lists (last). A name
//! defined twice anywhere is [`SceneError::DuplicateId`]. Surfaces and
//! assets are added to the world in that same order, so ids are stable for
//! a given file set.

use std::collections::BTreeMap;

use omni_core::{
    Ambient, Anchor, Joint, LightMount, Part, PartRole, Pattern, PointLight, ProcMaterial, Rgb,
    Shape, Spot, SurfaceMaterialId, Vec3, VisualAsset, VisualId, VisualInstance, WalkCycle, World,
};
use omni_core::{CoreError, ObjectId};

use crate::error::SceneError;
use crate::load::{check_name, parse_color};
use crate::schema::{
    AnchorSpec, AssetLibrary, AssetSpec, PartSpec, PatternSpec, RoleSpec, SceneDesc, ShapeSpec,
    SurfaceSpec,
};

/// Default texture feature size, world units.
const DEFAULT_FEATURE: f32 = 1.0;
/// Default texture variation.
const DEFAULT_VARIATION: f32 = 0.5;

/// Adds the v2 content of `scene` and `libraries` to `world` (already built
/// from the v1 part of the scene). Names resolve across the scene and all
/// libraries; a duplicate name is [`SceneError::DuplicateId`].
pub(crate) fn build_visuals(
    scene: &SceneDesc,
    libraries: &[AssetLibrary],
    world: &mut World,
) -> Result<(), SceneError> {
    let has_v2 = !scene.surfaces.is_empty()
        || !scene.assets.is_empty()
        || !scene.lights.is_empty()
        || scene.ambient.is_some()
        || scene.entities.iter().any(|e| e.visual.is_some())
        || libraries
            .iter()
            .any(|l| !l.surfaces.is_empty() || !l.assets.is_empty());
    if !has_v2 {
        return Ok(());
    }

    // Lookup only; never iterated, so map order cannot leak into the world.
    let mut surfaces: BTreeMap<&str, SurfaceMaterialId> = BTreeMap::new();
    let all_surfaces = libraries
        .iter()
        .flat_map(|l| &l.surfaces)
        .chain(&scene.surfaces);
    for (i, s) in all_surfaces.enumerate() {
        let material = proc_material(s)?;
        let id = world
            .add_surface_material(material)
            .map_err(|e| core_err(format!("surfaces[{i}] {:?}", s.id), e))?;
        if surfaces.insert(&s.id, id).is_some() {
            return Err(SceneError::DuplicateId(s.id.clone()));
        }
    }

    let mut assets: BTreeMap<&str, VisualId> = BTreeMap::new();
    let all_assets = libraries
        .iter()
        .flat_map(|l| &l.assets)
        .chain(&scene.assets);
    for (i, a) in all_assets.enumerate() {
        check_name(&a.id)?;
        let context = format!("assets[{i}] {:?}", a.id);
        let asset = visual_asset(a, &surfaces, &context)?;
        let id = world
            .add_visual(asset)
            .map_err(|e| core_err(context.clone(), e))?;
        if assets.insert(&a.id, id).is_some() {
            return Err(SceneError::DuplicateId(a.id.clone()));
        }
    }

    for (i, e) in scene.entities.iter().enumerate() {
        let Some(v) = &e.visual else { continue };
        let context = format!("entities[{i}] {:?} visual", e.id);
        let asset = *assets
            .get(v.asset.as_str())
            .ok_or_else(|| SceneError::UnknownRef {
                context: context.clone(),
                what: "asset",
                name: v.asset.clone(),
            })?;
        // Entity ids are array indices (load.rs adds them in order).
        let id = ObjectId(u32::try_from(i).unwrap_or(u32::MAX));
        world
            .attach_visual(
                id,
                VisualInstance {
                    asset,
                    offset: Vec3::from_array(v.offset),
                    yaw: v.yaw_deg.to_radians(),
                },
            )
            .map_err(|e| core_err(context, e))?;
    }

    for (i, l) in scene.lights.iter().enumerate() {
        let context = format!("lights[{i}]");
        if let Some(id) = &l.id {
            check_name(id)?;
        }
        let light = PointLight {
            pos: Vec3::from_array(l.pos),
            color: parse_color(&l.color)?,
            intensity: l.intensity,
            radius: l.radius,
            shadows: l.shadows.unwrap_or(true),
            enabled: l.enabled.unwrap_or(true),
        };
        let lid = world
            .add_light(light)
            .map_err(|e| core_err(context.clone(), e))?;
        if let Some(m) = &l.mount {
            let index = scene
                .entities
                .iter()
                .position(|e| e.id == m.entity)
                .ok_or_else(|| SceneError::UnknownRef {
                    context: context.clone(),
                    what: "entity",
                    name: m.entity.clone(),
                })?;
            let parent = ObjectId(u32::try_from(index).unwrap_or(u32::MAX));
            world
                .set_light_mount(
                    lid,
                    Some(LightMount {
                        parent,
                        offset: Vec3::from_array(m.offset),
                    }),
                )
                .map_err(|e| core_err(context.clone(), e))?;
        }
        if let Some(s) = &l.spot {
            world
                .set_light_spot(
                    lid,
                    Some(Spot {
                        dir: Vec3::from_array(s.dir),
                        inner: s.inner_deg.to_radians(),
                        outer: s.outer_deg.to_radians(),
                    }),
                )
                .map_err(|e| core_err(context, e))?;
        }
    }
    check_unique(scene.lights.iter().filter_map(|l| l.id.as_deref()))?;

    if let Some(a) = &scene.ambient {
        world
            .set_ambient(Ambient {
                color: parse_color(&a.color)?,
                intensity: a.intensity,
            })
            .map_err(|e| core_err("ambient", e))?;
    }
    Ok(())
}

/// Syntax checks on the scene's own v2 content (names, colours, glyph
/// ramps), so [`crate::load`] rejects them before any library is read.
/// References into libraries are checked by [`build_visuals`].
pub(crate) fn check_inline(scene: &SceneDesc) -> Result<(), SceneError> {
    for s in &scene.surfaces {
        proc_material(s)?;
    }
    check_unique(scene.surfaces.iter().map(|s| s.id.as_str()))?;
    for a in &scene.assets {
        check_name(&a.id)?;
        part_names(a)?;
    }
    check_unique(scene.assets.iter().map(|a| a.id.as_str()))?;
    for l in &scene.lights {
        if let Some(id) = &l.id {
            check_name(id)?;
        }
        parse_color(&l.color)?;
    }
    check_unique(scene.lights.iter().filter_map(|l| l.id.as_deref()))?;
    if let Some(a) = &scene.ambient {
        parse_color(&a.color)?;
    }
    for e in &scene.entities {
        if let Some(v) = &e.visual {
            check_name(&v.asset)?;
        }
    }
    Ok(())
}

fn check_unique<'a>(names: impl Iterator<Item = &'a str>) -> Result<(), SceneError> {
    let mut seen: BTreeMap<&str, ()> = BTreeMap::new();
    for n in names {
        if seen.insert(n, ()).is_some() {
            return Err(SceneError::DuplicateId(n.to_owned()));
        }
    }
    Ok(())
}

/// `SurfaceSpec` → `ProcMaterial` with documented defaults. Number ranges
/// are checked by the core when the material is added.
fn proc_material(s: &SurfaceSpec) -> Result<ProcMaterial, SceneError> {
    check_name(&s.id)?;
    let ramp = s.ramp.as_bytes();
    if ramp.is_empty()
        || ramp.len() > omni_core::MAX_RAMP
        || !ramp
            .iter()
            .all(|&g| omni_core::material::is_printable_ascii(g))
    {
        return Err(SceneError::BadGlyph(s.ramp.clone()));
    }
    Ok(ProcMaterial {
        ramp: ramp.to_vec(),
        dark: parse_color(&s.dark)?,
        lit: parse_color(&s.lit)?,
        bg: s.bg.as_deref().map_or(Ok(Rgb::new(0, 0, 0)), parse_color)?,
        pattern: match s.pattern.unwrap_or(PatternSpec::Noise) {
            PatternSpec::Noise => Pattern::Noise,
            PatternSpec::Rows { period } => Pattern::Rows { period },
            PatternSpec::Bricks { width, height } => Pattern::Bricks { width, height },
            PatternSpec::Strands => Pattern::Strands,
        },
        feature: s.feature.unwrap_or(DEFAULT_FEATURE),
        variation: s.variation.unwrap_or(DEFAULT_VARIATION),
        seed: s.seed.unwrap_or(0),
        anchor: match s.anchor.unwrap_or(AnchorSpec::Object) {
            AnchorSpec::Object => Anchor::Object,
            AnchorSpec::World => Anchor::World,
        },
        emissive: s.emissive.unwrap_or(0.0),
    })
}

/// Part names → indices; names are optional but unique in the asset.
fn part_names(a: &AssetSpec) -> Result<BTreeMap<&str, u16>, SceneError> {
    let mut names = BTreeMap::new();
    for (i, p) in a.parts.iter().enumerate() {
        if let Some(n) = &p.name {
            check_name(n)?;
            // Part counts past u16 are rejected by the core's MAX_PARTS.
            let idx = u16::try_from(i).unwrap_or(u16::MAX);
            if names.insert(n.as_str(), idx).is_some() {
                return Err(SceneError::DuplicateId(format!("{}.{n}", a.id)));
            }
        }
    }
    Ok(names)
}

fn visual_asset(
    a: &AssetSpec,
    surfaces: &BTreeMap<&str, SurfaceMaterialId>,
    context: &str,
) -> Result<VisualAsset, SceneError> {
    let names = part_names(a)?;
    let parts = a
        .parts
        .iter()
        .enumerate()
        .map(|(i, p)| part(p, surfaces, &format!("{context} parts[{i}]")))
        .collect::<Result<Vec<_>, _>>()?;
    let walk = match &a.walk {
        None => None,
        Some(w) => {
            let joints = w
                .joints
                .iter()
                .enumerate()
                .map(|(j, js)| {
                    let parts =
                        js.parts
                            .iter()
                            .map(|n| {
                                names.get(n.as_str()).copied().ok_or_else(|| {
                                    SceneError::UnknownRef {
                                        context: format!("{context} walk.joints[{j}]"),
                                        what: "part",
                                        name: n.clone(),
                                    }
                                })
                            })
                            .collect::<Result<Vec<_>, _>>()?;
                    Ok(Joint {
                        parts,
                        pivot: Vec3::from_array(js.pivot),
                        axis: Vec3::from_array(js.axis),
                        amplitude: js.amplitude_deg.to_radians(),
                        phase: js.phase,
                    })
                })
                .collect::<Result<Vec<_>, SceneError>>()?;
            Some(WalkCycle {
                joints,
                stride: w.stride,
                bob: w.bob,
            })
        }
    };
    VisualAsset::new(parts, walk).map_err(|e| core_err(context, e))
}

fn part(
    p: &PartSpec,
    surfaces: &BTreeMap<&str, SurfaceMaterialId>,
    context: &str,
) -> Result<Part, SceneError> {
    let material = *surfaces
        .get(p.surface.as_str())
        .ok_or_else(|| SceneError::UnknownRef {
            context: context.to_owned(),
            what: "surface",
            name: p.surface.clone(),
        })?;
    let v = Vec3::from_array;
    let shape = match p.shape {
        ShapeSpec::Box { half } => Shape::Box { half: v(half) },
        ShapeSpec::Wedge { half } => Shape::Wedge { half: v(half) },
        ShapeSpec::Ellipsoid { radii } => Shape::Ellipsoid { radii: v(radii) },
        ShapeSpec::Cylinder {
            radius,
            half_height,
        } => Shape::Cylinder {
            radius,
            half_height,
        },
        ShapeSpec::Cone {
            radius,
            half_height,
        } => Shape::Cone {
            radius,
            half_height,
        },
    };
    let [rx, ry, rz] = p.rotation_deg;
    if !(rx.is_finite() && ry.is_finite() && rz.is_finite()) {
        return Err(core_err(
            context,
            CoreError::NonFinite {
                field: "part.rotation_deg",
            },
        ));
    }
    let [w, x, y, z] = euler_xyz(rx.to_radians(), ry.to_radians(), rz.to_radians());
    // shortcut: omni-core does not re-export `glam::Quat` and this crate has
    // no glam dependency, so the quaternion is taken from a public identity
    // rotation and its components are written; use `Quat::from_euler` once
    // `Quat` is re-exported from `omni_core`.
    let mut rotation = omni_core::Pose::rest(1).rotations[0];
    (rotation.w, rotation.x, rotation.y, rotation.z) = (w, x, y, z);
    Ok(Part {
        shape,
        material,
        offset: v(p.offset),
        rotation,
        role: match p.role {
            RoleSpec::Solid => PartRole::Solid,
            RoleSpec::Carve => PartRole::Carve,
        },
    })
}

/// Components `(w, x, y, z)` of the unit quaternion for intrinsic XYZ Euler
/// angles in radians: rotate about X, then the new Y, then the new Z
/// (`Rx · Ry · Rz`, the same as glam `EulerRot::XYZ`).
fn euler_xyz(x: f32, y: f32, z: f32) -> [f32; 4] {
    let (sx, cx) = (x * 0.5).sin_cos();
    let (sy, cy) = (y * 0.5).sin_cos();
    let (sz, cz) = (z * 0.5).sin_cos();
    // qx·qy, then ·qz (Hamilton product).
    let (w1, x1, y1, z1) = (cx * cy, sx * cy, cx * sy, sx * sy);
    [
        w1 * cz - z1 * sz,
        x1 * cz + y1 * sz,
        y1 * cz - x1 * sz,
        z1 * cz + w1 * sz,
    ]
}

fn core_err(context: impl Into<String>, source: CoreError) -> SceneError {
    SceneError::Core {
        context: context.into(),
        source,
    }
}
