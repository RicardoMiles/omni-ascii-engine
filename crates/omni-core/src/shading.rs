//! Procedural surface materials for visual assets.
//!
//! A [`ProcMaterial`] turns a [`crate::SurfaceHit`] plus the light arriving
//! there into one printable ASCII glyph and RGB colours. Texture is anchored
//! to object-local or world coordinates with a fixed seed, so it never
//! re-rolls when the camera moves. `Cell.fg/bg` hold RGB, so lit colours
//! are written directly; the u8 [`crate::Palette`] stays for v1 face
//! materials only.
//!
//! Owner: integrator for the frozen types and validation; the core-visual
//! worker (wt/vq-core) owns `ProcMaterial::shade`.

use crate::error::CoreError;
use crate::material::is_printable_ascii;
use crate::surface::SurfaceHit;
use crate::types::{check_scalar, Rgb, Vec3};

/// Most glyphs in one material ramp.
pub const MAX_RAMP: usize = 16;

/// Coordinate frame the texture is anchored to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Anchor {
    /// Asset-local coordinates: texture travels with a moving object.
    #[default]
    Object,
    /// World coordinates: texture continues across neighbouring objects.
    World,
}

/// Structure of the surface texture. Sizes are world units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pattern {
    /// Value noise only.
    Noise,
    /// Horizontal courses (shingles, planks, cloth folds) every `period`.
    Rows {
        /// Course height.
        period: f32,
    },
    /// Offset bricks / stones of `width` × `height`.
    Bricks {
        /// Brick width.
        width: f32,
        /// Brick height.
        height: f32,
    },
    /// Direction-following strokes (grass, foliage, hair).
    Strands,
}

/// Procedural character material.
#[derive(Debug, Clone, PartialEq)]
pub struct ProcMaterial {
    /// Glyphs from dark/sparse to bright/dense, 1..=[`MAX_RAMP`], printable ASCII.
    pub ramp: Vec<u8>,
    /// Foreground colour in shadow.
    pub dark: Rgb,
    /// Foreground colour fully lit (white light).
    pub lit: Rgb,
    /// Background colour of cells showing this surface.
    pub bg: Rgb,
    /// Texture structure.
    pub pattern: Pattern,
    /// Noise feature size in world units (> 0); keep it near one cell or
    /// larger at default zoom to avoid swim.
    pub feature: f32,
    /// Strength of texture variation on glyph/colour, `0..=1`.
    pub variation: f32,
    /// Fixed texture seed.
    pub seed: u64,
    /// Texture frame.
    pub anchor: Anchor,
    /// Self-illumination `0..=1` (warm windows, lamp glass). Emissive
    /// surfaces do not light others; add a [`crate::PointLight`] for that.
    pub emissive: f32,
}

impl ProcMaterial {
    /// Checks ramp glyphs and number ranges.
    ///
    /// # Errors
    /// [`CoreError::InvalidGlyph`], [`CoreError::LimitExceeded`],
    /// [`CoreError::NonFinite`], [`CoreError::OutOfRange`].
    pub fn validate(&self) -> Result<(), CoreError> {
        if self.ramp.is_empty() || self.ramp.len() > MAX_RAMP {
            return Err(CoreError::LimitExceeded {
                what: "material ramp glyphs (1..=16)",
                limit: MAX_RAMP,
            });
        }
        if let Some(&g) = self.ramp.iter().find(|&&g| !is_printable_ascii(g)) {
            return Err(CoreError::InvalidGlyph(g));
        }
        let unit = |field: &'static str, v: f32| -> Result<(), CoreError> {
            check_scalar(field, v)?;
            if (0.0..=1.0).contains(&v) {
                Ok(())
            } else {
                Err(CoreError::OutOfRange { field })
            }
        };
        unit("material.variation", self.variation)?;
        unit("material.emissive", self.emissive)?;
        let positive = |field: &'static str, v: f32| -> Result<(), CoreError> {
            check_scalar(field, v)?;
            if v > 0.0 {
                Ok(())
            } else {
                Err(CoreError::OutOfRange { field })
            }
        };
        positive("material.feature", self.feature)?;
        match self.pattern {
            Pattern::Rows { period } => positive("pattern.period", period)?,
            Pattern::Bricks { width, height } => {
                positive("pattern.width", width)?;
                positive("pattern.height", height)?;
            }
            Pattern::Noise | Pattern::Strands => {}
        }
        Ok(())
    }

    /// Glyph, foreground and background for `hit` receiving `light`
    /// (linear RGB irradiance from [`crate::light::irradiance`], 1.0 = full
    /// white). Deterministic in (`hit`, `light`, material); no randomness
    /// beyond `seed`.
    pub fn shade(&self, hit: &SurfaceHit, light: Vec3) -> (u8, Rgb, Rgb) {
        let _ = (hit, light);
        todo!("core-visual worker (wt/vq-core): procedural glyph/colour")
    }
}
