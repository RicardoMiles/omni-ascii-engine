//! Parsing and world construction.
//!
//! Owner: W3 scene. Frozen in P0: the `pub` function and method signatures.
//! Bodies are implemented by W3 (design.md §9). Validation split: this crate
//! checks schema, names, references and string syntax; omni-core checks
//! numbers, bounds and limits.

use std::collections::BTreeMap;
use std::path::Path;

use omni_core::material::is_printable_ascii;
use omni_core::{
    Aabb, Camera, CameraDesc, CoreError, EntityDesc, EntityKind, FaceStyle, GridSize, Limits,
    Material, MaterialId, Motion, Palette, Rgb, Vec3, World,
};

use crate::error::SceneError;
use crate::schema::{
    AssetLibrary, EntitySpec, FaceStyleDesc, KindSpec, MotionSpec, SceneDesc, ASSETS_SCHEMA_NAME,
    ASSETS_SCHEMA_VERSION, MAX_SCENE_BYTES, MIN_SCHEMA_VERSION, SCHEMA_NAME, SCHEMA_VERSION,
};

/// Longest scene, material or entity name in bytes.
const MAX_NAME_BYTES: usize = 64;
/// Default character grid when the scene gives none.
const DEFAULT_FRAME: GridSize = GridSize::DEFAULT;

/// Parses scene text (≤ `MAX_SCENE_BYTES`) and checks schema and version.
///
/// It also checks everything this crate owns (names, duplicate ids,
/// material references, colour and glyph syntax), so a scene that loads
/// fails [`build_world`] only on values the core rejects.
///
/// # Errors
/// [`SceneError::TooLarge`], [`SceneError::Json`], [`SceneError::Schema`],
/// [`SceneError::Version`], and the name/reference/syntax errors of
/// [`build_world`].
pub fn load(text: &str) -> Result<SceneDesc, SceneError> {
    if text.len() > MAX_SCENE_BYTES {
        return Err(SceneError::TooLarge {
            len: text.len(),
            limit: MAX_SCENE_BYTES,
        });
    }
    let scene: SceneDesc =
        serde_json::from_str(text).map_err(|e| SceneError::Json(e.to_string()))?;
    resolve(&scene)?;
    Ok(scene)
}

/// Builds a validated core [`World`]: palette, materials and entities in
/// array order, names resolved to ids.
///
/// The start camera and the background style are validated too, so a world
/// that builds can be shown with [`SceneDesc::camera_desc`] and
/// [`SceneDesc::background`].
///
/// # Errors
/// Name/reference errors from this crate, [`SceneError::Core`] for values
/// the core rejects.
pub fn build_world(scene: &SceneDesc) -> Result<World, SceneError> {
    build_world_with_assets(scene, &[])
}

/// [`build_world`] plus v2 content: surfaces and assets from `libraries`
/// and the scene itself, entity visuals, lights and ambient. A v1 scene
/// (or a v2 scene without visual content) builds exactly as [`build_world`]
/// did in round 1.
///
/// # Errors
/// As [`build_world`], plus [`SceneError::UnknownRef`] and
/// [`SceneError::DuplicateId`] for v2 names.
pub fn build_world_with_assets(
    scene: &SceneDesc,
    libraries: &[AssetLibrary],
) -> Result<World, SceneError> {
    let mut world = build_v1_world(scene)?;
    crate::visual::build_visuals(scene, libraries, &mut world)?;
    Ok(world)
}

/// Parses an asset library file and checks its schema and version.
///
/// # Errors
/// [`SceneError::TooLarge`], [`SceneError::Json`], [`SceneError::Schema`],
/// [`SceneError::Version`].
pub fn load_assets(text: &str) -> Result<AssetLibrary, SceneError> {
    if text.len() > MAX_SCENE_BYTES {
        return Err(SceneError::TooLarge {
            len: text.len(),
            limit: MAX_SCENE_BYTES,
        });
    }
    let lib: AssetLibrary =
        serde_json::from_str(text).map_err(|e| SceneError::Json(e.to_string()))?;
    if lib.schema != ASSETS_SCHEMA_NAME {
        return Err(SceneError::Schema(lib.schema));
    }
    if lib.version != ASSETS_SCHEMA_VERSION {
        return Err(SceneError::Version(lib.version));
    }
    Ok(lib)
}

/// A scene read from disk with its asset libraries, ready to simulate.
#[derive(Debug, Clone)]
pub struct LoadedScene {
    /// Parsed scene.
    pub desc: SceneDesc,
    /// Built world.
    pub world: World,
}

/// Reads a scene file, its `uses` libraries (relative to the scene's
/// directory) and builds the world. The one loading entry point for front
/// ends (desktop, CLI, FFI).
///
/// # Errors
/// [`SceneError::Io`] and every [`load`] / [`load_assets`] /
/// [`build_world_with_assets`] error.
pub fn load_path(path: &Path) -> Result<LoadedScene, SceneError> {
    let desc = load(&read_text(path)?)?;
    let dir = path.parent().unwrap_or(Path::new("."));
    let libraries = desc
        .uses
        .iter()
        .map(|rel| {
            // Libraries resolve against the scene file's directory, never
            // the process cwd, so a copied assets/ tree (e.g. a macOS .app
            // bundle) keeps working.
            if Path::new(rel).is_absolute() {
                return Err(SceneError::Io {
                    path: rel.clone(),
                    message: "`uses` paths must be relative to the scene file".into(),
                });
            }
            let p = dir.join(rel);
            load_assets(&read_text(&p)?).map_err(|e| match e {
                SceneError::Json(m) => SceneError::Json(format!("{}: {m}", p.display())),
                other => other,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let world = build_world_with_assets(&desc, &libraries)?;
    Ok(LoadedScene { desc, world })
}

/// Reads at most `MAX_SCENE_BYTES` of UTF-8 text.
fn read_text(path: &Path) -> Result<String, SceneError> {
    let io = |e: std::io::Error| SceneError::Io {
        path: path.display().to_string(),
        message: e.to_string(),
    };
    let len = std::fs::metadata(path).map_err(io)?.len();
    if len > MAX_SCENE_BYTES as u64 {
        return Err(SceneError::TooLarge {
            len: usize::try_from(len).unwrap_or(usize::MAX),
            limit: MAX_SCENE_BYTES,
        });
    }
    std::fs::read_to_string(path).map_err(io)
}

/// Round-1 world construction: palette, face materials, box entities.
fn build_v1_world(scene: &SceneDesc) -> Result<World, SceneError> {
    let resolved = resolve(scene)?;

    let bounds = Aabb::new(vec3(scene.world.min), vec3(scene.world.max))
        .map_err(|e| core_err("world", e))?;
    let mut world = World::new(bounds, Limits::HARD).map_err(|e| core_err("world", e))?;
    let palette = Palette::new(resolved.palette).map_err(|e| core_err("palette", e))?;
    world
        .set_palette(palette)
        .map_err(|e| core_err("palette", e))?;

    for (i, (material, desc)) in resolved
        .materials
        .into_iter()
        .zip(&scene.materials)
        .enumerate()
    {
        world
            .add_material(material)
            .map_err(|e| core_err(format!("materials[{i}] {:?}", desc.id), e))?;
    }

    for (i, (spec, material)) in scene
        .entities
        .iter()
        .zip(resolved.entity_materials)
        .enumerate()
    {
        let context = || format!("entities[{i}] {:?}", spec.id);
        let aabb = Aabb::new(vec3(spec.min), vec3(spec.max)).map_err(|e| core_err(context(), e))?;
        world
            .add_entity(EntityDesc {
                aabb,
                material,
                motion: motion(spec),
                kind: match spec.kind {
                    KindSpec::Solid => EntityKind::Solid,
                    KindSpec::Decor => EntityKind::Decor,
                },
                label: Some(spec.id.clone()),
            })
            .map_err(|e| core_err(context(), e))?;
    }

    scene
        .background()?
        .validate(world.palette())
        .map_err(|e| core_err("frame.background", e))?;
    Camera::new(scene.camera_desc()).map_err(|e| core_err("camera", e))?;
    let size = scene.frame_size();
    // shortcut: mirrors CharacterFrame::new's 1..=MAX_GRID_DIM rule without
    // allocating a frame; drop it if the core gains a size-only check.
    let dim_ok = |d: u16| (1..=omni_core::frame::MAX_GRID_DIM).contains(&d);
    if !(dim_ok(size.width) && dim_ok(size.height)) {
        return Err(core_err(
            "frame",
            CoreError::InvalidGridSize {
                width: size.width.into(),
                height: size.height.into(),
            },
        ));
    }

    Ok(world)
}

impl SceneDesc {
    /// Start camera: scene values over core defaults (degrees → radians).
    /// A missing `target` is the centre of the world bounds.
    /// The result is validated by `Camera::new`.
    pub fn camera_desc(&self) -> CameraDesc {
        let d = CameraDesc::default();
        let c = &self.camera;
        let centre = (vec3(self.world.min) + vec3(self.world.max)) * 0.5;
        CameraDesc {
            target: c.target.map_or(centre, vec3),
            yaw: c.yaw_deg.map_or(d.yaw, f32::to_radians),
            pitch: c.pitch_deg.map_or(d.pitch, f32::to_radians),
            zoom: c.zoom.unwrap_or(d.zoom),
            char_aspect: c.char_aspect.unwrap_or(d.char_aspect),
        }
    }

    /// Character grid size (default 160×90). Validated by `CharacterFrame::new`.
    pub fn frame_size(&self) -> GridSize {
        GridSize::new(
            self.frame.width.unwrap_or(DEFAULT_FRAME.width),
            self.frame.height.unwrap_or(DEFAULT_FRAME.height),
        )
    }

    /// Empty-cell style (default `" "`, fg 0, bg 0).
    ///
    /// # Errors
    /// [`SceneError::BadGlyph`].
    pub fn background(&self) -> Result<FaceStyle, SceneError> {
        match &self.frame.background {
            Some(desc) => face_style(desc),
            None => Ok(FaceStyle {
                glyph: b' ',
                fg: 0,
                bg: 0,
            }),
        }
    }
}

/// What this crate derives from a scene before the core sees it.
struct Resolved {
    palette: Vec<Rgb>,
    materials: Vec<Material>,
    entity_materials: Vec<MaterialId>,
}

/// Checks schema, version, names, ids, references, colours and glyphs.
fn resolve(scene: &SceneDesc) -> Result<Resolved, SceneError> {
    if scene.schema != SCHEMA_NAME {
        return Err(SceneError::Schema(scene.schema.clone()));
    }
    if !(MIN_SCHEMA_VERSION..=SCHEMA_VERSION).contains(&scene.version) {
        return Err(SceneError::Version(scene.version));
    }
    if scene.version < 2 {
        let v2_fields = [
            ("uses", !scene.uses.is_empty()),
            ("surfaces", !scene.surfaces.is_empty()),
            ("assets", !scene.assets.is_empty()),
            ("lights", !scene.lights.is_empty()),
            ("ambient", scene.ambient.is_some()),
            (
                "entities[].visual",
                scene.entities.iter().any(|e| e.visual.is_some()),
            ),
        ];
        if let Some((field, _)) = v2_fields.iter().find(|(_, used)| *used) {
            return Err(SceneError::NeedsV2(field));
        }
    }
    if scene.version < 3 {
        let v3_fields = [
            (
                "entities[].motion driven",
                scene
                    .entities
                    .iter()
                    .any(|e| matches!(e.motion, Some(MotionSpec::Driven { .. }))),
            ),
            (
                "lights[].mount",
                scene.lights.iter().any(|l| l.mount.is_some()),
            ),
            (
                "lights[].spot",
                scene.lights.iter().any(|l| l.spot.is_some()),
            ),
        ];
        if let Some((field, _)) = v3_fields.iter().find(|(_, used)| *used) {
            return Err(SceneError::NeedsV3(field));
        }
    }
    check_name(&scene.name)?;

    let palette = scene
        .palette
        .iter()
        .map(|s| parse_color(s))
        .collect::<Result<Vec<_>, _>>()?;

    // Lookup only; never iterated, so map order cannot leak into the world.
    let mut material_ids: BTreeMap<&str, MaterialId> = BTreeMap::new();
    let mut materials = Vec::with_capacity(scene.materials.len());
    for (i, m) in scene.materials.iter().enumerate() {
        check_name(&m.id)?;
        // Ids past u16 are rejected by the core's material limit; saturate here.
        let id = MaterialId(u16::try_from(i).unwrap_or(u16::MAX));
        if material_ids.insert(&m.id, id).is_some() {
            return Err(SceneError::DuplicateId(m.id.clone()));
        }
        let top = face_style(&m.top)?;
        materials.push(Material {
            top,
            side_x: face_style(&m.side_x)?,
            side_y: face_style(&m.side_y)?,
            bottom: m.bottom.as_ref().map_or(Ok(top), face_style)?,
        });
    }

    let mut entity_names: BTreeMap<&str, ()> = BTreeMap::new();
    let mut entity_materials = Vec::with_capacity(scene.entities.len());
    for e in &scene.entities {
        check_name(&e.id)?;
        if entity_names.insert(&e.id, ()).is_some() {
            return Err(SceneError::DuplicateId(e.id.clone()));
        }
        let id = material_ids
            .get(e.material.as_str())
            .copied()
            .ok_or_else(|| SceneError::UnknownMaterial {
                entity: e.id.clone(),
                material: e.material.clone(),
            })?;
        entity_materials.push(id);
    }

    if let Some(bg) = &scene.frame.background {
        face_style(bg)?;
    }
    crate::visual::check_inline(scene)?;

    Ok(Resolved {
        palette,
        materials,
        entity_materials,
    })
}

/// Names are 1..=64 bytes with no control characters.
pub(crate) fn check_name(name: &str) -> Result<(), SceneError> {
    if name.is_empty() || name.len() > MAX_NAME_BYTES || name.chars().any(char::is_control) {
        return Err(SceneError::BadName(name.to_owned()));
    }
    Ok(())
}

/// `#rrggbb`, hex digits in either case.
pub(crate) fn parse_color(s: &str) -> Result<Rgb, SceneError> {
    let bad = || SceneError::BadColor(s.to_owned());
    let hex = s.strip_prefix('#').ok_or_else(bad)?;
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(bad());
    }
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| bad());
    Ok(Rgb::new(byte(0)?, byte(2)?, byte(4)?))
}

/// Exactly one printable ASCII character. Palette indices are checked by
/// the core against the world palette.
fn face_style(desc: &FaceStyleDesc) -> Result<FaceStyle, SceneError> {
    match desc.glyph.as_bytes() {
        [g] if is_printable_ascii(*g) => Ok(FaceStyle {
            glyph: *g,
            fg: desc.fg,
            bg: desc.bg,
        }),
        _ => Err(SceneError::BadGlyph(desc.glyph.clone())),
    }
}

fn motion(spec: &EntitySpec) -> Motion {
    match &spec.motion {
        None => Motion::Static,
        Some(MotionSpec::Linear { velocity }) => Motion::Linear {
            velocity: vec3(*velocity),
        },
        Some(MotionSpec::Waypoints {
            points,
            speed,
            looped,
        }) => Motion::Waypoints {
            points: points.iter().copied().map(vec3).collect(),
            speed: *speed,
            looped: *looped,
        },
        Some(MotionSpec::Controlled { speed }) => Motion::Controlled { speed: *speed },
        Some(MotionSpec::Driven {
            speed,
            turn_rate_deg,
        }) => Motion::Driven {
            speed: *speed,
            turn_rate: turn_rate_deg.to_radians(),
        },
    }
}

fn vec3(v: [f32; 3]) -> Vec3 {
    Vec3::from_array(v)
}

fn core_err(context: impl Into<String>, source: CoreError) -> SceneError {
    SceneError::Core {
        context: context.into(),
        source,
    }
}
