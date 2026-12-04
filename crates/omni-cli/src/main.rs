//! Headless entry point for Omni ASCII Engine: frame export and benchmarks.
//!
//! `render` loads a scene, runs N fixed simulation steps and writes one
//! [`CharacterFrame`] as text or JSON without creating a window (A1, A7).
//! `sequence` writes a run of text frames plus a manifest (continuous
//! evidence, V5/V8). `bench` times simulation and character generation
//! separately (A9).

mod args;
mod stats;

use std::io::Write;
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

use omni_core::{
    render, Camera, CameraDesc, Cell, CharacterFrame, FaceStyle, GridSize, Input, Motion, ObjectId,
    Palette, RenderStats, SimConfig, Simulation, Vec3,
};
use serde_json::json;

use crate::args::{Command, Format, View};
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
    camera: CameraDesc,
    /// Followed entity and the camera target's offset from its centre.
    follow: Option<(ObjectId, Vec3)>,
    background: Cell,
    frame: CharacterFrame,
}

impl Loaded {
    /// Camera for the current state: the scene camera with the view
    /// overrides, re-targeted on the followed entity.
    fn camera(&self) -> Result<Camera, String> {
        let mut desc = self.camera;
        if let Some((id, offset)) = self.follow {
            if let Some(e) = self.sim.world().entity(id) {
                desc.target = (e.aabb.min + e.aabb.max) * 0.5 + offset;
            }
        }
        Camera::new(desc).map_err(|e| format!("camera: {e}"))
    }

    /// Gives every controlled entity the input `dir`.
    fn drive(&mut self, dir: Vec3) -> Result<(), String> {
        let controlled: Vec<ObjectId> = self
            .sim
            .world()
            .entities()
            .iter()
            .filter(|e| matches!(e.motion, Motion::Controlled { .. }))
            .map(|e| e.id)
            .collect();
        for id in controlled {
            self.sim
                .set_input(id, Input { move_dir: dir })
                .map_err(|e| format!("--move: {e}"))?;
        }
        Ok(())
    }

    /// Renders the current state; a truncated frame is an error.
    fn render(&mut self) -> Result<RenderStats, String> {
        let camera = self.camera()?;
        let stats = render(self.sim.world(), &camera, self.background, &mut self.frame);
        if stats.truncated {
            return Err(format!(
                "frame exceeds the render budget of {} ray tests (omni_core::render::MAX_RAY_TESTS); use fewer entities, a smaller grid or a lower zoom",
                omni_core::render::MAX_RAY_TESTS
            ));
        }
        Ok(stats)
    }
}

fn load(path: &Path, grid: Option<GridSize>, view: &View) -> Result<Loaded, String> {
    let err = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
    // One loading entry point for every front end: v1 scenes and v2 scenes
    // whose `uses` libraries resolve relative to the scene file.
    let omni_scene::LoadedScene { desc: scene, world } =
        omni_scene::load_path(path).map_err(|e| err(&e))?;
    let mut camera = scene.camera_desc();
    if let Some(z) = view.zoom {
        camera.zoom = z;
    }
    if let Some(t) = view.target {
        camera.target = t;
    }
    Camera::new(camera).map_err(|e| err(&e))?;
    let follow = match &view.follow {
        None => None,
        Some(label) => {
            let e = world
                .entities()
                .iter()
                .find(|e| e.label.as_deref() == Some(label.as_str()))
                .ok_or_else(|| err(&format!("--follow: no entity {label:?}")))?;
            let centre = (e.aabb.min + e.aabb.max) * 0.5;
            // Centred on the entity unless --target sets the offset.
            let offset = view.target.map_or(Vec3::ZERO, |t| t - centre);
            Some((e.id, offset))
        }
    };
    let frame =
        CharacterFrame::new(grid.unwrap_or_else(|| scene.frame_size())).map_err(|e| err(&e))?;
    let style = scene.background().map_err(|e| err(&e))?;
    let background = background_cell(style, world.palette()).map_err(|e| err(&e))?;
    Ok(Loaded {
        name: scene.name.clone(),
        seed: scene.seed,
        sim: Simulation::new(world, SimConfig { seed: scene.seed }),
        camera,
        follow,
        background,
        frame,
    })
}

fn stats_json(s: RenderStats) -> serde_json::Value {
    json!({ "visible_objects": s.visible_objects, "cells_hit": s.cells_hit, "ray_tests": s.ray_tests, "truncated": s.truncated })
}

fn camera_json(c: &CameraDesc) -> serde_json::Value {
    json!({
        "target": [c.target.x, c.target.y, c.target.z],
        "yaw_deg": c.yaw.to_degrees(),
        "pitch_deg": c.pitch.to_degrees(),
        "zoom": c.zoom,
        "char_aspect": c.char_aspect,
    })
}

fn cmd_render(
    scene: &Path,
    steps: u64,
    move_dir: Option<Vec3>,
    format: Format,
    out: Option<&Path>,
    grid: Option<GridSize>,
    view: &View,
) -> Result<(), String> {
    let mut l = load(scene, grid, view)?;
    if let Some(dir) = move_dir {
        l.drive(dir)?;
    }
    for _ in 0..steps {
        l.sim.step();
    }
    let stats = l.render()?;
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

/// Continuous evidence: one fixed step per frame, frames 1..=`frames`,
/// every `every`-th written as text plus a JSON manifest. Frame N shows the
/// state after N steps (simulated time N/60 s).
fn cmd_sequence(
    scene: &Path,
    frames: u64,
    every: u64,
    out_dir: &Path,
    grid: Option<GridSize>,
    move_dir: Option<Vec3>,
    view: &View,
) -> Result<(), String> {
    let mut l = load(scene, grid, view)?;
    if let Some(dir) = move_dir {
        l.drive(dir)?;
    }
    let io = |p: &Path, e: std::io::Error| format!("{}: {e}", p.display());
    std::fs::create_dir_all(out_dir).map_err(|e| io(out_dir, e))?;
    let mut written = Vec::new();
    for n in 1..=frames {
        l.sim.step();
        if (n - 1) % every != 0 {
            continue;
        }
        let stats = l.render()?;
        let file = format!("frame_{n:06}.txt");
        let path = out_dir.join(&file);
        std::fs::write(&path, l.frame.to_text()).map_err(|e| io(&path, e))?;
        let cam = l.camera()?.desc();
        written.push(json!({
            "frame": n,
            "tick": l.sim.tick(),
            "file": file,
            "camera_target": [cam.target.x, cam.target.y, cam.target.z],
            "stats": stats_json(stats),
        }));
    }
    let size = l.frame.size();
    let manifest = json!({
        "schema": "omni-sequence",
        "version": 1,
        "scene": l.name,
        "scene_path": scene.display().to_string(),
        "seed": l.seed,
        "grid": { "width": size.width, "height": size.height },
        "camera": camera_json(&l.camera),
        "follow": view.follow,
        "fixed_dt": omni_core::FIXED_DT,
        "steps_per_frame": 1,
        "frames": frames,
        "every": every,
        "build": if cfg!(debug_assertions) { "debug" } else { "release" },
        "written": written,
    });
    let path = out_dir.join("sequence.json");
    let mut text = serde_json::to_string_pretty(&manifest).map_err(|e| format!("json: {e}"))?;
    text.push('\n');
    std::fs::write(&path, text).map_err(|e| io(&path, e))?;
    eprintln!(
        "omni-cli: {} of {frames} frames written to {}",
        written.len(),
        out_dir.display()
    );
    Ok(())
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
    let mut l = load(scene, grid, &View::default())?;
    let camera = l.camera()?;
    let entities = l.sim.world().entities().len();
    let mut sim_ns = Vec::with_capacity(frames as usize);
    let mut gen_ns = Vec::with_capacity(frames as usize);
    let mut core_ns = Vec::with_capacity(frames as usize);
    let mut last = RenderStats::default();
    for i in 0..warmup + frames {
        let t0 = Instant::now();
        l.sim.step();
        let t1 = Instant::now();
        last = render(l.sim.world(), &camera, l.background, &mut l.frame);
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
            view,
        } => cmd_render(&scene, steps, move_dir, format, out.as_deref(), grid, &view),
        Command::Sequence {
            scene,
            frames,
            every,
            out_dir,
            grid,
            move_dir,
            view,
        } => cmd_sequence(&scene, frames, every, &out_dir, grid, move_dir, &view),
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
