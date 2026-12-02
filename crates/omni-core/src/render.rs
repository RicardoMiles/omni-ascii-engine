//! Per-cell visibility: projected cell rect per entity, per-cell ray/AABB
//! depth test, face → material style.
//!
//! Owner: W1 core-render. Frozen in P0: the `pub` items and the `render`
//! signature. Algorithm: design.md §5, ADR 0002.

use std::ops::Range;

use crate::camera::Camera;
use crate::frame::{Cell, CharacterFrame};
use crate::types::{Aabb, Face, GridSize, Vec3};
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
/// [`DEPTH_EPSILON`] going to the lower id. Allocates nothing. Work is
/// capped by [`MAX_RAY_TESTS`].
///
/// Per entity (design.md §5): project the 8 box corners, take the covering
/// cell rectangle, cast each covered cell's centre ray against the box with
/// the slab method and depth-test the entry point against the cell. The
/// frame's own cells are the depth buffer. Visibility depends only on 3D
/// geometry and ids, never on draw order.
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
    let cells = frame.cells_mut();

    for entity in world.entities() {
        let Some(material) = world.material(entity.material) else {
            continue;
        };
        let Some((cols, rows)) = covered_cells(camera, &entity.aabb, grid) else {
            continue;
        };
        let covered = (cols.len() * rows.len()) as u64;
        if stats.ray_tests + covered > MAX_RAY_TESTS {
            stats.truncated = true;
            break;
        }
        for row in rows {
            for col in cols.clone() {
                stats.ray_tests += 1;
                let Some((t, face)) = rays.hit(col, row, &entity.aabb) else {
                    continue;
                };
                let cell = &mut cells[usize::from(row) * width + usize::from(col)];
                let nearer = t < cell.depth - DEPTH_EPSILON;
                let tie_wins = (t - cell.depth).abs() <= DEPTH_EPSILON
                    && matches!(cell.object, Some(o) if entity.id < o);
                if nearer || tie_wins {
                    (cell.glyph, cell.fg, cell.bg) =
                        material.shade(face, palette, (background.fg, background.bg));
                    cell.depth = t;
                    cell.object = Some(entity.id);
                }
            }
        }
    }

    count_visible(frame.cells(), &mut stats);
    stats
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
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = Vec3::splat(f32::NEG_INFINITY);
    for corner in aabb.corners() {
        let p = camera.project(corner, grid);
        lo = lo.min(p);
        hi = hi.max(p);
    }
    // `as` saturates; coordinates are finite because World validates them.
    let clamp = |v: f32, max: u16| (v as i64).clamp(0, i64::from(max)) as u16;
    let cols = clamp(lo.x.floor(), grid.width)..clamp(hi.x.floor() + 1.0, grid.width);
    let rows = clamp(lo.y.floor(), grid.height)..clamp(hi.y.floor() + 1.0, grid.height);
    (!cols.is_empty() && !rows.is_empty()).then_some((cols, rows))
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
