//! Character rig: reusable parts driven by a fixed-step walk cycle.
//!
//! A rig is a [`crate::VisualAsset`] whose [`WalkCycle`] swings groups of
//! parts (legs, arms with a held prop, coat hem) about pivots. The pose is a
//! pure function of distance walked, which the simulation accumulates on
//! fixed steps, so frames stay deterministic and headless-testable.
//!
//! Owner: integrator for the frozen types; the content worker
//! (wt/vq-content) owns `WalkCycle::pose` and the walk data.

use glam::Quat;

use crate::error::CoreError;
use crate::types::{check_scalar, check_vec3, Vec3};

/// Most joints one walk cycle may hold.
pub const MAX_JOINTS: usize = 16;

/// One swinging group of parts.
#[derive(Debug, Clone, PartialEq)]
pub struct Joint {
    /// Indices of the asset parts this joint moves (e.g. an arm and the
    /// prop it holds). Each `< parts.len()`, 1..=`MAX_PARTS` entries.
    pub parts: Vec<u16>,
    /// Pivot in asset-local coordinates (hip, shoulder).
    pub pivot: Vec3,
    /// Rotation axis in asset-local coordinates (non-zero; normalised on use).
    pub axis: Vec3,
    /// Peak swing in radians, `0..=PI`.
    pub amplitude: f32,
    /// Phase offset in cycles, `0..1` (0.5 = opposite leg).
    pub phase: f32,
}

/// Walk animation of a rigged asset.
#[derive(Debug, Clone, PartialEq)]
pub struct WalkCycle {
    /// Joints, 0..=[`MAX_JOINTS`].
    pub joints: Vec<Joint>,
    /// World units walked per full cycle (> 0).
    pub stride: f32,
    /// Peak vertical body bob in world units (>= 0), applied to all parts.
    pub bob: f32,
}

/// Evaluated pose: one rotation per joint (same order as
/// [`WalkCycle::joints`]) plus the body lift. Identity rotations and zero
/// lift are the rest pose.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Pose {
    /// Rotation of each joint about its pivot.
    pub rotations: Vec<Quat>,
    /// Vertical body offset (world units).
    pub lift: f32,
}

impl Pose {
    /// Rest pose for `joints` joints.
    pub fn rest(joints: usize) -> Self {
        Self {
            rotations: vec![Quat::IDENTITY; joints],
            lift: 0.0,
        }
    }
}

impl WalkCycle {
    /// Checks counts, numbers and part indices against an asset of
    /// `part_count` parts.
    ///
    /// # Errors
    /// [`CoreError::InvalidRig`], [`CoreError::LimitExceeded`],
    /// [`CoreError::NonFinite`], [`CoreError::OutOfRange`].
    pub fn validate(&self, part_count: usize) -> Result<(), CoreError> {
        if self.joints.len() > MAX_JOINTS {
            return Err(CoreError::LimitExceeded {
                what: "joints",
                limit: MAX_JOINTS,
            });
        }
        check_scalar("walk.stride", self.stride)?;
        check_scalar("walk.bob", self.bob)?;
        if self.stride <= 0.0 || self.bob < 0.0 {
            return Err(CoreError::InvalidRig {
                reason: "stride must be > 0 and bob >= 0",
            });
        }
        for j in &self.joints {
            if j.parts.is_empty() || j.parts.iter().any(|&p| usize::from(p) >= part_count) {
                return Err(CoreError::InvalidRig {
                    reason: "joint part index missing or out of range",
                });
            }
            check_vec3("joint.pivot", j.pivot)?;
            check_vec3("joint.axis", j.axis)?;
            check_scalar("joint.amplitude", j.amplitude)?;
            check_scalar("joint.phase", j.phase)?;
            if j.axis.length_squared() < 1e-12
                || !(0.0..=std::f32::consts::PI).contains(&j.amplitude)
                || !(0.0..1.0).contains(&j.phase)
            {
                return Err(CoreError::InvalidRig {
                    reason: "joint axis zero, amplitude outside 0..=pi or phase outside 0..1",
                });
            }
        }
        Ok(())
    }

    /// Pose after walking `distance` world units (fixed-step accumulated by
    /// the simulation; never wall time). Must return exactly
    /// `joints.len()` rotations, be periodic in `stride`, and return the
    /// rest pose at distance 0.
    ///
    /// Joint `j` swings by `amplitude * (sin(2π(c + phase)) - sin(2π·phase))`
    /// with `c = distance / stride`: a plain sine for phases 0 and 0.5 (left
    /// and right limbs), and a sine about a shifted centre for other phases,
    /// so distance 0 is always the rest pose. The body dips by up to `bob`
    /// twice per cycle (`lift = -bob · (1 - cos 4πc) / 2`), lowest when the
    /// legs are spread, which keeps the stance foot near the ground.
    pub fn pose(&self, distance: f32) -> Pose {
        use std::f32::consts::TAU;
        // `rem_euclid` keeps the phase in 0..1 for any finite distance, so
        // large walked distances keep their precision per cycle.
        let c = if distance.is_finite() {
            (distance / self.stride).rem_euclid(1.0)
        } else {
            0.0
        };
        let rotations = self
            .joints
            .iter()
            .map(|j| {
                let angle = j.amplitude * ((TAU * (c + j.phase)).sin() - (TAU * j.phase).sin());
                Quat::from_axis_angle(j.axis.normalize(), angle)
            })
            .collect();
        Pose {
            rotations,
            lift: -self.bob * 0.5 * (1.0 - (2.0 * TAU * c).cos()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cycle() -> WalkCycle {
        let joint = |phase: f32| Joint {
            parts: vec![0],
            pivot: Vec3::new(0.0, 0.0, 1.0),
            axis: Vec3::new(0.0, 2.0, 0.0),
            amplitude: 0.5,
            phase,
        };
        WalkCycle {
            joints: vec![joint(0.0), joint(0.5), joint(0.25)],
            stride: 1.6,
            bob: 0.05,
        }
    }

    fn close(a: &Pose, b: &Pose) -> bool {
        (a.lift - b.lift).abs() < 1e-4
            && a.rotations.len() == b.rotations.len()
            && a.rotations
                .iter()
                .zip(&b.rotations)
                .all(|(p, q)| p.abs_diff_eq(*q, 1e-4) || p.abs_diff_eq(-*q, 1e-4))
    }

    #[test]
    fn rest_at_zero_and_one_rotation_per_joint() {
        let w = cycle();
        let p = w.pose(0.0);
        assert_eq!(p.rotations.len(), 3);
        assert!(close(&p, &Pose::rest(3)));
        assert!(w.validate(1).is_ok());
    }

    #[test]
    fn periodic_in_stride() {
        let w = cycle();
        for d in [0.1_f32, 0.4, 0.77, 1.3] {
            assert!(close(&w.pose(d), &w.pose(d + w.stride)), "{d}");
            assert!(close(&w.pose(d), &w.pose(d + 5.0 * w.stride)), "{d}");
        }
        assert!(close(&w.pose(w.stride), &Pose::rest(3)));
    }

    #[test]
    fn opposite_limbs_swing_opposite_and_body_dips() {
        let w = cycle();
        let quarter = w.pose(w.stride * 0.25);
        let (axis_l, a_l) = quarter.rotations[0].to_axis_angle();
        let (axis_r, a_r) = quarter.rotations[1].to_axis_angle();
        // Same magnitude, opposite sense about +Y.
        assert!((a_l - 0.5).abs() < 1e-4 && (a_r - 0.5).abs() < 1e-4);
        assert!(axis_l.dot(axis_r) < -0.99);
        assert!((quarter.lift + 0.05).abs() < 1e-4);
        assert!(w.pose(w.stride * 0.5).lift.abs() < 1e-4);
        // Mid-cycle differs from rest: the pose actually changes.
        assert!(!close(&quarter, &Pose::rest(3)));
    }

    #[test]
    fn non_finite_distance_is_rest() {
        assert!(close(&cycle().pose(f32::NAN), &Pose::rest(3)));
    }
}
