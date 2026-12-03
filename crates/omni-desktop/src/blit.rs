//! Copies cached glyph tiles of a [`CharacterFrame`] into a pixel buffer.
//!
//! The only input is the frame: no world, camera or simulation state is
//! read here (ADR 0001/0003).

use omni_core::CharacterFrame;

use crate::glyphs::TileCache;

/// Pixel buffer geometry, `0x00RRGGBB` row-major.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Surface {
    /// Width in pixels.
    pub width: usize,
    /// Height in pixels.
    pub height: usize,
}

/// Fills `buf` with `clear`, then draws `frame` with its top-left cell at
/// `origin` (pixels). Cells past the buffer edge are clipped.
pub fn blit_frame(
    frame: &CharacterFrame,
    cache: &mut TileCache,
    buf: &mut [u32],
    surf: Surface,
    origin: (usize, usize),
    clear: u32,
) {
    debug_assert_eq!(buf.len(), surf.width * surf.height);
    buf.fill(clear);
    let (cw, ch) = (cache.atlas().cell_w(), cache.atlas().cell_h());
    let (ox, oy) = origin;
    let cols = usize::from(frame.size().width);
    for (row, cells) in frame.cells().chunks_exact(cols).enumerate() {
        let y0 = oy + row * ch;
        if y0 >= surf.height {
            break;
        }
        let tile_rows = ch.min(surf.height - y0);
        for (col, cell) in cells.iter().enumerate() {
            let x0 = ox + col * cw;
            if x0 >= surf.width {
                break;
            }
            let w = cw.min(surf.width - x0);
            let tile = cache.tile(cell);
            for ty in 0..tile_rows {
                let dst = (y0 + ty) * surf.width + x0;
                buf[dst..dst + w].copy_from_slice(&tile[ty * cw..ty * cw + w]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glyphs::{pack, GlyphAtlas};
    use omni_core::{Cell, GridSize, Rgb};

    fn cache() -> TileCache {
        TileCache::new(GlyphAtlas::bundled(16.0, 2.0).unwrap())
    }

    fn frame(w: u16, h: u16) -> CharacterFrame {
        let mut f = CharacterFrame::new(GridSize::new(w, h)).unwrap();
        let red = Rgb::new(255, 0, 0);
        let blue = Rgb::new(0, 0, 255);
        f.clear(Cell::empty(red, Rgb::default()));
        // Cell (1, 0): '#' red on blue.
        f.cells_mut()[1] = Cell {
            glyph: b'#',
            ..Cell::empty(red, blue)
        };
        f
    }

    #[test]
    fn cells_land_on_their_tiles() {
        let mut c = cache();
        let f = frame(3, 2);
        let surf = Surface {
            width: 30,
            height: 40,
        };
        let mut buf = vec![0xDEADBEEF; 30 * 40];
        blit_frame(&f, &mut c, &mut buf, surf, (0, 0), 0x123456);
        let tile = c.tile(&f.cells()[1]).to_vec();
        for y in 0..20 {
            assert_eq!(&buf[y * 30 + 10..y * 30 + 20], &tile[y * 10..y * 10 + 10]);
            assert!(buf[y * 30..y * 30 + 10].iter().all(|&p| p == 0));
        }
        assert!(!buf.contains(&0xDEADBEEF), "every pixel is written");
        assert!(
            !buf.contains(&0x123456),
            "no margin when the grid fits exactly"
        );
    }

    #[test]
    fn origin_centres_grid_inside_margins() {
        let mut c = cache();
        let f = frame(3, 2);
        // Grid is 30x40 px, drawn at (5, 5) in a 40x50 surface.
        let surf = Surface {
            width: 40,
            height: 50,
        };
        let mut buf = vec![0xDEADBEEF; 40 * 50];
        blit_frame(&f, &mut c, &mut buf, surf, (5, 5), 0x123456);
        let tile = c.tile(&f.cells()[1]).to_vec();
        for y in 0..20 {
            let r = (5 + y) * 40;
            assert_eq!(&buf[r + 15..r + 25], &tile[y * 10..y * 10 + 10]);
            assert_eq!(buf[r + 4], 0x123456, "left margin");
            assert_eq!(buf[r + 35], 0x123456, "right margin");
        }
        assert!(buf[..5 * 40].iter().all(|&p| p == 0x123456), "top margin");
        assert!(
            buf[45 * 40..].iter().all(|&p| p == 0x123456),
            "bottom margin"
        );
        assert!(!buf.contains(&0xDEADBEEF));
    }

    #[test]
    fn margins_use_clear_colour_and_edges_clip() {
        let mut c = cache();
        let f = frame(3, 2);
        let surf = Surface {
            width: 35,
            height: 45,
        };
        let mut buf = vec![0xDEADBEEF; 35 * 45];
        blit_frame(&f, &mut c, &mut buf, surf, (0, 0), 0x123456);
        assert!(buf[30..35].iter().all(|&p| p == 0x123456));
        assert!(buf[40 * 35..].iter().all(|&p| p == 0x123456));
        // Smaller than the grid: clipped without panicking.
        let surf = Surface {
            width: 15,
            height: 7,
        };
        let mut buf = vec![0xDEADBEEF; 15 * 7];
        blit_frame(&f, &mut c, &mut buf, surf, (0, 0), 0x123456);
        assert!(!buf.contains(&0xDEADBEEF));
        assert_eq!(
            buf[10],
            pack(Rgb::new(0, 0, 255)),
            "clipped tile keeps its bg"
        );
    }
}
