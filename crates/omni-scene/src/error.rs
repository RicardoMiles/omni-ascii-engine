//! Scene errors.
//!
//! Owner: W3 scene. Frozen in P0: the enum name and the listed variants.
//! The enum is `#[non_exhaustive]`, so W3 may add variants; nobody outside
//! omni-scene matches it exhaustively.

use omni_core::CoreError;

/// Why a scene could not be loaded or turned into a world.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum SceneError {
    /// Input larger than `MAX_SCENE_BYTES`.
    #[error("scene text is {len} bytes, limit is {limit}")]
    TooLarge {
        /// Input size.
        len: usize,
        /// Limit.
        limit: usize,
    },
    /// JSON syntax or shape error (message from serde_json, with line/column).
    #[error("scene JSON: {0}")]
    Json(String),
    /// `schema` field is not `"omni-scene"`.
    #[error("schema must be \"omni-scene\", found {0:?}")]
    Schema(String),
    /// Unsupported `version`.
    #[error("unsupported scene version {0}")]
    Version(u32),
    /// Two materials or two entities share an id.
    #[error("duplicate id {0:?}")]
    DuplicateId(String),
    /// An entity names a material that does not exist.
    #[error("entity {entity:?} uses unknown material {material:?}")]
    UnknownMaterial {
        /// Entity id.
        entity: String,
        /// Material name.
        material: String,
    },
    /// A palette entry is not `#rrggbb`.
    #[error("bad colour {0:?}, expected #rrggbb")]
    BadColor(String),
    /// A glyph string is not exactly one printable ASCII character.
    #[error("bad glyph {0:?}, expected one printable ASCII character")]
    BadGlyph(String),
    /// A name is empty or longer than 64 bytes.
    #[error("bad name {0:?}")]
    BadName(String),
    /// The core rejected a value; `context` says where.
    #[error("{context}: {source}")]
    Core {
        /// Location in the scene, e.g. `entities[3] "bridge"`.
        context: String,
        /// Core error.
        source: CoreError,
    },
}
