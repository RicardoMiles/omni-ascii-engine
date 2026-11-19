//! 3D AABB overlap tests used by the simulation.
//!
//! Owner: W2 core-sim. Frozen in P0: the `pub` items below. Bodies marked
//! `todo!` are implemented by W2 (design.md §7).

use crate::types::Aabb;

/// Gap or penetration (world units) at or below which two boxes count as
/// touching, not colliding.
pub const CONTACT_EPSILON: f32 = 1e-4;

/// True when `a` and `b` overlap by more than [`CONTACT_EPSILON`] on all
/// three axes. Boxes that only share a face, or overlap in XY at different
/// heights, do not overlap.
///
/// To be implemented by W2.
pub fn overlaps(_a: &Aabb, _b: &Aabb) -> bool {
    todo!("W2: strict 3D AABB overlap with CONTACT_EPSILON")
}
