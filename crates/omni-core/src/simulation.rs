//! Fixed-timestep simulation: motion and 3D AABB collision.
//!
//! Owner: W2 core-sim. Frozen in P0: every `pub` item and signature below
//! (design.md §7).

use crate::collision::overlaps;
use crate::error::CoreError;
use crate::light::PointLight;
use crate::types::{Aabb, LightId, ObjectId, Vec3};
use crate::world::{Entity, EntityKind, EntityPose, Motion, Occupancy, World};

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
    /// Horizontal distance walked, modulo the stride (drives a rigged
    /// visual's pose).
    walked: f32,
    /// Target pose of a `Driven` entity (none = stand still).
    target: Option<EntityPose>,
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
    /// Entities moved in the current step and their displacement.
    moved: Vec<(usize, Vec3)>,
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
            moved: Vec::new(),
        }
    }

    /// Advances exactly one [`FIXED_DT`]: moves entities in ascending
    /// `ObjectId`, resolving 3D collisions per axis (X, then Y, then Z).
    ///
    /// On each axis the entity takes its whole move unless that would leave
    /// the world bounds (the move is cut at the bound) or, for a `Solid`
    /// entity, sweep into another `Solid` entity: the move is then cut where
    /// the two boxes first touch, so fast movers neither tunnel through thin
    /// walls nor stall short of them. `Decor` entities move freely and never
    /// block. A blocked `Linear` or `Controlled` entity keeps pushing; a
    /// blocked waypoint follower retries the same waypoint next tick.
    pub fn step(&mut self) {
        self.tick += 1;
        if !self.has_movers {
            return;
        }
        self.turn_driven();
        let bounds = self.world.bounds();
        let entities = self.world.entities_mut();
        for i in 0..entities.len() {
            let st = &mut self.state[i];
            let min = entities[i].aabb.min;
            let (desired, reaches_waypoint) = match &entities[i].motion {
                Motion::Static => continue,
                Motion::Linear { velocity } => (*velocity * FIXED_DT, false),
                Motion::Controlled { speed } => (st.input * (*speed * FIXED_DT), false),
                Motion::Driven { speed, .. } => {
                    let Some(target) = st.target else { continue };
                    let base = Vec3::new(
                        (min.x + entities[i].aabb.max.x) * 0.5,
                        (min.y + entities[i].aabb.max.y) * 0.5,
                        min.z,
                    );
                    let delta = target.pos - base;
                    let dist = delta.length();
                    let reach = *speed * FIXED_DT;
                    if dist <= reach {
                        (delta, false)
                    } else {
                        (delta * (reach / dist), false)
                    }
                }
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
                let d = if solid {
                    let swept = swept_limit(
                        entities,
                        i,
                        &aabb,
                        axis,
                        d,
                        &self.occupancy,
                        &mut self.scratch,
                    );
                    if swept != d {
                        blocked = true;
                    }
                    swept
                } else {
                    d
                };
                if d == 0.0 {
                    continue;
                }
                aabb.min[axis] += d;
                aabb.max[axis] += d;
            }
            if aabb != start {
                self.moved.push((i, aabb.min - start.min));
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
        self.update_poses();
        self.world.refresh_light_mounts();
    }

    /// Turns every `Driven` entity toward its target heading by at most
    /// `turn_rate · FIXED_DT` (shortest arc) and resizes its collision box
    /// to the turned footprint. A turn whose box would leave the world or
    /// newly overlap another solid entity is refused for this step.
    fn turn_driven(&mut self) {
        let bounds = self.world.bounds();
        for i in 0..self.world.entities().len() {
            let e = &self.world.entities()[i];
            let Motion::Driven { turn_rate, .. } = e.motion else {
                continue;
            };
            let Some(target) = self.state[i].target else {
                continue;
            };
            let id = e.id;
            let solid = e.kind == EntityKind::Solid;
            let old = e.aabb;
            let yaw = self.world.heading(id).unwrap_or(0.0);
            let diff = wrap_angle(target.yaw - yaw);
            if diff == 0.0 {
                continue;
            }
            let max = turn_rate * FIXED_DT;
            let new_yaw = wrap_angle(yaw + diff.clamp(-max, max));
            let Some(turned) = self.world.turned_box(id, new_yaw) else {
                continue;
            };
            if !bounds.contains(&turned) {
                continue;
            }
            if solid {
                self.occupancy.query(&turned, &mut self.scratch);
                let entities = self.world.entities();
                let hit = self.scratch.iter().any(|&j| {
                    let o = &entities[j as usize].aabb;
                    j as usize != i && !overlaps(&old, o) && overlaps(&turned, o)
                });
                if hit {
                    continue;
                }
            }
            self.world.entities_mut()[i].aabb = turned;
            if solid {
                self.occupancy.update(id, &turned);
            }
            self.world.set_heading(id, new_yaw);
        }
    }

    /// Sets the target pose of a `Driven` entity (ADR 0007); it applies from
    /// the next step and stays until replaced.
    ///
    /// # Errors
    /// [`CoreError::UnknownObject`], [`CoreError::NotDriven`],
    /// [`CoreError::NonFinite`].
    pub fn set_pose_target(&mut self, id: ObjectId, target: EntityPose) -> Result<(), CoreError> {
        let entity = self.world.entity(id).ok_or(CoreError::UnknownObject(id))?;
        if !matches!(entity.motion, Motion::Driven { .. }) {
            return Err(CoreError::NotDriven(id));
        }
        target.validate()?;
        self.state[id.index()].target = Some(target);
        Ok(())
    }

    /// Current position (bottom centre of the collision box) and heading of
    /// any entity.
    pub fn entity_pose(&self, id: ObjectId) -> Option<EntityPose> {
        self.world.entity_pose(id)
    }

    /// Walk animation for entities whose visual is rigged: accumulates the
    /// horizontal distance each moved entity actually travelled this step
    /// (after collision), evaluates its [`crate::WalkCycle`] at that
    /// distance and turns it to face the move direction (asset +X forward).
    /// A purely vertical move keeps the previous facing. Depends only on
    /// fixed steps, never on wall time or frame count.
    fn update_poses(&mut self) {
        for k in 0..self.moved.len() {
            let (i, delta) = self.moved[k];
            let id = self.world.entities()[i].id;
            let Some(inst) = self.world.visual(id) else {
                continue;
            };
            let Some(walk) = self.world.visual_asset(inst.asset).and_then(|a| a.walk()) else {
                continue;
            };
            let step = delta.truncate().length();
            if step <= f32::EPSILON {
                continue;
            }
            let st = &mut self.state[i];
            // Kept modulo the stride: the pose is periodic in it, and this
            // keeps f32 precision over long walks.
            st.walked = (st.walked + step).rem_euclid(walk.stride);
            let pose = walk.pose(st.walked);
            // A driven entity keeps the heading its turn limit gave it.
            let yaw = if matches!(self.world.entities()[i].motion, Motion::Driven { .. }) {
                self.world.heading(id).unwrap_or(0.0)
            } else {
                delta.y.atan2(delta.x)
            };
            self.world.set_pose(id, pose, yaw);
        }
        self.moved.clear();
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

    /// Replaces light `id` in the simulated world (switch, dim, move).
    ///
    /// # Errors
    /// As [`World::set_light`].
    pub fn set_light(&mut self, id: LightId, light: PointLight) -> Result<(), CoreError> {
        self.world.set_light(id, light)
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

/// Angle in `(-π, π]`.
fn wrap_angle(a: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let w = (a + PI).rem_euclid(TAU) - PI;
    if w <= -PI {
        w + TAU
    } else {
        w
    }
}

/// Longest part of the move `d` along `axis` that entity `me`, starting at
/// `old`, can make before it would strictly overlap ([`overlaps`]) another
/// solid entity. The whole swept box is tested, so thin walls cannot be
/// skipped, and the move is cut at the contact distance instead of dropped.
///
/// shortcut: a pair that already overlaps at `old` (authored overlapping)
/// is ignored so the boxes can separate instead of locking up; upgrade to a
/// penetration-depth push-out if scenes need it.
fn swept_limit(
    entities: &[Entity],
    me: usize,
    old: &Aabb,
    axis: usize,
    d: f32,
    occupancy: &Occupancy,
    scratch: &mut Vec<u32>,
) -> f32 {
    let mut swept = *old;
    if d > 0.0 {
        swept.max[axis] += d;
    } else {
        swept.min[axis] += d;
    }
    occupancy.query(&swept, scratch);
    let mut allowed = d.abs();
    for &j in scratch.iter() {
        let j = j as usize;
        let other = &entities[j].aabb;
        if j == me || overlaps(old, other) || !overlaps(&swept, other) {
            continue;
        }
        let gap = if d > 0.0 {
            other.min[axis] - old.max[axis]
        } else {
            old.min[axis] - other.max[axis]
        };
        allowed = allowed.min(gap.max(0.0));
    }
    allowed.copysign(d)
}
