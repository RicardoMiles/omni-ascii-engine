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
use crate::surface::{occluded_with, SurfaceHit};
use crate::types::{check_scalar, check_vec3, ObjectId, Rgb, Vec3};
use crate::world::World;

/// Fixes a light to an entity (ADR 0007): the light's position is
/// `anchor + Rz(heading) · offset`, where the anchor is the bottom centre of
/// the parent's collision box and the heading is [`World::heading`].
/// Recomputed when set and after every [`crate::Simulation::step`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightMount {
    /// Entity the light moves with.
    pub parent: ObjectId,
    /// Position in the parent's frame (asset +X forward, +Z up), world units.
    pub offset: Vec3,
}

/// Cone of a spot light (ADR 0007). The contribution is multiplied by
/// `smoothstep(cos outer, cos inner, dot(-L, dir))`, `L` pointing from the
/// surface to the light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    /// Beam axis: in the parent's frame for a mounted light, world frame
    /// otherwise. Non-zero; normalised on use.
    pub dir: Vec3,
    /// Half-angle of full intensity, radians, `0 < inner <= outer`.
    pub inner: f32,
    /// Half-angle where the beam reaches zero, radians, `<= MAX_SPOT_ANGLE`.
    pub outer: f32,
}

/// Widest spot half-angle (90°): wider cones are point lights.
pub const MAX_SPOT_ANGLE: f32 = std::f32::consts::FRAC_PI_2;

impl Spot {
    /// Checks numbers.
    ///
    /// # Errors
    /// [`CoreError::NonFinite`] or [`CoreError::InvalidLight`].
    pub fn validate(&self) -> Result<(), CoreError> {
        check_vec3("spot.dir", self.dir)?;
        check_scalar("spot.inner", self.inner)?;
        check_scalar("spot.outer", self.outer)?;
        if self.dir.length_squared() < 1e-12 {
            return Err(CoreError::InvalidLight {
                field: "spot dir must be non-zero",
            });
        }
        if !(self.inner > 0.0 && self.inner <= self.outer && self.outer <= MAX_SPOT_ANGLE) {
            return Err(CoreError::InvalidLight {
                field: "spot 0 < inner <= outer <= 90 deg",
            });
        }
        Ok(())
    }

    /// Cone weight for a world beam axis `axis` (unit) and the unit vector
    /// `from_light` from the light to the surface.
    pub(crate) fn weight(&self, axis: Vec3, from_light: Vec3) -> f32 {
        let c = axis.dot(from_light);
        let (lo, hi) = (self.outer.cos(), self.inner.cos());
        if hi - lo <= 1e-6 {
            return if c >= hi { 1.0 } else { 0.0 };
        }
        let x = ((c - lo) / (hi - lo)).clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    }
}

/// Most point lights one world may hold. Raised from 8 (round 2) so
/// scenes can give figures and corners their own local lights.
pub const MAX_LIGHTS: usize = 32;

/// Most lights evaluated (with shadow rays) at one surface point: every
/// light of the world (core7, R13-5). The earlier cut to the strongest 8
/// popped cells where the 8th and 9th lights swapped, and any fade at a
/// cut loses light where many equal lights overlap, so no cut is made:
/// shadow work per point is bounded by [`MAX_LIGHTS`]. Lights out of range
/// or facing away cost one distance test.
pub const MAX_LIGHTS_PER_HIT: usize = MAX_LIGHTS;

/// Share of the ambient light reaching a downward-facing surface (an
/// upward one gets all of it).
const HEMI_FLOOR: f32 = 0.45;

/// Shadow rays start at `hit.pos + hit.normal * SHADOW_EPSILON` (world
/// units, ~1/250 of a cell at default zoom) and call
/// [`crate::surface::occluded`] with `ignore = None`, so other parts of the
/// same asset (eaves, recess walls, limbs) still shadow the lit surface
/// while the surface does not shadow itself.
pub const SHADOW_EPSILON: f32 = 1e-3;

/// Radius of the bulb around a [`PointLight`] (world units) used for
/// shadow tests (see `bulb_visibility`): thin geometry reaching into the
/// light (a lamp pole, a candle wick) does not swallow it; geometry wider
/// than the bulb around the light still does.
const LIGHT_BULB_RADIUS: f32 = 0.1;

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
///
/// Per enabled light at distance `d`: `colour × intensity × falloff(d) ×
/// max(N·L, 0)`, with `falloff(d) = (1 − (d/radius)²)²` (1 at the light,
/// smoothly 0 at `radius`). Shadowed lights test the segment from
/// `hit.pos + hit.normal * SHADOW_EPSILON` to the light with
/// `occluded(.., None)`, so other parts of the same asset cast shadows too;
/// a light mounted on an entity ([`World::set_light_mount`]) ignores that
/// entity, so a headlamp set into a car body still lights the road.
/// The light is treated as a small bulb (radius 0.1): the point nearest the
/// surface is tested, then four rim points, giving the visible share; so
/// geometry that only pokes into the bulb does not block it, and a light
/// buried in thicker opaque geometry is fully blocked (emissive parts never
/// block).
pub fn irradiance(world: &World, hit: &SurfaceHit) -> Vec3 {
    irradiance_with(world, |e| world.visual_bounds(e.id), |_| Vec3::ZERO, hit)
}

/// Entity → visual bounds, as supplied by the renderer.
type BoundsFn<'a> = &'a dyn Fn(&crate::world::Entity) -> Option<crate::types::Aabb>;
/// Entity → draw shift (see `crate::surface::Posed::shift`).
type ShiftFn<'a> = &'a dyn Fn(&crate::world::Entity) -> Vec3;

/// [`irradiance`] with visual bounds and per-entity draw shifts supplied
/// by the renderer, so the shadows a figure casts follow the figure where
/// it is drawn.
pub(crate) fn irradiance_with(
    world: &World,
    bounds: impl Fn(&crate::world::Entity) -> Option<crate::types::Aabb>,
    shift: impl Fn(&crate::world::Entity) -> Vec3,
    hit: &SurfaceHit,
) -> Vec3 {
    let (bounds, shift): (BoundsFn<'_>, ShiftFn<'_>) = (&bounds, &shift);
    let amb = world.ambient();
    // Sky ambient: full from above, HEMI_FLOOR from below, so the cold
    // night light alone already models curved and tilted surfaces (tops
    // of hats, shoulders and roof slopes lighter than undersides and
    // walls) instead of filling them with one flat colour.
    let sky = HEMI_FLOOR + (1.0 - HEMI_FLOOR) * (0.5 + 0.5 * hit.normal.z.clamp(-1.0, 1.0));
    let mut total = rgb(amb.color) * amb.intensity * sky;
    // Unshadowed contribution of every light that reaches the point; all
    // of them (MAX_LIGHTS_PER_HIT = MAX_LIGHTS) are then evaluated with
    // shadows, strongest first so the summation order is fixed.
    let mut reach = [(0.0f32, 0usize); MAX_LIGHTS];
    let mut n = 0;
    for (i, light) in world.lights().iter().enumerate().filter(|(_, l)| l.enabled) {
        let to = light.pos - hit.pos;
        let d = to.length();
        if d >= light.radius {
            continue;
        }
        let ndotl = if d > 1e-6 {
            hit.normal.dot(to / d)
        } else {
            1.0
        };
        if ndotl <= 0.0 {
            continue;
        }
        let x = d / light.radius;
        let falloff = (1.0 - x * x) * (1.0 - x * x);
        let cone = match world.spot_axis(i) {
            Some((spot, axis)) if d > 1e-6 => spot.weight(axis, -to / d),
            _ => 1.0,
        };
        let amount = light.intensity * falloff * ndotl * cone;
        if amount > 0.0 && n < MAX_LIGHTS {
            reach[n] = (amount, i);
            n += 1;
        }
    }
    let reach = &mut reach[..n];
    // Strongest first; ties by light id (stable).
    reach.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    for &(amount, i) in reach.iter().take(MAX_LIGHTS_PER_HIT) {
        let light = &world.lights()[i];
        let to = light.pos - hit.pos;
        let d = to.length();
        let visible = if light.shadows {
            let start = hit.pos + hit.normal * SHADOW_EPSILON;
            // A mounted light (headlamp) sits in its parent's body; the
            // parent never shadows it, so the lamp need not be placed
            // exactly on the body's surface to light the ground ahead.
            let parent = world
                .light_mount(crate::types::LightId(i as u16))
                .map(|m| m.parent);
            bulb_visibility(
                world,
                bounds,
                shift,
                start,
                light.pos,
                to / d.max(1e-6),
                parent,
            )
        } else {
            1.0
        };
        if visible <= 0.0 {
            continue;
        }
        let amount = amount * visible;
        total += rgb(light.color) * amount;
    }
    total
}

/// Visible fraction of a light's bulb from `start` (`dir` points from the
/// surface to the light). The bulb point nearest the surface is tried
/// first; when it is blocked, four points on the bulb rim (perpendicular to
/// `dir`) are tried and the visible share is returned. This lets thin
/// geometry inside the bulb (a lamp pole) cast only a thin, soft shadow and
/// gives shadow edges a one-step penumbra; thick geometry around the light
/// still blocks it fully. Deterministic: the rim directions depend only on
/// `dir`.
fn bulb_visibility(
    world: &World,
    bounds: BoundsFn<'_>,
    shift: ShiftFn<'_>,
    start: Vec3,
    centre: Vec3,
    dir: Vec3,
    ignore: Option<crate::types::ObjectId>,
) -> f32 {
    let r = LIGHT_BULB_RADIUS;
    if (centre - start).length() <= r * 2.0 {
        return if occluded_with(world, bounds, shift, start, centre, ignore) {
            0.0
        } else {
            1.0
        };
    }
    if !occluded_with(world, bounds, shift, start, centre - dir * r, ignore) {
        return 1.0;
    }
    let u = dir.any_orthonormal_vector();
    let v = dir.cross(u);
    let seen = [u, -u, v, -v]
        .iter()
        .filter(|&&o| !occluded_with(world, bounds, shift, start, centre + o * r, ignore))
        .count();
    seen as f32 / 4.0
}

/// Colour as linear `0..=1` per channel.
fn rgb(c: Rgb) -> Vec3 {
    Vec3::new(f32::from(c.r), f32::from(c.g), f32::from(c.b)) / 255.0
}
