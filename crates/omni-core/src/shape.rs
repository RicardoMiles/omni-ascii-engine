//! Visual shapes: analytic primitives composed into reusable assets.
//!
//! Visual geometry is separate from the collision proxy: an entity keeps its
//! [`crate::Aabb`] for collision and occupancy, and may carry one
//! [`VisualInstance`] that is drawn instead of that box. See ADR 0005 and
//! `.kiro/specs/visual-quality-prototype/design.md` §2.
//!
//! Owner: integrator (types, validation, bounds; frozen in T1). The
//! `Shape::intersect` body is owned by the core-visual worker.

use glam::Quat;

use crate::error::CoreError;
use crate::rig::WalkCycle;
use crate::types::{check_scalar, check_vec3, Aabb, SurfaceMaterialId, Vec3, MAX_COORD};

/// Most parts one [`VisualAsset`] may hold.
pub const MAX_PARTS: usize = 64;
/// Most visual assets one world may hold.
pub const MAX_VISUALS: usize = 1024;

/// One analytic primitive in part-local coordinates, centred on the part
/// origin. Every extent is finite and `> 0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// Box spanning `±half`.
    Box {
        /// Half extents.
        half: Vec3,
    },
    /// Gable prism (pitched roof): base rectangle at `z = -half.z` spanning
    /// `±half.x` × `±half.y`, ridge along local X at `z = +half.z`, `y = 0`.
    /// Rotate the part for other ridge directions; scale `half.z` for pitch.
    Wedge {
        /// Half extents of the bounding box.
        half: Vec3,
    },
    /// Ellipsoid with semi-axes `radii` (tree crowns, heads, hat crowns).
    Ellipsoid {
        /// Semi-axes.
        radii: Vec3,
    },
    /// Cylinder along local Z, `|z| <= half_height` (posts, railings, hat
    /// brims, limbs). Rotated about X or Y it forms an arch top.
    Cylinder {
        /// Radius.
        radius: f32,
        /// Half height.
        half_height: f32,
    },
    /// Cone along local Z: base radius at `z = -half_height`, apex at
    /// `z = +half_height` (conifers, spires, skirts).
    Cone {
        /// Base radius.
        radius: f32,
        /// Half height.
        half_height: f32,
    },
}

/// Where a line enters and leaves one primitive: the closed interval
/// `[t_in, t_out]` of `origin + t * dir` with outward unit normals. Spans let
/// the renderer subtract [`PartRole::Carve`] parts (CSG difference).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Span {
    /// Entry parameter.
    pub t_in: f32,
    /// Outward unit normal at entry (part-local).
    pub n_in: Vec3,
    /// Exit parameter, `>= t_in`.
    pub t_out: f32,
    /// Outward unit normal at exit (part-local).
    pub n_out: Vec3,
}

impl Shape {
    /// Checks every extent is finite, `> 0` and `<= MAX_COORD`.
    ///
    /// # Errors
    /// [`CoreError::InvalidShape`].
    pub fn validate(&self) -> Result<(), CoreError> {
        let ok = |v: f32| v.is_finite() && v > 0.0 && v <= MAX_COORD;
        let valid = match *self {
            Shape::Box { half } | Shape::Wedge { half } => ok(half.x) && ok(half.y) && ok(half.z),
            Shape::Ellipsoid { radii } => ok(radii.x) && ok(radii.y) && ok(radii.z),
            Shape::Cylinder {
                radius,
                half_height,
            }
            | Shape::Cone {
                radius,
                half_height,
            } => ok(radius) && ok(half_height),
        };
        if valid {
            Ok(())
        } else {
            Err(CoreError::InvalidShape {
                reason: "shape extents must be finite and > 0",
            })
        }
    }

    /// Half extents of the part-local box holding the shape.
    pub fn half_extents(&self) -> Vec3 {
        match *self {
            Shape::Box { half } | Shape::Wedge { half } => half,
            Shape::Ellipsoid { radii } => radii,
            Shape::Cylinder {
                radius,
                half_height,
            }
            | Shape::Cone {
                radius,
                half_height,
            } => Vec3::new(radius, radius, half_height),
        }
    }

    /// Span of the part-local line `origin + t * dir` (`t` over all reals,
    /// `dir` unit length) through the shape, or `None` on a miss. Tangent
    /// grazes may count as a hit of zero length; results must be
    /// deterministic for identical inputs.
    pub fn intersect(&self, origin: Vec3, dir: Vec3) -> Option<Span> {
        match *self {
            Shape::Box { half } => convex_span(origin, dir, &box_planes(half)),
            Shape::Wedge { half } => convex_span(origin, dir, &wedge_planes(half)),
            Shape::Ellipsoid { radii } => ellipsoid_span(origin, dir, radii),
            Shape::Cylinder {
                radius,
                half_height,
            } => {
                let side = cylinder_side(origin, dir, radius)?;
                clip(side, slab_z(origin, dir, half_height)?)
            }
            Shape::Cone {
                radius,
                half_height,
            } => cone_span(origin, dir, radius, half_height),
        }
    }
}

/// Half-space `n · p <= d` (outward normal `n`, unit length).
type Plane = (Vec3, f32);

/// Lines this close to parallel with a plane or slab are tested by position.
const PARALLEL_EPS: f32 = 1e-7;

fn box_planes(h: Vec3) -> [Plane; 6] {
    [
        (Vec3::Z, h.z),
        (Vec3::NEG_Z, h.z),
        (Vec3::X, h.x),
        (Vec3::NEG_X, h.x),
        (Vec3::Y, h.y),
        (Vec3::NEG_Y, h.y),
    ]
}

/// Gable prism: two roof slopes through the ridge `(y = 0, z = +h.z)` and
/// the eaves `(y = ±h.y, z = −h.z)`, plus base and gable ends.
fn wedge_planes(h: Vec3) -> [Plane; 5] {
    // Slope +y: 2·hz·y + hy·z <= hy·hz, normalised.
    let n = Vec3::new(0.0, 2.0 * h.z, h.y);
    let len = n.length();
    let d = h.y * h.z / len;
    let slope_pos = n / len;
    let slope_neg = Vec3::new(0.0, -slope_pos.y, slope_pos.z);
    [
        (slope_pos, d),
        (slope_neg, d),
        (Vec3::NEG_Z, h.z),
        (Vec3::X, h.x),
        (Vec3::NEG_X, h.x),
    ]
}

/// Line through the intersection of half-spaces. Planes are listed in a
/// fixed order; an entry/exit tie keeps the earlier plane (so a box ray on
/// an edge reports its top face first).
fn convex_span(o: Vec3, dir: Vec3, planes: &[Plane]) -> Option<Span> {
    let mut span = Span {
        t_in: f32::NEG_INFINITY,
        n_in: planes[0].0,
        t_out: f32::INFINITY,
        n_out: planes[0].0,
    };
    for &(n, d) in planes {
        let denom = n.dot(dir);
        let dist = d - n.dot(o);
        if denom.abs() < PARALLEL_EPS {
            if dist < 0.0 {
                return None;
            }
            continue;
        }
        let t = dist / denom;
        if denom < 0.0 {
            if t > span.t_in {
                span.t_in = t;
                span.n_in = n;
            }
        } else if t < span.t_out {
            span.t_out = t;
            span.n_out = n;
        }
    }
    (span.t_in <= span.t_out && span.t_in.is_finite() && span.t_out.is_finite()).then_some(span)
}

/// Entry/exit of `|z| <= h` along the line; normals ±Z. A line parallel to
/// the slab gives an unbounded span when inside it.
fn slab_z(o: Vec3, dir: Vec3, h: f32) -> Option<Span> {
    if dir.z.abs() < PARALLEL_EPS {
        return (o.z.abs() <= h).then_some(Span {
            t_in: f32::NEG_INFINITY,
            n_in: Vec3::Z,
            t_out: f32::INFINITY,
            n_out: Vec3::Z,
        });
    }
    let (t1, t2) = ((h - o.z) / dir.z, (-h - o.z) / dir.z);
    Some(if t1 < t2 {
        Span {
            t_in: t1,
            n_in: Vec3::Z,
            t_out: t2,
            n_out: Vec3::NEG_Z,
        }
    } else {
        Span {
            t_in: t2,
            n_in: Vec3::NEG_Z,
            t_out: t1,
            n_out: Vec3::Z,
        }
    })
}

/// Intersection of two spans (entry ties keep `a`).
fn clip(a: Span, b: Span) -> Option<Span> {
    let (t_in, n_in) = if b.t_in > a.t_in {
        (b.t_in, b.n_in)
    } else {
        (a.t_in, a.n_in)
    };
    let (t_out, n_out) = if b.t_out < a.t_out {
        (b.t_out, b.n_out)
    } else {
        (a.t_out, a.n_out)
    };
    (t_in <= t_out && t_in.is_finite() && t_out.is_finite()).then_some(Span {
        t_in,
        n_in,
        t_out,
        n_out,
    })
}

/// Real roots of `a t² + 2 b t + c = 0`, ascending, numerically stable form.
fn roots(a: f32, b: f32, c: f32) -> Option<(f32, f32)> {
    let disc = b * b - a * c;
    if disc < 0.0 {
        return None;
    }
    let q = -(b + b.signum() * disc.sqrt());
    let (r1, r2) = if q == 0.0 { (0.0, 0.0) } else { (q / a, c / q) };
    Some((r1.min(r2), r1.max(r2)))
}

/// Span of the infinite side `x² + y² <= R²`; normals point away from the axis.
fn cylinder_side(o: Vec3, dir: Vec3, radius: f32) -> Option<Span> {
    let a = dir.x * dir.x + dir.y * dir.y;
    let b = o.x * dir.x + o.y * dir.y;
    let c = o.x * o.x + o.y * o.y - radius * radius;
    if a < PARALLEL_EPS {
        // Line parallel to the axis: inside everywhere or nowhere.
        return (c <= 0.0).then_some(Span {
            t_in: f32::NEG_INFINITY,
            n_in: Vec3::Z,
            t_out: f32::INFINITY,
            n_out: Vec3::Z,
        });
    }
    let (t1, t2) = roots(a, b, c)?;
    let radial = |t: f32| {
        let p = o + dir * t;
        unit_or(Vec3::new(p.x, p.y, 0.0), Vec3::X)
    };
    Some(Span {
        t_in: t1,
        n_in: radial(t1),
        t_out: t2,
        n_out: radial(t2),
    })
}

fn unit_or(v: Vec3, fallback: Vec3) -> Vec3 {
    v.try_normalize().unwrap_or(fallback)
}

fn ellipsoid_span(o: Vec3, dir: Vec3, r: Vec3) -> Option<Span> {
    // Unit sphere in scaled space; same `t` because only the line is scaled.
    let (os, ds) = (o / r, dir / r);
    let (t1, t2) = roots(ds.dot(ds), os.dot(ds), os.dot(os) - 1.0)?;
    let inv2 = (r * r).recip();
    Some(Span {
        t_in: t1,
        n_in: unit_or((o + dir * t1) * inv2, -dir),
        t_out: t2,
        n_out: unit_or((o + dir * t2) * inv2, dir),
    })
}

/// Cone `x² + y² <= k² (h − z)²`, `k = R / 2h`, clipped to `|z| <= h` (the
/// slab removes the upper nappe of the double cone, leaving a convex set).
fn cone_span(o: Vec3, dir: Vec3, radius: f32, h: f32) -> Option<Span> {
    let slab = slab_z(o, dir, h)?;
    let k2 = (radius / (2.0 * h)).powi(2);
    // f(t) = a t² + 2 b t + c with w = h − z.
    let (wo, wd) = (h - o.z, -dir.z);
    let a = dir.x * dir.x + dir.y * dir.y - k2 * wd * wd;
    let b = o.x * dir.x + o.y * dir.y - k2 * wo * wd;
    let c = o.x * o.x + o.y * o.y - k2 * wo * wo;
    let grad = |p: Vec3| Vec3::new(p.x, p.y, k2 * (h - p.z));
    let side = |t_in: f32, t_out: f32| Span {
        t_in,
        n_in: unit_or(grad(o + dir * t_in), Vec3::Z),
        t_out,
        n_out: unit_or(grad(o + dir * t_out), Vec3::Z),
    };
    let inf = f32::INFINITY;
    let pieces: [Option<Span>; 2] = if a.abs() < PARALLEL_EPS {
        // Linear: 2 b t + c <= 0.
        if b.abs() < PARALLEL_EPS {
            [(c <= 0.0).then(|| side(-inf, inf)), None]
        } else {
            let t = -c / (2.0 * b);
            [
                Some(if b > 0.0 { side(-inf, t) } else { side(t, inf) }),
                None,
            ]
        }
    } else {
        let (t1, t2) = roots(a, b, c)?;
        if a > 0.0 {
            [Some(side(t1, t2)), None]
        } else {
            [Some(side(-inf, t1)), Some(side(t2, inf))]
        }
    };
    // Infinite ends carry placeholder normals; `clip` replaces them with the slab's.
    pieces
        .into_iter()
        .flatten()
        .filter_map(|p| clip(slab, p))
        .max_by(|x, y| (x.t_out - x.t_in).total_cmp(&(y.t_out - y.t_in)))
}

/// Whether a part adds or removes volume.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PartRole {
    /// Adds volume (union with the other solid parts).
    #[default]
    Solid,
    /// Removes volume from the asset's solid parts: arch openings, window
    /// recesses, notches in crowns. The cavity wall it exposes is shaded
    /// with this part's material. Never visible on its own.
    Carve,
}

/// One primitive placed in asset-local space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part {
    /// Geometry.
    pub shape: Shape,
    /// Surface material; must exist in the world.
    pub material: SurfaceMaterialId,
    /// Part origin in asset-local coordinates (world units).
    pub offset: Vec3,
    /// Part-local → asset-local rotation (unit quaternion).
    pub rotation: Quat,
    /// Solid or carve.
    pub role: PartRole,
}

impl Part {
    /// Asset-local box holding the rotated, offset shape.
    pub fn local_bounds(&self) -> Aabb {
        let h = self.shape.half_extents();
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for corner in (Aabb { min: -h, max: h }).corners() {
            let p = self.offset + self.rotation * corner;
            lo = lo.min(p);
            hi = hi.max(p);
        }
        Aabb { min: lo, max: hi }
    }

    /// Checks shape, offset and rotation.
    ///
    /// # Errors
    /// [`CoreError::InvalidShape`], [`CoreError::NonFinite`],
    /// [`CoreError::OutOfRange`].
    pub fn validate(&self) -> Result<(), CoreError> {
        self.shape.validate()?;
        check_vec3("part.offset", self.offset)?;
        let q = self.rotation;
        for v in [q.x, q.y, q.z, q.w] {
            check_scalar("part.rotation", v)?;
        }
        if (q.length() - 1.0).abs() > 1e-3 {
            return Err(CoreError::InvalidShape {
                reason: "part rotation must be a unit quaternion",
            });
        }
        Ok(())
    }
}

/// A reusable visual asset: 1..=[`MAX_PARTS`] parts, optionally rigged with
/// a walk cycle. Assets know nothing about scenes; many entities may share
/// one asset.
#[derive(Debug, Clone, PartialEq)]
pub struct VisualAsset {
    parts: Vec<Part>,
    walk: Option<WalkCycle>,
}

impl VisualAsset {
    /// Builds a validated asset. Material ids are checked by
    /// [`crate::World::add_visual`].
    ///
    /// # Errors
    /// [`CoreError::InvalidShape`] (no solid part, bad part),
    /// [`CoreError::LimitExceeded`], [`CoreError::InvalidRig`].
    pub fn new(parts: Vec<Part>, walk: Option<WalkCycle>) -> Result<Self, CoreError> {
        if parts.len() > MAX_PARTS {
            return Err(CoreError::LimitExceeded {
                what: "visual parts",
                limit: MAX_PARTS,
            });
        }
        if !parts.iter().any(|p| p.role == PartRole::Solid) {
            return Err(CoreError::InvalidShape {
                reason: "asset needs at least one solid part",
            });
        }
        for p in &parts {
            p.validate()?;
        }
        if let Some(w) = &walk {
            w.validate(parts.len())?;
        }
        Ok(Self { parts, walk })
    }

    /// Parts in index order.
    pub fn parts(&self) -> &[Part] {
        &self.parts
    }

    /// Walk cycle, if the asset is rigged.
    pub fn walk(&self) -> Option<&WalkCycle> {
        self.walk.as_ref()
    }

    /// Asset-local box holding every solid part at rest pose.
    pub fn local_bounds(&self) -> Aabb {
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for p in self.parts.iter().filter(|p| p.role == PartRole::Solid) {
            let b = p.local_bounds();
            lo = lo.min(b.min);
            hi = hi.max(b.max);
        }
        Aabb { min: lo, max: hi }
    }
}

/// Places a [`VisualAsset`] on an entity.
///
/// The asset origin sits at the bottom centre of the entity's collision box
/// (`x, y` centre, `z = min.z`) plus `offset`, rotated by `yaw` about +Z.
/// The visual moves with the entity; collision ignores it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VisualInstance {
    /// Asset; must exist in the world.
    pub asset: crate::types::VisualId,
    /// Extra offset from the anchor point (world units).
    pub offset: Vec3,
    /// Facing about +Z in radians (0 = asset +X faces world +X).
    pub yaw: f32,
}
