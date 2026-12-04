//! Scene format v1 data types (design.md §9).
//!
//! Owner: W3 scene. Frozen in P0: the public structs, their fields and the
//! JSON field names. W3 may add private helpers, serde attributes that keep
//! the documented JSON shape, and tests.

use serde::Deserialize;

/// Required value of the top-level `schema` field.
pub const SCHEMA_NAME: &str = "omni-scene";
/// Newest scene format version this crate reads (v2: visual assets,
/// surface materials, lights). Versions `MIN_SCHEMA_VERSION..=SCHEMA_VERSION`
/// load; a v1 file must not use v2 fields and renders exactly as round 1.
/// v3 (ADR 0007) adds `motion.type = "driven"`, `lights[].mount` and
/// `lights[].spot`; a v1 or v2 file must not use them and builds as before.
pub const SCHEMA_VERSION: u32 = 3;
/// Oldest scene format version this crate reads.
pub const MIN_SCHEMA_VERSION: u32 = 1;
/// Required value of an asset library's `schema` field.
pub const ASSETS_SCHEMA_NAME: &str = "omni-assets";
/// Asset library format version this crate reads.
pub const ASSETS_SCHEMA_VERSION: u32 = 1;
/// Largest accepted scene text, checked before parsing.
pub const MAX_SCENE_BYTES: usize = 8 * 1024 * 1024;

/// A whole scene file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SceneDesc {
    /// Must be [`SCHEMA_NAME`].
    pub schema: String,
    /// Must be [`SCHEMA_VERSION`].
    pub version: u32,
    /// Display name; the core never branches on it.
    pub name: String,
    /// Simulation RNG seed.
    #[serde(default)]
    pub seed: u64,
    /// World bounds.
    pub world: WorldBoundsDesc,
    /// `"#rrggbb"` colours, 1..=256.
    pub palette: Vec<String>,
    /// Materials; `MaterialId` = array index.
    pub materials: Vec<MaterialDesc>,
    /// Start camera; missing fields use the core defaults.
    #[serde(default)]
    pub camera: CameraSpec,
    /// Character grid and background.
    #[serde(default)]
    pub frame: FrameSpec,
    /// Entities; `ObjectId` = array index.
    pub entities: Vec<EntitySpec>,
    /// v2: asset library files (paths relative to the scene file) whose
    /// surfaces and assets this scene may reference. Resolved by
    /// [`crate::load_path`]; ignored by [`crate::load`].
    #[serde(default)]
    pub uses: Vec<String>,
    /// v2: inline procedural surface materials.
    #[serde(default)]
    pub surfaces: Vec<SurfaceSpec>,
    /// v2: inline visual assets.
    #[serde(default)]
    pub assets: Vec<AssetSpec>,
    /// v2: point lights, at most `omni_core::MAX_LIGHTS`.
    #[serde(default)]
    pub lights: Vec<LightSpec>,
    /// v2: ambient light (default neutral white 1.0).
    #[serde(default)]
    pub ambient: Option<AmbientSpec>,
}

/// An asset library file (`assets/models/*.json`): reusable surfaces and
/// assets with no layout. Names are global across a scene and its libraries.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssetLibrary {
    /// Must be [`ASSETS_SCHEMA_NAME`].
    pub schema: String,
    /// Must be [`ASSETS_SCHEMA_VERSION`].
    pub version: u32,
    /// Procedural surface materials.
    #[serde(default)]
    pub surfaces: Vec<SurfaceSpec>,
    /// Visual assets.
    #[serde(default)]
    pub assets: Vec<AssetSpec>,
}

/// `surfaces[]`: one procedural material (`omni_core::ProcMaterial`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurfaceSpec {
    /// Unique name.
    pub id: String,
    /// Glyph ramp dark → bright, 1..=16 printable ASCII characters.
    pub ramp: String,
    /// `#rrggbb` shadow colour.
    pub dark: String,
    /// `#rrggbb` lit colour.
    pub lit: String,
    /// `#rrggbb` cell background (default `#000000`).
    #[serde(default)]
    pub bg: Option<String>,
    /// Texture structure (default noise).
    #[serde(default)]
    pub pattern: Option<PatternSpec>,
    /// Feature size in world units (default 1.0).
    #[serde(default)]
    pub feature: Option<f32>,
    /// Variation 0..=1 (default 0.5).
    #[serde(default)]
    pub variation: Option<f32>,
    /// Texture seed (default 0).
    #[serde(default)]
    pub seed: Option<u64>,
    /// Texture anchor (default object).
    #[serde(default)]
    pub anchor: Option<AnchorSpec>,
    /// Self-illumination 0..=1 (default 0); e.g. warm window glass.
    #[serde(default)]
    pub emissive: Option<f32>,
}

/// `surfaces[].pattern`, tagged by `type`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum PatternSpec {
    /// Value noise.
    Noise,
    /// Horizontal courses.
    Rows {
        /// Course height.
        period: f32,
    },
    /// Offset bricks.
    Bricks {
        /// Brick width.
        width: f32,
        /// Brick height.
        height: f32,
    },
    /// Direction-following strokes.
    Strands,
}

/// `surfaces[].anchor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AnchorSpec {
    /// Asset-local coordinates.
    Object,
    /// World coordinates.
    World,
}

/// `assets[]`: a reusable visual asset, optionally rigged.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssetSpec {
    /// Unique name.
    pub id: String,
    /// Parts, 1..=64.
    pub parts: Vec<PartSpec>,
    /// Walk cycle; present = rigged character.
    #[serde(default)]
    pub walk: Option<WalkSpec>,
}

/// `assets[].parts[]`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartSpec {
    /// Optional name, unique in the asset; joints refer to parts by it
    /// (`"hat_brim"`, `"arm_l"`, `"lantern"`).
    #[serde(default)]
    pub name: Option<String>,
    /// Geometry.
    pub shape: ShapeSpec,
    /// Surface name.
    pub surface: String,
    /// Part origin in asset-local units (default origin).
    #[serde(default)]
    pub offset: [f32; 3],
    /// Rotation as XYZ Euler degrees (default none).
    #[serde(default)]
    pub rotation_deg: [f32; 3],
    /// `"solid"` (default) or `"carve"` (arch openings, recesses, notches).
    #[serde(default)]
    pub role: RoleSpec,
}

/// `parts[].shape`, tagged by `type`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum ShapeSpec {
    /// Box of half extents.
    Box {
        /// Half extents.
        half: [f32; 3],
    },
    /// Gable prism, ridge along local X.
    Wedge {
        /// Half extents.
        half: [f32; 3],
    },
    /// Ellipsoid.
    Ellipsoid {
        /// Semi-axes.
        radii: [f32; 3],
    },
    /// Z-axis cylinder.
    Cylinder {
        /// Radius.
        radius: f32,
        /// Half height.
        half_height: f32,
    },
    /// Z-axis cone, apex up.
    Cone {
        /// Base radius.
        radius: f32,
        /// Half height.
        half_height: f32,
    },
}

/// `parts[].role`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RoleSpec {
    /// Adds volume.
    #[default]
    Solid,
    /// Removes volume.
    Carve,
}

/// `assets[].walk`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WalkSpec {
    /// World units per cycle.
    pub stride: f32,
    /// Body bob (default 0).
    #[serde(default)]
    pub bob: f32,
    /// Joints, 0..=16.
    pub joints: Vec<JointSpec>,
}

/// `walk.joints[]`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JointSpec {
    /// Names of the parts this joint moves (limb plus held prop).
    pub parts: Vec<String>,
    /// Pivot, asset-local.
    pub pivot: [f32; 3],
    /// Rotation axis, asset-local.
    pub axis: [f32; 3],
    /// Peak swing in degrees.
    pub amplitude_deg: f32,
    /// Phase in cycles 0..1 (default 0).
    #[serde(default)]
    pub phase: f32,
}

/// `lights[]`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LightSpec {
    /// Optional name (FFI/tools address lights by index).
    #[serde(default)]
    pub id: Option<String>,
    /// World position.
    pub pos: [f32; 3],
    /// `#rrggbb`.
    pub color: String,
    /// Peak intensity 0..=16.
    pub intensity: f32,
    /// Falloff radius.
    pub radius: f32,
    /// Cast shadows (default true).
    #[serde(default)]
    pub shadows: Option<bool>,
    /// Switched on (default true).
    #[serde(default)]
    pub enabled: Option<bool>,
    /// v3: moves with an entity; `pos` is then ignored.
    #[serde(default)]
    pub mount: Option<LightMountSpec>,
    /// v3: spot cone.
    #[serde(default)]
    pub spot: Option<SpotSpec>,
}

/// `lights[].mount` (v3).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LightMountSpec {
    /// Entity name (`entities[].id`).
    pub entity: String,
    /// Position in the entity's frame (+X forward, +Z up) from the bottom
    /// centre of its box.
    pub offset: [f32; 3],
}

/// `lights[].spot` (v3).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpotSpec {
    /// Beam axis (entity frame when mounted, world otherwise).
    pub dir: [f32; 3],
    /// Full-intensity half-angle, degrees.
    pub inner_deg: f32,
    /// Zero-intensity half-angle, degrees, `inner_deg..=90`.
    pub outer_deg: f32,
}

/// `ambient`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AmbientSpec {
    /// `#rrggbb`.
    pub color: String,
    /// Intensity 0..=16.
    pub intensity: f32,
}

/// `entities[].visual` (v2).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VisualSpec {
    /// Asset name.
    pub asset: String,
    /// Offset from the box's bottom centre (default none).
    #[serde(default)]
    pub offset: [f32; 3],
    /// Facing in degrees about +Z (default 0).
    #[serde(default)]
    pub yaw_deg: f32,
}

/// `world` object.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldBoundsDesc {
    /// Minimum corner.
    pub min: [f32; 3],
    /// Maximum corner.
    pub max: [f32; 3],
}

/// One face style: `{ "glyph": "#", "fg": 3, "bg": 0 }`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FaceStyleDesc {
    /// Exactly one printable ASCII character.
    pub glyph: String,
    /// Foreground palette index.
    pub fg: u8,
    /// Background palette index.
    pub bg: u8,
}

/// One material.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialDesc {
    /// Unique name referenced by entities.
    pub id: String,
    /// +Z face.
    pub top: FaceStyleDesc,
    /// ±X faces.
    pub side_x: FaceStyleDesc,
    /// ±Y faces.
    pub side_y: FaceStyleDesc,
    /// −Z face; defaults to `top`.
    #[serde(default)]
    pub bottom: Option<FaceStyleDesc>,
}

/// `camera` object; every field optional.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CameraSpec {
    /// Grid-centre world point.
    pub target: Option<[f32; 3]>,
    /// Yaw in degrees.
    pub yaw_deg: Option<f32>,
    /// Pitch below horizon in degrees.
    pub pitch_deg: Option<f32>,
    /// Columns per world unit.
    pub zoom: Option<f32>,
    /// Cell pixel height / width.
    pub char_aspect: Option<f32>,
}

/// `frame` object; every field optional.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrameSpec {
    /// Columns (default 160).
    pub width: Option<u16>,
    /// Rows (default 90).
    pub height: Option<u16>,
    /// Empty-cell style (default `" "`, 0, 0).
    pub background: Option<FaceStyleDesc>,
}

/// `entities[].kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KindSpec {
    /// Collides.
    #[default]
    Solid,
    /// Rendered only.
    Decor,
}

/// `entities[].motion`, tagged by `type`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum MotionSpec {
    /// Constant velocity.
    Linear {
        /// Units per second.
        velocity: [f32; 3],
    },
    /// Visit points in order.
    Waypoints {
        /// Target positions of the box's min corner.
        points: Vec<[f32; 3]>,
        /// Units per second.
        speed: f32,
        /// Restart after the last point.
        #[serde(default)]
        looped: bool,
    },
    /// Player/script controlled.
    Controlled {
        /// Units per second at full input.
        speed: f32,
    },
    /// v3: moves and turns toward a pose target set at run time.
    Driven {
        /// Largest speed, units per second.
        speed: f32,
        /// Largest turn rate, degrees per second.
        turn_rate_deg: f32,
    },
}

/// One entity.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntitySpec {
    /// Unique name; becomes `Entity.label`.
    pub id: String,
    /// Material name.
    pub material: String,
    /// Minimum corner.
    pub min: [f32; 3],
    /// Maximum corner.
    pub max: [f32; 3],
    /// Collision participation.
    #[serde(default)]
    pub kind: KindSpec,
    /// Motion; absent = static.
    #[serde(default)]
    pub motion: Option<MotionSpec>,
    /// v2: visual asset drawn instead of the box (the box still collides;
    /// `material` is then only used if the asset is missing at build time,
    /// which is an error).
    #[serde(default)]
    pub visual: Option<VisualSpec>,
}
