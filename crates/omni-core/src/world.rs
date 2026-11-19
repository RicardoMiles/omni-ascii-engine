//! World state: bounds, palette, materials and box entities.
//!
//! Owner: W2 core-sim. Frozen in P0: every `pub` item below and its
//! signature. The constructor/accessor bodies are real so other workers can
//! build test worlds now; W2 may add `pub(crate)` mutation helpers, private
//! indices (e.g. a broadphase) and tests, but must not change public items.

use crate::error::CoreError;
use crate::material::{Material, Palette, MAX_PALETTE};
use crate::types::{check_scalar, check_vec3, Aabb, MaterialId, ObjectId, Vec3};

/// Longest entity label in bytes.
pub const MAX_LABEL_BYTES: usize = 64;
/// Most waypoints a [`Motion::Waypoints`] may hold.
pub const MAX_WAYPOINTS: usize = 64;
/// Largest speed (world units per second) any motion may use.
pub const MAX_SPEED: f32 = 1000.0;

/// Count limits for one world. Values above [`Limits::HARD`] are rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Most entities.
    pub max_entities: usize,
    /// Most materials.
    pub max_materials: usize,
}

impl Limits {
    /// Absolute caps no world may exceed.
    pub const HARD: Limits = Limits {
        max_entities: 100_000,
        max_materials: 256,
    };
}

impl Default for Limits {
    fn default() -> Self {
        Self::HARD
    }
}

/// Whether an entity takes part in collision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EntityKind {
    /// Blocks and is blocked by other solid entities.
    #[default]
    Solid,
    /// Rendered only; never collides.
    Decor,
}

/// How an entity moves under [`crate::Simulation::step`].
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Motion {
    /// Never moves.
    #[default]
    Static,
    /// Constant velocity (world units per second).
    Linear {
        /// Velocity.
        velocity: Vec3,
    },
    /// Moves the box's `min` corner toward each point in turn at `speed`.
    Waypoints {
        /// Target positions of the box's `min` corner, 1..=[`MAX_WAYPOINTS`].
        points: Vec<Vec3>,
        /// World units per second, `0..=MAX_SPEED`.
        speed: f32,
        /// Restart from the first point after the last.
        looped: bool,
    },
    /// Driven by [`crate::Input`] via [`crate::Simulation::set_input`].
    Controlled {
        /// World units per second at full input, `0..=MAX_SPEED`.
        speed: f32,
    },
}

impl Motion {
    /// Checks numbers and counts.
    ///
    /// # Errors
    /// [`CoreError::NonFinite`], [`CoreError::OutOfRange`],
    /// [`CoreError::InvalidMotion`] or [`CoreError::LimitExceeded`].
    pub fn validate(&self) -> Result<(), CoreError> {
        let check_speed = |s: f32| -> Result<(), CoreError> {
            check_scalar("motion.speed", s)?;
            if !(0.0..=MAX_SPEED).contains(&s) {
                return Err(CoreError::OutOfRange {
                    field: "motion.speed",
                });
            }
            Ok(())
        };
        match self {
            Motion::Static => Ok(()),
            Motion::Linear { velocity } => {
                check_vec3("motion.velocity", *velocity)?;
                if velocity.abs().max_element() > MAX_SPEED {
                    return Err(CoreError::OutOfRange {
                        field: "motion.velocity",
                    });
                }
                Ok(())
            }
            Motion::Waypoints { points, speed, .. } => {
                if points.is_empty() {
                    return Err(CoreError::InvalidMotion {
                        reason: "waypoints list is empty",
                    });
                }
                if points.len() > MAX_WAYPOINTS {
                    return Err(CoreError::LimitExceeded {
                        what: "waypoints",
                        limit: MAX_WAYPOINTS,
                    });
                }
                for p in points {
                    check_vec3("motion.points", *p)?;
                }
                check_speed(*speed)
            }
            Motion::Controlled { speed } => check_speed(*speed),
        }
    }
}

/// Input to [`World::add_entity`].
#[derive(Debug, Clone, PartialEq)]
pub struct EntityDesc {
    /// Box in world units; must lie inside the world bounds.
    pub aabb: Aabb,
    /// Material; must exist.
    pub material: MaterialId,
    /// Motion; validated with [`Motion::validate`].
    pub motion: Motion,
    /// Collision participation.
    pub kind: EntityKind,
    /// Optional debug/scene name, at most [`MAX_LABEL_BYTES`].
    pub label: Option<String>,
}

/// One box in the world.
#[derive(Debug, Clone, PartialEq)]
pub struct Entity {
    /// Stable id (= index in [`World::entities`]).
    pub id: ObjectId,
    /// Current box in world units.
    pub aabb: Aabb,
    /// Material.
    pub material: MaterialId,
    /// Motion.
    pub motion: Motion,
    /// Collision participation.
    pub kind: EntityKind,
    /// Optional debug/scene name.
    pub label: Option<String>,
}

/// The 3D world: right-handed, Z up, 1 unit = 1 tile edge.
#[derive(Debug, Clone)]
pub struct World {
    bounds: Aabb,
    limits: Limits,
    palette: Palette,
    materials: Vec<Material>,
    entities: Vec<Entity>,
    revision: u64,
}

impl World {
    /// Empty world with the default two-colour palette.
    ///
    /// # Errors
    /// Invalid `bounds` numbers, or `limits` above [`Limits::HARD`].
    pub fn new(bounds: Aabb, limits: Limits) -> Result<Self, CoreError> {
        let bounds = Aabb::new(bounds.min, bounds.max)?;
        if limits.max_entities > Limits::HARD.max_entities {
            return Err(CoreError::LimitExceeded {
                what: "max_entities",
                limit: Limits::HARD.max_entities,
            });
        }
        if limits.max_materials > Limits::HARD.max_materials.min(MAX_PALETTE) {
            return Err(CoreError::LimitExceeded {
                what: "max_materials",
                limit: Limits::HARD.max_materials,
            });
        }
        Ok(Self {
            bounds,
            limits,
            palette: Palette::default(),
            materials: Vec::new(),
            entities: Vec::new(),
            revision: 0,
        })
    }

    /// Replaces the palette. Every existing material must stay valid.
    ///
    /// # Errors
    /// [`CoreError::InvalidPaletteIndex`] if an existing material breaks.
    pub fn set_palette(&mut self, palette: Palette) -> Result<(), CoreError> {
        for m in &self.materials {
            m.validate(&palette)?;
        }
        self.palette = palette;
        self.revision += 1;
        Ok(())
    }

    /// Adds a material validated against the current palette.
    ///
    /// # Errors
    /// [`CoreError::LimitExceeded`] or a [`Material::validate`] error.
    pub fn add_material(&mut self, material: Material) -> Result<MaterialId, CoreError> {
        if self.materials.len() >= self.limits.max_materials {
            return Err(CoreError::LimitExceeded {
                what: "materials",
                limit: self.limits.max_materials,
            });
        }
        material.validate(&self.palette)?;
        let id = MaterialId(self.materials.len() as u16);
        self.materials.push(material);
        self.revision += 1;
        Ok(id)
    }

    /// Adds an entity; its id is the next insertion index.
    ///
    /// # Errors
    /// Limit, number, bounds, material, motion or label errors.
    pub fn add_entity(&mut self, desc: EntityDesc) -> Result<ObjectId, CoreError> {
        if self.entities.len() >= self.limits.max_entities {
            return Err(CoreError::LimitExceeded {
                what: "entities",
                limit: self.limits.max_entities,
            });
        }
        let aabb = Aabb::new(desc.aabb.min, desc.aabb.max)?;
        if !self.bounds.contains(&aabb) {
            return Err(CoreError::OutsideWorld);
        }
        if self.material(desc.material).is_none() {
            return Err(CoreError::UnknownMaterial(desc.material));
        }
        desc.motion.validate()?;
        if desc
            .label
            .as_ref()
            .is_some_and(|l| l.len() > MAX_LABEL_BYTES)
        {
            return Err(CoreError::LimitExceeded {
                what: "label bytes",
                limit: MAX_LABEL_BYTES,
            });
        }
        let id = ObjectId(self.entities.len() as u32);
        self.entities.push(Entity {
            id,
            aabb,
            material: desc.material,
            motion: desc.motion,
            kind: desc.kind,
            label: desc.label,
        });
        self.revision += 1;
        Ok(id)
    }

    /// World bounds.
    pub fn bounds(&self) -> Aabb {
        self.bounds
    }

    /// Limits this world was created with.
    pub fn limits(&self) -> Limits {
        self.limits
    }

    /// Palette.
    pub fn palette(&self) -> &Palette {
        &self.palette
    }

    /// Materials in id order.
    pub fn materials(&self) -> &[Material] {
        &self.materials
    }

    /// Material by id.
    pub fn material(&self, id: MaterialId) -> Option<&Material> {
        self.materials.get(id.index())
    }

    /// Entities in id order.
    pub fn entities(&self) -> &[Entity] {
        &self.entities
    }

    /// Entity by id.
    pub fn entity(&self, id: ObjectId) -> Option<&Entity> {
        self.entities.get(id.index())
    }

    /// Counter bumped on every mutation (renderers may cache on it).
    pub fn revision(&self) -> u64 {
        self.revision
    }
}
