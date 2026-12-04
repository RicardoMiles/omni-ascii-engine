//! Surface queries against visual geometry: the hit record every material
//! and light evaluation consumes, and the occlusion test lights use.
//!
//! Owner: integrator for the frozen types/signatures; the core-visual
//! worker (wt/vq-core) owns the bodies.
//!
//! Along one line, an asset's volume is `∪ solid spans − ∪ carve spans`
//! (CSG difference, ADR 0005). A visible surface is a solid entry or a
//! carve exit at which the volume just beyond is solid. Each part is tested
//! in its own posed frame; transforms are rigid, so the line parameter `t`
//! is the same in every frame.

use glam::Quat;

use crate::render::DEPTH_EPSILON;
use crate::shape::{PartRole, Shape, Span, VisualAsset, MAX_PARTS};
use crate::types::{Aabb, ObjectId, Ray, SurfaceMaterialId, Vec3};
use crate::world::{Entity, World};

/// The visible surface point found along one ray.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfaceHit {
    /// Ray parameter of the hit (depth along camera forward).
    pub t: f32,
    /// World position.
    pub pos: Vec3,
    /// Outward unit normal, world space.
    pub normal: Vec3,
    /// Entity hit.
    pub object: ObjectId,
    /// Part index inside the entity's visual asset; `None` for an entity
    /// drawn as its v1 collision box.
    pub part: Option<u16>,
    /// Surface material; `None` for a v1 box (face [`crate::Material`]).
    pub material: Option<SurfaceMaterialId>,
    /// Hit position in asset-local coordinates (texture anchor for
    /// [`crate::shading::Anchor::Object`]); equals `pos - aabb.min` for a
    /// v1 box.
    pub local: Vec3,
}

/// Nearest surface along `ray` with `t_min <= t <= t_max`, over every
/// entity: visual assets (posed, carve parts subtracted) and v1 boxes.
/// Ties within [`crate::render::DEPTH_EPSILON`] go to the lower
/// `ObjectId`, then the lower part index.
pub fn raycast(world: &World, ray: &Ray, t_min: f32, t_max: f32) -> Option<SurfaceHit> {
    let mut best: Option<SurfaceHit> = None;
    for e in world.entities() {
        let Some(bounds) = world.visual_bounds(e.id) else {
            continue;
        };
        if line_box(ray.origin, ray.dir, &bounds, t_min, t_max).is_none() {
            continue;
        }
        let hit = match Posed::new(world, e) {
            Some(posed) => posed.hit(ray.origin, ray.dir, t_min, t_max),
            None => box_hit(e, ray.origin, ray.dir, t_min, t_max),
        };
        if let Some(h) = hit {
            // Ascending ids: a later entity must be strictly nearer.
            if best.is_none_or(|b| h.t < b.t - DEPTH_EPSILON) {
                best = Some(h);
            }
        }
    }
    best
}

/// True when solid geometry blocks the open segment `from → to`.
/// `ignore` skips one whole entity; lighting must pass `None` and start at
/// the surface offset by [`crate::light::SHADOW_EPSILON`] along the normal,
/// so a composite asset can shadow itself. `ignore` is for callers such as
/// a lamp housing that would otherwise block its own light. Only entities
/// whose visual bounds meet the segment are tested.
///
/// Solid parts with an emissive material (`emissive > 0`: lamp glass, lit
/// windows) do not block, so a light placed inside its glass shines out
/// while the opaque housing (post, cap) still casts shadows.
pub fn occluded(world: &World, from: Vec3, to: Vec3, ignore: Option<ObjectId>) -> bool {
    occluded_with(
        world,
        |e| world.visual_bounds(e.id),
        |_| Vec3::ZERO,
        from,
        to,
        ignore,
    )
}

/// [`occluded`] with the visual bounds and a per-entity draw shift supplied
/// by the renderer (bounds computed once per frame and already shifted).
pub(crate) fn occluded_with(
    world: &World,
    bounds: impl Fn(&Entity) -> Option<Aabb>,
    shift: impl Fn(&Entity) -> Vec3,
    from: Vec3,
    to: Vec3,
    ignore: Option<ObjectId>,
) -> bool {
    let delta = to - from;
    let len = delta.length();
    if !len.is_finite() || len <= CSG_PROBE * 2.0 {
        return false;
    }
    let dir = delta / len;
    let (a, b) = (0.0, len - CSG_PROBE);
    world.entities().iter().any(|e| {
        if Some(e.id) == ignore {
            return false;
        }
        let Some(bb) = bounds(e) else {
            return false;
        };
        if line_box(from, dir, &bb, a, len).is_none() {
            return false;
        }
        match Posed::new(world, e) {
            Some(mut posed) => {
                posed.shift(shift(e));
                posed.blocks(from, dir, a, b)
            }
            None => box_span(e, from, dir).is_some_and(|s| s.t_out > a + CSG_PROBE && s.t_in < b),
        }
    })
}

/// Probe distance past a boundary when asking "is the volume solid here?".
/// Parts thinner than this along a ray are ignored.
pub(crate) const CSG_PROBE: f32 = 1e-4;

/// Span of `origin + t·dir` through the box (world space), clipped to
/// `[t_min, t_max]` with [`CSG_PROBE`] slack.
pub(crate) fn line_box(
    origin: Vec3,
    dir: Vec3,
    b: &Aabb,
    t_min: f32,
    t_max: f32,
) -> Option<(f32, f32)> {
    let c = (b.min + b.max) * 0.5;
    let half = (b.max - b.min) * 0.5 + Vec3::splat(CSG_PROBE);
    let s = Shape::Box { half }.intersect(origin - c, dir)?;
    (s.t_out >= t_min && s.t_in <= t_max).then_some((s.t_in, s.t_out))
}

/// Span of a line through an entity's collision box.
fn box_span(e: &Entity, origin: Vec3, dir: Vec3) -> Option<Span> {
    let c = (e.aabb.min + e.aabb.max) * 0.5;
    let half = (e.aabb.max - e.aabb.min) * 0.5;
    // Degenerate (flat) boxes are legal in v1; give them a hair of thickness.
    let half = half.max(Vec3::splat(f32::EPSILON));
    Shape::Box { half }.intersect(origin - c, dir)
}

/// Surface of a v1 entity drawn as its box.
pub(crate) fn box_hit(
    e: &Entity,
    origin: Vec3,
    dir: Vec3,
    t_min: f32,
    t_max: f32,
) -> Option<SurfaceHit> {
    let s = box_span(e, origin, dir)?;
    if s.t_in < t_min || s.t_in > t_max {
        return None;
    }
    let pos = origin + dir * s.t_in;
    Some(SurfaceHit {
        t: s.t_in,
        pos,
        normal: s.n_in,
        object: e.id,
        part: None,
        material: None,
        local: pos - e.aabb.min,
    })
}

/// One part placed in the world for the current pose.
#[derive(Debug, Clone, Copy)]
struct PartFrame {
    /// Part-local → world rotation.
    rot: Quat,
    /// Inverse of `rot`.
    inv: Quat,
    /// Part origin in world space.
    pos: Vec3,
}

/// An entity's visual asset with every part posed in world space.
pub(crate) struct Posed<'w> {
    asset: &'w VisualAsset,
    object: ObjectId,
    frames: [PartFrame; MAX_PARTS],
    /// Bit `i` set when part `i` is a solid with an emissive material
    /// (lamp glass, lit window): it is drawn but does not block light.
    glass: u64,
}

/// A boundary along the line where the CSG volume may begin.
#[derive(Debug, Clone, Copy)]
struct Candidate {
    t: f32,
    part: u16,
    /// Part-local outward normal of the visible surface.
    normal: Vec3,
}

impl<'w> Posed<'w> {
    /// `None` when the entity draws as its v1 box.
    pub(crate) fn new(world: &'w World, e: &Entity) -> Option<Self> {
        let inst = world.visual(e.id)?;
        let asset = world.visual_asset(inst.asset)?;
        let anchor = world.visual_anchor(e.id)?;
        let yaw = Quat::from_rotation_z(inst.yaw);
        let rig = asset.walk().zip(world.pose(e.id));
        let ident = PartFrame {
            rot: Quat::IDENTITY,
            inv: Quat::IDENTITY,
            pos: Vec3::ZERO,
        };
        let mut frames = [ident; MAX_PARTS];
        let mut glass = 0u64;
        for (i, (part, slot)) in asset.parts().iter().zip(frames.iter_mut()).enumerate() {
            let (mut off, mut rot) = (part.offset, part.rotation);
            if let Some((walk, pose)) = rig {
                for (j, joint) in walk.joints.iter().enumerate() {
                    if joint.parts.contains(&(i as u16)) {
                        let r = pose
                            .rotations
                            .get(j)
                            .copied()
                            .filter(|q| q.is_finite() && q.length_squared() > 0.0)
                            .map_or(Quat::IDENTITY, Quat::normalize);
                        off = joint.pivot + r * (off - joint.pivot);
                        rot = r * rot;
                    }
                }
                if pose.lift.is_finite() {
                    off.z += pose.lift;
                }
            }
            let emissive = world
                .surface_material(part.material)
                .is_some_and(|m| m.emissive > 0.0);
            if part.role == PartRole::Solid && emissive {
                glass |= 1 << i;
            }
            let rot = (yaw * rot).normalize();
            *slot = PartFrame {
                rot,
                inv: rot.inverse(),
                pos: anchor + yaw * off,
            };
        }
        Some(Self {
            asset,
            object: e.id,
            frames,
            glass,
        })
    }

    /// Spans of the world line through every part, in part order.
    fn spans(&self, origin: Vec3, dir: Vec3, out: &mut [Option<Span>; MAX_PARTS]) {
        for ((part, f), slot) in self
            .asset
            .parts()
            .iter()
            .zip(&self.frames)
            .zip(out.iter_mut())
        {
            *slot = part.shape.intersect(f.inv * (origin - f.pos), f.inv * dir);
        }
    }

    /// Whether the volume is solid at parameter `t`: inside a solid span
    /// (closed) and inside no carve span (open).
    /// Parts whose bit is set in `skip` count as empty.
    fn solid_at(&self, spans: &[Option<Span>; MAX_PARTS], t: f32, skip: u64) -> bool {
        let mut solid = false;
        for (i, (part, s)) in self.asset.parts().iter().zip(spans).enumerate() {
            let Some(s) = s else { continue };
            if skip & (1 << i) != 0 {
                continue;
            }
            match part.role {
                PartRole::Solid => solid |= s.t_in <= t && t <= s.t_out,
                PartRole::Carve => {
                    if s.t_in < t && t < s.t_out {
                        return false;
                    }
                }
            }
        }
        solid
    }

    /// Solid entries and carve exits (cavity walls) in part order.
    fn candidates<'a>(
        &'a self,
        spans: &'a [Option<Span>; MAX_PARTS],
    ) -> impl Iterator<Item = Candidate> + 'a {
        self.asset
            .parts()
            .iter()
            .zip(spans)
            .enumerate()
            .filter_map(|(i, (part, s))| {
                let s = (*s)?;
                Some(match part.role {
                    PartRole::Solid => Candidate {
                        t: s.t_in,
                        part: i as u16,
                        normal: s.n_in,
                    },
                    // Leaving a carve exposes the cavity wall, facing back into the cavity.
                    PartRole::Carve => Candidate {
                        t: s.t_out,
                        part: i as u16,
                        normal: -s.n_out,
                    },
                })
            })
    }

    /// Shading normal for part `i` when it is drawn as a thin part seen
    /// along `dir`: a bar (longest half extent at least `aspect` times the
    /// middle one) faces the viewer, perpendicular to its long axis; a
    /// plate (middle at least `aspect` times the shortest) shows its flat
    /// side to the viewer. A part a cell or two wide cannot show its round
    /// shading, and with the exact normal a sample on its curved side
    /// (normal changing fast across a 0.02-unit bar) flips glyph on 1e-6
    /// ray rounding. `None` for compact parts.
    pub(crate) fn thin_normal(&self, i: u16, dir: Vec3, aspect: f32) -> Option<Vec3> {
        let p = self.asset.parts().get(usize::from(i))?;
        let f = &self.frames[usize::from(i)];
        let h = p.shape.half_extents().to_array();
        let mut order = [0usize, 1, 2];
        order.sort_by(|&a, &b| h[a].total_cmp(&h[b]));
        let [lo, mid, hi] = order;
        let axis = |k: usize| {
            let mut v = [0.0; 3];
            v[k] = 1.0;
            f.rot * Vec3::from_array(v)
        };
        let view = -dir;
        if h[hi] >= aspect * h[mid] {
            let a = axis(hi);
            return (view - a * view.dot(a)).try_normalize();
        }
        if h[mid] >= aspect * h[lo] {
            let a = axis(lo);
            return Some(if a.dot(view) >= 0.0 { a } else { -a });
        }
        None
    }

    /// Moves every posed part by `delta` (world units) for this render only:
    /// hits, lighting and the shadows this asset casts all use the moved
    /// parts. Collision and the world are untouched.
    pub(crate) fn shift(&mut self, delta: Vec3) {
        for f in &mut self.frames[..self.asset.parts().len()] {
            f.pos += delta;
        }
    }

    /// World normal `n` on part `i` taken into asset-local rest-pose space,
    /// the frame `SurfaceHit::local` is in: the same face gets the same
    /// local normal whatever the entity's yaw, walk pose or draw shift.
    pub(crate) fn local_normal(&self, i: u16, n: Vec3) -> Option<Vec3> {
        let p = self.asset.parts().get(usize::from(i))?;
        let f = &self.frames[usize::from(i)];
        (p.rotation * (f.inv * n)).try_normalize()
    }

    /// Asset-local centre of part `i` when its surface is curved
    /// (ellipsoid, cylinder, cone); `None` for flat-faced parts.
    pub(crate) fn curved_centre(&self, i: u16) -> Option<Vec3> {
        let p = self.asset.parts().get(usize::from(i))?;
        matches!(
            p.shape,
            crate::shape::Shape::Ellipsoid { .. }
                | crate::shape::Shape::Cylinder { .. }
                | crate::shape::Shape::Cone { .. }
        )
        .then_some(p.offset)
    }

    /// Whether part `i`'s longest half extent is at least `aspect` times its
    /// shortest (bars, rails, poles, brims; not a lantern or a head).
    pub(crate) fn is_elongated(&self, i: u16, aspect: f32) -> bool {
        self.asset.parts().get(usize::from(i)).is_some_and(|p| {
            let h = p.shape.half_extents();
            h.max_element() >= aspect * h.min_element()
        })
    }

    /// Every solid part with its posed world-space box (index order). The
    /// renderer projects these to find thin parts (bars, rails, outlines)
    /// for coverage sampling.
    pub(crate) fn solid_part_boxes(&self) -> impl Iterator<Item = (u16, Aabb)> + '_ {
        self.asset
            .parts()
            .iter()
            .zip(&self.frames)
            .enumerate()
            .filter(|(_, (p, _))| p.role == PartRole::Solid)
            .map(|(i, (p, f))| {
                let h = p.shape.half_extents();
                let mut lo = Vec3::splat(f32::INFINITY);
                let mut hi = Vec3::splat(f32::NEG_INFINITY);
                for c in (Aabb { min: -h, max: h }).corners() {
                    let w = f.pos + f.rot * c;
                    lo = lo.min(w);
                    hi = hi.max(w);
                }
                (i as u16, Aabb { min: lo, max: hi })
            })
    }

    /// Part `i`'s thinnest dimension as a world vector (full thickness
    /// along its shortest local axis): a plate's thickness, a bar's
    /// diameter. The renderer projects it to find bands (belts, trims)
    /// thinner than a cell that a projected box does not reveal.
    pub(crate) fn thin_axis(&self, i: u16) -> Option<Vec3> {
        let p = self.asset.parts().get(usize::from(i))?;
        let f = self.frames.get(usize::from(i))?;
        let h = p.shape.half_extents();
        let local = if h.x <= h.y && h.x <= h.z {
            Vec3::new(2.0 * h.x, 0.0, 0.0)
        } else if h.y <= h.z {
            Vec3::new(0.0, 2.0 * h.y, 0.0)
        } else {
            Vec3::new(0.0, 0.0, 2.0 * h.z)
        };
        Some(f.rot * local)
    }

    /// Nearest visible surface with `t_min <= t <= t_max`. Ties within
    /// [`DEPTH_EPSILON`] go to the lower part index.
    pub(crate) fn hit(
        &self,
        origin: Vec3,
        dir: Vec3,
        t_min: f32,
        t_max: f32,
    ) -> Option<SurfaceHit> {
        let mut spans = [None; MAX_PARTS];
        self.spans(origin, dir, &mut spans);
        let mut best: Option<Candidate> = None;
        for c in self.candidates(&spans) {
            if c.t < t_min || c.t > t_max || !self.solid_at(&spans, c.t + CSG_PROBE, 0) {
                continue;
            }
            let better = best.is_none_or(|b| {
                c.t < b.t - DEPTH_EPSILON || ((c.t - b.t).abs() <= DEPTH_EPSILON && c.part < b.part)
            });
            if better {
                best = Some(c);
            }
        }
        let c = best?;
        let i = usize::from(c.part);
        let (part, f) = (&self.asset.parts()[i], &self.frames[i]);
        let pos = origin + dir * c.t;

        let p_local = f.inv * (pos - f.pos);
        Some(SurfaceHit {
            t: c.t,
            pos,
            normal: (f.rot * c.normal).normalize(),
            object: self.object,
            part: Some(c.part),
            material: Some(part.material),
            // Rest-pose asset-local point: texture stays glued to a swinging limb.
            local: part.offset + part.rotation * p_local,
        })
    }

    /// Whether any light-blocking volume lies in the open interval `(a, b)`.
    /// Emissive solid parts are skipped: a lamp's light sits inside its
    /// glass, and glowing windows let their light out.
    fn blocks(&self, origin: Vec3, dir: Vec3, a: f32, b: f32) -> bool {
        let mut spans = [None; MAX_PARTS];
        self.spans(origin, dir, &mut spans);
        let blocked = std::iter::once(a)
            .chain(self.candidates(&spans).map(|c| c.t))
            .filter(|&t| t >= a && t < b)
            .any(|t| self.solid_at(&spans, t + CSG_PROBE, self.glass));
        blocked
    }
}
