//! Where frames come from: a loaded scene rendered by the core, or the
//! synthetic test pattern. Everything after this module sees only a
//! [`CharacterFrame`].

use std::path::Path;

use omni_core::camera::DEFAULT_CHAR_ASPECT;
use omni_core::{
    render, Camera, Cell, CharacterFrame, FaceStyle, GridSize, Palette, RenderStats, Rgb,
    SimConfig, Simulation,
};
use omni_scene::MAX_SCENE_BYTES;

/// Empty-cell value for `render` from the scene's background style.
///
/// # Errors
/// A palette index the palette does not hold.
pub fn background_cell(style: FaceStyle, palette: &Palette) -> Result<Cell, String> {
    let colour = |i| {
        palette
            .get(i)
            .ok_or(format!("background palette index {i} not in palette"))
    };
    Ok(Cell {
        glyph: style.glyph,
        ..Cell::empty(colour(style.fg)?, colour(style.bg)?)
    })
}

/// A scene: simulation, camera and the reused frame.
#[derive(Debug)]
pub struct SceneView {
    /// Scene display name.
    pub name: String,
    /// The simulation (owns the world).
    pub sim: Simulation,
    /// The view camera.
    pub camera: Camera,
    background: Cell,
    frame: CharacterFrame,
    warned_truncated: bool,
}

impl SceneView {
    /// Reads, validates and builds a scene file.
    ///
    /// # Errors
    /// I/O, size, scene or core validation errors as text.
    pub fn load(path: &Path) -> Result<Self, String> {
        let err = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
        let len = std::fs::metadata(path).map_err(|e| err(&e))?.len();
        if len > MAX_SCENE_BYTES as u64 {
            return Err(err(&format!(
                "{len} bytes exceeds the {MAX_SCENE_BYTES}-byte scene limit"
            )));
        }
        let text = std::fs::read_to_string(path).map_err(|e| err(&e))?;
        let scene = omni_scene::load(&text).map_err(|e| err(&e))?;
        let world = omni_scene::build_world(&scene).map_err(|e| err(&e))?;
        let camera = Camera::new(scene.camera_desc()).map_err(|e| err(&e))?;
        let frame = CharacterFrame::new(scene.frame_size()).map_err(|e| err(&e))?;
        let style = scene.background().map_err(|e| err(&e))?;
        let background = background_cell(style, world.palette()).map_err(|e| err(&e))?;
        Ok(Self {
            name: scene.name.clone(),
            sim: Simulation::new(world, SimConfig { seed: scene.seed }),
            camera,
            background,
            frame,
            warned_truncated: false,
        })
    }

    /// Renders the current world into the reused frame.
    /// Warns once on stderr if the render budget cut a frame short.
    pub fn render(&mut self) -> RenderStats {
        let stats = render(
            self.sim.world(),
            &self.camera,
            self.background,
            &mut self.frame,
        );
        if stats.truncated && !self.warned_truncated {
            self.warned_truncated = true;
            eprintln!(
                "omni-desktop: frame hit the render budget of {} ray tests; later entities are not drawn",
                omni_core::render::MAX_RAY_TESTS
            );
        }
        stats
    }

    /// The last rendered frame.
    pub fn frame(&self) -> &CharacterFrame {
        &self.frame
    }

    /// Clear colour for window margins.
    pub fn clear_colour(&self) -> Rgb {
        self.background.bg
    }
}

/// Frame source of the viewer.
#[derive(Debug)]
pub enum View {
    /// A scene rendered by the core every frame.
    Scene(Box<SceneView>),
    /// A fixed frame (test pattern).
    Static(CharacterFrame),
}

impl View {
    /// Cell height/width the camera assumes; the glyph cell uses the same.
    pub fn char_aspect(&self) -> f32 {
        match self {
            View::Scene(s) => s.camera.desc().char_aspect,
            View::Static(_) => DEFAULT_CHAR_ASPECT,
        }
    }

    /// Grid size.
    pub fn grid(&self) -> GridSize {
        self.frame().size()
    }

    /// The frame to present.
    pub fn frame(&self) -> &CharacterFrame {
        match self {
            View::Scene(s) => s.frame(),
            View::Static(f) => f,
        }
    }

    /// Margin colour.
    pub fn clear_colour(&self) -> Rgb {
        match self {
            View::Scene(s) => s.clear_colour(),
            View::Static(_) => Rgb::default(),
        }
    }
}

/// Synthetic 160×90 frame: every printable glyph in rows, plus fg/bg colour
/// bands, to check glyph tiles and colours without the core renderer.
pub fn test_pattern() -> CharacterFrame {
    let size = GridSize::DEFAULT;
    let mut f = CharacterFrame::new(size).expect("160x90 is a valid grid");
    let w = usize::from(size.width);
    for (i, cell) in f.cells_mut().iter_mut().enumerate() {
        let (col, row) = (i % w, i / w);
        let glyph = 0x20 + ((col + row) % 95) as u8;
        let band = (row / 10) as u8;
        let fg = Rgb::new(255 - band * 20, 128 + band * 12, band * 25);
        let bg = if row % 10 == 0 {
            Rgb::new(40, 40, 80)
        } else {
            Rgb::new(0, 0, (row % 10) as u8 * 6)
        };
        *cell = Cell {
            glyph,
            ..Cell::empty(fg, bg)
        };
    }
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_cell_resolves_palette() {
        let p = Palette::new(vec![Rgb::new(1, 2, 3), Rgb::new(4, 5, 6)]).unwrap();
        let c = background_cell(
            FaceStyle {
                glyph: b'.',
                fg: 1,
                bg: 0,
            },
            &p,
        )
        .unwrap();
        assert_eq!(
            (c.glyph, c.fg, c.bg, c.object),
            (b'.', Rgb::new(4, 5, 6), Rgb::new(1, 2, 3), None)
        );
        assert!(c.depth.is_infinite());
        assert!(background_cell(
            FaceStyle {
                glyph: b' ',
                fg: 2,
                bg: 0
            },
            &p
        )
        .is_err());
    }

    #[test]
    fn test_pattern_is_printable_and_full_size() {
        let f = test_pattern();
        assert_eq!(f.size(), GridSize::DEFAULT);
        assert!(f.cells().iter().all(|c| (0x20..=0x7E).contains(&c.glyph)));
        let distinct: std::collections::BTreeSet<u8> = f.cells().iter().map(|c| c.glyph).collect();
        assert_eq!(distinct.len(), 95);
    }

    #[test]
    fn missing_or_huge_scene_is_an_error_not_a_panic() {
        assert!(SceneView::load(Path::new("/nonexistent/scene.json")).is_err());
    }
}
