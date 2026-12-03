//! Shared value types used by every core module.
//!
//! Owner: integrator (frozen in P0). Workers consume these types and must not
//! edit this file; request changes through the change protocol in the P0
//! handover.

use crate::error::CoreError;

pub use glam::{Vec2, Vec3};

/// Largest absolute value allowed for any world coordinate (world units).
pub const MAX_COORD: f32 = 1.0e5;

/// Stable identifier of an entity: its insertion index in the [`crate::World`].
///
/// Ids are dense, assigned in insertion order (scene file order) and never
/// reused. Lower ids win depth ties (see [`crate::render::DEPTH_EPSILON`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct ObjectId(pub u32);

impl ObjectId {
    /// Index of this id into [`crate::World::entities`].
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

/// Identifier of a material: its index in [`crate::World::materials`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct MaterialId(pub u16);

impl MaterialId {
    /// Index of this id into [`crate::World::materials`].
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

/// Identifier of a visual asset: its index in [`crate::World::visuals`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct VisualId(pub u16);

/// Identifier of a procedural surface material: its index in
/// [`crate::World::surface_materials`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct SurfaceMaterialId(pub u16);

/// Identifier of a point light: its index in [`crate::World::lights`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct LightId(pub u16);

/// 24-bit colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Rgb {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
}

impl Rgb {
    /// Builds a colour from its three channels.
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

/// Size of a character grid in cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct GridSize {
    /// Columns.
    pub width: u16,
    /// Rows.
    pub height: u16,
}

impl GridSize {
    /// Default prototype grid, 160×90 cells.
    pub const DEFAULT: GridSize = GridSize {
        width: 160,
        height: 90,
    };

    /// Builds a grid size without validation (see [`crate::CharacterFrame::new`]).
    pub const fn new(width: u16, height: u16) -> Self {
        Self { width, height }
    }

    /// Number of cells, `width * height`.
    pub fn cell_count(self) -> usize {
        self.width as usize * self.height as usize
    }
}

/// Axis-aligned box in world units, `min <= max` on every axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    /// Minimum corner.
    pub min: Vec3,
    /// Maximum corner.
    pub max: Vec3,
}

impl Aabb {
    /// Builds a validated box: every coordinate finite, `|c| <= MAX_COORD`,
    /// and `min <= max` per axis.
    ///
    /// # Errors
    /// [`CoreError::NonFinite`], [`CoreError::OutOfRange`] or
    /// [`CoreError::InvalidAabb`].
    pub fn new(min: Vec3, max: Vec3) -> Result<Self, CoreError> {
        check_vec3("aabb", min)?;
        check_vec3("aabb", max)?;
        if min.cmpgt(max).any() {
            return Err(CoreError::InvalidAabb);
        }
        Ok(Self { min, max })
    }

    /// True when `other` lies entirely inside `self` (inclusive).
    pub fn contains(&self, other: &Aabb) -> bool {
        self.min.cmple(other.min).all() && self.max.cmpge(other.max).all()
    }

    /// The 8 corners, in a fixed order (x fastest, then y, then z).
    pub fn corners(&self) -> [Vec3; 8] {
        let (a, b) = (self.min, self.max);
        [
            Vec3::new(a.x, a.y, a.z),
            Vec3::new(b.x, a.y, a.z),
            Vec3::new(a.x, b.y, a.z),
            Vec3::new(b.x, b.y, a.z),
            Vec3::new(a.x, a.y, b.z),
            Vec3::new(b.x, a.y, b.z),
            Vec3::new(a.x, b.y, b.z),
            Vec3::new(b.x, b.y, b.z),
        ]
    }
}

/// Orthographic ray: `origin + t * dir`, `t` over all reals.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray {
    /// Point on the plane through the camera target.
    pub origin: Vec3,
    /// Unit view direction (camera forward).
    pub dir: Vec3,
}

/// Which face of a box a ray entered. Also the fixed tie priority order
/// (declaration order, `Top` first) when one ray enters on an edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum Face {
    /// +Z face.
    Top,
    /// ±X faces.
    SideX,
    /// ±Y faces.
    SideY,
    /// −Z face.
    Bottom,
}

/// Validates one scalar: finite and `|v| <= MAX_COORD`.
///
/// # Errors
/// [`CoreError::NonFinite`] or [`CoreError::OutOfRange`] naming `field`.
pub fn check_scalar(field: &'static str, v: f32) -> Result<(), CoreError> {
    if !v.is_finite() {
        return Err(CoreError::NonFinite { field });
    }
    if v.abs() > MAX_COORD {
        return Err(CoreError::OutOfRange { field });
    }
    Ok(())
}

/// Validates each component of a vector with [`check_scalar`].
///
/// # Errors
/// As [`check_scalar`].
pub fn check_vec3(field: &'static str, v: Vec3) -> Result<(), CoreError> {
    check_scalar(field, v.x)?;
    check_scalar(field, v.y)?;
    check_scalar(field, v.z)
}
