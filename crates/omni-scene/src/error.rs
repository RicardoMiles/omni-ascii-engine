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
    /// A v1 scene uses a v2-only field.
    #[error("field {0:?} needs scene version 2")]
    NeedsV2(&'static str),
    /// A v1 or v2 scene uses a v3-only field (ADR 0007).
    #[error("field {0:?} needs scene version 3")]
    NeedsV3(&'static str),
    /// A reference (surface, asset, part name) does not resolve.
    #[error("{context}: unknown {what} {name:?}")]
    UnknownRef {
        /// Where, e.g. `assets[2] "house" parts[0]`.
        context: String,
        /// Kind of name.
        what: &'static str,
        /// The name.
        name: String,
    },
    /// A scene or asset library file could not be read.
    #[error("{path}: {message}")]
    Io {
        /// File path.
        path: String,
        /// OS error text.
        message: String,
    },
    /// The core rejected a value; `context` says where.
    #[error("{context}: {source}")]
    Core {
        /// Location in the scene, e.g. `entities[3] "bridge"`.
        context: String,
        /// Core error.
        source: CoreError,
    },
}
