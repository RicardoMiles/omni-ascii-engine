//! Fixed-timestep simulation: motion and 3D AABB collision.
//!
//! Owner: W2 core-sim. Frozen in P0: every `pub` item and signature below.
//! Bodies marked `todo!` are implemented by W2 (design.md §7).

use crate::error::CoreError;
use crate::types::{ObjectId, Vec3};
use crate::world::World;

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

/// Owns a [`World`] and advances it one fixed tick at a time.
#[derive(Debug, Clone)]
pub struct Simulation {
    world: World,
    config: SimConfig,
    tick: u64,
}

impl Simulation {
    /// Wraps `world` at tick 0.
    pub fn new(world: World, config: SimConfig) -> Self {
        Self {
            world,
            config,
            tick: 0,
        }
    }

    /// Advances exactly one [`FIXED_DT`]: moves entities in ascending
    /// `ObjectId`, resolving 3D collisions per axis (X, then Y, then Z).
    ///
    /// To be implemented by W2.
    pub fn step(&mut self) {
        todo!("W2: fixed-step motion and collision (design.md §7)")
    }

    /// Sets the input for a `Controlled` entity; it applies from the next step.
    ///
    /// # Errors
    /// [`CoreError::UnknownObject`], [`CoreError::NotControllable`],
    /// [`CoreError::NonFinite`].
    ///
    /// To be implemented by W2.
    pub fn set_input(&mut self, _id: ObjectId, _input: Input) -> Result<(), CoreError> {
        todo!("W2: route input to Controlled entities")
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
