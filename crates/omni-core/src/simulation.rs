//! Fixed-timestep simulation: motion and 3D AABB collision.
//!
//! Owner: W2 core-sim. Frozen in P0: every `pub` item and signature below
//! (design.md §7).

use crate::collision::overlaps;
use crate::error::CoreError;
use crate::types::{Aabb, ObjectId, Vec3};
use crate::world::{Entity, EntityKind, Motion, Occupancy, World};

/// The only simulation step length, in seconds (1/60). Ticks are integers.
pub const FIXED_DT: f32 = 1.0 / 60.0;

/// Most fixed steps a real-time front-end may run per presented frame.
pub const MAX_STEPS_PER_FRAME: u32 = 5;

/// Simulation settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SimConfig {
    /// Seed for the simulation's SplitMix64 RNG.
    pub seed: u64,
}

/// Player/script input for one `Controlled` entity.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Input {
    /// Desired move direction in world axes; normalised by the simulation,
    /// zero means stop.
    pub move_dir: Vec3,
}

/// Per-entity simulation state, indexed like [`World::entities`].
#[derive(Debug, Clone, Copy, Default)]
struct MoverState {
    /// Index of the waypoint being approached.
    next_waypoint: usize,
    /// A non-looped waypoint path has reached its last point.
    finished: bool,
    /// Normalised input direction of a `Controlled` entity.
    input: Vec3,
}

/// Owns a [`World`] and advances it one fixed tick at a time.
///
/// The world cannot gain entities while simulated, so per-entity state and
/// the broadphase are sized once in [`Simulation::new`].
#[derive(Debug, Clone)]
pub struct Simulation {
    world: World,
    config: SimConfig,
    tick: u64,
    has_movers: bool,
    state: Vec<MoverState>,
    occupancy: Occupancy,
    scratch: Vec<u32>,
}

impl Simulation {
    /// Wraps `world` at tick 0.
    pub fn new(world: World, config: SimConfig) -> Self {
        let has_movers = world
            .entities()
            .iter()
            .any(|e| !matches!(e.motion, Motion::Static));
        let state = vec![MoverState::default(); world.entities().len()];
        let occupancy = Occupancy::new(&world);
        Self {
            world,
            config,
            tick: 0,
            has_movers,
            state,
            occupancy,
            scratch: Vec::new(),
        }
    }

    /// Advances exactly one [`FIXED_DT`]: moves entities in ascending
    /// `ObjectId`, resolving 3D collisions per axis (X, then Y, then Z).
    ///
    /// On each axis the entity takes its whole move unless that would leave
    /// the world bounds (the move is cut at the bound) or, for a `Solid`
    /// entity, start a strict 3D overlap ([`overlaps`]) with another `Solid`
    /// entity (that axis's move is dropped for this tick). `Decor` entities
    /// move freely and never block. A blocked `Linear` or `Controlled`
    /// entity keeps pushing; a blocked waypoint follower retries the same
    /// waypoint next tick.
    pub fn step(&mut self) {
        self.tick += 1;
        if !self.has_movers {
            return;
        }
        let bounds = self.world.bounds();
        let entities = self.world.entities_mut();
        for i in 0..entities.len() {
            let st = &mut self.state[i];
            let min = entities[i].aabb.min;
            let (desired, reaches_waypoint) = match &entities[i].motion {
                Motion::Static => continue,
                Motion::Linear { velocity } => (*velocity * FIXED_DT, false),
                Motion::Controlled { speed } => (st.input * (*speed * FIXED_DT), false),
                Motion::Waypoints { points, speed, .. } => {
                    if st.finished {
                        continue;
                    }
                    let delta = points[st.next_waypoint] - min;
                    let dist = delta.length();
                    let reach = *speed * FIXED_DT;
                    if dist <= reach {
                        (delta, true)
                    } else {
                        (delta * (reach / dist), false)
                    }
                }
            };
            let solid = entities[i].kind == EntityKind::Solid;
            let start = entities[i].aabb;
            let mut aabb = start;
            let mut blocked = false;
            for axis in 0..3 {
                let want = desired[axis];
                if want == 0.0 {
                    continue;
                }
                // Cut at the world bounds; `max`/`min` never panic, unlike
                // `clamp`, should rounding leave lo > hi.
                let lo = bounds.min[axis] - aabb.min[axis];
                let hi = bounds.max[axis] - aabb.max[axis];
                let d = want.max(lo).min(hi);
                if d != want {
                    blocked = true;
                }
                if d == 0.0 {
                    continue;
                }
                let mut cand = aabb;
                cand.min[axis] += d;
                cand.max[axis] += d;
                if solid
                    && starts_overlap(
                        entities,
                        i,
                        &aabb,
                        &cand,
                        &self.occupancy,
                        &mut self.scratch,
                    )
                {
                    blocked = true;
                    continue;
                }
                aabb = cand;
            }
            if aabb != start {
                entities[i].aabb = aabb;
                if solid {
                    self.occupancy.update(entities[i].id, &aabb);
                }
            }
            if reaches_waypoint && !blocked {
                if let Motion::Waypoints { points, looped, .. } = &entities[i].motion {
                    st.next_waypoint += 1;
                    if st.next_waypoint == points.len() {
                        if *looped {
                            st.next_waypoint = 0;
                        } else {
                            st.next_waypoint -= 1;
                            st.finished = true;
                        }
                    }
                }
            }
        }
    }

    /// Sets the input for a `Controlled` entity; it applies from the next step.
    ///
    /// # Errors
    /// [`CoreError::UnknownObject`], [`CoreError::NotControllable`],
    /// [`CoreError::NonFinite`].
    pub fn set_input(&mut self, id: ObjectId, input: Input) -> Result<(), CoreError> {
        let entity = self.world.entity(id).ok_or(CoreError::UnknownObject(id))?;
        if !matches!(entity.motion, Motion::Controlled { .. }) {
            return Err(CoreError::NotControllable(id));
        }
        if !input.move_dir.is_finite() {
            return Err(CoreError::NonFinite {
                field: "input.move_dir",
            });
        }
        self.state[id.index()].input = input.move_dir.normalize_or_zero();
        Ok(())
    }

    /// The world being simulated.
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Number of steps taken.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Settings this simulation was created with.
    pub fn config(&self) -> SimConfig {
        self.config
    }
}

/// True when moving entity `me` from `old` to `cand` creates a strict 3D
/// overlap with another solid entity.
///
/// shortcut: a pair that already overlaps at `old` (authored overlapping)
/// is ignored so the boxes can separate instead of locking up; upgrade to a
/// penetration-depth push-out if scenes need it.
fn starts_overlap(
    entities: &[Entity],
    me: usize,
    old: &Aabb,
    cand: &Aabb,
    occupancy: &Occupancy,
    scratch: &mut Vec<u32>,
) -> bool {
    occupancy.query(cand, scratch);
    scratch.iter().any(|&j| {
        let j = j as usize;
        j != me && overlaps(cand, &entities[j].aabb) && !overlaps(old, &entities[j].aabb)
    })
}
