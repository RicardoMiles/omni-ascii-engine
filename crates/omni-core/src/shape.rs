//! Visual shapes: analytic primitives composed into reusable assets.
//!
//! Visual geometry is separate from the collision proxy: an entity keeps its
//! [`crate::Aabb`] for collision and occupancy, and may carry one
//! [`VisualInstance`] that is drawn instead of that box. See ADR 0005 and
//! `.kiro/specs/visual-quality-prototype/design.md` §2.
//!
//! Owner: integrator (types, validation, bounds; frozen in T1). The
//! `Shape::intersect` body is owned by the core-visual worker.

use glam::Quat;

use crate::error::CoreError;
use crate::rig::WalkCycle;
use crate::types::{check_scalar, check_vec3, Aabb, SurfaceMaterialId, Vec3, MAX_COORD};

/// Most parts one [`VisualAsset`] may hold.
pub const MAX_PARTS: usize = 64;
/// Most visual assets one world may hold.
pub const MAX_VISUALS: usize = 1024;

/// One analytic primitive in part-local coordinates, centred on the part
/// origin. Every extent is finite and `> 0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// Box spanning `±half`.
    Box {
        /// Half extents.
        half: Vec3,
    },
    /// Gable prism (pitched roof): base rectangle at `z = -half.z` spanning
    /// `±half.x` × `±half.y`, ridge along local X at `z = +half.z`, `y = 0`.
    /// Rotate the part for other ridge directions; scale `half.z` for pitch.
    Wedge {
        /// Half extents of the bounding box.
        half: Vec3,
    },
    /// Ellipsoid with semi-axes `radii` (tree crowns, heads, hat crowns).
    Ellipsoid {
        /// Semi-axes.
        radii: Vec3,
    },
    /// Cylinder along local Z, `|z| <= half_height` (posts, railings, hat
    /// brims, limbs). Rotated about X or Y it forms an arch top.
    Cylinder {
        /// Radius.
        radius: f32,
        /// Half height.
        half_height: f32,
    },
    /// Cone along local Z: base radius at `z = -half_height`, apex at
    /// `z = +half_height` (conifers, spires, skirts).
    Cone {
        /// Base radius.
        radius: f32,
        /// Half height.
        half_height: f32,
    },
}

/// Where a line enters and leaves one primitive: the closed interval
/// `[t_in, t_out]` of `origin + t * dir` with outward unit normals. Spans let
/// the renderer subtract [`PartRole::Carve`] parts (CSG difference).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Span {
    /// Entry parameter.
    pub t_in: f32,
    /// Outward unit normal at entry (part-local).
    pub n_in: Vec3,
    /// Exit parameter, `>= t_in`.
    pub t_out: f32,
    /// Outward unit normal at exit (part-local).
    pub n_out: Vec3,
}

impl Shape {
    /// Checks every extent is finite, `> 0` and `<= MAX_COORD`.
    ///
    /// # Errors
    /// [`CoreError::InvalidShape`].
    pub fn validate(&self) -> Result<(), CoreError> {
        let ok = |v: f32| v.is_finite() && v > 0.0 && v <= MAX_COORD;
        let valid = match *self {
            Shape::Box { half } | Shape::Wedge { half } => ok(half.x) && ok(half.y) && ok(half.z),
            Shape::Ellipsoid { radii } => ok(radii.x) && ok(radii.y) && ok(radii.z),
            Shape::Cylinder {
                radius,
                half_height,
            }
            | Shape::Cone {
                radius,
                half_height,
            } => ok(radius) && ok(half_height),
        };
        if valid {
            Ok(())
        } else {
            Err(CoreError::InvalidShape {
                reason: "shape extents must be finite and > 0",
            })
        }
    }

    /// Half extents of the part-local box holding the shape.
    pub fn half_extents(&self) -> Vec3 {
        match *self {
            Shape::Box { half } | Shape::Wedge { half } => half,
            Shape::Ellipsoid { radii } => radii,
            Shape::Cylinder {
                radius,
                half_height,
            }
            | Shape::Cone {
                radius,
                half_height,
            } => Vec3::new(radius, radius, half_height),
        }
    }

    /// Span of the part-local line `origin + t * dir` (`t` over all reals,
    /// `dir` unit length) through the shape, or `None` on a miss. Tangent
    /// grazes may count as a hit of zero length; results must be
    /// deterministic for identical inputs.
    pub fn intersect(&self, origin: Vec3, dir: Vec3) -> Option<Span> {
        let _ = (origin, dir);
        todo!("core-visual worker (wt/vq-core): analytic line/primitive spans")
    }
}

/// Whether a part adds or removes volume.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PartRole {
    /// Adds volume (union with the other solid parts).
    #[default]
    Solid,
    /// Removes volume from the asset's solid parts: arch openings, window
    /// recesses, notches in crowns. The cavity wall it exposes is shaded
    /// with this part's material. Never visible on its own.
    Carve,
}

/// One primitive placed in asset-local space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part {
    /// Geometry.
    pub shape: Shape,
    /// Surface material; must exist in the world.
    pub material: SurfaceMaterialId,
    /// Part origin in asset-local coordinates (world units).
    pub offset: Vec3,
    /// Part-local → asset-local rotation (unit quaternion).
    pub rotation: Quat,
    /// Solid or carve.
    pub role: PartRole,
}

impl Part {
    /// Asset-local box holding the rotated, offset shape.
    pub fn local_bounds(&self) -> Aabb {
        let h = self.shape.half_extents();
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for corner in (Aabb { min: -h, max: h }).corners() {
            let p = self.offset + self.rotation * corner;
            lo = lo.min(p);
            hi = hi.max(p);
        }
        Aabb { min: lo, max: hi }
    }

    /// Checks shape, offset and rotation.
    ///
    /// # Errors
    /// [`CoreError::InvalidShape`], [`CoreError::NonFinite`],
    /// [`CoreError::OutOfRange`].
    pub fn validate(&self) -> Result<(), CoreError> {
        self.shape.validate()?;
        check_vec3("part.offset", self.offset)?;
        let q = self.rotation;
        for v in [q.x, q.y, q.z, q.w] {
            check_scalar("part.rotation", v)?;
        }
        if (q.length() - 1.0).abs() > 1e-3 {
            return Err(CoreError::InvalidShape {
                reason: "part rotation must be a unit quaternion",
            });
        }
        Ok(())
    }
}

/// A reusable visual asset: 1..=[`MAX_PARTS`] parts, optionally rigged with
/// a walk cycle. Assets know nothing about scenes; many entities may share
/// one asset.
#[derive(Debug, Clone, PartialEq)]
pub struct VisualAsset {
    parts: Vec<Part>,
    walk: Option<WalkCycle>,
}

impl VisualAsset {
    /// Builds a validated asset. Material ids are checked by
    /// [`crate::World::add_visual`].
    ///
    /// # Errors
    /// [`CoreError::InvalidShape`] (no solid part, bad part),
    /// [`CoreError::LimitExceeded`], [`CoreError::InvalidRig`].
    pub fn new(parts: Vec<Part>, walk: Option<WalkCycle>) -> Result<Self, CoreError> {
        if parts.len() > MAX_PARTS {
            return Err(CoreError::LimitExceeded {
                what: "visual parts",
                limit: MAX_PARTS,
            });
        }
        if !parts.iter().any(|p| p.role == PartRole::Solid) {
            return Err(CoreError::InvalidShape {
                reason: "asset needs at least one solid part",
            });
        }
        for p in &parts {
            p.validate()?;
        }
        if let Some(w) = &walk {
            w.validate(parts.len())?;
        }
        Ok(Self { parts, walk })
    }

    /// Parts in index order.
    pub fn parts(&self) -> &[Part] {
        &self.parts
    }

    /// Walk cycle, if the asset is rigged.
    pub fn walk(&self) -> Option<&WalkCycle> {
        self.walk.as_ref()
    }

    /// Asset-local box holding every solid part at rest pose.
    pub fn local_bounds(&self) -> Aabb {
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for p in self.parts.iter().filter(|p| p.role == PartRole::Solid) {
            let b = p.local_bounds();
            lo = lo.min(b.min);
            hi = hi.max(b.max);
        }
        Aabb { min: lo, max: hi }
    }
}

/// Places a [`VisualAsset`] on an entity.
///
/// The asset origin sits at the bottom centre of the entity's collision box
/// (`x, y` centre, `z = min.z`) plus `offset`, rotated by `yaw` about +Z.
/// The visual moves with the entity; collision ignores it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VisualInstance {
    /// Asset; must exist in the world.
    pub asset: crate::types::VisualId,
    /// Extra offset from the anchor point (world units).
    pub offset: Vec3,
    /// Facing about +Z in radians (0 = asset +X faces world +X).
    pub yaw: f32,
}
