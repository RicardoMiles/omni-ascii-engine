//! Command-line parsing for `omni-cli` (std only).

use std::path::PathBuf;

use omni_core::frame::MAX_GRID_DIM;
use omni_core::{GridSize, Vec3};

/// Usage text.
pub const USAGE: &str = "\
usage: omni-cli render   <scene.json> [--steps N] [--move X,Y,Z] [--format text|json] [--out <path>] [--grid WxH] [view]
       omni-cli sequence <scene.json> --out-dir <dir> [--frames N] [--every K] [--move X,Y,Z] [--grid WxH] [view]
       omni-cli bench    <scene.json> [--warmup N] [--frames N] [--grid WxH] [--samples <path>]

render  simulate N fixed steps (default 0), render one CharacterFrame without a
        window and print it as text (glyph rows) or JSON (cells with glyph,
        fg, bg, depth, object) to stdout or --out. --move drives every
        controlled entity in that world direction during the steps.
bench   run --warmup (default 100) untimed then --frames (default 1000) timed
        frames of one simulation step + one render each; print median/p95/max
        of simulation, character generation and their sum, plus RSS, as JSON.
sequence  continuous evidence: run --frames (default 600 = 10 s) fixed steps,
        one step per frame, and write every --every-th frame (default 1) as
        <dir>/frame_NNNNNN.txt (CharacterFrame text) plus <dir>/sequence.json
        (scene, seed, grid, camera, frame list, render stats).
--grid  overrides the scene's frame size (e.g. 80x45, 160x90, 240x135).
view    --zoom Z (columns per world unit), --target X,Y,Z (grid-centre world
        point), --follow <entity id> (centre the camera on that entity's box
        every frame; with --target, keep the offset of --target from the
        entity's start). The scene camera is used for anything not given.";

/// Most steps or frames accepted.
pub const MAX_COUNT: u64 = 1_000_000;

/// Output format of `render`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// `CharacterFrame::to_text`.
    Text,
    /// serde JSON of the frame plus run metadata.
    Json,
}

/// Camera overrides shared by `render` and `sequence`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct View {
    /// Columns per world unit.
    pub zoom: Option<f32>,
    /// Grid-centre world point.
    pub target: Option<Vec3>,
    /// Entity id (scene name) the camera follows.
    pub follow: Option<String>,
}

/// A parsed command.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// Headless frame export.
    Render {
        /// Scene file.
        scene: PathBuf,
        /// Simulation steps before rendering.
        steps: u64,
        /// Output format.
        format: Format,
        /// Output file (stdout when `None`).
        out: Option<PathBuf>,
        /// Grid override.
        grid: Option<GridSize>,
        /// Input for every `Controlled` entity during the steps.
        move_dir: Option<Vec3>,
        /// Camera overrides.
        view: View,
    },
    /// Text frame sequence export.
    Sequence {
        /// Scene file.
        scene: PathBuf,
        /// Frames (= fixed steps) to run.
        frames: u64,
        /// Write every K-th frame, from frame 1.
        every: u64,
        /// Output directory (created if missing).
        out_dir: PathBuf,
        /// Grid override.
        grid: Option<GridSize>,
        /// Input for every `Controlled` entity.
        move_dir: Option<Vec3>,
        /// Camera overrides.
        view: View,
    },
    /// Core timing.
    Bench {
        /// Scene file.
        scene: PathBuf,
        /// Untimed frames.
        warmup: u64,
        /// Timed frames.
        frames: u64,
        /// Grid override.
        grid: Option<GridSize>,
        /// Raw samples file.
        samples: Option<PathBuf>,
    },
    /// Print usage.
    Help,
}

fn count(v: &str, flag: &str) -> Result<u64, String> {
    let n: u64 = v.parse().map_err(|_| format!("{flag}: bad count {v:?}"))?;
    if n > MAX_COUNT {
        return Err(format!("{flag}: at most {MAX_COUNT}"));
    }
    Ok(n)
}

/// Parses `X,Y,Z` as three finite numbers.
///
/// # Errors
/// Bad syntax or a non-finite component.
pub fn parse_move(v: &str) -> Result<Vec3, String> {
    parse_vec3(v, "--move")
}

fn parse_vec3(v: &str, flag: &str) -> Result<Vec3, String> {
    let parts: Vec<&str> = v.split(',').collect();
    let bad = || format!("{flag}: expected X,Y,Z, got {v:?}");
    if parts.len() != 3 {
        return Err(bad());
    }
    let mut c = [0.0f32; 3];
    for (slot, part) in c.iter_mut().zip(parts) {
        let n: f32 = part.trim().parse().map_err(|_| bad())?;
        if !n.is_finite() {
            return Err(bad());
        }
        *slot = n;
    }
    Ok(Vec3::from(c))
}

/// Parses a zoom: finite and > 0 (the camera clamps it to its range).
fn parse_zoom(v: &str) -> Result<f32, String> {
    match v.parse::<f32>() {
        Ok(z) if z.is_finite() && z > 0.0 => Ok(z),
        _ => Err(format!("--zoom: expected a number > 0, got {v:?}")),
    }
}

/// Parses `WxH` with both sides in `1..=MAX_GRID_DIM`.
///
/// # Errors
/// Bad syntax or a side out of range.
pub fn parse_grid(v: &str) -> Result<GridSize, String> {
    let (w, h) = v
        .split_once(['x', 'X'])
        .ok_or_else(|| format!("--grid: expected WxH, got {v:?}"))?;
    let side = |s: &str| -> Result<u16, String> {
        let n: u16 = s.parse().map_err(|_| format!("--grid: bad size {v:?}"))?;
        if n == 0 || n > MAX_GRID_DIM {
            return Err(format!(
                "--grid: sides must be 1..={MAX_GRID_DIM}, got {v:?}"
            ));
        }
        Ok(n)
    };
    Ok(GridSize::new(side(w)?, side(h)?))
}

/// Parses arguments (without the program name).
///
/// # Errors
/// A message naming the bad argument.
pub fn parse<'a>(args: impl IntoIterator<Item = &'a str>) -> Result<Command, String> {
    let mut it = args.into_iter();
    let sub = match it.next() {
        None => return Err("missing command".into()),
        Some("-h" | "--help" | "help") => return Ok(Command::Help),
        Some(s @ ("render" | "bench" | "sequence")) => s,
        Some(s) => return Err(format!("unknown command {s:?}")),
    };
    let mut scene = None;
    let mut steps = None;
    let mut format = None;
    let mut out = None;
    let mut grid = None;
    let mut warmup = None;
    let mut frames = None;
    let mut samples = None;
    let mut move_dir = None;
    let mut view = View::default();
    let mut every = None;
    let mut out_dir = None;
    while let Some(a) = it.next() {
        let mut val = || it.next().ok_or_else(|| format!("{a} needs a value"));
        let render = sub == "render";
        let seq = sub == "sequence";
        let viewer = render || seq;
        match a {
            "-h" | "--help" => return Ok(Command::Help),
            "--grid" => grid = Some(parse_grid(val()?)?),
            "--zoom" if viewer => view.zoom = Some(parse_zoom(val()?)?),
            "--target" if viewer => view.target = Some(parse_vec3(val()?, a)?),
            "--follow" if viewer => view.follow = Some(val()?.to_string()),
            "--move" if viewer => move_dir = Some(parse_move(val()?)?),
            "--out-dir" if seq => out_dir = Some(PathBuf::from(val()?)),
            "--every" if seq => {
                let n = count(val()?, a)?;
                if n == 0 {
                    return Err("--every must be at least 1".into());
                }
                every = Some(n);
            }
            "--steps" if render => steps = Some(count(val()?, a)?),
            "--format" if render => {
                format = Some(match val()? {
                    "text" => Format::Text,
                    "json" => Format::Json,
                    f => return Err(format!("--format: expected text or json, got {f:?}")),
                })
            }
            "--out" if render => out = Some(PathBuf::from(val()?)),
            "--warmup" if sub == "bench" => warmup = Some(count(val()?, a)?),
            "--frames" if !render => {
                let n = count(val()?, a)?;
                if n == 0 {
                    return Err("--frames must be at least 1".into());
                }
                frames = Some(n);
            }
            "--samples" if sub == "bench" => samples = Some(PathBuf::from(val()?)),
            s if s.starts_with('-') => return Err(format!("unknown option {s} for {sub}")),
            s => {
                if scene.replace(PathBuf::from(s)).is_some() {
                    return Err("more than one scene path".into());
                }
            }
        }
    }
    let scene = scene.ok_or("missing scene path")?;
    Ok(if sub == "render" {
        Command::Render {
            scene,
            steps: steps.unwrap_or(0),
            format: format.unwrap_or(Format::Text),
            out,
            grid,
            move_dir,
            view,
        }
    } else if sub == "sequence" {
        Command::Sequence {
            scene,
            frames: frames.unwrap_or(600),
            every: every.unwrap_or(1),
            out_dir: out_dir.ok_or("sequence needs --out-dir")?,
            grid,
            move_dir,
            view,
        }
    } else {
        Command::Bench {
            scene,
            warmup: warmup.unwrap_or(100),
            frames: frames.unwrap_or(1000),
            grid,
            samples,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> Result<Command, String> {
        parse(s.split_whitespace())
    }

    #[test]
    fn move_arg() {
        match p("render s.json --steps 5 --move 1,0,-0.5").unwrap() {
            Command::Render { move_dir, .. } => {
                assert_eq!(move_dir, Some(Vec3::new(1.0, 0.0, -0.5)))
            }
            c => panic!("{c:?}"),
        }
        for bad in ["1,0", "1,0,0,0", "a,b,c", "1,inf,0"] {
            assert!(parse_move(bad).is_err(), "{bad}");
        }
        assert!(p("bench s.json --move 1,0,0").is_err());
    }

    #[test]
    fn render_args() {
        assert_eq!(
            p("render s.json --steps 120 --format json --out f.json --grid 80x45"),
            Ok(Command::Render {
                scene: "s.json".into(),
                steps: 120,
                format: Format::Json,
                out: Some("f.json".into()),
                grid: Some(GridSize::new(80, 45)),
                move_dir: None,
                view: View::default(),
            })
        );
        assert_eq!(
            p("render s.json"),
            Ok(Command::Render {
                scene: "s.json".into(),
                steps: 0,
                format: Format::Text,
                out: None,
                grid: None,
                move_dir: None,
                view: View::default(),
            })
        );
    }

    #[test]
    fn bench_args() {
        assert_eq!(
            p("bench b.json --warmup 10 --frames 50 --grid 240X135 --samples raw.json"),
            Ok(Command::Bench {
                scene: "b.json".into(),
                warmup: 10,
                frames: 50,
                grid: Some(GridSize::new(240, 135)),
                samples: Some("raw.json".into()),
            })
        );
        let Ok(Command::Bench { warmup, frames, .. }) = p("bench b.json") else {
            panic!()
        };
        assert_eq!((warmup, frames), (100, 1000));
        assert_eq!(p("--help"), Ok(Command::Help));
        assert_eq!(p("render x --help"), Ok(Command::Help));
    }

    #[test]
    fn sequence_and_view_args() {
        assert_eq!(
            p("sequence s.json --out-dir d --frames 30 --every 5 --zoom 12 --target 1,2,3 --follow hero"),
            Ok(Command::Sequence {
                scene: "s.json".into(),
                frames: 30,
                every: 5,
                out_dir: "d".into(),
                grid: None,
                move_dir: None,
                view: View {
                    zoom: Some(12.0),
                    target: Some(Vec3::new(1.0, 2.0, 3.0)),
                    follow: Some("hero".into()),
                },
            })
        );
        let Ok(Command::Sequence { frames, every, .. }) = p("sequence s.json --out-dir d") else {
            panic!()
        };
        assert_eq!((frames, every), (600, 1));
        let Ok(Command::Render { view, .. }) = p("render s.json --zoom 3") else {
            panic!()
        };
        assert_eq!(view.zoom, Some(3.0));
        for bad in [
            "sequence s.json",
            "sequence s.json --out-dir d --every 0",
            "sequence s.json --out-dir d --steps 3",
            "render s.json --zoom 0",
            "render s.json --zoom nan",
            "render s.json --target 1,2",
            "bench s.json --zoom 2",
            "bench s.json --every 2",
        ] {
            assert!(p(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn errors() {
        for bad in [
            "",
            "draw s.json",
            "render",
            "render a b",
            "render s.json --steps",
            "render s.json --steps -1",
            "render s.json --steps 99999999999",
            "render s.json --format yaml",
            "render s.json --warmup 3",
            "bench s.json --steps 3",
            "bench s.json --frames 0",
            "render s.json --grid 0x10",
            "render s.json --grid 2000x10",
            "render s.json --grid 160",
            "render s.json --grid axb",
            "render s.json --bogus",
        ] {
            assert!(p(bad).is_err(), "{bad:?}");
        }
    }
}
