//! winit event loop and softbuffer presentation.

use std::num::NonZeroU32;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

use softbuffer::{Context, Surface as SbSurface};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalSize};
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::window::{Window, WindowId};

use crate::blit::{blit_frame, Surface};
use crate::dump::write_png;
use crate::glyphs::{pack, GlyphAtlas, TileCache};
use crate::view::View;

/// Logical font sizes tried when `--font-px` is not given, largest first.
const AUTO_FONT_PX: std::ops::RangeInclusive<u32> = 6..=16;
/// Share of the monitor the window may take when fitting the font size.
const SCREEN_SHARE: f64 = 0.9;
/// Redraws to wait for the requested window size before counting frames anyway.
const MAX_SETTLE: u32 = 30;
const FRAME_INTERVAL: Duration = Duration::from_nanos(16_666_667);

struct Gpu {
    window: Rc<Window>,
    surface: SbSurface<Rc<Window>, Rc<Window>>,
    // Keeps the display connection alive for the surface.
    _context: Context<Rc<Window>>,
}

/// Viewer state; driven by winit.
pub struct App {
    view: View,
    font_px: Option<f32>,
    dump: Option<(PathBuf, u64)>,
    gpu: Option<Gpu>,
    cache: Option<TileCache>,
    scale: f64,
    /// Physical window size the grid needs at the current scale.
    want: PhysicalSize<u32>,
    /// Redraws presented before the window reached `want`.
    settle: u32,
    frame_no: u64,
    next_frame: Instant,
    /// First fatal error; `main` reports it after the loop exits.
    pub error: Option<String>,
}

impl App {
    /// Viewer for `view`; `dump` = (path, 1-based frame) for `--dump-png`.
    pub fn new(view: View, font_px: Option<f32>, dump: Option<(PathBuf, u64)>) -> Self {
        Self {
            view,
            font_px,
            dump,
            gpu: None,
            cache: None,
            scale: 1.0,
            want: PhysicalSize::new(0, 0),
            settle: 0,
            frame_no: 0,
            next_frame: Instant::now(),
            error: None,
        }
    }

    fn fail(&mut self, el: &ActiveEventLoop, msg: String) {
        if self.error.is_none() {
            self.error = Some(msg);
        }
        el.exit();
    }

    /// Largest auto font size whose grid fits the primary monitor (logical px).
    fn auto_font_px(&self, el: &ActiveEventLoop) -> f32 {
        let Some(m) = el
            .primary_monitor()
            .or_else(|| el.available_monitors().next())
        else {
            return *AUTO_FONT_PX.end() as f32;
        };
        let avail: LogicalSize<f64> = m.size().to_logical(m.scale_factor());
        let grid = self.view.grid();
        for px in AUTO_FONT_PX.rev() {
            if let Ok(a) = GlyphAtlas::bundled(px as f32, self.view.char_aspect()) {
                let w = (usize::from(grid.width) * a.cell_w()) as f64;
                let h = (usize::from(grid.height) * a.cell_h()) as f64;
                if w <= avail.width * SCREEN_SHARE && h <= avail.height * SCREEN_SHARE {
                    return px as f32;
                }
            }
        }
        *AUTO_FONT_PX.start() as f32
    }

    /// Rebuilds the tile cache at the current scale; returns the window's
    /// physical size for the grid.
    fn rebuild_cache(&mut self) -> Result<PhysicalSize<u32>, String> {
        let px = self.font_px.unwrap_or(*AUTO_FONT_PX.end() as f32) * self.scale as f32;
        let atlas = GlyphAtlas::bundled(px, self.view.char_aspect())?;
        let grid = self.view.grid();
        let size = PhysicalSize::new(
            (usize::from(grid.width) * atlas.cell_w()) as u32,
            (usize::from(grid.height) * atlas.cell_h()) as u32,
        );
        self.cache = Some(TileCache::new(atlas));
        self.want = size;
        self.settle = 0;
        Ok(size)
    }

    fn redraw(&mut self, el: &ActiveEventLoop) -> Result<(), String> {
        let (Some(gpu), Some(cache)) = (self.gpu.as_mut(), self.cache.as_mut()) else {
            return Ok(());
        };
        let size = gpu.window.inner_size();
        // Frames count once the window has the grid's size (or the system
        // refused it for MAX_SETTLE redraws), so dumps show the whole grid.
        if size == self.want || self.settle >= MAX_SETTLE {
            self.frame_no += 1;
        } else {
            self.settle += 1;
        }
        if let View::Scene(s) = &mut self.view {
            s.render();
        }
        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else {
            return Ok(()); // minimised
        };
        gpu.surface
            .resize(w, h)
            .map_err(|e| format!("surface resize: {e}"))?;
        let mut buf = gpu
            .surface
            .buffer_mut()
            .map_err(|e| format!("surface buffer: {e}"))?;
        let surf = Surface {
            width: size.width as usize,
            height: size.height as usize,
        };
        blit_frame(
            self.view.frame(),
            cache,
            &mut buf,
            surf,
            pack(self.view.clear_colour()),
        );
        let dump_now =
            self.frame_no > 0 && matches!(&self.dump, Some((_, n)) if *n == self.frame_no);
        if dump_now {
            if let Some((path, _)) = &self.dump {
                write_png(path, &buf, size.width, size.height)?;
                eprintln!(
                    "omni-desktop: frame {} ({}x{} px, scale {}, {} tiles, {} baked) written to {}",
                    self.frame_no,
                    size.width,
                    size.height,
                    self.scale,
                    cache.len(),
                    cache.misses(),
                    path.display()
                );
            }
        }
        buf.present().map_err(|e| format!("present: {e}"))?;
        if dump_now {
            el.exit();
        }
        Ok(())
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }
        if self.font_px.is_none() {
            self.font_px = Some(self.auto_font_px(el));
        }
        let title = match &self.view {
            View::Scene(s) => format!("Omni ASCII Engine — {}", s.name),
            View::Static(_) => "Omni ASCII Engine — test pattern".to_string(),
        };
        let attrs = Window::default_attributes()
            .with_title(title)
            .with_visible(true);
        let window = match el.create_window(attrs) {
            Ok(w) => Rc::new(w),
            Err(e) => return self.fail(el, format!("create window: {e}")),
        };
        self.scale = window.scale_factor();
        let size = match self.rebuild_cache() {
            Ok(s) => s,
            Err(e) => return self.fail(el, e),
        };
        let _ = window.request_inner_size(size);
        let context = match Context::new(window.clone()) {
            Ok(c) => c,
            Err(e) => return self.fail(el, format!("softbuffer context: {e}")),
        };
        let surface = match SbSurface::new(&context, window.clone()) {
            Ok(s) => s,
            Err(e) => return self.fail(el, format!("softbuffer surface: {e}")),
        };
        window.request_redraw();
        self.gpu = Some(Gpu {
            window,
            surface,
            _context: context,
        });
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                self.scale = scale_factor;
                match self.rebuild_cache() {
                    Ok(size) => {
                        if let Some(g) = &self.gpu {
                            let _ = g.window.request_inner_size(size);
                        }
                    }
                    Err(e) => self.fail(el, e),
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(e) = self.redraw(el) {
                    self.fail(el, e);
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let now = Instant::now();
        if now >= self.next_frame {
            if let Some(g) = &self.gpu {
                g.window.request_redraw();
            }
            self.next_frame = (self.next_frame + FRAME_INTERVAL).max(now);
        }
        el.set_control_flow(ControlFlow::WaitUntil(self.next_frame));
    }
}
