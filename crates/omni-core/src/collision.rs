//! 3D AABB overlap tests used by the simulation.
//!
//! Owner: W2 core-sim. Frozen in P0: the `pub` items below (design.md §7).

use crate::types::{Aabb, Vec3};

/// Gap or penetration (world units) at or below which two boxes count as
/// touching, not colliding.
pub const CONTACT_EPSILON: f32 = 1e-4;

/// True when `a` and `b` overlap by more than [`CONTACT_EPSILON`] on all
/// three axes. Boxes that only share a face, or overlap in XY at different
/// heights, do not overlap.
pub fn overlaps(a: &Aabb, b: &Aabb) -> bool {
    // Penetration depth per axis; negative means a gap.
    let pen_lo = a.max - b.min;
    let pen_hi = b.max - a.min;
    pen_lo.cmpgt(Vec3::splat(CONTACT_EPSILON)).all()
        && pen_hi.cmpgt(Vec3::splat(CONTACT_EPSILON)).all()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(min: [f32; 3], max: [f32; 3]) -> Aabb {
        Aabb::new(Vec3::from(min), Vec3::from(max)).unwrap()
    }

    #[test]
    fn overlap_needs_all_three_axes() {
        let a = b([0.0; 3], [1.0; 3]);
        assert!(overlaps(&a, &b([0.5; 3], [1.5; 3])));
        // Same XY footprint, higher Z: not an overlap.
        assert!(!overlaps(&a, &b([0.0, 0.0, 2.0], [1.0, 1.0, 3.0])));
        // Contained box overlaps.
        assert!(overlaps(&a, &b([0.25; 3], [0.75; 3])));
    }

    #[test]
    fn touching_within_epsilon_is_not_overlap() {
        let a = b([0.0; 3], [1.0; 3]);
        assert!(!overlaps(&a, &b([1.0, 0.0, 0.0], [2.0, 1.0, 1.0])));
        assert!(!overlaps(&a, &b([1.0 - 0.5e-4, 0.0, 0.0], [2.0, 1.0, 1.0])));
        assert!(overlaps(&a, &b([1.0 - 1e-3, 0.0, 0.0], [2.0, 1.0, 1.0])));
        // Symmetric.
        let c = b([0.5; 3], [1.5; 3]);
        assert_eq!(overlaps(&a, &c), overlaps(&c, &a));
    }
}
