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
    ///
    /// Steps: `tone` = brightness of `light` (max channel, clamped to 1,
    /// raised to [`TONE_GAMMA`]), at least `emissive`; the anchored texture
    /// (value noise, rows, bricks or strands, chosen per pattern and by the
    /// surface normal) moves tone up or down by up to `variation`, and seams
    /// (row gaps, mortar) darken it; the result picks the ramp glyph and
    /// blends `dark → lit`, tinted by the light's hue. The texture is
    /// sampled at `hit.local` (Object) or `hit.pos` (World), never at screen
    /// cells, so panning moves the texture with the surface.
    pub fn shade(&self, hit: &SurfaceHit, light: Vec3) -> (u8, Rgb, Rgb) {
        let p = match self.anchor {
            Anchor::Object => hit.local,
            Anchor::World => hit.pos,
        };
        let (tex, seam) = self.texture(p, hit.normal);
        let peak = light.max_element().max(0.0);
        let lit_tone = if peak.is_finite() {
            peak.min(1.0).powf(TONE_GAMMA)
        } else {
            0.0
        };
        let tone = lit_tone.max(self.emissive);
        let v = self.variation;
        let shaded =
            (tone * (1.0 + v * (tex - 0.5) * 1.2) - v * seam * 0.45 * tone).clamp(0.0, 1.0);

        let last = self.ramp.len().saturating_sub(1);
        let index = ((shaded * last as f32) + 0.5) as usize;
        let glyph = self.ramp.get(index.min(last)).copied().unwrap_or(b'?');

        // Hue of the arriving light (brightest channel = 1); emissive
        // surfaces keep their own colour.
        let hue = if peak > 1e-6 && peak.is_finite() {
            (light / peak).clamp(Vec3::ZERO, Vec3::ONE)
        } else {
            Vec3::ONE
        };
        let hue = hue.lerp(Vec3::ONE, self.emissive);
        let colour_t =
            (tone * (1.0 + v * (tex - 0.5) * 0.6) - v * seam * 0.3 * tone).clamp(0.0, 1.0);
        let fg = to_rgb(rgb(self.dark).lerp(rgb(self.lit), colour_t) * hue);
        let bg = to_rgb(rgb(self.bg) * hue * (0.25 + 0.75 * tone));
        (glyph, fg, bg)
    }

    /// Texture value in `0..=1` and seam strength in `0..=1` at `p`.
    fn texture(&self, p: Vec3, n: Vec3) -> (f32, f32) {
        let f = self.feature;
        let seed = self.seed;
        let flat = n.z.abs() > 0.7;
        // Horizontal tangent coordinate of a vertical face.
        let across = if n.x.abs() > n.y.abs() { p.y } else { p.x };
        match self.pattern {
            Pattern::Noise => (fbm(p / f, seed), 0.0),
            Pattern::Rows { period } => {
                // Courses run horizontally on walls/roofs, along X on floors.
                let (v, u) = if flat { (p.y, p.x) } else { (p.z, across) };
                let row = (v / period).floor();
                let frac = v / period - row;
                // Each course has its own tone; shingle-like breaks along it.
                let course = hash01(row as i32, 0, 0, seed);
                let grain = noise(Vec3::new(u / f, row, 0.0), seed ^ 0x51);
                let seam = if frac < 0.2 { 1.0 - frac / 0.2 } else { 0.0 };
                (0.5 * course + 0.5 * grain, seam)
            }
            Pattern::Bricks { width, height } => {
                let (u, v) = if flat { (p.x, p.y) } else { (across, p.z) };
                let row = (v / height).floor();
                let shift = if (row as i64).rem_euclid(2) == 1 {
                    0.5
                } else {
                    0.0
                };
                let col = (u / width + shift).floor();
                let fu = u / width + shift - col;
                let fv = v / height - row;
                // Mortar as a fraction of the brick, so it stays visible at
                // the brick sizes authored for a given view.
                let seam = if fu < 0.1 || fv < 0.18 { 1.0 } else { 0.0 };
                let brick = hash01(col as i32, row as i32, 1, seed);
                (0.65 * brick + 0.35 * fbm(p / f, seed ^ 0xb1), seam)
            }
            Pattern::Strands => {
                // Vertical streaks on upright faces, tufts on flat ones.
                let q = if flat {
                    p / f
                } else {
                    Vec3::new(across / f, p.z / (4.0 * f), 0.0)
                };
                let t = fbm(q, seed);
                let tuft = hash01(
                    (q.x * 2.0).floor() as i32,
                    (q.y * 2.0).floor() as i32,
                    (q.z * 2.0).floor() as i32,
                    seed ^ 0x5a,
                );
                (0.6 * t + 0.4 * tuft, 0.0)
            }
        }
    }
}

/// Tone curve exponent for light brightness (`< 1` lifts dim light so
/// cold ambient surfaces stay readable).
pub const TONE_GAMMA: f32 = 0.8;

fn rgb(c: Rgb) -> Vec3 {
    Vec3::new(f32::from(c.r), f32::from(c.g), f32::from(c.b)) / 255.0
}

fn to_rgb(v: Vec3) -> Rgb {
    let q = |x: f32| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    Rgb::new(q(v.x), q(v.y), q(v.z))
}

/// SplitMix64-style hash of a lattice point to `0..=1`.
fn hash01(x: i32, y: i32, z: i32, seed: u64) -> f32 {
    let mut h = seed
        ^ (x as u32 as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ (y as u32 as u64).wrapping_mul(0xc2b2_ae3d_27d4_eb4f)
        ^ (z as u32 as u64).wrapping_mul(0x1656_67b1_9e37_79f9);
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^= h >> 31;
    (h >> 40) as f32 / ((1u64 << 24) - 1) as f32
}

/// Trilinear value noise with smoothstep weights, `0..=1`.
fn noise(p: Vec3, seed: u64) -> f32 {
    let b = p.floor();
    let f = p - b;
    let w = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let (x, y, z) = (b.x as i32, b.y as i32, b.z as i32);
    let c = |dx: i32, dy: i32, dz: i32| hash01(x + dx, y + dy, z + dz, seed);
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let x00 = lerp(c(0, 0, 0), c(1, 0, 0), w.x);
    let x10 = lerp(c(0, 1, 0), c(1, 1, 0), w.x);
    let x01 = lerp(c(0, 0, 1), c(1, 0, 1), w.x);
    let x11 = lerp(c(0, 1, 1), c(1, 1, 1), w.x);
    lerp(lerp(x00, x10, w.y), lerp(x01, x11, w.y), w.z)
}

/// Two octaves of [`noise`].
fn fbm(p: Vec3, seed: u64) -> f32 {
    (noise(p, seed) * 2.0 + noise(p * 2.03, seed ^ 0x9e37)) / 3.0
}
