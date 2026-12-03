//! Smallest use of the public API: load a scene file, step the simulation,
//! render one character frame and print it.
//!
//! ```text
//! cargo run -p omni-scene --example render_scene -- assets/scenes/courtyard.json 60
//! ```

use std::process::ExitCode;

use omni_core::{render, Camera, Cell, CharacterFrame, SimConfig, Simulation};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let path = args
        .next()
        .unwrap_or_else(|| "assets/scenes/spatial-test.json".into());
    let ticks: u32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(0);

    let result = (|| -> Result<String, Box<dyn std::error::Error>> {
        // v1 and v2 scenes; `uses` libraries resolve next to the scene file.
        let omni_scene::LoadedScene { desc: scene, world } =
            omni_scene::load_path(std::path::Path::new(&path))?;

        let style = scene.background()?;
        let palette = world.palette();
        let background = Cell {
            glyph: style.glyph,
            fg: palette.get(style.fg).unwrap_or_default(),
            bg: palette.get(style.bg).unwrap_or_default(),
            depth: f32::INFINITY,
            object: None,
        };

        let mut sim = Simulation::new(world, SimConfig { seed: scene.seed });
        for _ in 0..ticks {
            sim.step();
        }
        let camera = Camera::new(scene.camera_desc())?;
        let mut frame = CharacterFrame::new(scene.frame_size())?;
        let stats = render(sim.world(), &camera, background, &mut frame);
        eprintln!(
            "{}: tick {}, {} visible objects, {} cells hit",
            scene.name,
            sim.tick(),
            stats.visible_objects,
            stats.cells_hit
        );
        Ok(frame.to_text())
    })();

    match result {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("render_scene: {path}: {e}");
            ExitCode::FAILURE
        }
    }
}
