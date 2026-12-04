//! Where frames come from: a loaded scene rendered by the core, or the
//! synthetic test pattern. Everything after this module sees only a
//! [`CharacterFrame`].

use std::path::{Path, PathBuf};

use omni_core::camera::DEFAULT_CHAR_ASPECT;
use omni_core::{
    render, Camera, Cell, CharacterFrame, FaceStyle, GridSize, Input, Motion, ObjectId, Palette,
    RenderStats, Rgb, SimConfig, Simulation, Vec3,
};

use crate::input::{CameraAction, ScriptCmd};
use crate::pose::PoseScript;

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
    path: PathBuf,
    poses: Option<PoseScript>,
}

impl SceneView {
    /// Reads, validates and builds a scene file and the asset libraries it
    /// `uses` (paths relative to the scene file) via [`omni_scene::load_path`].
    ///
    /// # Errors
    /// I/O, size, scene, library or core validation errors as text.
    pub fn load(path: &Path) -> Result<Self, String> {
        let err = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
        let omni_scene::LoadedScene { desc: scene, world } =
            omni_scene::load_path(path).map_err(|e| err(&e))?;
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
            path: path.to_path_buf(),
            poses: None,
        })
    }

    /// Replays `poses` from now on (`--pose-script`); when the script ends,
    /// the world restarts from the scene file and the script from step 0.
    /// The camera is kept.
    ///
    /// # Errors
    /// The script names an object that is not a driven entity of this scene.
    pub fn set_pose_script(&mut self, poses: PoseScript) -> Result<(), String> {
        poses.check(&self.sim)?;
        self.poses = Some(poses);
        Ok(())
    }

    /// One fixed simulation step, with this step's pose targets set first.
    ///
    /// # Errors
    /// Reloading the scene at the end of a pose script failed, or the
    /// simulation refused a target.
    pub fn step(&mut self) -> Result<(), String> {
        if let Some(poses) = self.poses.take() {
            if self.sim.tick() >= poses.step_count() {
                self.sim = Self::load(&self.path)?.sim;
            }
            let tick = self.sim.tick();
            let applied = poses.apply(&mut self.sim, tick);
            self.poses = Some(poses);
            applied?;
        }
        self.sim.step();
        Ok(())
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

    /// Display name.
    pub fn name(&self) -> &str {
        match self {
            View::Scene(s) => &s.name,
            View::Static(_) => "test-pattern",
        }
    }

    /// Simulation tick (0 for a static frame).
    pub fn tick(&self) -> u64 {
        match self {
            View::Scene(s) => s.sim.tick(),
            View::Static(_) => 0,
        }
    }

    /// Applies a camera action. World coordinates are never touched.
    pub fn camera_action(&mut self, a: CameraAction) {
        if let View::Scene(s) = self {
            a.apply(&mut s.camera);
        }
    }

    /// Steps the simulation once and renders; a static frame is unchanged.
    ///
    /// # Errors
    /// See [`SceneView::step`].
    pub fn step_and_render(&mut self) -> Result<Option<RenderStats>, String> {
        match self {
            View::Scene(s) => {
                s.step()?;
                Ok(Some(s.render()))
            }
            View::Static(_) => Ok(None),
        }
    }
}

/// Drives the controlled entity and script commands of a [`View`]; shared by
/// the window and `--dump-sequence` paths so both act the same.
#[derive(Debug, Clone, Copy)]
pub struct Pilot {
    controlled: Option<ObjectId>,
    move_dir: Vec3,
}

impl Pilot {
    /// Finds the scene's first `Controlled` entity, if any.
    pub fn new(view: &View) -> Self {
        let controlled = match view {
            View::Scene(s) => s
                .sim
                .world()
                .entities()
                .iter()
                .find(|e| matches!(e.motion, Motion::Controlled { .. }))
                .map(|e| e.id),
            View::Static(_) => None,
        };
        Self {
            controlled,
            move_dir: Vec3::ZERO,
        }
    }

    /// The controlled entity.
    pub fn controlled(&self) -> Option<ObjectId> {
        self.controlled
    }

    /// Sends a new move direction to the controlled entity when it changed.
    ///
    /// # Errors
    /// No controlled entity, or the simulation refused the input.
    pub fn set_move(&mut self, view: &mut View, dir: Vec3) -> Result<(), String> {
        if dir == self.move_dir {
            return Ok(());
        }
        let (View::Scene(s), Some(id)) = (view, self.controlled) else {
            return Err("scene has no controlled entity".into());
        };
        s.sim
            .set_input(id, Input { move_dir: dir })
            .map_err(|e| format!("set_input: {e}"))?;
        self.move_dir = dir;
        Ok(())
    }

    /// Applies one frame's script commands; returns (dump path, quit).
    ///
    /// # Errors
    /// A `move` the scene cannot take.
    pub fn apply(
        &mut self,
        view: &mut View,
        cmds: Vec<ScriptCmd>,
    ) -> Result<(Option<PathBuf>, bool), String> {
        let mut dump = None;
        let mut quit = false;
        for cmd in cmds {
            match cmd {
                ScriptCmd::Camera(a) => view.camera_action(a),
                ScriptCmd::Move(v) => self.set_move(view, v)?,
                ScriptCmd::Dump(p) => dump = Some(PathBuf::from(p)),
                ScriptCmd::Quit => quit = true,
                ScriptCmd::Wait(_) => {}
            }
        }
        Ok((dump, quit))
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

    const CASE_B: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/scenes/case-b-drive.json"
    );
    const CASE_B_TARGETS: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/reports/engine-delivery/case-b/case-b-drive.targets.txt"
    );

    #[test]
    fn pose_script_drives_the_scene_and_restarts_at_its_end() {
        let full = PoseScript::read(Path::new(CASE_B_TARGETS)).unwrap();
        assert_eq!(full.step_count(), 1200);
        // The first 10 steps of the recorded drive.
        let text = std::fs::read_to_string(CASE_B_TARGETS).unwrap();
        let short: String = text
            .lines()
            .filter(|l| {
                l.starts_with(|c: char| !c.is_ascii_digit())
                    || l.split(' ').next().and_then(|s| s.parse::<u32>().ok()) < Some(10)
            })
            .map(|l| format!("{l}\n"))
            .collect();
        let short = PoseScript::parse(&short).unwrap();
        assert_eq!(short.step_count(), 10);

        let mut s = SceneView::load(Path::new(CASE_B)).unwrap();
        let rover = s
            .sim
            .world()
            .entities()
            .iter()
            .find(|e| matches!(e.motion, Motion::Driven { .. }))
            .map(|e| e.id)
            .unwrap();
        let start = s.sim.entity_pose(rover).unwrap();
        s.set_pose_script(short.clone()).unwrap();
        for _ in 0..10 {
            s.step().unwrap();
        }
        let moved = s.sim.entity_pose(rover).unwrap();
        assert!(
            (moved.pos - start.pos).length() > 0.1,
            "{start:?} -> {moved:?}"
        );

        // Step 11 restarts the world and replays step 0.
        s.step().unwrap();
        assert_eq!(s.sim.tick(), 1);
        let mut fresh = SceneView::load(Path::new(CASE_B)).unwrap();
        fresh.set_pose_script(short).unwrap();
        fresh.step().unwrap();
        assert_eq!(s.sim.entity_pose(rover), fresh.sim.entity_pose(rover));
    }

    #[test]
    fn pose_script_on_a_non_driven_object_is_refused() {
        let mut s = SceneView::load(Path::new(CASE_B)).unwrap();
        let fixed = s
            .sim
            .world()
            .entities()
            .iter()
            .find(|e| !matches!(e.motion, Motion::Driven { .. }))
            .map(|e| e.id.0)
            .unwrap();
        let bad = PoseScript::parse(&format!("omni-pose-targets 1\n0 {fixed} 0 0 0 0\n")).unwrap();
        assert!(s.set_pose_script(bad).unwrap_err().contains("not driven"));
        let unknown = PoseScript::parse("omni-pose-targets 1\n0 999999 0 0 0 0\n").unwrap();
        assert!(s.set_pose_script(unknown).unwrap_err().contains("unknown"));
    }

    #[test]
    fn missing_or_huge_scene_is_an_error_not_a_panic() {
        assert!(SceneView::load(Path::new("/nonexistent/scene.json")).is_err());
    }
}
