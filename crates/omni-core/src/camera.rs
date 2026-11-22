//! Orthographic camera with a basis derived from yaw/pitch.
//!
//! Owner: W1 core-render. Frozen in P0: every `pub` item and signature.
//! Construction, basis, pan, zoom and reset are real so front-ends can be
//! built now; `cell_ray` and `project` follow design.md §4.

use crate::error::CoreError;
use crate::types::{GridSize, Ray, Vec3};

/// Smallest zoom (columns per world unit).
pub const MIN_ZOOM: f32 = 0.25;
/// Largest zoom (columns per world unit).
pub const MAX_ZOOM: f32 = 64.0;
/// Default yaw: 45° (looking toward +X +Y).
pub const DEFAULT_YAW: f32 = std::f32::consts::FRAC_PI_4;
/// Default pitch: atan(1/√2) ≈ 35.264° below the horizon.
pub const DEFAULT_PITCH: f32 = 0.615_479_7;
/// Default zoom (columns per world unit).
pub const DEFAULT_ZOOM: f32 = 4.0;
/// Default cell pixel height / width.
pub const DEFAULT_CHAR_ASPECT: f32 = 2.0;

/// Camera parameters; also the state `reset` returns to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraDesc {
    /// World point at the centre of the grid.
    pub target: Vec3,
    /// Rotation about +Z from +X, radians.
    pub yaw: f32,
    /// Angle below the horizon, radians, in (0, π/2].
    pub pitch: f32,
    /// Columns per world unit, clamped to [`MIN_ZOOM`]..=[`MAX_ZOOM`].
    pub zoom: f32,
    /// Cell pixel height / cell pixel width, in 0.5..=4.
    pub char_aspect: f32,
}

impl Default for CameraDesc {
    fn default() -> Self {
        Self {
            target: Vec3::ZERO,
            yaw: DEFAULT_YAW,
            pitch: DEFAULT_PITCH,
            zoom: DEFAULT_ZOOM,
            char_aspect: DEFAULT_CHAR_ASPECT,
        }
    }
}

/// Orthonormal camera basis in world space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Basis {
    /// Screen right.
    pub right: Vec3,
    /// Screen up.
    pub up: Vec3,
    /// View direction (into the screen).
    pub forward: Vec3,
}

/// Orthographic camera. Panning and zooming change only the camera.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    home: CameraDesc,
    current: CameraDesc,
}

impl Camera {
    /// Validates `desc` and makes it both the current and the reset state.
    ///
    /// # Errors
    /// [`CoreError::InvalidCamera`] naming the bad field.
    pub fn new(desc: CameraDesc) -> Result<Self, CoreError> {
        let bad = |field| Err(CoreError::InvalidCamera { field });
        if !desc.target.is_finite() || desc.target.abs().max_element() > crate::types::MAX_COORD {
            return bad("target");
        }
        if !desc.yaw.is_finite() {
            return bad("yaw");
        }
        if !(desc.pitch > 0.0 && desc.pitch <= std::f32::consts::FRAC_PI_2) {
            return bad("pitch");
        }
        if !(MIN_ZOOM..=MAX_ZOOM).contains(&desc.zoom) {
            return bad("zoom");
        }
        if !(0.5..=4.0).contains(&desc.char_aspect) {
            return bad("char_aspect");
        }
        Ok(Self {
            home: desc,
            current: desc,
        })
    }

    /// Current parameters.
    pub fn desc(&self) -> CameraDesc {
        self.current
    }

    /// Basis from the current yaw/pitch: `forward = (cos p cos y, cos p sin y, −sin p)`,
    /// `right = normalize(forward × Z)`, `up = right × forward`.
    pub fn basis(&self) -> Basis {
        let (sy, cy) = self.current.yaw.sin_cos();
        let (sp, cp) = self.current.pitch.sin_cos();
        let forward = Vec3::new(cp * cy, cp * sy, -sp);
        let right = forward.cross(Vec3::Z).normalize();
        let up = right.cross(forward);
        Basis { right, up, forward }
    }

    /// Moves the view by whole or fractional cells (`dy` positive = screen down).
    /// Non-finite deltas are ignored.
    pub fn pan(&mut self, dx_cells: f32, dy_cells: f32) {
        if !(dx_cells.is_finite() && dy_cells.is_finite()) {
            return;
        }
        let b = self.basis();
        let c = self.current;
        let delta = b.right * (dx_cells / c.zoom) - b.up * (dy_cells * c.char_aspect / c.zoom);
        let target = c.target + delta;
        if target.abs().max_element() <= crate::types::MAX_COORD {
            self.current.target = target;
        }
    }

    /// Multiplies zoom by `factor`, clamped to [`MIN_ZOOM`]..=[`MAX_ZOOM`].
    /// Non-finite or non-positive factors are ignored.
    pub fn zoom(&mut self, factor: f32) {
        if factor.is_finite() && factor > 0.0 {
            self.current.zoom = (self.current.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        }
    }

    /// Restores the parameters given to [`Camera::new`].
    pub fn reset(&mut self) {
        self.current = self.home;
    }

    /// Ray through the centre of cell (`col`, `row`), row 0 at the top
    /// (design.md §4).
    ///
    /// `origin = target + right·sx + up·sy` with
    /// `sx = (col + 0.5 − W/2) / zoom` and `sy = −(row + 0.5 − H/2) · char_aspect / zoom`;
    /// `dir = forward`. Depth `t` along the ray is signed (no near plane).
    pub fn cell_ray(&self, col: u16, row: u16, grid: GridSize) -> Ray {
        let b = self.basis();
        let c = self.current;
        let sx = (f32::from(col) + 0.5 - f32::from(grid.width) * 0.5) / c.zoom;
        let sy = -(f32::from(row) + 0.5 - f32::from(grid.height) * 0.5) * c.char_aspect / c.zoom;
        Ray {
            origin: c.target + b.right * sx + b.up * sy,
            dir: b.forward,
        }
    }

    /// Inverse of [`Camera::cell_ray`]: fractional `(col, row, depth)` of `p`.
    ///
    /// Cell `c` spans `[c, c + 1)`, so the centre of cell (`col`, `row`)
    /// projects to `(col + 0.5, row + 0.5)`. `depth` is the signed distance
    /// along `forward` from the plane through the target; smaller is closer.
    pub fn project(&self, p: Vec3, grid: GridSize) -> Vec3 {
        let b = self.basis();
        let c = self.current;
        let d = p - c.target;
        let col = d.dot(b.right) * c.zoom + f32::from(grid.width) * 0.5;
        let row = f32::from(grid.height) * 0.5 - d.dot(b.up) * c.zoom / c.char_aspect;
        Vec3::new(col, row, d.dot(b.forward))
    }
}
