//! `--pose-script`: replays an `omni-pose-targets 1` file, as written by
//! `examples/case_b_follow.rs`, through the public
//! [`Simulation::set_pose_target`]. Input path only: the viewer sets the
//! targets of step `k` just before the `k`-th `step()`, exactly as the
//! example and the C++/Python replays do, and never runs a controller.

use std::path::Path;

use omni_core::{EntityPose, Motion, ObjectId, Simulation, Vec3};

/// Largest script file read, bytes (a 1200-step two-car script is ~100 KB).
pub const MAX_SCRIPT_BYTES: u64 = 64 << 20;
/// Most steps a script may cover (about 4.6 hours at 60 steps/s).
pub const MAX_SCRIPT_STEPS: usize = 1_000_000;
/// Most targets set in one step.
pub const MAX_TARGETS_PER_STEP: usize = 64;

/// Parsed pose-target script: per step, the targets to set before it.
#[derive(Debug, Clone, PartialEq)]
pub struct PoseScript {
    steps: Vec<Vec<(ObjectId, EntityPose)>>,
}

impl PoseScript {
    /// Reads and parses a script file.
    ///
    /// # Errors
    /// I/O, a file over [`MAX_SCRIPT_BYTES`], or a parse error, as text.
    pub fn read(path: &Path) -> Result<Self, String> {
        let err = |e: &dyn std::fmt::Display| format!("--pose-script {}: {e}", path.display());
        let len = std::fs::metadata(path).map_err(|e| err(&e))?.len();
        if len > MAX_SCRIPT_BYTES {
            return Err(err(&format!("larger than {MAX_SCRIPT_BYTES} bytes")));
        }
        let text = std::fs::read_to_string(path).map_err(|e| err(&e))?;
        Self::parse(&text).map_err(|e| err(&e))
    }

    /// Parses `omni-pose-targets 1` text: a header line, `#` comments, then
    /// `step object x y z yaw` lines (f32 decimals, yaw in radians).
    ///
    /// # Errors
    /// Wrong header, a malformed line, a non-finite number, or a step or
    /// target count over the limits.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut lines = text.lines();
        if lines.next().map(str::trim_end) != Some("omni-pose-targets 1") {
            return Err("first line must be `omni-pose-targets 1`".into());
        }
        let mut steps: Vec<Vec<(ObjectId, EntityPose)>> = Vec::new();
        for (n, line) in lines.enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let bad = |why: &str| format!("line {}: {why}: {line:?}", n + 2);
            let f: Vec<&str> = line.split_whitespace().collect();
            if f.len() != 6 {
                return Err(bad("expected `step object x y z yaw`"));
            }
            let step: usize = f[0].parse().map_err(|_| bad("bad step"))?;
            if step >= MAX_SCRIPT_STEPS {
                return Err(bad(&format!("step must be below {MAX_SCRIPT_STEPS}")));
            }
            let object: u32 = f[1].parse().map_err(|_| bad("bad object id"))?;
            let mut v = [0f32; 4];
            for (slot, s) in v.iter_mut().zip(&f[2..]) {
                *slot = s.parse().map_err(|_| bad("bad number"))?;
            }
            let pose = EntityPose {
                pos: Vec3::new(v[0], v[1], v[2]),
                yaw: v[3],
            };
            pose.validate().map_err(|e| bad(&e.to_string()))?;
            if steps.len() <= step {
                steps.resize(step + 1, Vec::new());
            }
            if steps[step].len() >= MAX_TARGETS_PER_STEP {
                return Err(bad(&format!(
                    "more than {MAX_TARGETS_PER_STEP} targets in one step"
                )));
            }
            steps[step].push((ObjectId(object), pose));
        }
        if steps.is_empty() {
            return Err("no targets".into());
        }
        Ok(Self { steps })
    }

    /// Steps the script covers (last target step + 1).
    pub fn step_count(&self) -> u64 {
        self.steps.len() as u64
    }

    /// Checks that every object the script names is a `Driven` entity of
    /// this simulation, so [`Self::apply`] cannot fail later.
    ///
    /// # Errors
    /// The first unknown or non-driven object.
    pub fn check(&self, sim: &Simulation) -> Result<(), String> {
        for (id, _) in self.steps.iter().flatten() {
            match sim.world().entity(*id) {
                None => return Err(format!("--pose-script: unknown object {}", id.0)),
                Some(e) if !matches!(e.motion, Motion::Driven { .. }) => {
                    return Err(format!("--pose-script: object {} is not driven", id.0))
                }
                Some(_) => {}
            }
        }
        Ok(())
    }

    /// Sets the targets listed for `step` (none past the end).
    ///
    /// # Errors
    /// The simulation refused a target (not after a passed [`Self::check`]).
    pub fn apply(&self, sim: &mut Simulation, step: u64) -> Result<(), String> {
        let Some(targets) = usize::try_from(step).ok().and_then(|s| self.steps.get(s)) else {
            return Ok(());
        };
        for (id, pose) in targets {
            sim.set_pose_target(*id, *pose)
                .map_err(|e| format!("--pose-script step {step}: {e}"))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_header_comments_and_steps() {
        let s = PoseScript::parse(
            "omni-pose-targets 1\n# c\n0 1 1 2 0 0.5\n0 2 3 4 0 0\n\n2 1 5 6 0 -1.25\n",
        )
        .unwrap();
        assert_eq!(s.step_count(), 3);
        assert_eq!(s.steps[0].len(), 2);
        assert!(s.steps[1].is_empty());
        assert_eq!(
            s.steps[2][0],
            (
                ObjectId(1),
                EntityPose {
                    pos: Vec3::new(5.0, 6.0, 0.0),
                    yaw: -1.25
                }
            )
        );
    }

    #[test]
    fn rejects_bad_input() {
        for bad in [
            "",
            "omni-pose-targets 2\n0 1 0 0 0 0\n",
            "omni-pose-targets 1\n",
            "omni-pose-targets 1\n0 1 0 0 0\n",
            "omni-pose-targets 1\n0 1 0 0 0 0 9\n",
            "omni-pose-targets 1\nx 1 0 0 0 0\n",
            "omni-pose-targets 1\n-1 1 0 0 0 0\n",
            "omni-pose-targets 1\n0 1 NaN 0 0 0\n",
            "omni-pose-targets 1\n0 1 0 0 0 inf\n",
            "omni-pose-targets 1\n1000000 1 0 0 0 0\n",
        ] {
            assert!(PoseScript::parse(bad).is_err(), "{bad:?} should fail");
        }
        let many: String = std::iter::once("omni-pose-targets 1\n".to_string())
            .chain((0..=MAX_TARGETS_PER_STEP).map(|_| "0 1 0 0 0 0\n".to_string()))
            .collect();
        assert!(PoseScript::parse(&many).is_err());
    }
}
