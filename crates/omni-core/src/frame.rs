//! `CharacterFrame`: the primary render product.
//!
//! Owner: W1 core-render. Frozen in P0: every `pub` item and signature.
//! With the `serde` feature the frame derives `Serialize` for JSON export
//! (empty cells have `depth = +inf`, which serde_json writes as `null`).

use crate::error::CoreError;
use crate::material::is_printable_ascii;
use crate::types::{GridSize, ObjectId, Rgb};

/// Largest width or height of a character grid.
pub const MAX_GRID_DIM: u16 = 1024;

/// One character cell.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Cell {
    /// Printable ASCII glyph (space = empty).
    pub glyph: u8,
    /// Foreground colour.
    pub fg: Rgb,
    /// Background colour.
    pub bg: Rgb,
    /// Ray depth of the visible surface; `f32::INFINITY` when empty.
    pub depth: f32,
    /// Visible object, if any.
    pub object: Option<ObjectId>,
}

impl Cell {
    /// Empty cell: space, given colours, infinite depth, no object.
    pub const fn empty(fg: Rgb, bg: Rgb) -> Self {
        Self {
            glyph: b' ',
            fg,
            bg,
            depth: f32::INFINITY,
            object: None,
        }
    }
}

/// Grid of cells, row-major, row 0 at the top.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct CharacterFrame {
    size: GridSize,
    cells: Vec<Cell>,
}

impl CharacterFrame {
    /// Frame of `size` filled with black empty cells.
    ///
    /// # Errors
    /// [`CoreError::InvalidGridSize`] when a side is 0 or above [`MAX_GRID_DIM`].
    pub fn new(size: GridSize) -> Result<Self, CoreError> {
        if size.width == 0
            || size.height == 0
            || size.width > MAX_GRID_DIM
            || size.height > MAX_GRID_DIM
        {
            return Err(CoreError::InvalidGridSize {
                width: size.width.into(),
                height: size.height.into(),
            });
        }
        Ok(Self {
            size,
            cells: vec![Cell::empty(Rgb::default(), Rgb::default()); size.cell_count()],
        })
    }

    /// Grid size.
    pub fn size(&self) -> GridSize {
        self.size
    }

    /// All cells, row-major.
    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    /// Mutable cells, row-major (renderer use).
    pub fn cells_mut(&mut self) -> &mut [Cell] {
        &mut self.cells
    }

    /// Cell at (`col`, `row`), if inside the grid.
    pub fn cell(&self, col: u16, row: u16) -> Option<&Cell> {
        if col >= self.size.width || row >= self.size.height {
            return None;
        }
        self.cells
            .get(row as usize * self.size.width as usize + col as usize)
    }

    /// Sets every cell to `cell`.
    pub fn clear(&mut self, cell: Cell) {
        self.cells.fill(cell);
    }

    /// Glyph rows joined with `\n` (one after every row). Deterministic.
    ///
    /// A glyph outside printable ASCII (only possible through
    /// [`CharacterFrame::cells_mut`]) is written as `?`, so the text is
    /// always printable ASCII plus newlines.
    pub fn to_text(&self) -> String {
        let width = usize::from(self.size.width);
        let mut out = String::with_capacity(self.cells.len() + usize::from(self.size.height));
        for row in self.cells.chunks_exact(width) {
            out.extend(row.iter().map(|c| {
                if is_printable_ascii(c.glyph) {
                    char::from(c.glyph)
                } else {
                    '?'
                }
            }));
            out.push('\n');
        }
        out
    }
}
