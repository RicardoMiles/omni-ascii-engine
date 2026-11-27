//! Command-line parsing for `omni-desktop` (std only).

use std::path::PathBuf;

/// Usage text printed by `--help` and on argument errors.
pub const USAGE: &str = "\
usage: omni-desktop <scene.json> [options]
       omni-desktop --test-pattern [options]

options:
  --font-px <px>        logical font size (default: largest of 6..=16 that fits the screen)
  --dump-png <path>     write the presented pixels of frame N to a PNG, then exit
  --after-frames <N>    frame number for --dump-png (default 1, the first frame)
  --test-pattern        show a synthetic frame (all glyphs, colour bands); no scene
  -h, --help            show this text";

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
        ] {
            assert!(run(bad).is_err(), "{bad:?} should fail");
        }
    }
}
