//! Surface queries against visual geometry: the hit record every material
//! and light evaluation consumes, and the occlusion test lights use.
//!
//! Owner: integrator for the frozen types/signatures; the core-visual
//! worker (wt/vq-core) owns the bodies.

use crate::types::{ObjectId, Ray, SurfaceMaterialId, Vec3};
use crate::world::World;

/// The visible surface point found along one ray.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfaceHit {
    /// Ray parameter of the hit (depth along camera forward).
    pub t: f32,
    /// World position.
    pub pos: Vec3,
    /// Outward unit normal, world space.
    pub normal: Vec3,
    /// Entity hit.
    pub object: ObjectId,
    /// Part index inside the entity's visual asset; `None` for an entity
    /// drawn as its v1 collision box.
    pub part: Option<u16>,
    /// Surface material; `None` for a v1 box (face [`crate::Material`]).
    pub material: Option<SurfaceMaterialId>,
    /// Hit position in asset-local coordinates (texture anchor for
    /// [`crate::shading::Anchor::Object`]); equals `pos - aabb.min` for a
    /// v1 box.
    pub local: Vec3,
}

/// Nearest surface along `ray` with `t_min <= t <= t_max`, over every
/// entity: visual assets (posed, carve parts subtracted) and v1 boxes.
/// Ties within [`crate::render::DEPTH_EPSILON`] go to the lower
/// `ObjectId`, then the lower part index.
pub fn raycast(world: &World, ray: &Ray, t_min: f32, t_max: f32) -> Option<SurfaceHit> {
    let _ = (world, ray, t_min, t_max);
    todo!("core-visual worker (wt/vq-core): visual raycast")
}

/// True when solid geometry blocks the open segment `from → to`.
/// `ignore` skips one whole entity; lighting must pass `None` and start at
/// the surface offset by [`crate::light::SHADOW_EPSILON`] along the normal,
/// so a composite asset can shadow itself. `ignore` is for callers such as
/// a lamp housing that would otherwise block its own light. Only entities
/// whose visual bounds meet the segment are tested.
pub fn occluded(world: &World, from: Vec3, to: Vec3, ignore: Option<ObjectId>) -> bool {
    let _ = (world, from, to, ignore);
    todo!("core-visual worker (wt/vq-core): shadow segment test")
}
