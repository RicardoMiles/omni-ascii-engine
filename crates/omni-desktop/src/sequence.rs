//! `--dump-sequence`: headless consecutive frames for motion evidence.
//!
//! No window: each frame runs the script batch, one `FIXED_DT` simulation
//! step and the core render, then blits the [`omni_core::CharacterFrame`]
//! with the same tile cache and fit the window uses. Frame N shows tick N,
//! so the same scene, script and flags give byte-identical files.

use omni_core::FIXED_DT;

use crate::args::Sequence;
use crate::blit::{blit_frame, Surface};
use crate::dump::write_png;
use crate::fit::{cell_h_for, fit_grid};
use crate::glyphs::{bundled_font, cell_w_for_px, pack, GlyphAtlas, TileCache};
use crate::input::{ScriptCmd, ScriptRunner};
use crate::view::{Pilot, View};

/// Font size of `--dump-sequence` when `--font-px` is not given.
pub const DEFAULT_FONT_PX: f32 = 16.0;

/// Options of one sequence run.
#[derive(Debug)]
pub struct SequenceRun {
    /// Directory, frame count and stride.
    pub seq: Sequence,
    /// Font size in pixels (scale 1).
    pub font_px: f32,
    /// Surface size in pixels; `None` = the grid at `font_px`.
    pub surface: Option<(u32, u32)>,
    /// `--input-script` commands.
    pub script: Option<Vec<ScriptCmd>>,
}

/// Writes the sequence.
///
/// # Errors
/// Font, I/O or script errors as text.
pub fn run(mut view: View, opts: SequenceRun) -> Result<(), String> {
    let font = bundled_font()?;
    let grid = view.grid();
    let (cols, rows) = (usize::from(grid.width), usize::from(grid.height));
    let aspect = view.char_aspect();
    let cell_w = cell_w_for_px(&font, opts.font_px);
    let (sw, sh) = match opts.surface {
        Some((w, h)) => (w as usize, h as usize),
        None => (cols * cell_w, rows * cell_h_for(cell_w, aspect)),
    };
    let fit = fit_grid(sw, sh, cols, rows, aspect, cell_w);
    let mut cache = TileCache::new(GlyphAtlas::for_cell_w(&font, fit.cell_w, aspect)?);
    let dir = &opts.seq.dir;
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;

    let mut script = opts.script.map(ScriptRunner::new);
    let mut pilot = Pilot::new(&view);
    let surf = Surface {
        width: sw,
        height: sh,
    };
    let mut buf = vec![0u32; sw * sh];
    let clear = pack(view.clear_colour());
    let (mut last, mut written) = (0u64, 0u64);
    let mut truncated = false;
    for frame_no in 1..=opts.seq.frames {
        let (dump, quit) = match script.as_mut() {
            Some(r) => pilot.apply(&mut view, r.next_frame())?,
            None => (None, false),
        };
        if let Some(stats) = view.step_and_render()? {
            truncated |= stats.truncated;
        }
        blit_frame(
            view.frame(),
            &mut cache,
            &mut buf,
            surf,
            (fit.x0, fit.y0),
            clear,
        );
        if (frame_no - 1) % opts.seq.every == 0 {
            let stem = dir.join(format!("frame_{frame_no:06}"));
            write_png(&stem.with_extension("png"), &buf, sw as u32, sh as u32)?;
            let txt = stem.with_extension("txt");
            std::fs::write(&txt, view.frame().to_text())
                .map_err(|e| format!("{}: {e}", txt.display()))?;
            written += 1;
        }
        if let Some(p) = dump {
            write_png(&p, &buf, sw as u32, sh as u32)?;
        }
        last = frame_no;
        if quit {
            break;
        }
    }

    let (gw, gh) = fit.grid_px(cols, rows);
    let manifest = format!(
        "{{\"mode\":\"dump-sequence\",\"scene\":{:?},\"grid\":[{cols},{rows}],\"surface_px\":[{sw},{sh}],\
\"grid_px\":[{gw},{gh}],\"cell_px\":[{},{}],\"origin_px\":[{},{}],\"font_px\":{},\"char_aspect\":{aspect},\
\"fixed_dt\":{FIXED_DT},\"frames\":{last},\"every\":{},\"written\":{written},\"last_tick\":{},\
\"render_truncated\":{truncated},\"stepping\":\"one FIXED_DT step per frame; frame N shows tick N\",\
\"files\":\"frame_NNNNNN.png = pixels the window path blits; frame_NNNNNN.txt = CharacterFrame::to_text\"}}\n",
        view.name(),
        fit.cell_w,
        fit.cell_h,
        fit.x0,
        fit.y0,
        opts.font_px,
        opts.seq.every,
        view.tick(),
    );
    let mpath = dir.join("sequence.json");
    std::fs::write(&mpath, manifest).map_err(|e| format!("{}: {e}", mpath.display()))?;
    eprintln!(
        "omni-desktop: {written} of {last} frames ({sw}x{sh} px, cell {}x{}) written to {}",
        fit.cell_w,
        fit.cell_h,
        dir.display()
    );
    Ok(())
}
