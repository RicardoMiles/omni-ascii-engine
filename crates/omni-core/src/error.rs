//! Core error type.
//!
//! Owner: integrator (frozen in P0). The variant list is complete for the
//! prototype; workers must not add variants. Request a change through the
//! change protocol in the P0 handover.

use crate::types::{LightId, MaterialId, ObjectId, SurfaceMaterialId, VisualId};

/// Every recoverable failure the core reports. Core functions return these
/// instead of panicking on bad input.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum CoreError {
    /// A number was NaN or infinite.
    #[error("{field}: value is not finite")]
    NonFinite {
        /// Which field held the value.
        field: &'static str,
    },
    /// A number was outside its allowed range (coordinates, speed, zoom, ...).
    #[error("{field}: value out of range")]
    OutOfRange {
        /// Which field held the value.
        field: &'static str,
    },
    /// An AABB had `min > max` on some axis.
    #[error("aabb min is greater than max")]
    InvalidAabb,
    /// An entity box is not inside the world bounds.
    #[error("entity box is outside the world bounds")]
    OutsideWorld,
    /// A count limit (entities, materials, palette, waypoints, label bytes) was exceeded.
    #[error("{what}: limit of {limit} exceeded")]
    LimitExceeded {
        /// What was counted.
        what: &'static str,
        /// The limit in force.
        limit: usize,
    },
    /// A material id does not exist in the world.
    #[error("unknown material {0:?}")]
    UnknownMaterial(MaterialId),
    /// An object id does not exist in the world.
    #[error("unknown object {0:?}")]
    UnknownObject(ObjectId),
    /// A glyph byte is outside printable ASCII `0x20..=0x7E`.
    #[error("glyph 0x{0:02x} is not printable ASCII")]
    InvalidGlyph(u8),
    /// A palette index does not exist in the palette.
    #[error("palette index {0} does not exist")]
    InvalidPaletteIndex(u8),
    /// A palette was empty.
    #[error("palette is empty")]
    EmptyPalette,
    /// A character grid size was zero or above the maximum.
    #[error("invalid grid size {width}x{height}")]
    InvalidGridSize {
        /// Requested columns.
        width: u32,
        /// Requested rows.
        height: u32,
    },
    /// A camera parameter was invalid (non-finite, zero zoom, bad pitch or aspect).
    #[error("invalid camera parameter {field}")]
    InvalidCamera {
        /// Which parameter.
        field: &'static str,
    },
    /// A motion description was invalid (e.g. empty waypoint list, negative speed).
    #[error("invalid motion: {reason}")]
    InvalidMotion {
        /// Short reason.
        reason: &'static str,
    },
    /// Input was sent to an entity whose motion is not `Controlled`.
    #[error("object {0:?} is not controllable")]
    NotControllable(ObjectId),
    /// A pose target was sent to an entity whose motion is not `Driven`.
    #[error("object {0:?} is not driven")]
    NotDriven(ObjectId),
    /// A visual shape or asset is malformed (bad extent, no solid part, bad rotation).
    #[error("invalid shape: {reason}")]
    InvalidShape {
        /// Short reason.
        reason: &'static str,
    },
    /// A visual asset id does not exist in the world.
    #[error("unknown visual asset {0:?}")]
    UnknownVisual(VisualId),
    /// A surface material id does not exist in the world.
    #[error("unknown surface material {0:?}")]
    UnknownSurfaceMaterial(SurfaceMaterialId),
    /// A light parameter is invalid.
    #[error("invalid light: {field}")]
    InvalidLight {
        /// Which parameter rule failed.
        field: &'static str,
    },
    /// A light id does not exist in the world.
    #[error("unknown light {0:?}")]
    UnknownLight(LightId),
    /// A rig / walk cycle is malformed.
    #[error("invalid rig: {reason}")]
    InvalidRig {
        /// Short reason.
        reason: &'static str,
    },
}
