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
    /// Steps: `tone` = brightness of `light` (max channel) through the
    /// [`EXPOSURE`] tone curve, at least `emissive`; the anchored texture
    /// (value noise, rows, bricks or strands, chosen per pattern and by the
    /// surface normal) moves tone up or down by up to `variation`, and seams
    /// (row gaps, mortar) darken it; the result picks the ramp glyph and
    /// blends `dark → lit`, tinted by the light's hue. Light above 1 adds an
    /// over-exposed share of `lit`, and light above 0.45 tints the
    /// background with `lit` × hue (warm pools stay visible where glyphs are
    /// sparse); emissive surfaces skip both. Flat `Strands` (ground cover)
    /// use calm three-feature patches with sparse blades. The texture is
    /// sampled at `hit.local` (Object) or `hit.pos` (World), never at screen
    /// cells, so panning moves the texture with the surface.
    pub fn shade(&self, hit: &SurfaceHit, light: Vec3) -> (u8, Rgb, Rgb) {
        self.shade_filtered(hit, light, &CellShade::PLAIN)
    }

    /// [`ProcMaterial::shade`] with the renderer's per-cell inputs (see
    /// [`CellShade`]).
    pub(crate) fn shade_filtered(
        &self,
        hit: &SurfaceHit,
        light: Vec3,
        cell: &CellShade,
    ) -> (u8, Rgb, Rgb) {
        let CellShade {
            footprint,
            edge,
            marks,
            view,
            local_normal,
            curved_centre,
        } = *cell;
        // Texture point and texture normal in the same frame: asset-local
        // rest pose for Object (the renderer supplies the local normal; a
        // v1 box or a caller without one has world = local axes), world
        // for World. Lighting and the form term use the world normal.
        let (p, tn) = match self.anchor {
            Anchor::Object => (hit.local, local_normal.unwrap_or(hit.normal)),
            Anchor::World => (hit.pos, hit.normal),
        };
        let (tex, seam) = self.texture(p, tn, footprint);
        let peak = light.max_element();
        let peak = if peak.is_finite() { peak.max(0.0) } else { 0.0 };
        // Form: a surface turning away from the viewer gets less of its
        // light toward its outline, one facing the viewer squarely a little
        // more. A face at the default oblique angle is unchanged. With the
        // highlight shoulder of `tone_map`, a lamp-lit coat or crown no
        // longer saturates into one flat block of the top glyph: its glyphs
        // fall off across the curve. `view` = ZERO turns it off (public
        // `shade`).
        let form = if view == Vec3::ZERO || self.emissive >= 1.0 {
            1.0
        } else {
            let facing = hit.normal.dot(-view).max(0.0);
            (facing / FORM_REF).sqrt().clamp(FORM_MIN, FORM_MAX)
        };
        let tone = tone_map(peak * form).max(self.emissive);
        let v = self.variation;
        let shaded =
            (tone * (1.0 + v * (tex - 0.5) * 0.9) - v * seam * 0.45 * tone).clamp(0.0, 1.0);

        let last = self.ramp.len().saturating_sub(1);
        // Between two ramp levels, the choice follows the surface: an
        // anchored threshold made of contour stripes along the surface's
        // slope (marks run with roof pitch, coat curvature and limb
        // direction) plus a per-patch offset, so an evenly lit area mixes
        // the two nearest glyphs in a shape-following pattern instead of
        // one glyph filling the whole face. The ramp mean stays the tone.
        let threshold = if self.emissive >= 1.0 || !marks {
            0.5
        } else {
            let centre = curved_centre.filter(|_| matches!(self.anchor, Anchor::Object));
            mark_threshold(p, tn, centre, self.feature, footprint, self.seed)
        };
        let level = shaded * last as f32;
        let index = (level + threshold).floor().max(0.0) as usize;

        let glyph = self.ramp.get(index.min(last)).copied().unwrap_or(b'?');

        // Note (R14-6): irradiance never drops when a light is added, but the
        // final colour can: the hue is normalised to mean 1, so a light of
        // another colour near full tone shifts the channels (measured: fg
        // luma down by at most 5.5 of 255 on a 13th light). Decided to keep
        // it: normalising only above tone 1 would add a visible kink.
        // Hue of the arriving light, normalised to mean 1 so a coloured light
        // tints without darkening (a cold blue ambient leaves green grass
        // readable, a warm lamp pushes red up); emissive surfaces keep their
        // own colour.
        let mean = light.element_sum() / 3.0;
        let hue = if peak > 1e-6 && mean > 1e-6 {
            (light.max(Vec3::ZERO) / mean).min(Vec3::splat(MAX_HUE))
        } else {
            Vec3::ONE
        };
        let hue = hue.lerp(Vec3::ONE, self.emissive);
        let colour_t =
            (tone * (1.0 + v * (tex - 0.5) * 0.6) - v * seam * 0.3 * tone).clamp(0.0, 1.0);
        let lit = rgb(self.lit);
        // Light above 1 over-exposes toward a brighter tint of `lit`, so a
        // strong warm lamp reads as warm highlight, not just as `lit`.
        let over = (peak - 1.0).clamp(0.0, 1.0) * (1.0 - self.emissive);
        let fg = rgb(self.dark).lerp(lit, colour_t) * hue + lit * hue * over * OVEREXPOSE;
        // Spill: the light pool also tints the cell background (evaluated at
        // this cell's own 3D hit, no spreading), so warm light stays visible
        // where the ramp glyph is sparse.
        let spill =
            ((peak - SPILL_START) / (1.5 - SPILL_START)).clamp(0.0, 1.0) * (1.0 - self.emissive);
        let bg = rgb(self.bg) * hue * (0.25 + 0.75 * tone) + lit * hue * spill * BG_SPILL;
        // Outline: a lifted rim of the surface's own lit colour on the near
        // side; a darkened backdrop on the far side.
        let e = edge.clamp(-1.0, 1.0);
        let (fg, bg) = if e > 0.0 {
            let rim = lit * hue * (RIM_LIFT * e);
            (fg + rim, bg + rim * 0.25)
        } else if e < 0.0 {
            let k = 1.0 + HALO_DARKEN * e;
            (fg * k, bg * k)
        } else {
            (fg, bg)
        };
        (glyph, to_rgb(fg), to_rgb(bg))
    }

    /// Texture value in `0..=1` and seam strength in `0..=1` at `p`.
    fn texture(&self, p: Vec3, n: Vec3, footprint: f32) -> (f32, f32) {
        let (tex, seam, detail) = self.texture_raw(p, n, footprint);
        let (a, s) = (band(detail, footprint), band(detail * 0.4, footprint));
        (0.5 + (tex - 0.5) * a, seam * s)
    }

    /// Unfiltered texture value, seam strength and the pattern's smallest
    /// detail size in world units (for `band`).
    fn texture_raw(&self, p: Vec3, n: Vec3, footprint: f32) -> (f32, f32, f32) {
        let f = self.feature;
        let seed = self.seed;
        let flat = n.z.abs() > 0.7;
        // Horizontal tangent coordinate of an upright face. Object-anchored
        // texture uses x + y, which varies along any upright face whatever
        // the object's yaw, so a turning object never switches axis (the
        // world normal does not say which local axis a face follows).
        let across = match self.anchor {
            Anchor::Object => p.x + p.y,
            Anchor::World => {
                if n.x.abs() > n.y.abs() {
                    p.y
                } else {
                    p.x
                }
            }
        };
        match self.pattern {
            Pattern::Noise => (fbm(p / f, seed), 0.0, f),
            Pattern::Rows { period } => {
                // Courses run horizontally on walls/roofs, along X on floors.
                let (v, u) = if flat { (p.y, p.x) } else { (p.z, across) };
                let row = (v / period).floor();
                let frac = v / period - row;
                // Each course has its own tone; shingle-like breaks along it.
                let course = hash01(row as i32, 0, 0, seed);
                let grain = noise(Vec3::new(u / f, row, 0.0), seed ^ 0x51);
                let seam = if frac < 0.2 { 1.0 - frac / 0.2 } else { 0.0 };
                (0.5 * course + 0.5 * grain, seam, period.min(f))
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
                (
                    0.65 * brick + 0.35 * fbm(p / f, seed ^ 0xb1),
                    seam,
                    width.min(height),
                )
            }
            Pattern::Strands if flat => {
                // Ground cover: calm patches three features wide, with
                // sparse single-cell blades (about 1 in 6) on top, instead
                // of a per-cell speckle.
                // In-plane coordinates only: a flat face usually sits on a
                // lattice plane (z = 0), where floor(z) flips between 0 and
                // −1 on 1e-7 ray rounding and made blades sparkle when the
                // camera panned vertically.
                let p = Vec3::new(p.x, p.y, 0.0);
                let patches = fbm(p / (3.0 * f), seed);
                let q = (p / f).floor();
                let blade = hash01(q.x as i32, q.y as i32, 0, seed ^ 0x5a);
                let blade = if blade > 0.83 { 1.0 } else { 0.0 };
                // Patches are filtered on their own, larger scale.
                let patches = 0.5 + (patches - 0.5) * band(3.0 * f, footprint);
                (0.75 * patches + 0.25 * blade, 0.0, f)
            }
            Pattern::Strands => {
                // Vertical streaks on upright faces (foliage, bark, hair).
                let q = Vec3::new(across / f, p.z / (4.0 * f), 0.0);
                let t = fbm(q, seed);
                let tuft = hash01(
                    (q.x * 2.0).floor() as i32,
                    (q.y * 2.0).floor() as i32,
                    0,
                    seed ^ 0x5a,
                );
                (0.6 * t + 0.4 * tuft, 0.0, f)
            }
        }
    }
}

/// Exposure of the tone curve `tone(L) = (1 − e^(−k·L)) / (1 − e^(−k))`
/// for light `L` in `0..=1` (1 above). It lifts dim light so cold ambient
/// surfaces land in the lower-middle of the ramp (L 0.18 → 0.43) while full
/// light still reaches the top glyph.
pub const EXPOSURE: f32 = 3.0;

/// Largest per-channel hue gain.
const MAX_HUE: f32 = 1.6;

/// Share of `lit` added on top for light above 1 (over-exposure).
const OVEREXPOSE: f32 = 0.45;
/// Light level where background spill starts.
const SPILL_START: f32 = 0.45;
/// Share of `lit` the background reaches at full spill (light 1.5).
const BG_SPILL: f32 = 0.2;

/// Top share of the tone range kept for light above 1 (the highlight
/// shoulder): light up to 1 fills `0..1 − HIGHLIGHT`, stronger light rolls
/// up to 1, reaching the top glyph only near a lamp. Without it every
/// surface lit at or above 1 drew the same top glyph.
pub const HIGHLIGHT: f32 = 0.12;
/// Light above 1 that reaches 63 % of the highlight shoulder.
const HIGHLIGHT_SCALE: f32 = 0.6;

/// Light level → `0..=1` tone (see [`EXPOSURE`] and [`HIGHLIGHT`]).
fn tone_map(l: f32) -> f32 {
    if l >= 1.0 {
        return 1.0 - HIGHLIGHT * (-(l - 1.0) / HIGHLIGHT_SCALE).exp();
    }
    (1.0 - HIGHLIGHT) * (1.0 - (-EXPOSURE * l).exp()) / (1.0 - (-EXPOSURE).exp())
}

fn rgb(c: Rgb) -> Vec3 {
    Vec3::new(f32::from(c.r), f32::from(c.g), f32::from(c.b)) / 255.0
}

fn to_rgb(v: Vec3) -> Rgb {
    let q = |x: f32| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    Rgb::new(q(v.x), q(v.y), q(v.z))
}

/// Per-cell inputs the renderer gives [`ProcMaterial::shade_filtered`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct CellShade {
    /// World size of one cell: texture detail smaller than about two
    /// footprints fades toward its mean, so sub-cell patterns do not alias
    /// into a moving moire ("boil"). `0` = unfiltered.
    pub footprint: f32,
    /// Silhouette signal, decided from 3D ray depths (never frame
    /// colours): `> 0` on the near side of a depth break (the outline:
    /// brighter colour), `< 0` on the far side (the backdrop
    /// just behind an outline: darker colour), `0` elsewhere. The glyph is
    /// left alone, so a swinging limb does not reshuffle glyphs along its
    /// outline.
    /// Magnitude `0..=1`.
    pub edge: f32,
    /// Orientation-following mark threshold on (off for thin parts).
    pub marks: bool,
    /// Camera forward for the form term (`ZERO` = off).
    pub view: Vec3,
    /// Hit normal in asset-local rest pose, for object-anchored texture.
    pub local_normal: Option<Vec3>,
    /// Centre of a curved part (ellipsoid, cylinder, cone) in the frame of
    /// the texture point: its mark stripes are measured from there (see
    /// `mark_threshold`). `None` for flat-faced parts and v1 boxes.
    pub curved_centre: Option<Vec3>,
}

impl CellShade {
    /// No filtering, outline, form term or local normal (public `shade`).
    pub const PLAIN: CellShade = CellShade {
        footprint: 0.0,
        edge: 0.0,
        marks: true,
        view: Vec3::ZERO,
        local_normal: None,
        curved_centre: None,
    };
}

/// Offset of the mark patch lattice, in patches: far from the 0 and 1/2
/// planes that authored geometry sits on.
const LATTICE_OFFSET: f32 = 0.371_3;

/// `N·V` of a face seen at the default oblique angle (pitch 35.26°): the
/// form term leaves such faces unchanged.
const FORM_REF: f32 = 0.577;
/// Darkest form factor (surfaces seen edge-on, at an outline).
const FORM_MIN: f32 = 0.5;
/// Brightest form factor (surfaces facing the viewer squarely).
const FORM_MAX: f32 = 1.15;

/// Share of the lit colour added to an outline cell (near side).
const RIM_LIFT: f32 = 0.35;
/// How much a backdrop cell just behind an outline is darkened (far side).
const HALO_DARKEN: f32 = 0.6;

/// Threshold `0..1` deciding between the two ramp levels around a tone, at
/// anchored point `p` with surface normal `n`.
///
/// It mixes contour stripes along the surface's slope (the direction of
/// steepest climb in the tangent plane; on flat faces the x axis) with a
/// per-patch hash. The mark size is the material's `feature`, but never
/// under ~1.5 cells, rounded up to a power of two of the feature so a
/// zoom only changes it at whole octaves. Everything is anchored at `p`
/// (object or world) with the material seed: stable under pan, glued to a
/// moving object, and following its curvature, since a curved surface
/// turns its slope and so its stripes.
fn mark_threshold(
    p: Vec3,
    n: Vec3,
    centre: Option<Vec3>,
    feature: f32,
    footprint: f32,
    seed: u64,
) -> f32 {
    let mut size = feature.max(1e-3);
    if footprint > 0.0 && footprint.is_finite() {
        while size < 1.5 * footprint && size < 1e3 {
            size *= 2.0;
        }
    }
    // The patch lattice is offset by an odd fraction of a patch, so faces
    // authored on round coordinates (ground at z = 0, a wall at x = 0)
    // never sit exactly on a lattice plane, where 1e-7 ray rounding would
    // flip floor() between neighbouring patches (see the flat Strands
    // note in `texture_raw`). Flat faces ignore their height entirely.
    let pp = if n.z.abs() > 0.9 {
        Vec3::new(p.x, p.y, 0.0)
    } else {
        p
    };
    // Both terms are continuous in `p` (smooth value noise, triangle-wave
    // stripes), so a point moved by ray rounding moves its threshold by the
    // same tiny amount: a glyph only flips where the tone itself sits on a
    // level boundary, as with plain rounding.
    let patch = noise(
        pp / (2.0 * size) + Vec3::splat(LATTICE_OFFSET),
        seed ^ 0x7e3,
    );
    let up = Vec3::Z - n * n.z;
    let Some(slope) = up.try_normalize().filter(|_| n.z.abs() < 0.9) else {
        // Flat faces have no slope: patches only.
        return patch.clamp(0.0, 0.999);
    };
    // On a curved part the slope turns with the normal, so measuring the
    // stripe phase from the asset origin makes its spatial frequency grow
    // with the part's distance from that origin (a tail lamp 1.4 units
    // out: about one stripe per cell, which boils as the object moves).
    // Measured from the part's own centre the phase gradient stays about
    // 1 / size: an upright cylinder keeps height stripes, and a sphere
    // or a wheel (normal ⟂ slope everywhere) keeps the patches only.
    let rel = centre.map_or(pp, |c| p - c);
    let phase = (rel.dot(slope) / size + LATTICE_OFFSET).rem_euclid(1.0);
    let stripe = 1.0 - (2.0 * phase - 1.0).abs();
    (0.6 * stripe + 0.4 * patch).clamp(0.0, 0.999)
}

/// Contrast kept for texture detail of `size` world units seen through
/// cells of `footprint`: 0 at or below one cell, 1 from 2.5 cells
/// (smoothstep between). A non-positive footprint keeps full contrast.
fn band(size: f32, footprint: f32) -> f32 {
    if footprint <= 0.0 || !footprint.is_finite() {
        return 1.0;
    }
    let x = ((size / footprint - 1.0) / 1.5).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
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
