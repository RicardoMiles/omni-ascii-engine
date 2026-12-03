//! Window fit: which glyph cell size shows the whole character grid in a
//! window, and where the grid sits inside it.
//!
//! Pure integer maths, no window. The grid is never cropped while a cell of
//! at least [`MIN_CELL_W`] pixels fits; spare pixels become centred margins
//! (letterbox / pillarbox). Window size only picks the cell's pixel size:
//! camera and world coordinates are never touched here.

/// Smallest cell width (physical px) the viewer draws. Below this glyphs are
/// unreadable; the window's minimum size keeps it reachable.
pub const MIN_CELL_W: usize = 3;

/// Cell height for `cell_w`, so the cell's pixel aspect (h/w) matches the
/// camera's `char_aspect` as closely as whole pixels allow.
pub fn cell_h_for(cell_w: usize, char_aspect: f32) -> usize {
    (cell_w as f32 * char_aspect).round().max(1.0) as usize
}

/// Placement of the grid in a pixel surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fit {
    /// Cell width in physical pixels.
    pub cell_w: usize,
    /// Cell height in physical pixels.
    pub cell_h: usize,
    /// Left margin in pixels.
    pub x0: usize,
    /// Top margin in pixels.
    pub y0: usize,
}

impl Fit {
    /// Grid size in pixels for `cols` x `rows` cells.
    pub fn grid_px(&self, cols: usize, rows: usize) -> (usize, usize) {
        (cols * self.cell_w, rows * self.cell_h)
    }
}

/// Largest cell width in `MIN_CELL_W..=max_cell_w` whose `cols` x `rows`
/// grid fits a `win_w` x `win_h` surface, centred. If not even
/// [`MIN_CELL_W`] fits, uses it at the top-left (the caller clips; the
/// window's minimum size prevents this).
pub fn fit_grid(
    win_w: usize,
    win_h: usize,
    cols: usize,
    rows: usize,
    char_aspect: f32,
    max_cell_w: usize,
) -> Fit {
    let max_cell_w = max_cell_w.max(MIN_CELL_W);
    let fits = |cw: usize| cols * cw <= win_w && rows * cell_h_for(cw, char_aspect) <= win_h;
    let cell_w = (MIN_CELL_W..=max_cell_w)
        .rev()
        .find(|&cw| fits(cw))
        .unwrap_or(MIN_CELL_W);
    let cell_h = cell_h_for(cell_w, char_aspect);
    Fit {
        cell_w,
        cell_h,
        x0: win_w.saturating_sub(cols * cell_w) / 2,
        y0: win_h.saturating_sub(rows * cell_h) / 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_window_has_no_margin() {
        let f = fit_grid(1600, 1800, 160, 90, 2.0, 10);
        assert_eq!(
            f,
            Fit {
                cell_w: 10,
                cell_h: 20,
                x0: 0,
                y0: 0
            }
        );
    }

    #[test]
    fn short_window_shrinks_cells_instead_of_cropping_rows() {
        // 160x90 at 10x20 needs 1800 px; the window is only 1400 tall.
        let f = fit_grid(1600, 1400, 160, 90, 2.0, 10);
        let (w, h) = f.grid_px(160, 90);
        assert!(h <= 1400 && w <= 1600, "whole grid visible: {w}x{h}");
        assert_eq!((f.cell_w, f.cell_h), (7, 14));
        assert_eq!((f.x0, f.y0), (240, 70));
    }

    #[test]
    fn large_window_is_capped_and_centred() {
        let f = fit_grid(3000, 2500, 160, 90, 2.0, 10);
        assert_eq!((f.cell_w, f.cell_h), (10, 20));
        assert_eq!((f.x0, f.y0), (700, 350));
    }

    #[test]
    fn narrow_window_pillarboxes_by_width() {
        let f = fit_grid(1000, 2000, 160, 90, 2.0, 10);
        assert_eq!(f.cell_w, 6);
        assert_eq!(f.grid_px(160, 90), (960, 1080));
        assert_eq!((f.x0, f.y0), (20, 460));
    }

    #[test]
    fn every_fit_keeps_aspect_and_is_the_largest() {
        for aspect in [1.5f32, 2.0, 2.2] {
            for (w, h) in [(800, 600), (1280, 800), (2560, 1600), (3456, 2234)] {
                let f = fit_grid(w, h, 160, 90, aspect, 40);
                assert_eq!(f.cell_h, cell_h_for(f.cell_w, aspect));
                let (gw, gh) = f.grid_px(160, 90);
                if f.cell_w > MIN_CELL_W {
                    assert!(gw <= w && gh <= h, "{aspect} {w}x{h}");
                    let bigger = f.cell_w + 1;
                    assert!(
                        f.cell_w == 40 || 160 * bigger > w || 90 * cell_h_for(bigger, aspect) > h
                    );
                }
                // Centred: the two margins differ by at most one pixel.
                assert_eq!(f.x0 * 2 + gw.min(w) + w.saturating_sub(gw) % 2, w);
                assert_eq!(f.y0 * 2 + gh.min(h) + h.saturating_sub(gh) % 2, h);
            }
        }
    }

    #[test]
    fn tiny_window_falls_back_to_minimum_cell() {
        let f = fit_grid(100, 50, 160, 90, 2.0, 10);
        assert_eq!((f.cell_w, f.x0, f.y0), (MIN_CELL_W, 0, 0));
        assert_eq!(fit_grid(0, 0, 160, 90, 2.0, 0).cell_w, MIN_CELL_W);
    }
}
