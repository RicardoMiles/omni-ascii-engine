//! Command-line parsing for `omni-desktop` (std only).

use std::path::PathBuf;

use crate::input::{parse_script, ScriptCmd};

/// Usage text printed by `--help` and on argument errors.
pub const USAGE: &str = "\
usage: omni-desktop <scene.json> [options]
       omni-desktop --test-pattern [options]

options:
  --font-px <px>        logical font size (default: largest of 6..=16 that fits the screen)
  --dump-png <path>     write the presented pixels of frame N to a PNG, then exit
  --after-frames <N>    frame number for --dump-png (default 1, the first frame)
  --input-script <s>    run commands, one batch per frame, e.g. 'pan 5,0; dump a.png; zoom 2;
                        wait 10; reset; dump b.png; quit'; also: move x,y,z (controlled entity)
  --bench               time frames: --warmup N (default 100) then --frames N (default 1000);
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
    /// `--dump-png` target.
    pub dump_png: Option<PathBuf>,
    /// Frame (1-based) dumped by `--dump-png`.
    pub after_frames: u64,
    /// `--input-script` text, already parsed.
    pub script: Option<Vec<ScriptCmd>>,
    /// `--bench` settings.
    pub bench: Option<Bench>,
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

/// Most frames `--warmup` or `--frames` accepts.
pub const MAX_BENCH_FRAMES: u64 = 1_000_000;

fn count(v: &str, flag: &str) -> Result<u64, String> {
    let n: u64 = v.parse().map_err(|_| format!("{flag}: bad count {v:?}"))?;
    if n > MAX_BENCH_FRAMES {
        return Err(format!("{flag}: at most {MAX_BENCH_FRAMES}"));
    }
    Ok(n)
}

/// Parse result.
#[derive(Debug, Clone, PartialEq)]
pub enum Parsed {
    /// Run with these options.
    Run(Args),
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
    let mut dump_png = None;
    let mut after_frames = None;
    let mut script = None;
    let mut bench = false;
    let mut warmup = None;
    let mut frames = None;
    let mut samples = None;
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
            "--input-script" => {
                script = Some(
                    parse_script(value(&mut it, a)?).map_err(|e| format!("--input-script: {e}"))?,
                )
            }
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
    if !bench && (warmup.is_some() || frames.is_some() || samples.is_some()) {
        return Err("--warmup/--frames/--samples need --bench".into());
    }
    if bench && (dump_png.is_some() || script.is_some()) {
        return Err("--bench runs alone, without --dump-png or --input-script".into());
    }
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
    Ok(Parsed::Run(Args {
        source,
        font_px,
        dump_png,
        after_frames: after_frames.unwrap_or(1),
        script,
        bench,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(s: &str) -> Result<Args, String> {
        match parse(s.split_whitespace())? {
            Parsed::Run(a) => Ok(a),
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
        let a = run("--test-pattern").unwrap();
        assert_eq!(
            (a.source, a.font_px, a.dump_png, a.after_frames),
            (Source::TestPattern, None, None, 1)
        );
        assert_eq!(parse(["x", "--help"]), Ok(Parsed::Help));
        assert_eq!((a.script, a.bench), (None, None));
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
        ] {
            assert!(run(bad).is_err(), "{bad:?} should fail");
        }
    }
}
