//! Per-cell visibility: projected cell rect per entity, per-cell ray/AABB
//! depth test, face → material style.
//!
//! Owner: W1 core-render. Frozen in P0: the `pub` items and the `render`
//! signature. The body is implemented by W1 (design.md §5).

use crate::camera::Camera;
use crate::frame::{Cell, CharacterFrame};
use crate::world::World;

/// Slab-test slack: a ray hits when `t_near <= t_far + HIT_EPSILON`.
pub const HIT_EPSILON: f32 = 1e-5;
/// Depths within this distance tie; the lower `ObjectId` wins.
pub const DEPTH_EPSILON: f32 = 1e-4;

/// Counters from one [`render`] call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RenderStats {
    /// Distinct objects owning at least one cell.
    pub visible_objects: u32,
    /// Cells showing an object.
    pub cells_hit: u32,
    /// Ray/AABB slab tests performed.
    pub ray_tests: u64,
}

/// Renders `world` as seen by `camera` into `frame`.
///
/// Clears `frame` to `background` (depth +inf, no object), then for each
/// entity in ascending id writes the nearest hit per cell, ties within
/// [`DEPTH_EPSILON`] going to the lower id. Allocates nothing.
///
/// To be implemented by W1.
pub fn render(
    _world: &World,
    _camera: &Camera,
    _background: Cell,
    _frame: &mut CharacterFrame,
) -> RenderStats {
    todo!("W1: per-cell visibility (design.md §5)")
}
