//! Local point lights and ambient light.
//!
//! Light reaching a surface = ambient + Σ enabled point lights with
//! distance falloff (zero at `radius`), `max(N·L, 0)` facing response and,
//! when `shadows` is set, [`crate::surface::occluded`] visibility from the
//! surface offset by [`SHADOW_EPSILON`] with `ignore = None`. Falloff
//! is evaluated at the 3D hit point; there is no screen-space glow pass.
//!
//! Owner: integrator for the frozen types and validation; the core-visual
//! worker (wt/vq-core) owns `irradiance`.

use crate::error::CoreError;
use crate::surface::SurfaceHit;
use crate::types::{check_scalar, check_vec3, Rgb, Vec3};
use crate::world::World;

/// Most point lights one world may hold (bounds shadow-query work).
pub const MAX_LIGHTS: usize = 8;

/// Shadow rays start at `hit.pos + hit.normal * SHADOW_EPSILON` (world
/// units, ~1/250 of a cell at default zoom) and call
/// [`crate::surface::occluded`] with `ignore = None`, so other parts of the
/// same asset (eaves, recess walls, limbs) still shadow the lit surface
/// while the surface does not shadow itself.
pub const SHADOW_EPSILON: f32 = 1e-3;

/// A local light source.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointLight {
    /// World position.
    pub pos: Vec3,
    /// Light colour (warm lamps: e.g. `#ffb060`).
    pub color: Rgb,
    /// Peak intensity `0..=16` (1.0 ≈ full white at the light).
    pub intensity: f32,
    /// Distance where the contribution reaches zero (> 0).
    pub radius: f32,
    /// Test occlusion between surface and light.
    pub shadows: bool,
    /// Switched on.
    pub enabled: bool,
}

impl PointLight {
    /// Checks numbers.
    ///
    /// # Errors
    /// [`CoreError::NonFinite`], [`CoreError::OutOfRange`],
    /// [`CoreError::InvalidLight`].
    pub fn validate(&self) -> Result<(), CoreError> {
        check_vec3("light.pos", self.pos)?;
        check_scalar("light.intensity", self.intensity)?;
        check_scalar("light.radius", self.radius)?;
        if !(0.0..=16.0).contains(&self.intensity) || self.radius <= 0.0 {
            return Err(CoreError::InvalidLight {
                field: "intensity 0..=16, radius > 0",
            });
        }
        Ok(())
    }
}

/// Uniform light reaching every surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ambient {
    /// Colour (cold night: e.g. `#4060a0`).
    pub color: Rgb,
    /// Intensity `0..=16`.
    pub intensity: f32,
}

impl Default for Ambient {
    /// Neutral white at 1.0 (an unlit v2 scene looks like its `lit` colours).
    fn default() -> Self {
        Self {
            color: Rgb::new(255, 255, 255),
            intensity: 1.0,
        }
    }
}

impl Ambient {
    /// Checks numbers.
    ///
    /// # Errors
    /// [`CoreError::NonFinite`] or [`CoreError::InvalidLight`].
    pub fn validate(&self) -> Result<(), CoreError> {
        check_scalar("ambient.intensity", self.intensity)?;
        if !(0.0..=16.0).contains(&self.intensity) {
            return Err(CoreError::InvalidLight {
                field: "ambient intensity 0..=16",
            });
        }
        Ok(())
    }
}

/// Linear RGB light arriving at `hit` (ambient + point lights, falloff,
/// N·L, shadows). Deterministic; never reads the character frame.
pub fn irradiance(world: &World, hit: &SurfaceHit) -> Vec3 {
    let _ = (world, hit);
    todo!("core-visual worker (wt/vq-core): ambient + point light sum")
}
