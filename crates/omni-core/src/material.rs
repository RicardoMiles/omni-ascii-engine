//! Character materials and the limited colour palette.
//!
//! Owner: W1 core-render. Frozen in P0: the public types and signatures below.
//! The validation bodies are real (World construction needs them); W1 may add
//! private helpers and tests but must not change public signatures.

use crate::error::CoreError;
use crate::types::{Face, Rgb};

/// Most colours a palette may hold (indices are `u8`).
pub const MAX_PALETTE: usize = 256;

/// True for printable ASCII `0x20..=0x7E` (space is a valid empty glyph).
pub fn is_printable_ascii(glyph: u8) -> bool {
    (0x20..=0x7E).contains(&glyph)
}

/// Limited colour palette shared by all materials of a world.
#[derive(Debug, Clone, PartialEq)]
pub struct Palette {
    colors: Vec<Rgb>,
}

impl Palette {
    /// Builds a palette of 1..=[`MAX_PALETTE`] colours.
    ///
    /// # Errors
    /// [`CoreError::EmptyPalette`] or [`CoreError::LimitExceeded`].
    pub fn new(colors: Vec<Rgb>) -> Result<Self, CoreError> {
        if colors.is_empty() {
            return Err(CoreError::EmptyPalette);
        }
        if colors.len() > MAX_PALETTE {
            return Err(CoreError::LimitExceeded {
                what: "palette colours",
                limit: MAX_PALETTE,
            });
        }
        Ok(Self { colors })
    }

    /// Colour at `index`, if it exists.
    pub fn get(&self, index: u8) -> Option<Rgb> {
        self.colors.get(index as usize).copied()
    }

    /// All colours in index order.
    pub fn colors(&self) -> &[Rgb] {
        &self.colors
    }
}

impl Default for Palette {
    /// Two colours: 0 = black, 1 = light grey.
    fn default() -> Self {
        Self {
            colors: vec![Rgb::new(0, 0, 0), Rgb::new(200, 200, 200)],
        }
    }
}

/// How one face of a box is drawn: a glyph plus palette indices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaceStyle {
    /// Printable ASCII glyph.
    pub glyph: u8,
    /// Foreground palette index.
    pub fg: u8,
    /// Background palette index.
    pub bg: u8,
}

impl FaceStyle {
    /// Checks the glyph range and that both indices exist in `palette`.
    ///
    /// # Errors
    /// [`CoreError::InvalidGlyph`] or [`CoreError::InvalidPaletteIndex`].
    pub fn validate(&self, palette: &Palette) -> Result<(), CoreError> {
        if !is_printable_ascii(self.glyph) {
            return Err(CoreError::InvalidGlyph(self.glyph));
        }
        for idx in [self.fg, self.bg] {
            if palette.get(idx).is_none() {
                return Err(CoreError::InvalidPaletteIndex(idx));
            }
        }
        Ok(())
    }
}

/// Character material: one style per face class. Face choice is the
/// prototype's lighting model (top lit, sides darker, chosen by data).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Material {
    /// +Z face.
    pub top: FaceStyle,
    /// ±X faces.
    pub side_x: FaceStyle,
    /// ±Y faces.
    pub side_y: FaceStyle,
    /// −Z face.
    pub bottom: FaceStyle,
}

impl Material {
    /// Style for the given face.
    pub fn style(&self, face: Face) -> FaceStyle {
        match face {
            Face::Top => self.top,
            Face::SideX => self.side_x,
            Face::SideY => self.side_y,
            Face::Bottom => self.bottom,
        }
    }

    /// Glyph and resolved colours for `face`: the renderer's whole lighting
    /// model (design.md §5 step 4). Face choice stands in for light: data
    /// gives tops, sides and bottoms their own glyph and colours.
    ///
    /// A World only holds validated materials, so the fallbacks never fire
    /// there; they keep a hand-built invalid material from producing a
    /// non-printable glyph (`?` instead) or a missing colour (`fallback`).
    pub(crate) fn shade(
        &self,
        face: Face,
        palette: &Palette,
        fallback: (Rgb, Rgb),
    ) -> (u8, Rgb, Rgb) {
        let s = self.style(face);
        let glyph = if is_printable_ascii(s.glyph) {
            s.glyph
        } else {
            b'?'
        };
        (
            glyph,
            palette.get(s.fg).unwrap_or(fallback.0),
            palette.get(s.bg).unwrap_or(fallback.1),
        )
    }

    /// Validates all four face styles against `palette`.
    ///
    /// # Errors
    /// As [`FaceStyle::validate`].
    pub fn validate(&self, palette: &Palette) -> Result<(), CoreError> {
        for s in [self.top, self.side_x, self.side_y, self.bottom] {
            s.validate(palette)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fs(glyph: u8, fg: u8, bg: u8) -> FaceStyle {
        FaceStyle { glyph, fg, bg }
    }

    #[test]
    fn shade_picks_the_face_style_and_resolves_palette_colours() {
        let palette = Palette::new(vec![Rgb::new(0, 0, 0), Rgb::new(9, 8, 7)]).unwrap();
        let m = Material {
            top: fs(b'T', 1, 0),
            side_x: fs(b'X', 0, 1),
            side_y: fs(b'Y', 1, 1),
            bottom: fs(b'B', 0, 0),
        };
        let fb = (Rgb::new(1, 1, 1), Rgb::new(2, 2, 2));
        let (k, w) = (Rgb::new(0, 0, 0), Rgb::new(9, 8, 7));
        assert_eq!(m.shade(Face::Top, &palette, fb), (b'T', w, k));
        assert_eq!(m.shade(Face::SideX, &palette, fb), (b'X', k, w));
        assert_eq!(m.shade(Face::SideY, &palette, fb), (b'Y', w, w));
        assert_eq!(m.shade(Face::Bottom, &palette, fb), (b'B', k, k));
    }

    #[test]
    fn shade_never_emits_non_printable_glyphs_or_missing_colours() {
        let palette = Palette::default();
        let bad = fs(0x07, 200, 201);
        let m = Material {
            top: bad,
            side_x: bad,
            side_y: bad,
            bottom: bad,
        };
        let fb = (Rgb::new(1, 2, 3), Rgb::new(4, 5, 6));
        assert_eq!(m.shade(Face::Top, &palette, fb), (b'?', fb.0, fb.1));
    }
}
