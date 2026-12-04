//! Per-cell visibility: projected cell rect per entity, per-cell ray depth
//! test against the box (v1) or posed visual parts (v2), then shading.
//!
//! Owner: W1 core-render. Frozen in P0: the `pub` items and the `render`
//! signature. Algorithm: design.md §5, ADR 0002.

use std::ops::Range;

use crate::camera::Camera;
use crate::frame::{Cell, CharacterFrame};
use crate::light::irradiance_with;
use crate::shading::CellShade;
use crate::surface::{box_hit, line_box, Posed, SurfaceHit};
use crate::types::{Aabb, Face, GridSize, Rgb, Vec3};
use crate::world::{Limits, World};

/// Slab-test slack: a ray hits when `t_near <= t_far + HIT_EPSILON`.
pub const HIT_EPSILON: f32 = 1e-5;
/// Depths within this distance tie; the lower `ObjectId` wins.
pub const DEPTH_EPSILON: f32 = 1e-4;

/// A ray direction component below this is treated as parallel to that
/// slab, so the slab is tested spatially with [`HIT_EPSILON`] slack. Without
/// it a straight-down f32 camera (forward x/y ≈ 4e-8) turns a 3e-8 offset at
/// a box edge into a t-gap of ~1 and misses cell rays lying on the edge.
/// shortcut: assumes |t| along a ray stays well under 1e3 units, so the
/// ignored sideways drift (< 1e-3) is invisible; revisit for huge worlds.
const PARALLEL_EPSILON: f32 = 1e-6;

/// Most ray/AABB tests one [`render`] call performs. When the next entity's
/// covered cells would pass it, that entity and every later one are skipped
/// and [`RenderStats::truncated`] is set, so a hostile or oversized scene costs
/// bounded CPU (about 0.3 s in release on an M2 Pro) instead of hanging. The
/// 1 000-box benchmark at 160×90 uses ~16 000 tests, 1 250× below the cap.
pub const MAX_RAY_TESTS: u64 = 20_000_000;

/// Counters from one [`render`] call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RenderStats {
    /// Distinct objects owning at least one cell.
    pub visible_objects: u32,
    /// Cells showing an object.
    pub cells_hit: u32,
    /// Ray/AABB slab tests performed.
    pub ray_tests: u64,
    /// True when [`MAX_RAY_TESTS`] stopped the frame early; entities from the
    /// first one over budget onward were not drawn.
    pub truncated: bool,
}

/// Renders `world` as seen by `camera` into `frame`.
///
/// Clears `frame` to `background` (depth +inf, no object), then for each
/// entity in ascending id writes the nearest hit per cell, ties within
/// [`DEPTH_EPSILON`] going to the lower id. Work is capped by
/// [`MAX_RAY_TESTS`].
///
/// Per entity (design.md §5): project the 8 corners of
/// [`World::visual_bounds`] (the collision box for a v1 entity, the posed
/// visual otherwise), take the covering cell rectangle, cast each covered
/// cell's centre ray and depth-test the entry point against the cell. The
/// frame's own cells are the depth buffer. A v1 entity uses the slab test
/// and its face material, exactly as in round 1 (no allocation). A visual
/// entity is hit against its posed parts with carve parts subtracted; once
/// every entity is placed, a second pass shades only the cells such an
/// entity won, through [`crate::surface::SurfaceHit`] → light → surface
/// material. Visibility depends only on 3D geometry and ids, never on draw
/// order. No colour image of the scene exists at any point.
pub fn render(
    world: &World,
    camera: &Camera,
    background: Cell,
    frame: &mut CharacterFrame,
) -> RenderStats {
    frame.clear(Cell {
        depth: f32::INFINITY,
        object: None,
        ..background
    });
    let grid = frame.size();
    let width = usize::from(grid.width);
    let rays = CellRays::new(camera, grid);
    let palette = world.palette();
    let mut stats = RenderStats::default();
    let any_visual = world
        .entities()
        .iter()
        .any(|e| world.visual(e.id).is_some());
    // Part index per cell for the coverage pass (visual worlds only, so a
    // v1-only render still allocates nothing).
    let mut parts: Vec<u16> = if any_visual {
        vec![NO_PART; grid.cell_count()]
    } else {
        Vec::new()
    };
    let cells = frame.cells_mut();
    let mut drawn = 0;

    for entity in world.entities() {
        let Some(material) = world.material(entity.material) else {
            continue;
        };
        let shift = if any_visual {
            draw_shift(world, camera, entity)
        } else {
            Vec3::ZERO
        };
        let posed = posed_shifted(world, entity, shift);
        let bounds = match posed {
            Some(_) => shifted_bounds(world, entity.id, shift),
            None => Some(entity.aabb),
        };
        let Some((cols, rows)) = bounds.and_then(|b| covered_cells(camera, &b, grid)) else {
            drawn = entity.id.index() + 1;
            continue;
        };
        let covered = (cols.len() * rows.len()) as u64;
        if stats.ray_tests + covered > MAX_RAY_TESTS {
            stats.truncated = true;
            break;
        }
        drawn = entity.id.index() + 1;
        for row in rows {
            for col in cols.clone() {
                stats.ray_tests += 1;
                let hit = match &posed {
                    None => rays
                        .hit(col, row, &entity.aabb)
                        .map(|(t, f)| (t, Some(f), NO_PART)),
                    Some(p) => p
                        .hit(
                            rays.origin(col, row),
                            rays.dir,
                            f32::NEG_INFINITY,
                            f32::INFINITY,
                        )
                        .map(|h| (h.t, None, h.part.unwrap_or(NO_PART))),
                };
                let Some((t, face, part)) = hit else {
                    continue;
                };
                let i = usize::from(row) * width + usize::from(col);
                let cell = &mut cells[i];
                let nearer = t < cell.depth - DEPTH_EPSILON;
                let tie_wins = (t - cell.depth).abs() <= DEPTH_EPSILON
                    && matches!(cell.object, Some(o) if entity.id < o);
                if nearer || tie_wins {
                    if let Some(face) = face {
                        (cell.glyph, cell.fg, cell.bg) =
                            material.shade(face, palette, (background.fg, background.bg));
                    }
                    cell.depth = t;
                    cell.object = Some(entity.id);
                    if any_visual {
                        parts[i] = part;
                    }
                }
            }
        }
    }

    if any_visual {
        let scene = VisualScene::new(world, camera, &world.entities()[..drawn]);
        let sampled = coverage_pass(&scene, &rays, &parts, background, frame, &mut stats);
        shade_visual_cells(&scene, &rays, &sampled, background, frame);
    }
    count_visible(frame.cells(), &mut stats);
    stats
}

/// Draw shift of an entity for this camera. Rigged assets (characters) move
/// so their anchor lands on a cell centre: a figure walking a fraction of a
/// cell per frame steps by whole cells, and its coat, limbs and held props
/// keep the same glyphs between steps instead of resampling every frame
/// (texture boil). The shift lies in the ground plane (along camera right
/// and the horizontal direction that maps to screen up), at most half a
/// cell on screen each way, so the figure stays on its floor. Everything
/// the render does with the figure uses it: its hits, its lighting and the
/// shadows it casts, so body and shadow move together. Collision and the
/// world are untouched. Other entities: zero.
fn draw_shift(world: &World, camera: &Camera, entity: &crate::world::Entity) -> Vec3 {
    let rigged = is_rigged(world, entity.id);
    let Some(anchor) = world.visual_anchor(entity.id).filter(|_| rigged) else {
        return Vec3::ZERO;
    };
    let (b, d) = (camera.basis(), camera.desc());
    let rel = anchor - d.target;
    // Screen offset from the target in cells (column right, row down),
    // snapped to a fixed one-cell lattice tied to the target, so whole-cell
    // pans keep the same phase.
    let sx = rel.dot(b.right) * d.zoom;
    let sy = -rel.dot(b.up) * d.zoom / d.char_aspect;
    let snap = |v: f32| (v - 0.5).round() + 0.5 - v;
    let (dx, dy) = (snap(sx), snap(sy));
    // Horizontal direction perpendicular to `right` (which is horizontal)
    // facing screen up; at a near-horizon pitch it barely moves the screen,
    // so fall back to `up` there.
    let h = Vec3::new(-b.right.y, b.right.x, 0.0);
    let h = if h.dot(b.up) < 0.0 { -h } else { h };
    let along_up = if h.dot(b.up) >= 0.2 {
        h / h.dot(b.up)
    } else {
        b.up
    };
    b.right * (dx / d.zoom) - along_up * (dy * d.char_aspect / d.zoom)
}

/// Whether entity `id` draws a rigged visual (a character).
fn is_rigged(world: &World, id: crate::types::ObjectId) -> bool {
    world
        .visual(id)
        .and_then(|v| world.visual_asset(v.asset))
        .is_some_and(|a| a.walk().is_some())
}

/// An entity's posed visual moved by `shift` (see [`draw_shift`]).
fn posed_shifted<'w>(
    world: &'w World,
    entity: &crate::world::Entity,
    shift: Vec3,
) -> Option<Posed<'w>> {
    let mut posed = Posed::new(world, entity)?;
    if shift != Vec3::ZERO {
        posed.shift(shift);
    }
    Some(posed)
}

/// Visual bounds of `id` moved by `shift`.
fn shifted_bounds(world: &World, id: crate::types::ObjectId, shift: Vec3) -> Option<Aabb> {
    world.visual_bounds(id).map(|b| Aabb {
        min: b.min + shift,
        max: b.max + shift,
    })
}

/// `parts` entry for a cell showing no visual part.
const NO_PART: u16 = u16::MAX;

/// Solid parts that are elongated (longest half extent at least
/// [`THIN_ASPECT`] times the shortest: bars, rails, poles, brims) and whose
/// projected box is narrower or shorter than this many cells are "thin":
/// cells near them get the dense 4×4 sample grid, and a thin part covering
/// at least [`THIN_MIN_SAMPLES`] of those samples wins the cell, so bars do
/// not blink in and out as they slide between cell centres. Compact parts
/// (a held lantern, a finial) use plain majority coverage, so their outline
/// does not dilate.
const THIN_CELLS: f32 = 3.0;
/// Elongation (longest / shortest half extent) that makes a part thin.
const THIN_ASPECT: f32 = 3.0;
/// Screen thickness (cells, along a column or row) below which an elongated
/// part's thinnest dimension makes it a band (see [`thin_owner`]), even
/// when its projected box is large.
const BAND_CELLS: f32 = 1.0;
/// Largest projected box (cells²) a band may have: trims and belts on a
/// vehicle or a building, not a road or floor slab (whose edge band is
/// left to edge sampling).
const BAND_MAX_AREA: f32 = 4096.0;

/// Edge-cell sub-samples (2×2) after the centre sample, as fractions of a
/// cell (column, row). Fixed, so results are deterministic.
const EDGE_SAMPLES: [(f32, f32); 4] = [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)];

/// Thin-part cell grid (4×4, quarter-cell spacing) after the centre sample,
/// top-left first. The grid sits at 0, 1/4, 1/2, 3/4 of the cell (not
/// centred), so a thin part's left and right (top and bottom) edges flip
/// cells at different moments when it grows symmetrically about a cell
/// boundary (the grid centre, i.e. a part the camera is centred on): its
/// drawn width then changes one cell at a time.
const THIN_SAMPLES: [(f32, f32); 16] = {
    let o = [-0.5, -0.25, 0.0, 0.25];
    let mut s = [(0.0, 0.0); 16];
    let mut i = 0;
    while i < 16 {
        s[i] = (o[i % 4], o[i / 4]);
        i += 1;
    }
    s
};

/// Most entity tests the coverage pass may spend in one frame. Past it the
/// remaining cells keep their single centre sample (the frame is still
/// complete; `truncated` is not set). Bounds a hostile scene's extra cost.
pub const MAX_COVERAGE_TESTS: u64 = 4_000_000;

/// Per-frame data for the visual passes: entities drawn, their posed
/// visuals and visual bounds.
struct VisualScene<'w> {
    world: &'w World,
    camera: &'w Camera,
    /// Camera forward (view direction) for the form term.
    view: Vec3,
    entities: &'w [crate::world::Entity],
    posed: Vec<Option<Posed<'w>>>,
    /// Visual bounds of every entity, moved by its draw shift.
    bounds: Vec<Option<Aabb>>,
    /// Draw shift of every entity (see [`draw_shift`]).
    shifts: Vec<Vec3>,
}

impl<'w> VisualScene<'w> {
    fn new(world: &'w World, camera: &'w Camera, entities: &'w [crate::world::Entity]) -> Self {
        let shifts: Vec<Vec3> = world
            .entities()
            .iter()
            .map(|e| draw_shift(world, camera, e))
            .collect();
        Self {
            world,
            camera,
            view: camera.basis().forward,
            entities,
            posed: entities
                .iter()
                .map(|e| posed_shifted(world, e, shifts[e.id.index()]))
                .collect(),
            bounds: world
                .entities()
                .iter()
                .map(|e| shifted_bounds(world, e.id, shifts[e.id.index()]))
                .collect(),
            shifts,
        }
    }

    /// Nearest surface along one sub-sample ray over every drawn entity,
    /// with the same tie rule as [`crate::surface::raycast`]. Adds the
    /// entities tested to `tests`.
    fn nearest(&self, origin: Vec3, dir: Vec3, tests: &mut u64) -> Option<SurfaceHit> {
        self.nearest_of(0..self.entities.len(), origin, dir, tests)
    }

    /// [`Self::nearest`] over the entities at `slots` (ascending indices
    /// into `entities`): the same answer as over every entity whenever the
    /// others cannot be on the ray.
    fn nearest_of(
        &self,
        slots: impl IntoIterator<Item = usize>,
        origin: Vec3,
        dir: Vec3,
        tests: &mut u64,
    ) -> Option<SurfaceHit> {
        let mut best: Option<SurfaceHit> = None;
        for (e, posed) in slots
            .into_iter()
            .map(|k| (&self.entities[k], &self.posed[k]))
        {
            let Some(b) = self.bounds[e.id.index()] else {
                continue;
            };
            *tests += 1;
            if line_box(origin, dir, &b, f32::NEG_INFINITY, f32::INFINITY).is_none() {
                continue;
            }
            let hit = match posed {
                Some(p) => p.hit(origin, dir, f32::NEG_INFINITY, f32::INFINITY),
                None => box_hit(e, origin, dir, f32::NEG_INFINITY, f32::INFINITY),
            };
            if let Some(h) = hit {
                if best.is_none_or(|b| h.t < b.t - DEPTH_EPSILON) {
                    best = Some(h);
                }
            }
        }
        best
    }

    /// Glyph and colours for `hit`: v1 boxes by face material, visuals by
    /// light and procedural material (texture band-limited to the cell).
    fn shade(&self, hit: &SurfaceHit, background: Cell, edge: f32, marks: bool) -> (u8, Rgb, Rgb) {
        let world = self.world;
        if hit.part.is_none() {
            let Some(m) = world
                .entity(hit.object)
                .and_then(|e| world.material(e.material))
            else {
                return (b'?', background.fg, background.bg);
            };
            return m.shade(
                face_of(hit.normal),
                world.palette(),
                (background.fg, background.bg),
            );
        }
        self.shade_lit(hit, self.light(hit), background, edge, marks)
    }

    /// Light arriving at `hit` (see [`irradiance_with`]).
    fn light(&self, hit: &SurfaceHit) -> Vec3 {
        irradiance_with(
            self.world,
            |e| self.bounds.get(e.id.index()).copied().flatten(),
            |e| self.shifts.get(e.id.index()).copied().unwrap_or(Vec3::ZERO),
            hit,
        )
    }

    /// [`Self::shade`] of a visual-part hit with the light already known.
    fn shade_lit(
        &self,
        hit: &SurfaceHit,
        light: Vec3,
        background: Cell,
        edge: f32,
        marks: bool,
    ) -> (u8, Rgb, Rgb) {
        let world = self.world;
        let Some(mat) = hit.material.and_then(|m| world.surface_material(m)) else {
            return (b'?', background.fg, background.bg);
        };
        let posed = self.posed.get(hit.object.index()).and_then(|p| p.as_ref());
        let local_normal = hit
            .part
            .zip(posed)
            .and_then(|(i, p)| p.local_normal(i, hit.normal));
        let curved_centre = hit.part.zip(posed).and_then(|(i, p)| p.curved_centre(i));
        mat.shade_filtered(
            hit,
            light,
            &CellShade {
                footprint: cell_footprint(self.camera),
                edge,
                // Rigged figures (characters) get no marks: their light
                // and pose change every step, and a two-glyph mix flips on
                // each change (texture boil); their form comes from the
                // form term and highlight shoulder instead.
                marks: marks && !is_rigged(self.world, hit.object),
                view: self.view,
                local_normal,
                curved_centre,
            },
        )
    }
}

/// World size of one cell (its taller side): the smallest texture detail a
/// cell can show.
fn cell_footprint(camera: &Camera) -> f32 {
    let d = camera.desc();
    d.char_aspect.max(1.0) / d.zoom
}

/// Box face for a world normal (v1 boxes are axis aligned).
fn face_of(n: Vec3) -> Face {
    if n.z > 0.5 {
        Face::Top
    } else if n.z < -0.5 {
        Face::Bottom
    } else if n.x.abs() >= n.y.abs() {
        Face::SideX
    } else {
        Face::SideY
    }
}

/// How many rays a cell gets in the coverage pass (ordered: more is denser).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Sampling {
    /// The depth pass's centre ray only.
    Centre,
    /// Centre + [`EDGE_SAMPLES`].
    Edge,
    /// Centre + [`THIN_SAMPLES`].
    Thin,
}

/// The surface a cell shows when no thin part owns it (see [`thin_owner`]),
/// from its samples (`samples[0]` = centre, then the 2×2 or 4×4 grid,
/// top-left first). The centre does not vote. Samples on a `hidden` part
/// (a thin part drawn in a neighbouring cell) are left out, unless every
/// sample is hidden.
///
/// The object most grid samples see wins (empty counts as one candidate);
/// ties go to the top-left sample. Votes are per object, not per part, so
/// a background split between two parts of one building does not lose to
/// a foreground post covering fewer samples.
///
/// The representative hit is the winner's centre sample if it has one,
/// else its first grid sample.
fn pick(
    samples: &[Option<SurfaceHit>],
    hidden: &impl Fn(&SurfaceHit) -> bool,
) -> Option<SurfaceHit> {
    let (centre, grid) = (samples[0], &samples[1..]);
    let all_hidden = grid.iter().all(|s| s.is_some_and(|h| hidden(&h)));
    let keep = |s: &SurfaceHit| all_hidden || !hidden(s);
    let rep = |same: &dyn Fn(&SurfaceHit) -> bool| {
        centre
            .filter(|c| same(c) && keep(c))
            .or_else(|| grid.iter().flatten().find(|s| same(s) && keep(s)).copied())
    };
    // Majority by object over the grid; ties go to the top-left sample's
    // object, a fixed corner, so both edges of a part use the same
    // threshold position.
    let voters: Vec<Option<crate::types::ObjectId>> = grid
        .iter()
        .filter(|s| s.is_none_or(|h| keep(&h)))
        .map(|s| s.map(|h| h.object))
        .collect();
    let votes = |k: Option<crate::types::ObjectId>| voters.iter().filter(|&&o| o == k).count();
    let mut best = *voters.first()?;
    for &o in &voters[1..] {
        if votes(o) > votes(best) {
            best = o;
        }
    }
    let best = best?;
    rep(&|s: &SurfaceHit| s.object == best)
}

/// Most samples whose light [`face_mix`] averages for one cell.
const FACE_MIX_SAMPLES: usize = 4;

/// Normals closer than this (cosine) count as one face for [`face_mix`].
const SAME_FACE_COS: f32 = 0.99;

/// When the cell's grid samples on `rep`'s part show more than one face
/// (normals differing by more than [`SAME_FACE_COS`]), the hits to average
/// over: `rep` plus up to [`FACE_MIX_SAMPLES`] − 1 of those samples,
/// spread evenly in grid order. `None` when the part shows one face here
/// (the usual case: a cell inside a wall or a roof is unchanged).
fn face_mix(rep: &SurfaceHit, grid: &[Option<SurfaceHit>]) -> Option<Vec<SurfaceHit>> {
    rep.part?;
    let same: Vec<SurfaceHit> = grid
        .iter()
        .flatten()
        .filter(|s| (s.object, s.part) == (rep.object, rep.part))
        .copied()
        .collect();
    if !same
        .iter()
        .any(|s| s.normal.dot(rep.normal) < SAME_FACE_COS)
    {
        return None;
    }
    let stride = same.len().div_ceil(FACE_MIX_SAMPLES - 1).max(1);
    let mut set = vec![*rep];
    set.extend(same.iter().step_by(stride).take(FACE_MIX_SAMPLES - 1));
    Some(set)
}

/// Offsets (cells) of the probe rays [`thin_owner`] casts through a cell
/// centre, vertically and horizontally: −1 to +1 in sixths.
const PROBE: [f32; 13] = {
    let mut o = [0.0; 13];
    let mut k = 0;
    while k < 13 {
        o[k] = -1.0 + k as f32 / 6.0;
        k += 1;
    }
    o
};

/// The thin part drawn in cell (`col`, `row`), if any. A thin part is a
/// line one cell wide at most: along a probe through the cell centre
/// (vertical, then horizontal) its hits span an interval, and the part owns
/// the cell when the interval's midpoint falls in this cell (`-0.5 ≤ m <
/// 0.5`). So each column (row) a bar crosses draws it in exactly one cell:
/// it never breaks up or doubles as it slides or turns by less than a cell,
/// whatever its width relative to the sample grid. Nearest owner wins.
/// Parts whose interval reaches a probe end are wider than this rule
/// resolves and are left to [`pick`]. Thin parts seen in the cell's
/// samples that own nothing here go to `losers`: they are drawn in a
/// neighbour. Deterministic: fixed rays, no state between frames.
fn thin_owner(
    scene: &VisualScene<'_>,
    rays: &CellRays,
    (col, row): (u16, u16),
    samples: &[Option<SurfaceHit>],
    is_thin: &impl Fn(&SurfaceHit) -> bool,
    (cand, tests): (&[usize], &mut u64),
    losers: &mut Vec<(crate::types::ObjectId, u16)>,
) -> Option<SurfaceHit> {
    let key = |h: &SurfaceHit| (h.object, h.part.unwrap_or(NO_PART));
    let mut best: Option<SurfaceHit> = None;
    let mut owners: Vec<(crate::types::ObjectId, u16)> = Vec::new();
    let mut wide: Vec<(crate::types::ObjectId, u16)> = Vec::new();
    for vertical in [true, false] {
        let hits = PROBE.map(|o| {
            let (dx, dy) = if vertical { (0.0, o) } else { (o, 0.0) };
            scene.nearest_of(
                cand.iter().copied(),
                rays.origin_at(col, row, dx, dy),
                rays.dir,
                tests,
            )
        });
        let mut done: Vec<(crate::types::ObjectId, u16)> = Vec::new();
        for h in hits.iter().flatten().filter(|h| is_thin(h)) {
            let k = key(h);
            if done.contains(&k) {
                continue;
            }
            done.push(k);
            let on = |s: &Option<SurfaceHit>| s.is_some_and(|s| key(&s) == k);
            let lo = hits.iter().position(on).unwrap_or(0);
            let hi = hits.iter().rposition(on).unwrap_or(0);
            if lo == 0 || hi == PROBE.len() - 1 {
                wide.push(k);
                continue;
            }
            let mid = (PROBE[lo] + PROBE[hi]) * 0.5;
            if !(-0.5..0.5).contains(&mid) {
                losers.push(k);
                continue;
            }
            owners.push(k);
            // Shade at the part's sample nearest the cell centre.
            let near = (lo..=hi)
                .filter(|&j| on(&hits[j]))
                .min_by(|&a, &b| PROBE[a].abs().total_cmp(&PROBE[b].abs()))
                .and_then(|j| hits[j]);
            if let Some(n) = near {
                if best.is_none_or(|b| n.t < b.t) {
                    best = Some(n);
                }
            }
        }
    }
    // Thin parts only in the grid samples (not on the centre lines) are
    // drawn where their midpoint is, not here.
    for s in samples.iter().flatten().filter(|s| is_thin(s)) {
        if !losers.contains(&key(s)) {
            losers.push(key(s));
        }
    }
    losers.retain(|k| !owners.contains(k) && !wide.contains(k));
    best
}

/// Depth break (world units along the view ray) that makes an outline.
/// Below it, neighbouring surfaces touch (a wall meeting the ground, a
/// stone on a path) and get no outline.
const SILHOUETTE_GAP: f32 = 0.35;

/// Outline signal for a cell whose surface is at depth `t`, from the
/// cell's own grid samples and its four neighbours' centre-ray depths (the
/// ring outside the frame is cast too, so a cell's outline does not depend
/// on where the frame border falls); see [`ProcMaterial::shade_filtered`]'s
/// `edge`. The share of depths more than [`SILHOUETTE_GAP`] farther (or
/// empty) gives a positive rim, the share that much nearer a negative
/// halo, each doubled and capped at 1. Only 3D ray depths are read; no
/// frame colour is.
///
/// [`ProcMaterial::shade_filtered`]: crate::shading::ProcMaterial
fn silhouette_edge(grid: &[Option<SurfaceHit>], neighbours: [f32; 4], t: f32) -> f32 {
    let depths = grid
        .iter()
        .map(|s| s.map_or(f32::INFINITY, |s| s.t))
        .chain(neighbours);
    let (mut behind, mut front, mut n) = (0.0f32, 0.0f32, 0.0f32);
    for d in depths {
        n += 1.0;
        if d > t + SILHOUETTE_GAP {
            behind += 1.0;
        } else if d < t - SILHOUETTE_GAP {
            front += 1.0;
        }
    }
    let n = n.max(1.0);
    if front > 0.0 {
        -(2.0 * front / n).min(1.0)
    } else {
        (2.0 * behind / n).min(1.0)
    }
}

/// Coverage pass (visual worlds only): cells on a silhouette or part
/// boundary (a 4-neighbour shows a different object or part) get
/// [`EDGE_SAMPLES`], cells near a thin part get [`THIN_SAMPLES`]; [`pick`]
/// chooses the surface. The winning surface is shaded once into the cell;
/// nothing larger than the cell's own samples is kept. Returns the cells it
/// shaded.
fn coverage_pass(
    scene: &VisualScene<'_>,
    rays: &CellRays,
    parts: &[u16],
    background: Cell,
    frame: &mut CharacterFrame,
    stats: &mut RenderStats,
) -> Vec<bool> {
    let grid = frame.size();
    let (w, h) = (usize::from(grid.width), usize::from(grid.height));
    let mut want = vec![Sampling::Centre; w * h];
    // Thin parts by projected size; bit i of thin[e] = part i of entity e.
    let mut thin = vec![0u64; scene.posed.len()];
    for (slot, posed) in thin.iter_mut().zip(&scene.posed) {
        let Some(posed) = posed else { continue };
        for (i, b) in posed.solid_part_boxes() {
            let (lo, hi) = projected(scene.camera, &b, grid);
            let size = hi - lo;
            // A band: a plate whose thickness spans less than one cell on
            // screen (a belt line, a trim strip) is thin there too, though
            // its projected box is large.
            let band = posed.thin_axis(i).is_some_and(|a| {
                let (p0, p1) = (
                    scene.camera.project(Vec3::ZERO, grid),
                    scene.camera.project(a, grid),
                );
                let d = p1 - p0;
                d.x.abs().max(d.y.abs()) < BAND_CELLS
            }) && size.x * size.y <= BAND_MAX_AREA;
            if (size.x.min(size.y) >= THIN_CELLS && !band) || !posed.is_elongated(i, THIN_ASPECT) {
                continue;
            }
            *slot |= 1 << i;
            if let Some((cols, rows)) = covered_cells(scene.camera, &b, grid) {
                let r0 = usize::from(rows.start).saturating_sub(1);
                let r1 = (usize::from(rows.end) + 1).min(h);
                let c0 = usize::from(cols.start).saturating_sub(1);
                let c1 = (usize::from(cols.end) + 1).min(w);
                for r in r0..r1 {
                    want[r * w + c0..r * w + c1].fill(Sampling::Thin);
                }
            }
        }
    }
    // Silhouettes and part boundaries. Keys live on a grid one cell larger
    // on every side; the ring outside the frame is filled by casting those
    // cells' centre rays, so the choice of sampled cells depends only on
    // the world and the cell, never on where the frame border falls (a
    // one-cell pan still shifts the frame by exactly one cell).
    let mut tests = 0u64;
    let (ew, eh) = (w + 2, h + 2);
    let mut keys = vec![(None, NO_PART); ew * eh];
    // Centre depth of every cell and of the ring, for outlines.
    let mut depths = vec![f32::INFINITY; ew * eh];
    {
        let cells = frame.cells();
        for r in 0..h {
            for c in 0..w {
                keys[(r + 1) * ew + c + 1] = (cells[r * w + c].object, parts[r * w + c]);
                depths[(r + 1) * ew + c + 1] = cells[r * w + c].depth;
            }
        }
    }
    for er in 0..eh {
        for ec in 0..ew {
            if er != 0 && er != eh - 1 && ec != 0 && ec != ew - 1 {
                continue;
            }
            let (c, dx) = match ec {
                0 => (0, -1.0),
                _ if ec == ew - 1 => (w - 1, 1.0),
                _ => (ec - 1, 0.0),
            };
            let (r, dy) = match er {
                0 => (0, -1.0),
                _ if er == eh - 1 => (h - 1, 1.0),
                _ => (er - 1, 0.0),
            };
            let origin = rays.origin_at(c as u16, r as u16, dx, dy);
            let hit = scene.nearest(origin, rays.dir, &mut tests);
            keys[er * ew + ec] = hit.map_or((None, NO_PART), |h| {
                (Some(h.object), h.part.unwrap_or(NO_PART))
            });
            depths[er * ew + ec] = hit.map_or(f32::INFINITY, |h| h.t);
        }
    }
    for r in 0..h {
        for c in 0..w {
            let e = (r + 1) * ew + c + 1;
            let k = keys[e];
            if keys[e - 1] != k || keys[e + 1] != k || keys[e - ew] != k || keys[e + ew] != k {
                let n = &mut want[r * w + c];
                *n = (*n).max(Sampling::Edge);
            }
        }
    }

    let mut done = vec![false; w * h];
    let is_thin = |hit: &SurfaceHit| {
        hit.part.is_some_and(|p| {
            p < 64
                && thin
                    .get(hit.object.index())
                    .is_some_and(|m| m & (1 << p) != 0)
        })
    };
    let cells = frame.cells_mut();
    let mut losers = Vec::new();
    let mut cand: Vec<usize> = Vec::new();
    let rects: Vec<Option<(Vec3, Vec3)>> = scene
        .entities
        .iter()
        .map(|e| scene.bounds[e.id.index()].map(|b| projected(scene.camera, &b, grid)))
        .collect();
    for i in (0..w * h).filter(|&i| want[i] != Sampling::Centre) {
        if tests > MAX_COVERAGE_TESTS {
            break;
        }
        let (col, row) = ((i % w) as u16, (i / w) as u16);
        let offsets: &[(f32, f32)] = match want[i] {
            Sampling::Thin => &THIN_SAMPLES,
            _ => &EDGE_SAMPLES,
        };
        let mut buf: [Option<SurfaceHit>; 1 + THIN_SAMPLES.len()] = [None; 1 + THIN_SAMPLES.len()];
        // Entities whose projected bounds reach this cell's samples and
        // probes (one cell around it): the others cannot be hit, so
        // testing only these gives the same hits for fewer tests.
        let (cf, rf) = (f32::from(col), f32::from(row));
        cand.clear();
        cand.extend(rects.iter().enumerate().filter_map(|(k, r)| {
            r.filter(|(lo, hi)| {
                lo.x <= cf + 2.0 && hi.x >= cf - 1.0 && lo.y <= rf + 2.0 && hi.y >= rf - 1.0
            })
            .map(|_| k)
        }));
        buf[0] = scene.nearest_of(
            cand.iter().copied(),
            rays.origin(col, row),
            rays.dir,
            &mut tests,
        );
        for (slot, &(dx, dy)) in buf[1..].iter_mut().zip(offsets) {
            *slot = scene.nearest_of(
                cand.iter().copied(),
                rays.origin_at(col, row, dx, dy),
                rays.dir,
                &mut tests,
            );
        }
        let samples = &buf[..1 + offsets.len()];
        losers.clear();
        let owner = if want[i] == Sampling::Thin {
            thin_owner(
                scene,
                rays,
                (col, row),
                samples,
                &is_thin,
                (&cand, &mut tests),
                &mut losers,
            )
        } else {
            None
        };
        let hidden =
            |s: &SurfaceHit| is_thin(s) && losers.contains(&(s.object, s.part.unwrap_or(NO_PART)));
        let rep = owner.or_else(|| pick(samples, &hidden));
        let cell = &mut cells[i];
        match rep {
            None => {
                *cell = Cell {
                    depth: f32::INFINITY,
                    object: None,
                    ..background
                };
            }
            Some(mut hit) => {
                let same_v1 = hit.part.is_none() && cell.object == Some(hit.object);
                // Thin parts shade with a view-facing normal (see
                // `Posed::thin_normal`), so their edge glyphs hold on pans.
                if is_thin(&hit) {
                    if let Some(n) = scene
                        .posed
                        .get(hit.object.index())
                        .and_then(|p| p.as_ref())
                        .zip(hit.part)
                        .and_then(|(p, i)| p.thin_normal(i, rays.dir, THIN_ASPECT))
                    {
                        hit.normal = n;
                    }
                }
                if !same_v1 {
                    // Thin parts (one to three cells wide) show no marks:
                    // a bar has no room for them, and a threshold sweeping
                    // along it flips glyphs on sub-cell motion.
                    let thin = is_thin(&hit);
                    let e = (usize::from(row) + 1) * ew + usize::from(col) + 1;
                    let around = [depths[e - 1], depths[e + 1], depths[e - ew], depths[e + ew]];
                    let edge = silhouette_edge(&samples[1..], around, hit.t);
                    let faces = if thin {
                        None
                    } else {
                        face_mix(&hit, &samples[1..])
                    };
                    (cell.glyph, cell.fg, cell.bg) = match faces {
                        Some(set) => {
                            // The cell spans several faces of one part
                            // (a trim's top and end, a curve's turn): light
                            // and normal are the mean over those faces'
                            // samples, so a sub-cell face sliding under the
                            // centre ray does not flip the glyph each step.
                            let n = set.len() as f32;
                            let light = set.iter().map(|s| scene.light(s)).sum::<Vec3>() / n;
                            let normal = set.iter().map(|s| s.normal).sum::<Vec3>();
                            let mut mixed = hit;
                            mixed.normal = normal.try_normalize().unwrap_or(hit.normal);
                            scene.shade_lit(&mixed, light, background, edge, !thin)
                        }
                        None => scene.shade(&hit, background, edge, !thin),
                    };
                }
                cell.depth = hit.t;
                cell.object = Some(hit.object);
            }
        }
        done[i] = true;
    }
    stats.ray_tests += tests;
    done
}

/// Shades every visual cell the coverage pass left alone from its centre
/// hit, so lights are evaluated once per visible cell.
fn shade_visual_cells(
    scene: &VisualScene<'_>,
    rays: &CellRays,
    done: &[bool],
    background: Cell,
    frame: &mut CharacterFrame,
) {
    let grid = frame.size();
    let width = usize::from(grid.width);
    let cells = frame.cells_mut();
    for (entity, posed) in scene.entities.iter().zip(&scene.posed) {
        let Some(posed) = posed else {
            continue;
        };
        let Some((cols, rows)) =
            scene.bounds[entity.id.index()].and_then(|b| covered_cells(scene.camera, &b, grid))
        else {
            continue;
        };
        for row in rows {
            for col in cols.clone() {
                let i = usize::from(row) * width + usize::from(col);
                let cell = &mut cells[i];
                if done[i] || cell.object != Some(entity.id) {
                    continue;
                }
                let origin = rays.origin(col, row);
                let Some(hit) = posed.hit(origin, rays.dir, f32::NEG_INFINITY, f32::INFINITY)
                else {
                    continue;
                };
                (cell.glyph, cell.fg, cell.bg) = scene.shade(&hit, background, 0.0, true);
            }
        }
    }
}

/// Words in the visible-object bitset: one bit per possible entity.
const VISIBLE_WORDS: usize = Limits::HARD.max_entities.div_ceil(64);

/// Fills `cells_hit` and `visible_objects` from the finished frame, using a
/// stack bitset (12.5 KiB) so no heap allocation happens.
fn count_visible(cells: &[Cell], stats: &mut RenderStats) {
    let mut seen = [0u64; VISIBLE_WORDS];
    for id in cells.iter().filter_map(|c| c.object) {
        stats.cells_hit += 1;
        let (word, bit) = (id.index() / 64, id.index() % 64);
        if let Some(w) = seen.get_mut(word) {
            if *w & (1 << bit) == 0 {
                *w |= 1 << bit;
                stats.visible_objects += 1;
            }
        }
    }
}

/// Cell rectangle `[col0, col1) × [row0, row1)` covering the box's projected
/// corners, clamped to the grid; `None` when empty. It holds every cell whose
/// centre lies inside the projected hull (plus a margin); the slab test
/// decides the actual hit.
fn covered_cells(camera: &Camera, aabb: &Aabb, grid: GridSize) -> Option<(Range<u16>, Range<u16>)> {
    let (lo, hi) = projected(camera, aabb, grid);
    // `as` saturates; coordinates are finite because World validates them.
    let clamp = |v: f32, max: u16| (v as i64).clamp(0, i64::from(max)) as u16;
    let cols = clamp(lo.x.floor(), grid.width)..clamp(hi.x.floor() + 1.0, grid.width);
    let rows = clamp(lo.y.floor(), grid.height)..clamp(hi.y.floor() + 1.0, grid.height);
    (!cols.is_empty() && !rows.is_empty()).then_some((cols, rows))
}

/// Fractional (col, row, depth) bounds of the box's 8 projected corners.
fn projected(camera: &Camera, aabb: &Aabb, grid: GridSize) -> (Vec3, Vec3) {
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = Vec3::splat(f32::NEG_INFINITY);
    for corner in aabb.corners() {
        let p = camera.project(corner, grid);
        lo = lo.min(p);
        hi = hi.max(p);
    }
    (lo, hi)
}

/// The camera's cell rays with the basis computed once per frame.
///
/// Origins use the same formula as [`Camera::cell_ray`] (design.md §4).
struct CellRays {
    target: Vec3,
    right: Vec3,
    up: Vec3,
    dir: Vec3,
    inv: Vec3,
    half_width: f32,
    half_height: f32,
    zoom: f32,
    char_aspect: f32,
}

impl CellRays {
    fn new(camera: &Camera, grid: GridSize) -> Self {
        let b = camera.basis();
        let d = camera.desc();
        Self {
            target: d.target,
            right: b.right,
            up: b.up,
            dir: b.forward,
            inv: b.forward.recip(),
            half_width: f32::from(grid.width) * 0.5,
            half_height: f32::from(grid.height) * 0.5,
            zoom: d.zoom,
            char_aspect: d.char_aspect,
        }
    }

    fn origin(&self, col: u16, row: u16) -> Vec3 {
        // Same expression order as `Camera::cell_ray`, so origins are bit-identical.
        let sx = (f32::from(col) + 0.5 - self.half_width) / self.zoom;
        let sy = -(f32::from(row) + 0.5 - self.half_height) * self.char_aspect / self.zoom;
        self.target + self.right * sx + self.up * sy
    }

    /// Origin of a sub-sample ray at (`dx`, `dy`) cells from the centre of
    /// cell (`col`, `row`), `dy` positive = down.
    fn origin_at(&self, col: u16, row: u16, dx: f32, dy: f32) -> Vec3 {
        let sx = (f32::from(col) + 0.5 + dx - self.half_width) / self.zoom;
        let sy = -(f32::from(row) + 0.5 + dy - self.half_height) * self.char_aspect / self.zoom;
        self.target + self.right * sx + self.up * sy
    }

    /// Entry depth and entered face of the cell's line `origin + t·dir`
    /// (t over all reals) through `aabb`, or `None` on a miss. Hit when
    /// `t_near <= t_far + HIT_EPSILON`; entry-axis ties within `HIT_EPSILON`
    /// resolve by face priority Top > SideX > SideY > Bottom.
    fn hit(&self, col: u16, row: u16, aabb: &Aabb) -> Option<(f32, Face)> {
        let origin = self.origin(col, row);
        let mut near = [f32::NEG_INFINITY; 3];
        let mut far = f32::INFINITY;
        for axis in 0..3 {
            let (o, lo, hi) = (origin[axis], aabb.min[axis], aabb.max[axis]);
            if self.dir[axis].abs() < PARALLEL_EPSILON {
                // (Near-)parallel to this slab: inside it (with slack) or a miss.
                if o < lo - HIT_EPSILON || o > hi + HIT_EPSILON {
                    return None;
                }
                continue;
            }
            let (t1, t2) = ((lo - o) * self.inv[axis], (hi - o) * self.inv[axis]);
            near[axis] = t1.min(t2);
            far = far.min(t1.max(t2));
        }
        let t_near = near[0].max(near[1]).max(near[2]);
        if t_near > far + HIT_EPSILON {
            return None;
        }
        let on = |axis: usize| near[axis] >= t_near - HIT_EPSILON;
        // Entering the Z slab while looking down crosses the top face.
        let looking_down = self.dir.z < 0.0;
        let face = if looking_down && on(2) {
            Face::Top
        } else if on(0) {
            Face::SideX
        } else if on(1) {
            Face::SideY
        } else if looking_down {
            Face::Top
        } else {
            Face::Bottom
        };
        Some((t_near, face))
    }
}
