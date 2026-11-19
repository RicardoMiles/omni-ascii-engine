//! Scene format v1 data types (design.md §9).
//!
//! Owner: W3 scene. Frozen in P0: the public structs, their fields and the
//! JSON field names. W3 may add private helpers, serde attributes that keep
//! the documented JSON shape, and tests.

use serde::Deserialize;

/// Required value of the top-level `schema` field.
pub const SCHEMA_NAME: &str = "omni-scene";
/// Scene format version this crate reads.
pub const SCHEMA_VERSION: u32 = 1;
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
}
