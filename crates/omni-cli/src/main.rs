//! Headless entry point for Omni ASCII Engine: frame export, regression and
//! benchmarks.
//!
//! Owner: W4 frontends. P0 placeholder: it only reports that the commands
//! are not implemented yet and exits with status 2.

use std::process::ExitCode;

fn main() -> ExitCode {
    eprintln!("omni-cli: commands not implemented yet (P0 skeleton)");
    ExitCode::from(2)
}
