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
    pub fn pose(&self, distance: f32) -> Pose {
        let _ = distance;
        todo!("content worker (wt/vq-content): walk cycle evaluation")
    }
}
