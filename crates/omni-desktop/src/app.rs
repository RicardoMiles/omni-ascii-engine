//! winit event loop, input routing, fixed-step pacing and softbuffer
//! presentation.

use std::num::NonZeroU32;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

use omni_core::{Input, Motion, ObjectId, Vec3};
use softbuffer::{Context, Surface as SbSurface};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalSize};
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::window::{Window, WindowId};

use crate::args::Bench;
use crate::blit::{blit_frame, Surface};
use crate::clock::Accumulator;
use crate::dump::write_png;
use crate::glyphs::{pack, GlyphAtlas, TileCache};
use crate::input::{
    map_key, wheel_zoom, CameraAction, HeldMoves, KeyAction, ScriptCmd, ScriptRunner,
};
use crate::stats::{rss_kib, summarize};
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

/// Per-frame timings of `--bench`, nanoseconds.
#[derive(Debug, Default)]
struct BenchRun {
    cfg: Option<Bench>,
    simulation: Vec<u64>,
    character_generation: Vec<u64>,
    glyph_presentation: Vec<u64>,
    present: Vec<u64>,
    full_frame: Vec<u64>,
    last_start: Option<Instant>,
    visible_objects: u32,
}

/// Viewer options besides the frame source.
#[derive(Debug, Default)]
pub struct Options {
    /// Logical font size; `None` = fit the screen.
    pub font_px: Option<f32>,
    /// `--dump-png` path and 1-based frame.
    pub dump: Option<(PathBuf, u64)>,
    /// `--input-script` commands.
    pub script: Option<Vec<ScriptCmd>>,
    /// `--bench` settings.
    pub bench: Option<Bench>,
}

/// Viewer state; driven by winit.
pub struct App {
    view: View,
    font_px: Option<f32>,
    dump: Option<(PathBuf, u64)>,
    script: Option<ScriptRunner>,
    bench: Option<BenchRun>,
    /// One simulation step per counted frame instead of wall-clock pacing.
    lockstep: bool,
    clock: Accumulator,
    last_redraw: Option<Instant>,
    held: HeldMoves,
    controlled: Option<ObjectId>,
    move_dir: Vec3,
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
    /// Viewer for `view`.
    pub fn new(view: View, opts: Options) -> Self {
        let controlled = match &view {
            View::Scene(s) => s
                .sim
                .world()
                .entities()
                .iter()
                .find(|e| matches!(e.motion, Motion::Controlled { .. }))
                .map(|e| e.id),
            View::Static(_) => None,
        };
        let lockstep = opts.script.is_some() || opts.dump.is_some() || opts.bench.is_some();
        Self {
            view,
            font_px: opts.font_px,
            dump: opts.dump,
            script: opts.script.map(ScriptRunner::new),
            bench: opts.bench.map(|cfg| BenchRun {
                cfg: Some(cfg),
                ..BenchRun::default()
            }),
            lockstep,
            clock: Accumulator::new(),
            last_redraw: None,
            held: HeldMoves::default(),
            controlled,
            move_dir: Vec3::ZERO,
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

    fn camera_action(&mut self, a: CameraAction) {
        if let View::Scene(s) = &mut self.view {
            a.apply(&mut s.camera);
        }
    }

    /// Sends a new move direction to the controlled entity when it changed.
    fn set_move(&mut self, dir: Vec3) -> Result<(), String> {
        if dir == self.move_dir {
            return Ok(());
        }
        let (View::Scene(s), Some(id)) = (&mut self.view, self.controlled) else {
            return Err("scene has no controlled entity".into());
        };
        s.sim
            .set_input(id, Input { move_dir: dir })
            .map_err(|e| format!("set_input: {e}"))?;
        self.move_dir = dir;
        Ok(())
    }

    fn on_key(&mut self, el: &ActiveEventLoop, action: KeyAction, pressed: bool) {
        match action {
            KeyAction::Camera(a) if pressed => self.camera_action(a),
            KeyAction::Quit if pressed => el.exit(),
            KeyAction::Move(k) => {
                self.held.set(k, pressed);
                if let View::Scene(s) = &self.view {
                    let dir = self.held.direction(s.camera.basis());
                    if self.controlled.is_some() {
                        if let Err(e) = self.set_move(dir) {
                            self.fail(el, e);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// Runs this frame's script commands; returns (dump path, quit).
    fn run_script(&mut self) -> Result<(Option<PathBuf>, bool), String> {
        let Some(runner) = self.script.as_mut() else {
            return Ok((None, false));
        };
        let mut dump = None;
        let mut quit = false;
        for cmd in runner.next_frame() {
            match cmd {
                ScriptCmd::Camera(a) => self.camera_action(a),
                ScriptCmd::Move(v) => self.set_move(v)?,
                ScriptCmd::Dump(p) => dump = Some(PathBuf::from(p)),
                ScriptCmd::Quit => quit = true,
                ScriptCmd::Wait(_) => {}
            }
        }
        Ok((dump, quit))
    }

    fn redraw(&mut self, el: &ActiveEventLoop) -> Result<(), String> {
        let Some(gpu) = self.gpu.as_ref() else {
            return Ok(());
        };
        let start = Instant::now();
        let size = gpu.window.inner_size();
        // Frames count once the window has the grid's size (or the system
        // refused it for MAX_SETTLE redraws), so dumps show the whole grid.
        let counted = size == self.want || self.settle >= MAX_SETTLE;
        if counted {
            self.frame_no += 1;
        } else {
            self.settle += 1;
        }

        let (script_dump, quit) = if counted {
            self.run_script()?
        } else {
            (None, false)
        };

        // Simulation: one step per counted frame in lockstep, else wall clock.
        let elapsed = self.last_redraw.map_or(Duration::ZERO, |t| start - t);
        self.last_redraw = Some(start);
        let steps = match (self.lockstep, counted) {
            (true, true) => 1,
            (true, false) => 0,
            (false, _) => self.clock.advance(elapsed),
        };
        let t_sim = Instant::now();
        let mut visible = 0;
        if let View::Scene(s) = &mut self.view {
            for _ in 0..steps {
                s.sim.step();
            }
        }
        let t_render = Instant::now();
        if let View::Scene(s) = &mut self.view {
            visible = s.render().visible_objects;
        }
        let t_blit = Instant::now();

        let (Some(gpu), Some(cache)) = (self.gpu.as_mut(), self.cache.as_mut()) else {
            return Ok(());
        };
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
        let t_present = Instant::now();

        let arg_dump = match &self.dump {
            Some((p, n)) if counted && *n == self.frame_no => Some(p.clone()),
            _ => None,
        };
        for path in script_dump.iter().chain(arg_dump.iter()) {
            write_png(path, &buf, size.width, size.height)?;
            eprintln!(
                "omni-desktop: frame {} tick {} ({}x{} px, scale {}, {} tiles, {} baked) written to {}",
                self.frame_no,
                match &self.view {
                    View::Scene(s) => s.sim.tick(),
                    View::Static(_) => 0,
                },
                size.width,
                size.height,
                self.scale,
                cache.len(),
                cache.misses(),
                path.display()
            );
        }
        buf.present().map_err(|e| format!("present: {e}"))?;
        let t_end = Instant::now();

        if let Some(b) = self.bench.as_mut() {
            let cfg = b.cfg.clone().unwrap_or(Bench {
                warmup: 0,
                frames: 0,
                samples: None,
            });
            if counted && self.frame_no > cfg.warmup {
                let ns = |a: Instant, z: Instant| (z - a).as_nanos() as u64;
                b.simulation.push(ns(t_sim, t_render));
                b.character_generation.push(ns(t_render, t_blit));
                b.glyph_presentation.push(ns(t_blit, t_present));
                b.present.push(ns(t_present, t_end));
                if let Some(prev) = b.last_start {
                    b.full_frame.push(ns(prev, start));
                }
                b.visible_objects = visible;
            }
            b.last_start = Some(start);
            if counted && self.frame_no >= cfg.warmup + cfg.frames {
                self.finish_bench(size)?;
                el.exit();
            }
        }
        if arg_dump.is_some() || quit {
            el.exit();
        }
        Ok(())
    }

    fn finish_bench(&mut self, size: PhysicalSize<u32>) -> Result<(), String> {
        let Some(b) = self.bench.take() else {
            return Ok(());
        };
        let cfg = b.cfg.clone().unwrap_or(Bench {
            warmup: 0,
            frames: 0,
            samples: None,
        });
        let series = [
            ("simulation", &b.simulation),
            ("character_generation", &b.character_generation),
            ("glyph_presentation", &b.glyph_presentation),
            ("present", &b.present),
            ("full_frame", &b.full_frame),
        ];
        let grid = self.view.grid();
        let (cw, ch) = self
            .cache
            .as_ref()
            .map_or((0, 0), |c| (c.atlas().cell_w(), c.atlas().cell_h()));
        let name = match &self.view {
            View::Scene(s) => s.name.clone(),
            View::Static(_) => "test-pattern".into(),
        };
        let mut out = format!(
            "{{\"mode\":\"desktop-bench\",\"scene\":{:?},\"grid\":[{},{}],\"window_px\":[{},{}],\"scale_factor\":{},\
\"font_px_logical\":{},\"cell_px\":[{cw},{ch}],\"warmup\":{},\"frames\":{},\"visible_objects\":{},\"tiles\":{},\
\"control_flow\":\"Poll\",\"stepping\":\"1 FIXED_DT step per frame\"",
            name,
            grid.width,
            grid.height,
            size.width,
            size.height,
            self.scale,
            self.font_px.unwrap_or(0.0),
            cfg.warmup,
            cfg.frames,
            b.visible_objects,
            self.cache.as_ref().map_or(0, TileCache::len),
        );
        for (k, v) in series {
            let s = summarize(v).map_or("null".into(), |s| s.to_json());
            out.push_str(&format!(",\"{k}\":{s}"));
        }
        match rss_kib() {
            Some((kib, how)) => out.push_str(&format!(",\"rss_kib\":{kib},\"rss_method\":{how:?}")),
            None => out.push_str(",\"rss_kib\":null"),
        }
        out.push_str(
            ",\"notes\":\"character_generation = core render(); glyph_presentation = tile blit into the softbuffer \
buffer; present = softbuffer present() incl. compositor/vsync wait; full_frame = start-to-start interval\"}",
        );
        println!("{out}");
        if let Some(path) = &cfg.samples {
            let mut raw = String::from("{\"unit\":\"ns\"");
            for (k, v) in series {
                raw.push_str(&format!(",\"{k}\":{v:?}"));
            }
            raw.push('}');
            std::fs::write(path, raw).map_err(|e| format!("{}: {e}", path.display()))?;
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
            WindowEvent::KeyboardInput { event, .. } => {
                if let Some(a) = map_key(&event.logical_key) {
                    self.on_key(el, a, event.state == ElementState::Pressed);
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                if let Some(a) = wheel_zoom(delta) {
                    self.camera_action(a);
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

    fn exiting(&mut self, _el: &ActiveEventLoop) {
        if self.clock.dropped() > 0 {
            eprintln!(
                "omni-desktop: {} simulation steps dropped by the {}-step frame cap",
                self.clock.dropped(),
                omni_core::simulation::MAX_STEPS_PER_FRAME
            );
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if self.bench.is_some() {
            if let Some(g) = &self.gpu {
                g.window.request_redraw();
            }
            el.set_control_flow(ControlFlow::Poll);
            return;
        }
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
