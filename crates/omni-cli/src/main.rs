//! Headless entry point for Omni ASCII Engine: frame export and benchmarks.
//!
//! `render` loads a scene, runs N fixed simulation steps and writes one
//! [`CharacterFrame`] as text or JSON without creating a window (A1, A7).
//! `bench` times simulation and character generation separately (A9).

mod args;
mod stats;

use std::io::Write;
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

use omni_core::{
    render, Camera, Cell, CharacterFrame, FaceStyle, GridSize, Input, Motion, ObjectId, Palette,
    RenderStats, SimConfig, Simulation, Vec3,
};
use omni_scene::MAX_SCENE_BYTES;
use serde_json::json;

use crate::args::{Command, Format};
use crate::stats::{rss_kib, summarize};

/// Empty-cell value for `render` from the scene's background style.
fn background_cell(style: FaceStyle, palette: &Palette) -> Result<Cell, String> {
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

/// A loaded scene ready to step and render.
struct Loaded {
    name: String,
    seed: u64,
    sim: Simulation,
    camera: Camera,
    background: Cell,
    frame: CharacterFrame,
}

fn load(path: &Path, grid: Option<GridSize>) -> Result<Loaded, String> {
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
    let frame =
        CharacterFrame::new(grid.unwrap_or_else(|| scene.frame_size())).map_err(|e| err(&e))?;
    let style = scene.background().map_err(|e| err(&e))?;
    let background = background_cell(style, world.palette()).map_err(|e| err(&e))?;
    Ok(Loaded {
        name: scene.name.clone(),
        seed: scene.seed,
        sim: Simulation::new(world, SimConfig { seed: scene.seed }),
        camera,
        background,
        frame,
    })
}

fn stats_json(s: RenderStats) -> serde_json::Value {
    json!({ "visible_objects": s.visible_objects, "cells_hit": s.cells_hit, "ray_tests": s.ray_tests, "truncated": s.truncated })
}

fn cmd_render(
    scene: &Path,
    steps: u64,
    move_dir: Option<Vec3>,
    format: Format,
    out: Option<&Path>,
    grid: Option<GridSize>,
) -> Result<(), String> {
    let mut l = load(scene, grid)?;
    if let Some(dir) = move_dir {
        let controlled: Vec<ObjectId> = l
            .sim
            .world()
            .entities()
            .iter()
            .filter(|e| matches!(e.motion, Motion::Controlled { .. }))
            .map(|e| e.id)
            .collect();
        for id in controlled {
            l.sim
                .set_input(id, Input { move_dir: dir })
                .map_err(|e| format!("--move: {e}"))?;
        }
    }
    for _ in 0..steps {
        l.sim.step();
    }
    let stats = render(l.sim.world(), &l.camera, l.background, &mut l.frame);
    if stats.truncated {
        return Err(format!(
            "frame exceeds the render budget of {} ray tests (omni_core::render::MAX_RAY_TESTS); use fewer entities, a smaller grid or a lower zoom",
            omni_core::render::MAX_RAY_TESTS
        ));
    }
    let text = match format {
        Format::Text => l.frame.to_text(),
        Format::Json => {
            let size = l.frame.size();
            let doc = json!({
                "schema": "omni-frame",
                "version": 1,
                "scene": l.name,
                "seed": l.seed,
                "steps": steps,
                "tick": l.sim.tick(),
                "grid": { "width": size.width, "height": size.height },
                "stats": stats_json(stats),
                "frame": l.frame,
            });
            let mut s = serde_json::to_string(&doc).map_err(|e| format!("json: {e}"))?;
            s.push('\n');
            s
        }
    };
    match out {
        Some(p) => std::fs::write(p, text).map_err(|e| format!("{}: {e}", p.display())),
        None => std::io::stdout()
            .lock()
            .write_all(text.as_bytes())
            .map_err(|e| format!("stdout: {e}")),
    }
}

/// Best-effort CPU model name (macOS `sysctl`, Linux `/proc/cpuinfo`).
fn cpu_model() -> Option<String> {
    if let Ok(info) = std::fs::read_to_string("/proc/cpuinfo") {
        let line = info.lines().find(|l| l.starts_with("model name"))?;
        return Some(line.split_once(':')?.1.trim().to_string());
    }
    let out = std::process::Command::new("sysctl")
        .args(["-n", "machdep.cpu.brand_string"])
        .output()
        .ok()?;
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!s.is_empty()).then_some(s)
}

fn cmd_bench(
    scene: &Path,
    warmup: u64,
    frames: u64,
    grid: Option<GridSize>,
    samples: Option<&Path>,
) -> Result<(), String> {
    let mut l = load(scene, grid)?;
    let entities = l.sim.world().entities().len();
    let mut sim_ns = Vec::with_capacity(frames as usize);
    let mut gen_ns = Vec::with_capacity(frames as usize);
    let mut core_ns = Vec::with_capacity(frames as usize);
    let mut last = RenderStats::default();
    for i in 0..warmup + frames {
        let t0 = Instant::now();
        l.sim.step();
        let t1 = Instant::now();
        last = render(l.sim.world(), &l.camera, l.background, &mut l.frame);
        let t2 = Instant::now();
        if i >= warmup {
            sim_ns.push((t1 - t0).as_nanos() as u64);
            gen_ns.push((t2 - t1).as_nanos() as u64);
            core_ns.push((t2 - t0).as_nanos() as u64);
        }
    }
    let summary = |v: &[u64]| {
        summarize(v).map(|s| json!({ "n": s.n, "median_ms": s.median_ms, "p95_ms": s.p95_ms, "max_ms": s.max_ms }))
    };
    let size = l.frame.size();
    let rss = rss_kib();
    let report = json!({
        "mode": "core-bench",
        "scene": l.name,
        "seed": l.seed,
        "entities": entities,
        "grid": { "width": size.width, "height": size.height },
        "warmup": warmup,
        "frames": frames,
        "final_tick": l.sim.tick(),
        "last_render_stats": stats_json(last),
        "simulation": summary(&sim_ns),
        "character_generation": summary(&gen_ns),
        "core_total": summary(&core_ns),
        "rss_kib": rss.map(|r| r.0),
        "rss_method": rss.map(|r| r.1),
        "build": if cfg!(debug_assertions) { "debug" } else { "release" },
        "machine": {
            "os": std::env::consts::OS,
            "arch": std::env::consts::ARCH,
            "logical_cpus": std::thread::available_parallelism().map(|n| n.get()).ok(),
            "cpu": cpu_model(),
        },
        "method": "per frame: 1 Simulation::step then 1 render into a reused frame; std::time::Instant; nearest-rank percentiles; single thread",
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&report).map_err(|e| format!("json: {e}"))?
    );
    if let Some(p) = samples {
        let raw = json!({ "unit": "ns", "simulation": sim_ns, "character_generation": gen_ns, "core_total": core_ns });
        std::fs::write(p, raw.to_string()).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    Ok(())
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let cmd = match args::parse(argv.iter().map(String::as_str)) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("omni-cli: {e}\n\n{}", args::USAGE);
            return ExitCode::from(2);
        }
    };
    let result = match cmd {
        Command::Help => {
            println!("{}", args::USAGE);
            Ok(())
        }
        Command::Render {
            scene,
            steps,
            format,
            out,
            grid,
            move_dir,
        } => cmd_render(&scene, steps, move_dir, format, out.as_deref(), grid),
        Command::Bench {
            scene,
            warmup,
            frames,
            grid,
            samples,
        } => cmd_bench(&scene, warmup, frames, grid, samples.as_deref()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("omni-cli: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use omni_core::Rgb;

    #[test]
    fn background_cell_resolves_palette() {
        let p = Palette::new(vec![Rgb::new(1, 2, 3)]).unwrap();
        let c = background_cell(
            FaceStyle {
                glyph: b' ',
                fg: 0,
                bg: 0,
            },
            &p,
        )
        .unwrap();
        assert_eq!(
            (c.glyph, c.fg, c.bg),
            (b' ', Rgb::new(1, 2, 3), Rgb::new(1, 2, 3))
        );
        assert!(background_cell(
            FaceStyle {
                glyph: b' ',
                fg: 0,
                bg: 1
            },
            &p
        )
        .is_err());
    }

    #[test]
    fn frame_json_shape() {
        // The frame JSON the `render --format json` command embeds.
        let mut f = CharacterFrame::new(GridSize::new(2, 1)).unwrap();
        f.cells_mut()[1] = Cell {
            glyph: b'#',
            depth: 1.5,
            object: Some(omni_core::ObjectId(3)),
            ..Cell::empty(Rgb::new(9, 8, 7), Rgb::default())
        };
        let v = serde_json::to_value(&f).unwrap();
        assert_eq!(v["size"], json!({"width": 2, "height": 1}));
        assert_eq!(
            v["cells"][0]["depth"],
            serde_json::Value::Null,
            "inf depth is null"
        );
        assert_eq!(v["cells"][1]["glyph"], 35);
        assert_eq!(v["cells"][1]["object"], 3);
        assert_eq!(v["cells"][1]["fg"], json!({"r": 9, "g": 8, "b": 7}));
    }
}
