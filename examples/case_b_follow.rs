//! Case B sample follow controller (design.md "Case B freeze (N4)").
//!
//! Drives the leader `rover` of a v3 scene with the frozen B2 script and the
//! companion `pod` with a trail-following controller, through the public
//! API only (`Simulation::set_pose_target`, `Simulation::entity_pose`). It
//! writes the per-step pose targets to a script file that C++ and Python
//! replay; they never re-run this controller.
//!
//! ```text
//! cargo run --release -p omni-scene --example case_b_follow -- \
//!     assets/scenes/case-b-drive.json 1200 targets.txt [--state state.csv] \
//!     [--frames DIR] [--every N] [--replay targets.txt]
//! ```
//!
//! Target script format (`omni-pose-targets 1`, text, UTF-8):
//! - line 1: `omni-pose-targets 1`
//! - `#` lines: comments (scene, seed, steps, step length)
//! - every other line: `step object x y z yaw`. `step` is the 0-based step
//!   number; set this target with `set_pose_target(object, (x, y, z), yaw)`
//!   just before calling `step()` for the `step`-th time. `object` is the
//!   `ObjectId` index; `x y z yaw` are f32 printed as the shortest decimal
//!   that reads back to the same f32 (yaw in radians). Every step lists both
//!   cars, leader first. Parse each number straight to f32 (C `strtof`,
//!   Python `ctypes.c_float(float(s))`): the decimal round-trips exactly.
//!
//! `--state` writes one CSV row per step (after the step) with both poses,
//! the follow distances and the controller mode (B4 evidence). `--frames`
//! writes the CharacterFrame after every `--every`-th step (and step 0) as
//! `fNNNNN.ocf`: `OCF1`, width u16 LE, height u16 LE, then per cell glyph,
//! fg r g b, bg r g b. `--replay` reads a target script instead of running
//! the controller (to check the script reproduces the run).

use std::collections::VecDeque;
use std::f32::consts::PI;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use omni_core::{
    render, Camera, Cell, CharacterFrame, EntityPose, Motion, ObjectId, SimConfig, Simulation,
    Vec3, FIXED_DT,
};

/// Frozen numbers (design.md, sample follow controller).
const FOLLOW: f32 = 6.0;
const STOP_AT: f32 = 6.25;
const GO_AT: f32 = 6.75;
const HARD_MIN: f32 = 4.6;
const TRAIL_LEN: usize = 600;
/// Leader counts as stopped below this move per step.
const STILL: f32 = 1e-4;

/// One B2 leader phase: drive at `speed` toward heading `yaw_deg`, for
/// `secs` once the heading is reached (`None`: only until it is reached).
struct Phase {
    name: &'static str,
    yaw_deg: f32,
    speed: f32,
    secs: Option<f32>,
}

const SCRIPT: [Phase; 6] = [
    Phase {
        name: "forward",
        yaw_deg: 0.0,
        speed: 2.5,
        secs: Some(6.0),
    },
    Phase {
        name: "turn-left-90",
        yaw_deg: 90.0,
        speed: 2.5,
        secs: None,
    },
    Phase {
        name: "forward",
        yaw_deg: 90.0,
        speed: 2.5,
        secs: Some(4.0),
    },
    Phase {
        name: "turn-right-45",
        yaw_deg: 45.0,
        speed: 2.5,
        secs: None,
    },
    Phase {
        name: "stop",
        yaw_deg: 45.0,
        speed: 0.0,
        secs: Some(3.0),
    },
    Phase {
        name: "restart",
        yaw_deg: 45.0,
        speed: 2.5,
        secs: Some(4.0),
    },
];

/// Shortest signed angle from `a` to `b`, radians in (-π, π].
fn wrap(d: f32) -> f32 {
    let mut d = d % (2.0 * PI);
    if d > PI {
        d -= 2.0 * PI;
    } else if d <= -PI {
        d += 2.0 * PI;
    }
    d
}

/// The leader script state: which phase, and the step its timer started.
struct Leader {
    phase: usize,
    since: Option<u64>,
}

impl Leader {
    /// Target for this step, given the leader's pose and turn limit.
    fn target(
        &mut self,
        step: u64,
        pose: EntityPose,
        turn_rate: f32,
    ) -> (EntityPose, &'static str) {
        loop {
            let Some(ph) = SCRIPT.get(self.phase) else {
                return (pose, "end");
            };
            let want = ph.yaw_deg.to_radians();
            let reached = wrap(want - pose.yaw).abs() < 1e-4;
            if reached && self.since.is_none() {
                self.since = Some(step);
            }
            let done = match (ph.secs, self.since) {
                (None, Some(_)) => true,
                (Some(s), Some(t0)) => (step - t0) as f32 * FIXED_DT >= s - 1e-6,
                _ => false,
            };
            if done {
                self.phase += 1;
                self.since = None;
                continue;
            }
            // Turn as the core will (≤ turn_rate·dt), then aim one step of
            // travel along the new heading: the car drives on arcs, never
            // sideways.
            let max = turn_rate * FIXED_DT;
            let yaw = pose.yaw + wrap(want - pose.yaw).clamp(-max, max);
            let step_len = ph.speed * FIXED_DT;
            let pos = pose.pos + Vec3::new(yaw.cos(), yaw.sin(), 0.0) * step_len;
            return (EntityPose { pos, yaw: want }, ph.name);
        }
    }
}

/// Companion controller: a ring of the leader's recent poses.
struct Follower {
    trail: VecDeque<EntityPose>,
    hold: bool,
}

impl Follower {
    /// Seeds the trail as if the leader had driven in along its start
    /// heading at 2.5 units/s (so the companion has a trail at step 0).
    fn new(leader: EntityPose) -> Self {
        let back = Vec3::new(leader.yaw.cos(), leader.yaw.sin(), 0.0) * (2.5 * FIXED_DT);
        let mut trail = VecDeque::with_capacity(TRAIL_LEN);
        for i in (0..TRAIL_LEN).rev() {
            trail.push_back(EntityPose {
                pos: leader.pos - back * i as f32,
                yaw: leader.yaw,
            });
        }
        Self { trail, hold: true }
    }

    fn record(&mut self, leader: EntityPose) {
        if self.trail.len() == TRAIL_LEN {
            self.trail.pop_front();
        }
        self.trail.push_back(leader);
    }

    /// Trail length from the leader back to the trail point nearest `p`.
    fn trail_distance(&self, p: Vec3) -> f32 {
        let mut acc = 0.0;
        let (mut best, mut best_acc) = (f32::INFINITY, 0.0);
        let mut prev: Option<Vec3> = None;
        for q in self.trail.iter().rev() {
            if let Some(pr) = prev {
                acc += (pr - q.pos).truncate().length();
            }
            prev = Some(q.pos);
            let d = (q.pos - p).truncate().length();
            if d < best {
                best = d;
                best_acc = acc;
            }
        }
        best_acc
    }

    /// Newest trail pose at least FOLLOW behind the leader along the trail.
    fn follow_point(&self) -> EntityPose {
        let mut acc = 0.0;
        let mut prev: Option<EntityPose> = None;
        for q in self.trail.iter().rev() {
            if let Some(pr) = prev {
                acc += (pr.pos - q.pos).truncate().length();
            }
            if acc >= FOLLOW {
                return *q;
            }
            prev = Some(*q);
        }
        self.trail[0]
    }

    /// Target for the companion. Hold (own pose) when it has closed to
    /// STOP_AT behind a stopped leader, or below HARD_MIN at any time; go
    /// again (trail pose) once the trail distance passes GO_AT.
    fn target(
        &mut self,
        own: EntityPose,
        leader: EntityPose,
        leader_still: bool,
    ) -> (EntityPose, f32, f32) {
        let d = self.trail_distance(own.pos);
        let centre = (leader.pos - own.pos).truncate().length();
        if centre < HARD_MIN || (d <= STOP_AT && leader_still) {
            self.hold = true;
        } else if d > GO_AT {
            self.hold = false;
        }
        let t = if self.hold { own } else { self.follow_point() };
        (t, d, centre)
    }
}

fn find(sim: &Simulation, label: &str) -> Result<ObjectId, String> {
    sim.world()
        .entities()
        .iter()
        .find(|e| e.label.as_deref() == Some(label))
        .map(|e| e.id)
        .ok_or_else(|| format!("no entity {label:?}"))
}

fn turn_rate(sim: &Simulation, id: ObjectId) -> Result<f32, String> {
    match sim.world().entity(id).map(|e| &e.motion) {
        Some(Motion::Driven { turn_rate, .. }) => Ok(*turn_rate),
        _ => Err(format!("entity {} is not driven", id.0)),
    }
}

fn write_frame(dir: &Path, step: u64, frame: &CharacterFrame) -> std::io::Result<()> {
    let size = frame.size();
    let mut out = Vec::with_capacity(8 + frame.cells().len() * 7);
    out.extend_from_slice(b"OCF1");
    out.extend_from_slice(&size.width.to_le_bytes());
    out.extend_from_slice(&size.height.to_le_bytes());
    for c in frame.cells() {
        out.extend_from_slice(&[c.glyph, c.fg.r, c.fg.g, c.fg.b, c.bg.r, c.bg.g, c.bg.b]);
    }
    std::fs::write(dir.join(format!("f{step:05}.ocf")), out)
}

fn parse_script(text: &str) -> Result<Vec<Vec<(u32, EntityPose)>>, String> {
    let mut lines = text.lines();
    if lines.next() != Some("omni-pose-targets 1") {
        return Err("not an omni-pose-targets 1 file".into());
    }
    let mut steps: Vec<Vec<(u32, EntityPose)>> = Vec::new();
    for (n, line) in lines.enumerate() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let f: Vec<&str> = line.split_whitespace().collect();
        let bad = || format!("line {}: {line:?}", n + 2);
        if f.len() != 6 {
            return Err(bad());
        }
        let step: usize = f[0].parse().map_err(|_| bad())?;
        let object: u32 = f[1].parse().map_err(|_| bad())?;
        let v: Vec<f32> = f[2..]
            .iter()
            .map(|s| s.parse::<f32>())
            .collect::<Result<_, _>>()
            .map_err(|_| bad())?;
        if steps.len() <= step {
            steps.resize(step + 1, Vec::new());
        }
        steps[step].push((
            object,
            EntityPose {
                pos: Vec3::new(v[0], v[1], v[2]),
                yaw: v[3],
            },
        ));
    }
    Ok(steps)
}

struct Args {
    scene: PathBuf,
    steps: u64,
    out: PathBuf,
    state: Option<PathBuf>,
    frames: Option<PathBuf>,
    every: u64,
    replay: Option<PathBuf>,
}

fn args() -> Result<Args, String> {
    let mut it = std::env::args().skip(1);
    let usage = "usage: case_b_follow <scene> <steps> <targets-out> [--state CSV] [--frames DIR] [--every N] [--replay SCRIPT]";
    let scene = it.next().ok_or(usage)?.into();
    let steps = it.next().ok_or(usage)?.parse().map_err(|_| usage)?;
    let out = it.next().ok_or(usage)?.into();
    let mut a = Args {
        scene,
        steps,
        out,
        state: None,
        frames: None,
        every: 1,
        replay: None,
    };
    while let Some(flag) = it.next() {
        let v = it.next().ok_or(usage)?;
        match flag.as_str() {
            "--state" => a.state = Some(v.into()),
            "--frames" => a.frames = Some(v.into()),
            "--every" => a.every = v.parse().ok().filter(|&n| n > 0).ok_or(usage)?,
            "--replay" => a.replay = Some(v.into()),
            _ => return Err(usage.into()),
        }
    }
    Ok(a)
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let a = args()?;
    let omni_scene::LoadedScene { desc, world } = omni_scene::load_path(&a.scene)?;
    let style = desc.background()?;
    let palette = world.palette();
    let background = Cell {
        glyph: style.glyph,
        fg: palette.get(style.fg).unwrap_or_default(),
        bg: palette.get(style.bg).unwrap_or_default(),
        depth: f32::INFINITY,
        object: None,
    };
    let mut sim = Simulation::new(world, SimConfig { seed: desc.seed });
    let (rover, pod) = (find(&sim, "rover")?, find(&sim, "pod")?);
    let rate = turn_rate(&sim, rover)?;
    let camera = Camera::new(desc.camera_desc())?;
    let mut frame = CharacterFrame::new(desc.frame_size())?;
    let replay = match &a.replay {
        Some(p) => Some(parse_script(&std::fs::read_to_string(p)?)?),
        None => None,
    };
    if let Some(dir) = &a.frames {
        std::fs::create_dir_all(dir)?;
        render(sim.world(), &camera, background, &mut frame);
        write_frame(dir, 0, &frame)?;
    }
    let pose = |s: &Simulation, id| s.entity_pose(id).ok_or("pose missing");
    let mut leader = Leader {
        phase: 0,
        since: None,
    };
    let mut follower = Follower::new(pose(&sim, rover)?);
    let mut script = String::new();
    writeln!(script, "omni-pose-targets 1")?;
    writeln!(
        script,
        "# scene {} seed {} steps {} dt 1/60",
        desc.name, desc.seed, a.steps
    )?;
    writeln!(
        script,
        "# step object x y z yaw; objects rover={} pod={}",
        rover.0, pod.0
    )?;
    let mut state = String::from(
        "step,t,phase,mode,rover_x,rover_y,rover_yaw_deg,pod_x,pod_y,pod_yaw_deg,trail_dist,centre_dist,rover_turn_dps,pod_turn_dps,pod_speed\n",
    );
    let mut last_leader = pose(&sim, rover)?;
    let mut leader_still = true;
    for k in 0..a.steps {
        let (lp, cp) = (pose(&sim, rover)?, pose(&sim, pod)?);
        let (phase, mode, dist, centre);
        let targets: Vec<(ObjectId, EntityPose)> = match &replay {
            Some(r) => {
                (phase, mode, dist, centre) = (
                    "replay",
                    "replay",
                    follower.trail_distance(cp.pos),
                    (lp.pos - cp.pos).truncate().length(),
                );
                r.get(k as usize).map_or(Vec::new(), |v| {
                    v.iter().map(|(o, p)| (ObjectId(*o), *p)).collect()
                })
            }
            None => {
                let (lt, ph) = leader.target(k, lp, rate);
                let (ct, d, c) = follower.target(cp, lp, leader_still);
                (phase, mode, dist, centre) = (ph, if follower.hold { "hold" } else { "go" }, d, c);
                vec![(rover, lt), (pod, ct)]
            }
        };
        for (id, t) in &targets {
            sim.set_pose_target(*id, *t)?;
            writeln!(
                script,
                "{k} {} {} {} {} {}",
                id.0, t.pos.x, t.pos.y, t.pos.z, t.yaw
            )?;
        }
        sim.step();
        let (ln, cn) = (pose(&sim, rover)?, pose(&sim, pod)?);
        leader_still = (ln.pos - last_leader.pos).length() < STILL;
        last_leader = ln;
        follower.record(ln);
        let dps = |a: EntityPose, b: EntityPose| wrap(b.yaw - a.yaw).to_degrees() / FIXED_DT;
        writeln!(
            state,
            "{},{:.4},{phase},{mode},{:.4},{:.4},{:.3},{:.4},{:.4},{:.3},{dist:.4},{centre:.4},{:.3},{:.3},{:.4}",
            k + 1,
            (k + 1) as f32 * FIXED_DT,
            ln.pos.x,
            ln.pos.y,
            ln.yaw.to_degrees(),
            cn.pos.x,
            cn.pos.y,
            cn.yaw.to_degrees(),
            dps(lp, ln),
            dps(cp, cn),
            (cn.pos - cp.pos).length() / FIXED_DT,
        )?;
        if let Some(dir) = &a.frames {
            if (k + 1) % a.every == 0 {
                render(sim.world(), &camera, background, &mut frame);
                write_frame(dir, k + 1, &frame)?;
            }
        }
    }
    if a.replay.is_none() {
        std::fs::write(&a.out, script)?;
    }
    if let Some(p) = &a.state {
        std::fs::File::create(p)?.write_all(state.as_bytes())?;
    }
    eprintln!("case_b_follow: {} steps, tick {}", a.steps, sim.tick());
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("case_b_follow: {e}");
            ExitCode::FAILURE
        }
    }
}
