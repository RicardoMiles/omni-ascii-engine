//! Command-line parsing for `omni-desktop` (std only).

use std::path::{Path, PathBuf};

use crate::input::{parse_script, ScriptCmd};

/// Usage text printed by `--help` and on argument errors.
pub const USAGE: &str = "\
usage: omni-desktop <scene.json> [options]
       omni-desktop --test-pattern [options]

options:
  --font-px <px>        logical font size (default: largest of 6..=16 that fits the screen;
                        16 with --dump-sequence)
  --window-size <WxH>   window inner size in logical px (default: the grid at the font size).
                        The whole grid is always shown, centred; cells shrink to fit.
                        With --dump-sequence: the PNG size in px.
  --dump-png <path>     write the presented pixels of frame N to a PNG, then exit
  --after-frames <N>    frame number for --dump-png (default 1, the first frame)
  --dump-sequence <dir> headless, no window: write frames 1..=N as dir/frame_NNNNNN.png (glyph
                        pixels) and dir/frame_NNNNNN.txt (CharacterFrame text) plus
                        dir/sequence.json; one 1/60 s simulation step per frame
  --frames <N>          with --dump-sequence: frame count (default 600 = 10 s);
                        with --bench: timed frames (default 1000)
  --every <K>           with --dump-sequence: write every K-th frame, from frame 1 (default 1)
  --input-script <s>    run commands, one batch per frame, e.g. 'pan 5,0; dump a.png; zoom 2;
                        wait 10; reset; dump b.png; quit'; also: move x,y,z (controlled entity)
  --pose-script <file>  replay an `omni-pose-targets 1` file (examples/case_b_follow.rs) on the
                        scene's driven entities, one script step per simulation step; at the
                        end the scene restarts and the script runs again
  --bench               time frames: --warmup N (default 100) then --frames N;
                        prints a JSON report to stdout and exits
  --samples <path>      with --bench: write raw per-frame samples (ns) as JSON
  --test-pattern        show a synthetic frame (all glyphs, colour bands); no scene
  -h, --help            show this text

keys: arrows/WASD pan, +/- or wheel zoom, R reset, IJKL/U/O move the controlled entity, Esc quit.
With --input-script, --dump-png or --bench the simulation runs exactly one step per frame
(reproducible); otherwise a fixed-step accumulator (1/60 s, at most 5 steps per frame).";

/// What to show.
#[derive(Debug, Clone, PartialEq)]
pub enum Source {
    /// A scene file.
    Scene(PathBuf),
    /// The built-in glyph/colour test frame.
    TestPattern,
}

/// Parsed options.
#[derive(Debug, Clone, PartialEq)]
pub struct Args {
    /// What to show.
    pub source: Source,
    /// Logical font size; `None` = fit the screen.
    pub font_px: Option<f32>,
    /// `--window-size` in logical px.
    pub window_size: Option<(u32, u32)>,
    /// `--dump-png` target.
    pub dump_png: Option<PathBuf>,
    /// Frame (1-based) dumped by `--dump-png`.
    pub after_frames: u64,
    /// `--input-script` text, already parsed.
    pub script: Option<Vec<ScriptCmd>>,
    /// `--pose-script` file.
    pub pose_script: Option<PathBuf>,
    /// `--bench` settings.
    pub bench: Option<Bench>,
    /// `--dump-sequence` settings.
    pub sequence: Option<Sequence>,
}

/// `--bench` settings.
#[derive(Debug, Clone, PartialEq)]
pub struct Bench {
    /// Untimed frames first.
    pub warmup: u64,
    /// Timed frames.
    pub frames: u64,
    /// Raw samples output.
    pub samples: Option<PathBuf>,
}

/// `--dump-sequence` settings.
#[derive(Debug, Clone, PartialEq)]
pub struct Sequence {
    /// Output directory.
    pub dir: PathBuf,
    /// Frames to simulate.
    pub frames: u64,
    /// Write every K-th frame.
    pub every: u64,
}

/// Most frames `--warmup` or `--frames` accepts.
pub const MAX_BENCH_FRAMES: u64 = 1_000_000;
/// Most frames `--dump-sequence` simulates (10 minutes at 60 steps/s).
pub const MAX_SEQUENCE_FRAMES: u64 = 36_000;
/// Default `--dump-sequence` length: 10 s at the fixed step.
pub const DEFAULT_SEQUENCE_FRAMES: u64 = 600;
/// Bounds of each `--window-size` side, logical px.
pub const WINDOW_SIDE: std::ops::RangeInclusive<u32> = 64..=16_384;

fn count(v: &str, flag: &str) -> Result<u64, String> {
    let n: u64 = v.parse().map_err(|_| format!("{flag}: bad count {v:?}"))?;
    if n > MAX_BENCH_FRAMES {
        return Err(format!("{flag}: at most {MAX_BENCH_FRAMES}"));
    }
    Ok(n)
}

fn window_size(v: &str) -> Result<(u32, u32), String> {
    let bad = || format!("--window-size: expected WxH, e.g. 1280x800, got {v:?}");
    let (w, h) = v.split_once(['x', 'X']).ok_or_else(bad)?;
    let (w, h): (u32, u32) = (w.parse().map_err(|_| bad())?, h.parse().map_err(|_| bad())?);
    if !(WINDOW_SIDE.contains(&w) && WINDOW_SIDE.contains(&h)) {
        return Err(format!(
            "--window-size {v}: each side must be in {}..={}",
            WINDOW_SIDE.start(),
            WINDOW_SIDE.end()
        ));
    }
    Ok((w, h))
}

/// Scene a macOS app bundle opens when started with no arguments (Finder,
/// `open`), relative to `Contents/Resources`. `Resources/assets/` mirrors the
/// repo's `assets/` tree, so a scene's `uses` paths resolve unchanged.
pub const BUNDLE_DEFAULT_SCENE: &str = "assets/scenes/default.json";

/// `<X>.app/Contents/Resources/assets/scenes/default.json` when `exe` is
/// `<X>.app/Contents/MacOS/<exe>` and that file exists.
pub fn bundle_default_scene(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    if macos.file_name()? != "MacOS" || contents.file_name()? != "Contents" {
        return None;
    }
    let scene = contents.join("Resources").join(BUNDLE_DEFAULT_SCENE);
    scene.is_file().then_some(scene)
}

/// Pose script a bundle replays on its default scene, if the bundle has one.
pub const BUNDLE_DEFAULT_POSES: &str = "default.targets";

/// `default.targets` next to a bundle's `default.json`, when it exists.
pub fn bundle_default_poses(scene: &Path) -> Option<PathBuf> {
    let poses = scene.with_file_name(BUNDLE_DEFAULT_POSES);
    poses.is_file().then_some(poses)
}

/// Parse result.
#[derive(Debug, Clone, PartialEq)]
pub enum Parsed {
    /// Run with these options.
    Run(Box<Args>),
    /// Print usage and exit 0.
    Help,
}

fn value<'a>(it: &mut impl Iterator<Item = &'a str>, flag: &str) -> Result<&'a str, String> {
    it.next().ok_or_else(|| format!("{flag} needs a value"))
}

/// Parses arguments (without the program name).
///
/// # Errors
/// A message naming the bad or missing argument.
pub fn parse<'a>(args: impl IntoIterator<Item = &'a str>) -> Result<Parsed, String> {
    let mut it = args.into_iter();
    let mut scene = None;
    let mut test_pattern = false;
    let mut font_px = None;
    let mut win = None;
    let mut dump_png = None;
    let mut after_frames = None;
    let mut script = None;
    let mut pose_script = None;
    let mut bench = false;
    let mut warmup = None;
    let mut frames = None;
    let mut samples = None;
    let mut seq_dir = None;
    let mut every = None;
    while let Some(a) = it.next() {
        match a {
            "-h" | "--help" => return Ok(Parsed::Help),
            "--test-pattern" => test_pattern = true,
            "--font-px" => {
                let v = value(&mut it, a)?;
                let px: f32 = v
                    .parse()
                    .map_err(|_| format!("--font-px: bad number {v:?}"))?;
                if !(px.is_finite() && (4.0..=128.0).contains(&px)) {
                    return Err(format!("--font-px {v} outside 4..=128"));
                }
                font_px = Some(px);
            }
            "--window-size" => win = Some(window_size(value(&mut it, a)?)?),
            "--dump-png" => dump_png = Some(PathBuf::from(value(&mut it, a)?)),
            "--after-frames" => {
                let v = value(&mut it, a)?;
                let n: u64 = v
                    .parse()
                    .map_err(|_| format!("--after-frames: bad count {v:?}"))?;
                if n == 0 {
                    return Err("--after-frames must be at least 1".into());
                }
                after_frames = Some(n);
            }
            "--dump-sequence" => seq_dir = Some(PathBuf::from(value(&mut it, a)?)),
            "--every" => {
                let n = count(value(&mut it, a)?, a)?;
                if n == 0 {
                    return Err("--every must be at least 1".into());
                }
                every = Some(n);
            }
            "--input-script" => {
                script = Some(
                    parse_script(value(&mut it, a)?).map_err(|e| format!("--input-script: {e}"))?,
                )
            }
            "--pose-script" => pose_script = Some(PathBuf::from(value(&mut it, a)?)),
            "--bench" => bench = true,
            "--warmup" => warmup = Some(count(value(&mut it, a)?, a)?),
            "--frames" => {
                let n = count(value(&mut it, a)?, a)?;
                if n == 0 {
                    return Err("--frames must be at least 1".into());
                }
                frames = Some(n);
            }
            "--samples" => samples = Some(PathBuf::from(value(&mut it, a)?)),
            s if s.starts_with('-') => return Err(format!("unknown option {s}")),
            s => {
                if scene.replace(PathBuf::from(s)).is_some() {
                    return Err("more than one scene path".into());
                }
            }
        }
    }
    if after_frames.is_some() && dump_png.is_none() {
        return Err("--after-frames needs --dump-png".into());
    }
    if !bench && (warmup.is_some() || samples.is_some()) {
        return Err("--warmup/--samples need --bench".into());
    }
    if !bench && seq_dir.is_none() && frames.is_some() {
        return Err("--frames needs --bench or --dump-sequence".into());
    }
    if every.is_some() && seq_dir.is_none() {
        return Err("--every needs --dump-sequence".into());
    }
    if bench
        && (dump_png.is_some() || script.is_some() || seq_dir.is_some() || pose_script.is_some())
    {
        return Err(
            "--bench runs alone, without --dump-png, --dump-sequence, --input-script or --pose-script"
                .into(),
        );
    }
    if test_pattern && pose_script.is_some() {
        return Err("--pose-script needs a scene".into());
    }
    if seq_dir.is_some() && dump_png.is_some() {
        return Err("--dump-sequence and --dump-png are separate modes; use 'dump' in --input-script for extra PNGs".into());
    }
    let sequence = match seq_dir {
        Some(dir) => {
            let frames = frames.unwrap_or(DEFAULT_SEQUENCE_FRAMES);
            if frames > MAX_SEQUENCE_FRAMES {
                return Err(format!(
                    "--dump-sequence: at most {MAX_SEQUENCE_FRAMES} frames"
                ));
            }
            Some(Sequence {
                dir,
                frames,
                every: every.unwrap_or(1),
            })
        }
        None => None,
    };
    let bench = bench.then(|| Bench {
        warmup: warmup.unwrap_or(100),
        frames: frames.unwrap_or(1000),
        samples,
    });
    let source = match (scene, test_pattern) {
        (Some(p), false) => Source::Scene(p),
        (None, true) => Source::TestPattern,
        (Some(_), true) => return Err("give a scene or --test-pattern, not both".into()),
        (None, false) => return Err("missing scene path".into()),
    };
    Ok(Parsed::Run(Box::new(Args {
        source,
        font_px,
        window_size: win,
        dump_png,
        after_frames: after_frames.unwrap_or(1),
        script,
        pose_script,
        bench,
        sequence,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(s: &str) -> Result<Args, String> {
        match parse(s.split_whitespace())? {
            Parsed::Run(a) => Ok(*a),
            Parsed::Help => Err("help".into()),
        }
    }

    #[test]
    fn scene_with_dump() {
        let a = run("s.json --dump-png out.png --after-frames 30 --font-px 12").unwrap();
        assert_eq!(a.source, Source::Scene("s.json".into()));
        assert_eq!(a.dump_png, Some("out.png".into()));
        assert_eq!(a.after_frames, 30);
        assert_eq!(a.font_px, Some(12.0));
    }

    #[test]
    fn defaults_and_help() {
        let a = run("s.json --pose-script t.txt").unwrap();
        assert_eq!(a.pose_script, Some("t.txt".into()));
        let a = run("--test-pattern").unwrap();
        assert_eq!(
            (a.source, a.font_px, a.dump_png, a.after_frames),
            (Source::TestPattern, None, None, 1)
        );
        assert_eq!(parse(["x", "--help"]), Ok(Parsed::Help));
        assert_eq!((a.script, a.bench, a.sequence), (None, None, None));
        assert_eq!(a.pose_script, None);
        assert_eq!(a.window_size, None);
    }

    #[test]
    fn script_and_bench() {
        let a = parse(["s.json", "--input-script", "pan 5,0; zoom 2; reset"]).unwrap();
        let Parsed::Run(a) = a else { panic!() };
        assert_eq!(a.script.map(|s| s.len()), Some(3));
        let b = run("s.json --bench --frames 50 --samples raw.json")
            .unwrap()
            .bench
            .unwrap();
        assert_eq!(
            b,
            Bench {
                warmup: 100,
                frames: 50,
                samples: Some("raw.json".into())
            }
        );
        let b = run("s.json --bench").unwrap().bench.unwrap();
        assert_eq!((b.warmup, b.frames, b.samples), (100, 1000, None));
    }

    #[test]
    fn window_size_and_sequence() {
        let a = run("s.json --window-size 1280x800").unwrap();
        assert_eq!(a.window_size, Some((1280, 800)));
        let a = run("s.json --dump-sequence out --window-size 900X600").unwrap();
        assert_eq!(a.window_size, Some((900, 600)));
        assert_eq!(
            a.sequence,
            Some(Sequence {
                dir: "out".into(),
                frames: 600,
                every: 1
            })
        );
        let s = run("s.json --dump-sequence d --frames 900 --every 3 --input-script quit")
            .unwrap()
            .sequence
            .unwrap();
        assert_eq!((s.frames, s.every), (900, 3));
    }

    #[test]
    fn bundle_default_scene_only_inside_an_app_bundle() {
        let root = std::env::temp_dir().join(format!("omni-bundle-{}", std::process::id()));
        let contents = root.join("Viewer.app/Contents");
        std::fs::create_dir_all(contents.join("MacOS")).unwrap();
        std::fs::create_dir_all(contents.join("Resources/assets/scenes")).unwrap();
        let exe = contents.join("MacOS/omni-desktop");
        assert_eq!(bundle_default_scene(&exe), None, "no scene file yet");
        let scene = contents.join("Resources").join(BUNDLE_DEFAULT_SCENE);
        std::fs::write(&scene, "{}").unwrap();
        assert_eq!(bundle_default_scene(&exe), Some(scene.clone()));
        assert_eq!(bundle_default_scene(&root.join("bin/omni-desktop")), None);
        assert_eq!(bundle_default_scene(Path::new("omni-desktop")), None);
        assert_eq!(bundle_default_poses(&scene), None, "no pose script yet");
        let poses = scene.with_file_name(BUNDLE_DEFAULT_POSES);
        std::fs::write(&poses, "omni-pose-targets 1").unwrap();
        assert_eq!(bundle_default_poses(&scene), Some(poses));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn errors() {
        for bad in [
            "",
            "a.json b.json",
            "a.json --test-pattern",
            "a.json --font-px",
            "a.json --font-px nan",
            "a.json --font-px 1000",
            "a.json --after-frames 3",
            "a.json --dump-png x.png --after-frames 0",
            "a.json --dump-png x.png --after-frames -1",
            "a.json --bogus",
            "a.json --input-script",
            "a.json --input-script jump",
            "a.json --frames 10",
            "a.json --bench --frames 0",
            "a.json --bench --warmup 99999999",
            "a.json --bench --dump-png x.png",
            "a.json --bench --dump-sequence d",
            "a.json --dump-sequence d --dump-png x.png",
            "a.json --dump-sequence d --frames 40000",
            "a.json --dump-sequence d --every 0",
            "a.json --every 2",
            "a.json --window-size 800",
            "a.json --window-size 10x10",
            "a.json --window-size axb",
            "a.json --pose-script",
            "--test-pattern --pose-script t.txt",
            "a.json --bench --pose-script t.txt",
        ] {
            assert!(run(bad).is_err(), "{bad:?} should fail");
        }
    }
}
