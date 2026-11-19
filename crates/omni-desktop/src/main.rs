//! Desktop viewer for Omni ASCII Engine scenes.
//!
//! Owner: W4 frontends. P0 placeholder: it only reports that the viewer is
//! not implemented yet and exits with status 2. W4 replaces this with the
//! winit window, fontdue glyph cache, softbuffer presentation, input
//! (pan/zoom/reset) and `--dump-png`.

use std::process::ExitCode;

fn main() -> ExitCode {
    eprintln!("omni-desktop: viewer not implemented yet (P0 skeleton)");
    ExitCode::from(2)
}
