//! Desktop viewer for Omni ASCII Engine scenes.
//!
//! The core renders a [`omni_core::CharacterFrame`]; this binary only turns
//! the frame's glyphs and colours into pixels: fontdue rasterises the
//! bundled font into a per-(glyph, fg, bg) tile cache, tiles are copied row
//! by row into a softbuffer surface in a winit window. Keys, wheel and
//! `--input-script` drive the frozen camera/simulation API, `--pose-script`
//! replays recorded pose targets on driven entities; a fixed-step
//! accumulator paces the simulation. No world logic lives here.

mod app;
mod args;
mod blit;
mod clock;
mod dump;
mod fit;
mod glyphs;
mod input;
mod pose;
mod sequence;
mod stats;
mod view;

use std::process::ExitCode;

use winit::event_loop::EventLoop;

use crate::args::{Parsed, Source};
use crate::view::{SceneView, View};

fn run(args: args::Args) -> Result<(), String> {
    let view = match &args.source {
        Source::Scene(path) => {
            let mut scene = SceneView::load(path)?;
            if let Some(p) = &args.pose_script {
                scene.set_pose_script(pose::PoseScript::read(p)?)?;
            }
            View::Scene(Box::new(scene))
        }
        Source::TestPattern => View::Static(view::test_pattern()),
    };
    if let Some(seq) = args.sequence {
        return sequence::run(
            view,
            sequence::SequenceRun {
                seq,
                font_px: args.font_px.unwrap_or(sequence::DEFAULT_FONT_PX),
                surface: args.window_size,
                script: args.script,
            },
        );
    }
    let opts = app::Options {
        window_size: args.window_size,
        font_px: args.font_px,
        dump: args.dump_png.clone().map(|p| (p, args.after_frames)),
        script: args.script,
        bench: args.bench,
    };
    let mut app = app::App::new(view, opts);
    let el = EventLoop::new().map_err(|e| format!("event loop: {e}"))?;
    el.run_app(&mut app)
        .map_err(|e| format!("event loop: {e}"))?;
    match app.error {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

fn main() -> ExitCode {
    // Older macOS passes -psn_<n> when Finder launches an app.
    let mut argv: Vec<String> = std::env::args()
        .skip(1)
        .filter(|a| !a.starts_with("-psn_"))
        .collect();
    if argv.is_empty() {
        let exe = std::env::current_exe().and_then(std::fs::canonicalize);
        if let Some(scene) = exe.ok().and_then(|e| args::bundle_default_scene(&e)) {
            if let Some(poses) = args::bundle_default_poses(&scene) {
                argv.push("--pose-script".into());
                argv.push(poses.to_string_lossy().into_owned());
            }
            argv.push(scene.to_string_lossy().into_owned());
        }
    }
    match args::parse(argv.iter().map(String::as_str)) {
        Ok(Parsed::Help) => {
            println!("{}", args::USAGE);
            ExitCode::SUCCESS
        }
        Ok(Parsed::Run(a)) => match run(*a) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("omni-desktop: {e}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("omni-desktop: {e}\n\n{}", args::USAGE);
            ExitCode::from(2)
        }
    }
}
