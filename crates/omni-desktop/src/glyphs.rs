//! Glyph rasterisation and the pre-baked tile cache.
//!
//! fontdue rasterises each printable ASCII glyph once per pixel size into a
//! coverage mask the size of one character cell. A tile is that mask
//! blended once between a (fg, bg) pair into final `0x00RRGGBB` pixels, so
//! presenting a frame is only row copies of cached tiles (ADR 0003).

use std::collections::HashMap;

use fontdue::{Font, FontSettings};
use omni_core::{Cell, Rgb};

use crate::fit::cell_h_for;

/// The bundled font (JetBrains Mono 2.304, OFL-1.1; see `assets/fonts/SOURCE.md`).
pub const FONT_BYTES: &[u8] = include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf");

/// Parses the bundled font.
///
/// # Errors
/// Font parse failure.
pub fn bundled_font() -> Result<Font, String> {
    Font::from_bytes(FONT_BYTES, FontSettings::default()).map_err(|e| format!("font: {e}"))
}

/// Cell width in pixels of one advance of `font` at `px` (real glyph metrics).
pub fn cell_w_for_px(font: &Font, px: f32) -> usize {
    font.metrics('M', px).advance_width.round().max(1.0) as usize
}

/// First and last glyph the atlas covers (printable ASCII).
const FIRST_GLYPH: u8 = 0x20;
const LAST_GLYPH: u8 = 0x7E;
const GLYPH_COUNT: usize = (LAST_GLYPH - FIRST_GLYPH + 1) as usize;

/// Most tiles kept before the cache is emptied and refilled.
/// shortcut: clear-all instead of LRU; upgrade when scenes use more than
/// ~4k distinct (glyph, fg, bg) triples per frame.
pub const MAX_TILES: usize = 4096;

/// Coverage masks for every printable ASCII glyph at one cell size.
#[derive(Debug, Clone)]
pub struct GlyphAtlas {
    cell_w: usize,
    cell_h: usize,
    /// `GLYPH_COUNT` masks of `cell_w * cell_h` bytes, glyph-major.
    coverage: Vec<u8>,
}

impl GlyphAtlas {
    /// Loads the bundled font and rasterises it at `px` physical pixels.
    /// The cell is one advance wide and `round(width * char_aspect)` tall,
    /// so a cell's pixel aspect matches the camera's `char_aspect`.
    ///
    /// # Errors
    /// Font parse failure or a size that gives an empty cell.
    pub fn bundled(px: f32, char_aspect: f32) -> Result<Self, String> {
        Self::from_font(&bundled_font()?, px, char_aspect)
    }

    /// Rasterises `font` at `px` pixels (see [`GlyphAtlas::bundled`]).
    ///
    /// # Errors
    /// A size or aspect that gives an empty or oversized cell.
    pub fn from_font(font: &Font, px: f32, char_aspect: f32) -> Result<Self, String> {
        Self::with_cell(font, px, cell_w_for_px(font, px), char_aspect)
    }

    /// Rasterises `font` at the size whose advance is `cell_w` pixels, so the
    /// cell is exactly `cell_w` wide (used by the window fit).
    ///
    /// # Errors
    /// A width or aspect that gives an empty or oversized cell.
    pub fn for_cell_w(font: &Font, cell_w: usize, char_aspect: f32) -> Result<Self, String> {
        let per_px = font.metrics('M', 100.0).advance_width / 100.0;
        if !(per_px.is_finite() && per_px > 0.0) {
            return Err("font has no advance width".into());
        }
        Self::with_cell(font, cell_w as f32 / per_px, cell_w, char_aspect)
    }

    fn with_cell(font: &Font, px: f32, cell_w: usize, char_aspect: f32) -> Result<Self, String> {
        if !(px.is_finite() && (4.0..=256.0).contains(&px)) {
            return Err(format!("font size {px} px outside 4..=256"));
        }
        if !(char_aspect.is_finite() && (0.5..=4.0).contains(&char_aspect)) {
            return Err(format!("char aspect {char_aspect} outside 0.5..=4"));
        }
        let cell_w = cell_w.max(1);
        let cell_h = cell_h_for(cell_w, char_aspect);
        let line = font
            .horizontal_line_metrics(px)
            .ok_or("font has no horizontal line metrics")?;
        // Centre the font's line box vertically in the cell.
        let line_h = line.ascent - line.descent;
        let baseline = ((cell_h as f32 - line_h) / 2.0 + line.ascent).round() as i32;

        let tile_len = cell_w * cell_h;
        let mut coverage = vec![0u8; GLYPH_COUNT * tile_len];
        for (i, mask) in coverage.chunks_exact_mut(tile_len).enumerate() {
            let ch = char::from(FIRST_GLYPH + i as u8);
            let (m, bitmap) = font.rasterize(ch, px);
            let x0 = m.xmin + ((cell_w as f32 - m.advance_width) / 2.0).round() as i32;
            let y0 = baseline - (m.ymin + m.height as i32);
            for gy in 0..m.height {
                let y = y0 + gy as i32;
                if y < 0 || y >= cell_h as i32 {
                    continue;
                }
                for gx in 0..m.width {
                    let x = x0 + gx as i32;
                    if x < 0 || x >= cell_w as i32 {
                        continue;
                    }
                    let dst = &mut mask[y as usize * cell_w + x as usize];
                    *dst = (*dst).max(bitmap[gy * m.width + gx]);
                }
            }
        }
        Ok(Self {
            cell_w,
            cell_h,
            coverage,
        })
    }

    /// Cell width in pixels.
    pub fn cell_w(&self) -> usize {
        self.cell_w
    }

    /// Cell height in pixels.
    pub fn cell_h(&self) -> usize {
        self.cell_h
    }

    /// Coverage mask of `glyph`; non-printable bytes show as a space.
    pub fn mask(&self, glyph: u8) -> &[u8] {
        let g = if (FIRST_GLYPH..=LAST_GLYPH).contains(&glyph) {
            glyph
        } else {
            b' '
        };
        let len = self.cell_w * self.cell_h;
        let start = (g - FIRST_GLYPH) as usize * len;
        &self.coverage[start..start + len]
    }
}

/// Packs a colour as softbuffer's `0x00RRGGBB`.
pub fn pack(c: Rgb) -> u32 {
    (u32::from(c.r) << 16) | (u32::from(c.g) << 8) | u32::from(c.b)
}

fn blend(bg: u8, fg: u8, a: u8) -> u8 {
    let (bg, fg, a) = (u32::from(bg), u32::from(fg), u32::from(a));
    ((bg * (255 - a) + fg * a + 127) / 255) as u8
}

type TileKey = (u8, Rgb, Rgb);

/// Pre-blended tiles per (glyph, fg, bg), stored in one arena.
#[derive(Debug)]
pub struct TileCache {
    atlas: GlyphAtlas,
    index: HashMap<TileKey, usize>,
    pixels: Vec<u32>,
    misses: u64,
}

impl TileCache {
    /// Empty cache over `atlas`.
    pub fn new(atlas: GlyphAtlas) -> Self {
        Self {
            atlas,
            index: HashMap::new(),
            pixels: Vec::new(),
            misses: 0,
        }
    }

    /// The atlas the tiles are baked from.
    pub fn atlas(&self) -> &GlyphAtlas {
        &self.atlas
    }

    /// Number of cached tiles.
    pub fn len(&self) -> usize {
        self.index.len()
    }

    /// Tiles baked since creation (cache misses).
    pub fn misses(&self) -> u64 {
        self.misses
    }

    /// Final pixels of `cell`, `cell_w * cell_h` row-major, baking on a miss.
    pub fn tile(&mut self, cell: &Cell) -> &[u32] {
        let len = self.atlas.cell_w * self.atlas.cell_h;
        let key = (cell.glyph, cell.fg, cell.bg);
        let slot = match self.index.get(&key) {
            Some(&slot) => slot,
            None => {
                if self.index.len() >= MAX_TILES {
                    self.index.clear();
                    self.pixels.clear();
                }
                let slot = self.index.len();
                let mask = self.atlas.mask(cell.glyph);
                self.pixels.extend(mask.iter().map(|&a| {
                    pack(Rgb::new(
                        blend(cell.bg.r, cell.fg.r, a),
                        blend(cell.bg.g, cell.fg.g, a),
                        blend(cell.bg.b, cell.fg.b, a),
                    ))
                }));
                self.index.insert(key, slot);
                self.misses += 1;
                slot
            }
        };
        &self.pixels[slot * len..(slot + 1) * len]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(glyph: u8, fg: Rgb, bg: Rgb) -> Cell {
        Cell {
            glyph,
            ..Cell::empty(fg, bg)
        }
    }

    #[test]
    fn cell_matches_char_aspect() {
        let a = GlyphAtlas::bundled(16.0, 2.0).unwrap();
        assert_eq!(a.cell_w(), 10, "JetBrains Mono advance at 16 px is 9.6");
        assert_eq!(a.cell_h(), 20);
        let b = GlyphAtlas::bundled(32.0, 2.0).unwrap();
        assert_eq!((b.cell_w(), b.cell_h()), (19, 38));
    }

    #[test]
    fn exact_cell_widths_for_the_window_fit() {
        let font = bundled_font().unwrap();
        assert_eq!(cell_w_for_px(&font, 16.0), 10);
        for cw in [3, 7, 10, 19, 40] {
            let a = GlyphAtlas::for_cell_w(&font, cw, 2.0).unwrap();
            assert_eq!((a.cell_w(), a.cell_h()), (cw, cw * 2));
            assert!(a.mask(b'#').iter().any(|&c| c > 0), "cell {cw} has ink");
        }
    }

    #[test]
    fn space_is_blank_and_hash_has_ink() {
        let a = GlyphAtlas::bundled(16.0, 2.0).unwrap();
        assert!(a.mask(b' ').iter().all(|&c| c == 0));
        assert!(a.mask(b'#').iter().filter(|&&c| c > 128).count() > 10);
        // Non-printable falls back to space.
        assert_eq!(a.mask(0x07), a.mask(b' '));
        assert_eq!(a.mask(0xFF), a.mask(b' '));
    }

    #[test]
    fn rejects_bad_sizes() {
        assert!(GlyphAtlas::bundled(0.0, 2.0).is_err());
        assert!(GlyphAtlas::bundled(f32::NAN, 2.0).is_err());
        assert!(GlyphAtlas::bundled(16.0, 9.0).is_err());
    }

    #[test]
    fn tile_blends_fg_over_bg() {
        let mut c = TileCache::new(GlyphAtlas::bundled(16.0, 2.0).unwrap());
        let fg = Rgb::new(255, 0, 0);
        let bg = Rgb::new(0, 0, 255);
        let blank = c.tile(&cell(b' ', fg, bg)).to_vec();
        assert!(blank.iter().all(|&p| p == 0x0000FF));
        let full = c.tile(&cell(b'#', fg, bg)).to_vec();
        assert!(full.contains(&0xFF0000), "solid coverage is pure fg");
        assert!(full.contains(&0x0000FF), "zero coverage is pure bg");
    }

    #[test]
    fn tiles_are_cached_per_glyph_and_colours() {
        let mut c = TileCache::new(GlyphAtlas::bundled(16.0, 2.0).unwrap());
        let w = Rgb::new(200, 200, 200);
        let k = Rgb::new(0, 0, 0);
        c.tile(&cell(b'#', w, k));
        c.tile(&cell(b'#', w, k));
        assert_eq!((c.len(), c.misses()), (1, 1));
        c.tile(&cell(b'#', k, w));
        c.tile(&cell(b'.', w, k));
        assert_eq!((c.len(), c.misses()), (3, 3));
        // Depth/object do not change pixels, so they share a tile.
        let mut d = cell(b'#', w, k);
        d.depth = 3.0;
        c.tile(&d);
        assert_eq!(c.misses(), 3);
    }

    #[test]
    fn cache_is_bounded() {
        let mut c = TileCache::new(GlyphAtlas::bundled(8.0, 2.0).unwrap());
        for i in 0..(MAX_TILES + 10) {
            let fg = Rgb::new((i % 256) as u8, (i / 256) as u8, 0);
            c.tile(&cell(b'#', fg, Rgb::default()));
        }
        assert!(c.len() <= MAX_TILES);
        assert_eq!(c.misses(), (MAX_TILES + 10) as u64);
    }
}
