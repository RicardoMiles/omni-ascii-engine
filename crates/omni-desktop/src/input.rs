//! Keyboard, wheel and script input, mapped onto the frozen camera and
//! simulation APIs (`Camera::pan/zoom/reset`, `Simulation::set_input`).

use omni_core::{Basis, Camera, Vec3};
use winit::event::MouseScrollDelta;
use winit::keyboard::{Key, NamedKey};

/// Columns moved by one horizontal pan key press.
pub const PAN_COLS: f32 = 4.0;
/// Rows moved by one vertical pan key press.
pub const PAN_ROWS: f32 = 2.0;
/// Zoom factor of one `+`/`-` press or one wheel line.
pub const ZOOM_STEP: f32 = 1.25;
/// Pixel-wheel distance treated as one line.
const PIXELS_PER_LINE: f64 = 40.0;
/// Most script commands accepted.
pub const MAX_SCRIPT_COMMANDS: usize = 10_000;
/// Longest `wait` in frames.
pub const MAX_WAIT_FRAMES: u64 = 1_000_000;

/// A camera action.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CameraAction {
    /// Pan by cells (`dy` positive = screen down).
    Pan(f32, f32),
    /// Multiply zoom.
    Zoom(f32),
    /// Back to the scene's start view.
    Reset,
}

impl CameraAction {
    /// Applies the action. World coordinates are never touched.
    pub fn apply(self, camera: &mut Camera) {
        match self {
            CameraAction::Pan(dx, dy) => camera.pan(dx, dy),
            CameraAction::Zoom(f) => camera.zoom(f),
            CameraAction::Reset => camera.reset(),
        }
    }
}

/// Keys that steer the controllable entity while held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveKey {
    /// Screen-up along the ground (I).
    Forward,
    /// Screen-down along the ground (K).
    Back,
    /// Screen-left (J).
    Left,
    /// Screen-right (L).
    Right,
    /// World +Z (O).
    Up,
    /// World −Z (U).
    Down,
}

/// What a key press means.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum KeyAction {
    /// Camera action (fires on press and key repeat).
    Camera(CameraAction),
    /// Held movement key.
    Move(MoveKey),
    /// Close the viewer.
    Quit,
}

/// Maps a logical key: arrows/WASD pan, `+`/`=`/`-`/`_` zoom, R reset,
/// IJKL/U/O move the controllable entity, Escape quits.
pub fn map_key(key: &Key) -> Option<KeyAction> {
    use CameraAction::{Pan, Reset, Zoom};
    let a = match key {
        Key::Named(NamedKey::ArrowLeft) => KeyAction::Camera(Pan(-PAN_COLS, 0.0)),
        Key::Named(NamedKey::ArrowRight) => KeyAction::Camera(Pan(PAN_COLS, 0.0)),
        Key::Named(NamedKey::ArrowUp) => KeyAction::Camera(Pan(0.0, -PAN_ROWS)),
        Key::Named(NamedKey::ArrowDown) => KeyAction::Camera(Pan(0.0, PAN_ROWS)),
        Key::Named(NamedKey::Escape) => KeyAction::Quit,
        Key::Character(s) => match s.to_lowercase().as_str() {
            "a" => KeyAction::Camera(Pan(-PAN_COLS, 0.0)),
            "d" => KeyAction::Camera(Pan(PAN_COLS, 0.0)),
            "w" => KeyAction::Camera(Pan(0.0, -PAN_ROWS)),
            "s" => KeyAction::Camera(Pan(0.0, PAN_ROWS)),
            "+" | "=" => KeyAction::Camera(Zoom(ZOOM_STEP)),
            "-" | "_" => KeyAction::Camera(Zoom(1.0 / ZOOM_STEP)),
            "r" => KeyAction::Camera(Reset),
            "i" => KeyAction::Move(MoveKey::Forward),
            "k" => KeyAction::Move(MoveKey::Back),
            "j" => KeyAction::Move(MoveKey::Left),
            "l" => KeyAction::Move(MoveKey::Right),
            "o" => KeyAction::Move(MoveKey::Up),
            "u" => KeyAction::Move(MoveKey::Down),
            _ => return None,
        },
        _ => return None,
    };
    Some(a)
}

/// Wheel up zooms in by [`ZOOM_STEP`] per line.
pub fn wheel_zoom(delta: MouseScrollDelta) -> Option<CameraAction> {
    let lines = match delta {
        MouseScrollDelta::LineDelta(_, y) => f64::from(y),
        MouseScrollDelta::PixelDelta(p) => p.y / PIXELS_PER_LINE,
    };
    if lines == 0.0 || !lines.is_finite() {
        return None;
    }
    Some(CameraAction::Zoom(ZOOM_STEP.powf(lines as f32)))
}

/// Held movement keys.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HeldMoves {
    keys: [bool; 6],
}

impl HeldMoves {
    fn slot(k: MoveKey) -> usize {
        k as usize
    }

    /// Records a press (`true`) or release.
    pub fn set(&mut self, k: MoveKey, down: bool) {
        self.keys[Self::slot(k)] = down;
    }

    /// World move direction for the camera basis: forward/back follow the
    /// view direction flattened onto XY, left/right follow screen right,
    /// up/down are world Z. Not normalised (the simulation normalises).
    pub fn direction(&self, basis: Basis) -> Vec3 {
        let flat = |v: Vec3| Vec3::new(v.x, v.y, 0.0).normalize_or_zero();
        let fwd = flat(basis.forward);
        let right = flat(basis.right);
        let k = |m| if self.keys[Self::slot(m)] { 1.0 } else { 0.0 };
        fwd * (k(MoveKey::Forward) - k(MoveKey::Back))
            + right * (k(MoveKey::Right) - k(MoveKey::Left))
            + Vec3::Z * (k(MoveKey::Up) - k(MoveKey::Down))
    }
}

/// One `--input-script` command.
#[derive(Debug, Clone, PartialEq)]
pub enum ScriptCmd {
    /// `pan dx,dy` (cells).
    Camera(CameraAction),
    /// `move x,y,z` world direction for the controllable entity (`move 0,0,0` stops).
    Move(Vec3),
    /// `wait N`: let N frames pass.
    Wait(u64),
    /// `dump <path>`: write this frame's pixels to a PNG.
    Dump(String),
    /// `quit`: close the viewer.
    Quit,
}

fn floats<const N: usize>(cmd: &str, arg: &str) -> Result<[f32; N], String> {
    let parts: Vec<&str> = arg.split(',').map(str::trim).collect();
    if parts.len() != N {
        return Err(format!(
            "{cmd}: expected {N} comma-separated numbers, got {arg:?}"
        ));
    }
    let mut out = [0.0; N];
    for (o, p) in out.iter_mut().zip(parts) {
        let v: f32 = p.parse().map_err(|_| format!("{cmd}: bad number {p:?}"))?;
        if !v.is_finite() {
            return Err(format!("{cmd}: number must be finite, got {p:?}"));
        }
        *o = v;
    }
    Ok(out)
}

/// Parses `"pan 5,0; zoom 2; reset; move 1,0,0; wait 30; dump a.png; quit"`.
/// Commands are separated by `;` or newlines; empty commands are skipped.
///
/// # Errors
/// A message naming the bad command.
pub fn parse_script(text: &str) -> Result<Vec<ScriptCmd>, String> {
    let mut out = Vec::new();
    for raw in text.split([';', '\n']) {
        let raw = raw.trim();
        if raw.is_empty() {
            continue;
        }
        if out.len() >= MAX_SCRIPT_COMMANDS {
            return Err(format!(
                "script has more than {MAX_SCRIPT_COMMANDS} commands"
            ));
        }
        let (cmd, arg) = raw.split_once(char::is_whitespace).unwrap_or((raw, ""));
        let arg = arg.trim();
        let no_arg = |c: ScriptCmd| {
            if arg.is_empty() {
                Ok(c)
            } else {
                Err(format!("{cmd}: takes no argument"))
            }
        };
        out.push(match cmd {
            "pan" => {
                let [dx, dy] = floats::<2>(cmd, arg)?;
                ScriptCmd::Camera(CameraAction::Pan(dx, dy))
            }
            "zoom" => {
                let [f] = floats::<1>(cmd, arg)?;
                if f <= 0.0 {
                    return Err(format!("zoom: factor must be positive, got {arg}"));
                }
                ScriptCmd::Camera(CameraAction::Zoom(f))
            }
            "reset" => no_arg(ScriptCmd::Camera(CameraAction::Reset))?,
            "move" => ScriptCmd::Move(Vec3::from_array(floats::<3>(cmd, arg)?)),
            "wait" => {
                let n: u64 = arg
                    .parse()
                    .map_err(|_| format!("wait: bad frame count {arg:?}"))?;
                if n > MAX_WAIT_FRAMES {
                    return Err(format!("wait: at most {MAX_WAIT_FRAMES} frames"));
                }
                ScriptCmd::Wait(n)
            }
            "dump" => {
                if arg.is_empty() {
                    return Err("dump: needs a path".into());
                }
                ScriptCmd::Dump(arg.to_string())
            }
            "quit" => no_arg(ScriptCmd::Quit)?,
            other => return Err(format!("unknown script command {other:?}")),
        });
    }
    Ok(out)
}

/// Runs a script one frame at a time.
#[derive(Debug, Clone, Default)]
pub struct ScriptRunner {
    cmds: Vec<ScriptCmd>,
    pos: usize,
    wait: u64,
}

impl ScriptRunner {
    /// Runner over parsed commands.
    pub fn new(cmds: Vec<ScriptCmd>) -> Self {
        Self {
            cmds,
            pos: 0,
            wait: 0,
        }
    }

    /// True when every command has run.
    #[cfg(test)]
    pub fn finished(&self) -> bool {
        self.pos >= self.cmds.len() && self.wait == 0
    }

    /// Commands for the next frame, run before it is simulated and rendered:
    /// everything up to and including the next `dump` (which then applies
    /// to this frame), stopping early at a `wait`.
    pub fn next_frame(&mut self) -> Vec<ScriptCmd> {
        let mut out = Vec::new();
        if self.wait > 0 {
            self.wait -= 1;
            return out;
        }
        while let Some(c) = self.cmds.get(self.pos).cloned() {
            self.pos += 1;
            match c {
                ScriptCmd::Wait(n) => {
                    self.wait = n.saturating_sub(1);
                    if n > 0 {
                        break;
                    }
                }
                ScriptCmd::Dump(_) => {
                    out.push(c);
                    break;
                }
                c => out.push(c),
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use omni_core::CameraDesc;
    use winit::dpi::PhysicalPosition;
    use winit::keyboard::SmolStr;

    fn ch(s: &str) -> Key {
        Key::Character(SmolStr::new(s))
    }

    #[test]
    fn keys_map_to_actions() {
        use CameraAction::*;
        assert_eq!(
            map_key(&Key::Named(NamedKey::ArrowLeft)),
            Some(KeyAction::Camera(Pan(-4.0, 0.0)))
        );
        assert_eq!(
            map_key(&Key::Named(NamedKey::ArrowDown)),
            Some(KeyAction::Camera(Pan(0.0, 2.0)))
        );
        assert_eq!(map_key(&ch("D")), Some(KeyAction::Camera(Pan(4.0, 0.0))));
        assert_eq!(map_key(&ch("w")), Some(KeyAction::Camera(Pan(0.0, -2.0))));
        assert_eq!(map_key(&ch("+")), Some(KeyAction::Camera(Zoom(1.25))));
        assert_eq!(map_key(&ch("=")), Some(KeyAction::Camera(Zoom(1.25))));
        assert_eq!(map_key(&ch("-")), Some(KeyAction::Camera(Zoom(0.8))));
        assert_eq!(map_key(&ch("r")), Some(KeyAction::Camera(Reset)));
        assert_eq!(map_key(&ch("i")), Some(KeyAction::Move(MoveKey::Forward)));
        assert_eq!(map_key(&ch("u")), Some(KeyAction::Move(MoveKey::Down)));
        assert_eq!(
            map_key(&Key::Named(NamedKey::Escape)),
            Some(KeyAction::Quit)
        );
        assert_eq!(map_key(&ch("x")), None);
        assert_eq!(map_key(&Key::Named(NamedKey::Tab)), None);
    }

    #[test]
    fn wheel_zooms_per_line() {
        assert_eq!(
            wheel_zoom(MouseScrollDelta::LineDelta(0.0, 1.0)),
            Some(CameraAction::Zoom(1.25))
        );
        let Some(CameraAction::Zoom(f)) = wheel_zoom(MouseScrollDelta::LineDelta(0.0, -2.0)) else {
            panic!()
        };
        assert!((f - 0.64).abs() < 1e-6);
        let px = MouseScrollDelta::PixelDelta(PhysicalPosition::new(0.0, 40.0));
        assert_eq!(wheel_zoom(px), Some(CameraAction::Zoom(1.25)));
        assert_eq!(wheel_zoom(MouseScrollDelta::LineDelta(3.0, 0.0)), None);
    }

    #[test]
    fn camera_actions_change_only_the_camera_and_reset_restores() {
        let mut cam = Camera::new(CameraDesc::default()).unwrap();
        let home = cam.desc();
        CameraAction::Pan(5.0, 0.0).apply(&mut cam);
        assert_ne!(cam.desc().target, home.target);
        CameraAction::Zoom(2.0).apply(&mut cam);
        assert_eq!(cam.desc().zoom, home.zoom * 2.0);
        CameraAction::Reset.apply(&mut cam);
        assert_eq!(cam.desc(), home);
    }

    #[test]
    fn held_moves_follow_the_screen() {
        let cam = Camera::new(CameraDesc::default()).unwrap();
        let mut h = HeldMoves::default();
        assert_eq!(h.direction(cam.basis()), Vec3::ZERO);
        h.set(MoveKey::Forward, true);
        let d = h.direction(cam.basis());
        // Default yaw 45°: screen-up on the ground is +X +Y.
        assert!(
            (d - Vec3::new(1.0, 1.0, 0.0).normalize()).length() < 1e-5,
            "{d}"
        );
        h.set(MoveKey::Back, true);
        assert!(
            h.direction(cam.basis()).length() < 1e-6,
            "opposite keys cancel"
        );
        h.set(MoveKey::Forward, false);
        h.set(MoveKey::Back, false);
        h.set(MoveKey::Right, true);
        let r = h.direction(cam.basis());
        assert!(
            (r - Vec3::new(1.0, -1.0, 0.0).normalize()).length() < 1e-5,
            "{r}"
        );
        h.set(MoveKey::Right, false);
        h.set(MoveKey::Up, true);
        assert_eq!(h.direction(cam.basis()), Vec3::Z);
    }

    #[test]
    fn script_parses() {
        let s = parse_script("pan 5,0; zoom 2;reset\nmove 1, 0, 0; wait 30; dump out/a.png; quit;")
            .unwrap();
        assert_eq!(
            s,
            vec![
                ScriptCmd::Camera(CameraAction::Pan(5.0, 0.0)),
                ScriptCmd::Camera(CameraAction::Zoom(2.0)),
                ScriptCmd::Camera(CameraAction::Reset),
                ScriptCmd::Move(Vec3::X),
                ScriptCmd::Wait(30),
                ScriptCmd::Dump("out/a.png".into()),
                ScriptCmd::Quit,
            ]
        );
        assert_eq!(parse_script(" ; ;").unwrap(), vec![]);
    }

    #[test]
    fn script_errors() {
        for bad in [
            "pan 5",
            "pan 5,x",
            "pan nan,0",
            "pan inf,0",
            "zoom 0",
            "zoom -2",
            "reset now",
            "move 1,0",
            "wait -1",
            "wait 9999999",
            "dump",
            "jump 3",
        ] {
            assert!(parse_script(bad).is_err(), "{bad:?}");
        }
        let long = "reset;".repeat(MAX_SCRIPT_COMMANDS + 1);
        assert!(parse_script(&long).is_err());
    }

    #[test]
    fn runner_schedules_frames() {
        let mut r = ScriptRunner::new(
            parse_script("pan 1,0; dump a.png; zoom 2; wait 2; reset; dump b.png; quit").unwrap(),
        );
        assert_eq!(
            r.next_frame(),
            vec![
                ScriptCmd::Camera(CameraAction::Pan(1.0, 0.0)),
                ScriptCmd::Dump("a.png".into())
            ]
        );
        // Frame 2: zoom, then wait 2 covers frames 2 and 3.
        assert_eq!(
            r.next_frame(),
            vec![ScriptCmd::Camera(CameraAction::Zoom(2.0))]
        );
        assert_eq!(r.next_frame(), vec![]);
        assert_eq!(
            r.next_frame(),
            vec![
                ScriptCmd::Camera(CameraAction::Reset),
                ScriptCmd::Dump("b.png".into())
            ]
        );
        assert!(!r.finished());
        assert_eq!(r.next_frame(), vec![ScriptCmd::Quit]);
        assert!(r.finished());
        assert_eq!(r.next_frame(), vec![]);
    }
}
