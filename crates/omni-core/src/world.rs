//! World state: bounds, palette, materials and box entities.
//!
//! Owner: W2 core-sim. Frozen in P0: every `pub` item below and its
//! signature. The constructor/accessor bodies are real so other workers can
//! build test worlds now; W2 may add `pub(crate)` mutation helpers, private
//! indices (e.g. a broadphase) and tests, but must not change public items.

use crate::error::CoreError;
use crate::material::{Material, Palette, MAX_PALETTE};
use glam::Quat;

use crate::light::{Ambient, LightMount, PointLight, Spot, MAX_LIGHTS};
use crate::rig::Pose;
use crate::shading::ProcMaterial;
use crate::shape::{VisualAsset, VisualInstance, MAX_VISUALS};
use crate::types::{
    check_scalar, check_vec3, Aabb, LightId, MaterialId, ObjectId, SurfaceMaterialId, Vec3,
    VisualId,
};

/// Most procedural surface materials one world may hold.
pub const MAX_SURFACE_MATERIALS: usize = 256;

/// Visual attached to one entity plus its current pose.
#[derive(Debug, Clone, PartialEq)]
struct Attached {
    instance: VisualInstance,
    pose: Pose,
}

/// Longest entity label in bytes.
pub const MAX_LABEL_BYTES: usize = 64;
/// Most waypoints a [`Motion::Waypoints`] may hold.
pub const MAX_WAYPOINTS: usize = 64;
/// Largest speed (world units per second) any motion may use.
pub const MAX_SPEED: f32 = 1000.0;
/// Largest turn rate (radians per second) a [`Motion::Driven`] may use (720°/s).
pub const MAX_TURN_RATE: f32 = 4.0 * std::f32::consts::PI;

/// Position and heading of an entity (ADR 0007).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct EntityPose {
    /// Bottom centre of the collision box, world units.
    pub pos: Vec3,
    /// Heading about +Z, radians (0 = asset +X along world +X).
    pub yaw: f32,
}

impl EntityPose {
    /// Checks numbers.
    ///
    /// # Errors
    /// [`CoreError::NonFinite`].
    pub fn validate(&self) -> Result<(), CoreError> {
        check_vec3("pose.pos", self.pos)?;
        check_scalar("pose.yaw", self.yaw)
    }
}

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
    /// Moves and turns toward a target pose set by
    /// [`crate::Simulation::set_pose_target`] (ADR 0007): per step it turns
    /// by at most `turn_rate · FIXED_DT` (shortest arc), then moves by at
    /// most `speed · FIXED_DT` toward the target position. The authored box
    /// is the footprint at heading 0; the collision box is the axis-aligned
    /// bound of that footprint turned by the heading.
    Driven {
        /// Largest speed, world units per second, `0..=MAX_SPEED`.
        speed: f32,
        /// Largest turn rate, radians per second, `0..=MAX_TURN_RATE`.
        turn_rate: f32,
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
            Motion::Driven { speed, turn_rate } => {
                check_scalar("motion.turn_rate", *turn_rate)?;
                if !(0.0..=MAX_TURN_RATE).contains(turn_rate) {
                    return Err(CoreError::OutOfRange {
                        field: "motion.turn_rate",
                    });
                }
                check_speed(*speed)
            }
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
    surface_materials: Vec<ProcMaterial>,
    visuals: Vec<VisualAsset>,
    /// Index-aligned with `entities`.
    attached: Vec<Option<Attached>>,
    lights: Vec<PointLight>,
    ambient: Ambient,
    /// Heading per entity (index-aligned with `entities`), radians.
    headings: Vec<f32>,
    /// Half-extents of each entity's authored box (its footprint at heading 0).
    half_extents: Vec<Vec3>,
    /// Mount per light (index-aligned with `lights`).
    light_mounts: Vec<Option<LightMount>>,
    /// Spot cone per light (index-aligned with `lights`).
    light_spots: Vec<Option<Spot>>,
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
            surface_materials: Vec::new(),
            visuals: Vec::new(),
            attached: Vec::new(),
            lights: Vec::new(),
            ambient: Ambient::default(),
            headings: Vec::new(),
            half_extents: Vec::new(),
            light_mounts: Vec::new(),
            light_spots: Vec::new(),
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
        if let Motion::Waypoints { points, .. } = &desc.motion {
            // Each waypoint is a target for the box's `min` corner; the box
            // must fit inside the world at every one of them.
            let size = aabb.max - aabb.min;
            for p in points {
                let at = Aabb {
                    min: *p,
                    max: *p + size,
                };
                if !self.bounds.contains(&at) {
                    return Err(CoreError::OutsideWorld);
                }
            }
        }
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
        self.attached.push(None);
        self.headings.push(0.0);
        self.half_extents.push((aabb.max - aabb.min) * 0.5);
        self.revision += 1;
        Ok(id)
    }

    /// Adds a procedural surface material.
    ///
    /// # Errors
    /// [`CoreError::LimitExceeded`] or a [`ProcMaterial::validate`] error.
    pub fn add_surface_material(
        &mut self,
        material: ProcMaterial,
    ) -> Result<SurfaceMaterialId, CoreError> {
        if self.surface_materials.len() >= MAX_SURFACE_MATERIALS {
            return Err(CoreError::LimitExceeded {
                what: "surface materials",
                limit: MAX_SURFACE_MATERIALS,
            });
        }
        material.validate()?;
        let id = SurfaceMaterialId(self.surface_materials.len() as u16);
        self.surface_materials.push(material);
        self.revision += 1;
        Ok(id)
    }

    /// Adds a visual asset whose part materials exist.
    ///
    /// # Errors
    /// [`CoreError::LimitExceeded`] or [`CoreError::UnknownSurfaceMaterial`].
    pub fn add_visual(&mut self, asset: VisualAsset) -> Result<VisualId, CoreError> {
        if self.visuals.len() >= MAX_VISUALS {
            return Err(CoreError::LimitExceeded {
                what: "visual assets",
                limit: MAX_VISUALS,
            });
        }
        for p in asset.parts() {
            if self.surface_material(p.material).is_none() {
                return Err(CoreError::UnknownSurfaceMaterial(p.material));
            }
        }
        let id = VisualId(self.visuals.len() as u16);
        self.visuals.push(asset);
        self.revision += 1;
        Ok(id)
    }

    /// Attaches (or replaces) the visual drawn for entity `id` instead of
    /// its collision box. Collision keeps using the box.
    ///
    /// # Errors
    /// [`CoreError::UnknownObject`], [`CoreError::UnknownVisual`],
    /// [`CoreError::NonFinite`], [`CoreError::OutOfRange`].
    pub fn attach_visual(
        &mut self,
        id: ObjectId,
        instance: VisualInstance,
    ) -> Result<(), CoreError> {
        if self.entity(id).is_none() {
            return Err(CoreError::UnknownObject(id));
        }
        let asset = self
            .visual_asset(instance.asset)
            .ok_or(CoreError::UnknownVisual(instance.asset))?;
        check_vec3("visual.offset", instance.offset)?;
        check_scalar("visual.yaw", instance.yaw)?;
        let joints = asset.walk().map_or(0, |w| w.joints.len());
        let yaw = instance.yaw;
        self.attached[id.index()] = Some(Attached {
            instance,
            pose: Pose::rest(joints),
        });
        self.headings[id.index()] = yaw;
        // A driven entity's box turns with its heading from the start.
        if matches!(self.entities[id.index()].motion, Motion::Driven { .. }) {
            if let Some(b) = self.turned_box(id, yaw) {
                self.entities[id.index()].aabb = b;
            }
        }
        self.refresh_light_mounts();
        self.revision += 1;
        Ok(())
    }

    /// Adds a point light, at most [`MAX_LIGHTS`].
    ///
    /// # Errors
    /// [`CoreError::LimitExceeded`] or a [`PointLight::validate`] error.
    pub fn add_light(&mut self, light: PointLight) -> Result<LightId, CoreError> {
        if self.lights.len() >= MAX_LIGHTS {
            return Err(CoreError::LimitExceeded {
                what: "lights",
                limit: MAX_LIGHTS,
            });
        }
        light.validate()?;
        let id = LightId(self.lights.len() as u16);
        self.lights.push(light);
        self.light_mounts.push(None);
        self.light_spots.push(None);
        self.revision += 1;
        Ok(id)
    }

    /// Replaces light `id` (switch, dim, move).
    ///
    /// # Errors
    /// [`CoreError::UnknownLight`] or a [`PointLight::validate`] error.
    pub fn set_light(&mut self, id: LightId, light: PointLight) -> Result<(), CoreError> {
        light.validate()?;
        let slot = self
            .lights
            .get_mut(usize::from(id.0))
            .ok_or(CoreError::UnknownLight(id))?;
        *slot = light;
        self.refresh_light_mounts();
        self.revision += 1;
        Ok(())
    }

    /// Mounts light `id` on an entity, or unmounts it with `None` (the light
    /// then stays where it is). Sets the light's position at once.
    ///
    /// # Errors
    /// [`CoreError::UnknownLight`], [`CoreError::UnknownObject`],
    /// [`CoreError::NonFinite`].
    pub fn set_light_mount(
        &mut self,
        id: LightId,
        mount: Option<LightMount>,
    ) -> Result<(), CoreError> {
        let i = usize::from(id.0);
        if i >= self.lights.len() {
            return Err(CoreError::UnknownLight(id));
        }
        if let Some(m) = mount {
            if self.entity(m.parent).is_none() {
                return Err(CoreError::UnknownObject(m.parent));
            }
            check_vec3("mount.offset", m.offset)?;
        }
        self.light_mounts[i] = mount;
        self.refresh_light_mounts();
        self.revision += 1;
        Ok(())
    }

    /// Gives light `id` a spot cone, or makes it a point light with `None`.
    ///
    /// # Errors
    /// [`CoreError::UnknownLight`] or a [`Spot::validate`] error.
    pub fn set_light_spot(&mut self, id: LightId, spot: Option<Spot>) -> Result<(), CoreError> {
        let i = usize::from(id.0);
        if i >= self.lights.len() {
            return Err(CoreError::UnknownLight(id));
        }
        if let Some(s) = spot {
            s.validate()?;
        }
        self.light_spots[i] = spot;
        self.revision += 1;
        Ok(())
    }

    /// Mount of light `id`, if any.
    pub fn light_mount(&self, id: LightId) -> Option<LightMount> {
        self.light_mounts.get(usize::from(id.0)).copied().flatten()
    }

    /// Spot cone of light `id`, if any.
    pub fn light_spot(&self, id: LightId) -> Option<Spot> {
        self.light_spots.get(usize::from(id.0)).copied().flatten()
    }

    /// Spot cone of light index `i` and its world beam axis (unit).
    pub(crate) fn spot_axis(&self, i: usize) -> Option<(Spot, Vec3)> {
        let spot = self.light_spots.get(i).copied().flatten()?;
        let dir = match self.light_mounts.get(i).copied().flatten() {
            Some(m) => Quat::from_rotation_z(self.headings[m.parent.index()]) * spot.dir,
            None => spot.dir,
        };
        Some((spot, dir.normalize_or_zero()))
    }

    /// Heading of entity `id` (radians about +Z).
    pub fn heading(&self, id: ObjectId) -> Option<f32> {
        self.headings.get(id.index()).copied()
    }

    /// Position (bottom centre of the collision box) and heading of `id`.
    pub fn entity_pose(&self, id: ObjectId) -> Option<EntityPose> {
        let e = self.entity(id)?;
        Some(EntityPose {
            pos: bottom_centre(&e.aabb),
            yaw: self.headings[id.index()],
        })
    }

    /// Collision box of entity `id` if its authored footprint were turned to
    /// `yaw` about the current box centre (axis-aligned bound, ADR 0007).
    pub(crate) fn turned_box(&self, id: ObjectId, yaw: f32) -> Option<Aabb> {
        let e = self.entity(id)?;
        let h = self.half_extents[id.index()];
        let (s, c) = yaw.sin_cos();
        let hx = c.abs() * h.x + s.abs() * h.y;
        let hy = s.abs() * h.x + c.abs() * h.y;
        let centre = (e.aabb.min + e.aabb.max) * 0.5;
        let half = Vec3::new(hx, hy, h.z);
        Some(Aabb {
            min: centre - half,
            max: centre + half,
        })
    }

    /// Sets entity `id`'s heading and its visual's facing (simulation use).
    pub(crate) fn set_heading(&mut self, id: ObjectId, yaw: f32) {
        if let Some(h) = self.headings.get_mut(id.index()) {
            *h = yaw;
        }
        if let Some(Some(a)) = self.attached.get_mut(id.index()) {
            a.instance.yaw = yaw;
        }
        self.revision += 1;
    }

    /// Moves every mounted light to its parent's current pose.
    pub(crate) fn refresh_light_mounts(&mut self) {
        for i in 0..self.lights.len() {
            let Some(m) = self.light_mounts[i] else {
                continue;
            };
            let Some(e) = self.entities.get(m.parent.index()) else {
                continue;
            };
            let yaw = self.headings[m.parent.index()];
            self.lights[i].pos = bottom_centre(&e.aabb) + Quat::from_rotation_z(yaw) * m.offset;
        }
    }

    /// Sets the ambient light.
    ///
    /// # Errors
    /// An [`Ambient::validate`] error.
    pub fn set_ambient(&mut self, ambient: Ambient) -> Result<(), CoreError> {
        ambient.validate()?;
        self.ambient = ambient;
        self.revision += 1;
        Ok(())
    }

    /// Surface materials in id order.
    pub fn surface_materials(&self) -> &[ProcMaterial] {
        &self.surface_materials
    }

    /// Surface material by id.
    pub fn surface_material(&self, id: SurfaceMaterialId) -> Option<&ProcMaterial> {
        self.surface_materials.get(usize::from(id.0))
    }

    /// Visual assets in id order.
    pub fn visuals(&self) -> &[VisualAsset] {
        &self.visuals
    }

    /// Visual asset by id.
    pub fn visual_asset(&self, id: VisualId) -> Option<&VisualAsset> {
        self.visuals.get(usize::from(id.0))
    }

    /// Visual attached to entity `id`, if any (otherwise it draws as its box).
    pub fn visual(&self, id: ObjectId) -> Option<&VisualInstance> {
        self.attached.get(id.index())?.as_ref().map(|a| &a.instance)
    }

    /// Current pose of entity `id`'s visual, if it has one.
    pub fn pose(&self, id: ObjectId) -> Option<&Pose> {
        self.attached.get(id.index())?.as_ref().map(|a| &a.pose)
    }

    /// Point lights in id order.
    pub fn lights(&self) -> &[PointLight] {
        &self.lights
    }

    /// Ambient light.
    pub fn ambient(&self) -> Ambient {
        self.ambient
    }

    /// World point where entity `id`'s visual asset origin sits: bottom
    /// centre of its collision box plus the instance offset.
    pub fn visual_anchor(&self, id: ObjectId) -> Option<Vec3> {
        let e = self.entity(id)?;
        let inst = self.visual(id)?;
        let base = Vec3::new(
            (e.aabb.min.x + e.aabb.max.x) * 0.5,
            (e.aabb.min.y + e.aabb.max.y) * 0.5,
            e.aabb.min.z,
        );
        Some(base + inst.offset)
    }

    /// World-space box that holds everything drawn for entity `id`: the
    /// posed visual if attached, otherwise the collision box. The renderer
    /// uses this, never the collision box, to pick covered cells, so
    /// overhangs and swinging limbs are not clipped.
    ///
    /// shortcut: a rigged asset gets a conservative cube of half-size 3R
    /// (R = farthest rest-bounds corner from the asset origin), which covers
    /// any joint rotation with pivots inside the rest bounds; tighten to the
    /// posed union if covered-cell counts ever matter.
    pub fn visual_bounds(&self, id: ObjectId) -> Option<Aabb> {
        let e = self.entity(id)?;
        let Some(inst) = self.visual(id) else {
            return Some(e.aabb);
        };
        let asset = self.visual_asset(inst.asset)?;
        let anchor = self.visual_anchor(id)?;
        let local = asset.local_bounds();
        if asset.walk().is_some() {
            let r = local
                .corners()
                .iter()
                .map(|c| c.length())
                .fold(0.0_f32, f32::max);
            let h = Vec3::splat(3.0 * r);
            return Some(Aabb {
                min: anchor - h,
                max: anchor + h,
            });
        }
        let yaw = Quat::from_rotation_z(inst.yaw);
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for c in local.corners() {
            let p = anchor + yaw * c;
            lo = lo.min(p);
            hi = hi.max(p);
        }
        Some(Aabb { min: lo, max: hi })
    }

    /// Updates the pose and facing of entity `id`'s visual (simulation use).
    /// Ignored when the entity has no visual.
    // Caller (walk phase in simulation.rs) lands with the content worker.
    #[allow(dead_code)]
    pub(crate) fn set_pose(&mut self, id: ObjectId, pose: Pose, yaw: f32) {
        if let Some(Some(a)) = self.attached.get_mut(id.index()) {
            a.pose = pose;
            a.instance.yaw = yaw;
            self.headings[id.index()] = yaw;
            self.revision += 1;
        }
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

    /// Mutable entities for the simulation. Bumps [`World::revision`]
    /// because the caller may move boxes.
    pub(crate) fn entities_mut(&mut self) -> &mut [Entity] {
        self.revision += 1;
        &mut self.entities
    }
}

/// Bottom centre of a box.
fn bottom_centre(b: &Aabb) -> Vec3 {
    Vec3::new(
        (b.min.x + b.max.x) * 0.5,
        (b.min.y + b.max.y) * 0.5,
        b.min.z,
    )
}

/// Most grid cells per axis in an [`Occupancy`] grid.
const OCC_MAX_DIM: usize = 64;
/// Smallest occupancy cell edge, world units.
const OCC_MIN_CELL: f32 = 2.0;
/// Entities covering more cells than this go to the always-tested list, so
/// memory stays `O(entities + cells)` whatever the box sizes are.
const OCC_MAX_CELLS_PER_ENTITY: usize = 64;

/// Where one entity is stored in an [`Occupancy`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Slot {
    /// Not a solid entity; never stored.
    Absent,
    /// Stored in the inclusive cell range `x0..=x1`, `y0..=y1`.
    Cells {
        x0: usize,
        y0: usize,
        x1: usize,
        y1: usize,
    },
    /// Stored in the always-tested list.
    Large,
}

/// Uniform XY grid broadphase over the solid entities of one world.
///
/// Only a candidate filter: callers still run the exact 3D test
/// ([`crate::collision::overlaps`]). Any two boxes that overlap in XY share
/// at least one cell, because cell indices are a monotone function of the
/// coordinate. Z is not bucketed (scenes are flat compared with their XY
/// extent).
#[derive(Debug, Clone)]
pub(crate) struct Occupancy {
    origin: Vec3,
    cell: Vec3,
    cols: usize,
    rows: usize,
    cells: Vec<Vec<u32>>,
    large: Vec<u32>,
    slots: Vec<Slot>,
}

impl Occupancy {
    /// Grid over `world`'s bounds holding every `Solid` entity.
    pub(crate) fn new(world: &World) -> Self {
        let bounds = world.bounds();
        let extent = bounds.max - bounds.min;
        let cell_x = (extent.x / OCC_MAX_DIM as f32).max(OCC_MIN_CELL);
        let cell_y = (extent.y / OCC_MAX_DIM as f32).max(OCC_MIN_CELL);
        let dim = |e: f32, c: f32| ((e / c).ceil() as usize).clamp(1, OCC_MAX_DIM);
        let cols = dim(extent.x, cell_x);
        let rows = dim(extent.y, cell_y);
        let mut occ = Self {
            origin: bounds.min,
            cell: Vec3::new(cell_x, cell_y, 1.0),
            cols,
            rows,
            cells: vec![Vec::new(); cols * rows],
            large: Vec::new(),
            slots: vec![Slot::Absent; world.entities().len()],
        };
        for e in world.entities() {
            if e.kind == EntityKind::Solid {
                occ.insert(e.id, &e.aabb);
            }
        }
        occ
    }

    fn col(&self, x: f32) -> usize {
        // `as usize` saturates: negatives become 0.
        (((x - self.origin.x) / self.cell.x).floor() as usize).min(self.cols - 1)
    }

    fn row(&self, y: f32) -> usize {
        (((y - self.origin.y) / self.cell.y).floor() as usize).min(self.rows - 1)
    }

    fn range(&self, aabb: &Aabb) -> (usize, usize, usize, usize) {
        (
            self.col(aabb.min.x),
            self.row(aabb.min.y),
            self.col(aabb.max.x),
            self.row(aabb.max.y),
        )
    }

    fn insert(&mut self, id: ObjectId, aabb: &Aabb) {
        let (x0, y0, x1, y1) = self.range(aabb);
        let slot = if (x1 - x0 + 1) * (y1 - y0 + 1) > OCC_MAX_CELLS_PER_ENTITY {
            self.large.push(id.0);
            Slot::Large
        } else {
            for y in y0..=y1 {
                for x in x0..=x1 {
                    self.cells[y * self.cols + x].push(id.0);
                }
            }
            Slot::Cells { x0, y0, x1, y1 }
        };
        self.slots[id.index()] = slot;
    }

    fn remove(&mut self, id: ObjectId) {
        let drop_id = |v: &mut Vec<u32>| {
            if let Some(i) = v.iter().position(|&e| e == id.0) {
                v.swap_remove(i);
            }
        };
        match self.slots[id.index()] {
            Slot::Absent => {}
            Slot::Large => drop_id(&mut self.large),
            Slot::Cells { x0, y0, x1, y1 } => {
                for y in y0..=y1 {
                    for x in x0..=x1 {
                        drop_id(&mut self.cells[y * self.cols + x]);
                    }
                }
            }
        }
        self.slots[id.index()] = Slot::Absent;
    }

    /// Moves a stored (solid) entity to `aabb`. Entities that were never
    /// stored (decor, unknown ids) are ignored.
    pub(crate) fn update(&mut self, id: ObjectId, aabb: &Aabb) {
        let Some(&old) = self.slots.get(id.index()) else {
            return;
        };
        if old == Slot::Absent {
            return;
        }
        if let Slot::Cells { x0, y0, x1, y1 } = old {
            if self.range(aabb) == (x0, y0, x1, y1) {
                return;
            }
        }
        self.remove(id);
        self.insert(id, aabb);
    }

    /// Writes the ids of every stored entity that may overlap `aabb` into
    /// `out`, ascending and without duplicates. Reuses `out`'s allocation.
    pub(crate) fn query(&self, aabb: &Aabb, out: &mut Vec<u32>) {
        out.clear();
        let (x0, y0, x1, y1) = self.range(aabb);
        for y in y0..=y1 {
            for x in x0..=x1 {
                out.extend_from_slice(&self.cells[y * self.cols + x]);
            }
        }
        out.extend_from_slice(&self.large);
        out.sort_unstable();
        out.dedup();
    }

    /// Number of grid cells (bounded by `OCC_MAX_DIM²`).
    #[cfg(test)]
    fn cell_count(&self) -> usize {
        self.cells.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::FaceStyle;

    fn world_with(boxes: &[(Vec3, Vec3, EntityKind)]) -> World {
        let bounds = Aabb::new(Vec3::splat(-50.0), Vec3::splat(50.0)).unwrap();
        let mut w = World::new(bounds, Limits::default()).unwrap();
        let s = FaceStyle {
            glyph: b'#',
            fg: 1,
            bg: 0,
        };
        let m = w
            .add_material(Material {
                top: s,
                side_x: s,
                side_y: s,
                bottom: s,
            })
            .unwrap();
        for &(min, max, kind) in boxes {
            w.add_entity(EntityDesc {
                aabb: Aabb::new(min, max).unwrap(),
                material: m,
                motion: Motion::Static,
                kind,
                label: None,
            })
            .unwrap();
        }
        w
    }

    fn query(occ: &Occupancy, min: Vec3, max: Vec3) -> Vec<u32> {
        let mut out = vec![99];
        occ.query(&Aabb::new(min, max).unwrap(), &mut out);
        out
    }

    #[test]
    fn query_finds_neighbours_only_and_skips_decor() {
        let w = world_with(&[
            (Vec3::ZERO, Vec3::ONE, EntityKind::Solid),
            (Vec3::splat(30.0), Vec3::splat(31.0), EntityKind::Solid),
            (Vec3::ZERO, Vec3::ONE, EntityKind::Decor),
        ]);
        let occ = Occupancy::new(&w);
        assert_eq!(query(&occ, Vec3::splat(0.5), Vec3::splat(1.5)), vec![0]);
        assert_eq!(query(&occ, Vec3::splat(29.0), Vec3::splat(30.5)), vec![1]);
        assert!(query(&occ, Vec3::splat(-40.0), Vec3::splat(-39.0)).is_empty());
    }

    #[test]
    fn large_entities_are_always_candidates_and_memory_is_bounded() {
        let w = world_with(&[
            (
                Vec3::splat(-50.0),
                Vec3::new(50.0, 50.0, -49.0),
                EntityKind::Solid,
            ),
            (Vec3::ZERO, Vec3::ONE, EntityKind::Solid),
        ]);
        let occ = Occupancy::new(&w);
        assert!(occ.cell_count() <= OCC_MAX_DIM * OCC_MAX_DIM);
        assert_eq!(occ.large, vec![0]);
        assert_eq!(query(&occ, Vec3::splat(40.0), Vec3::splat(41.0)), vec![0]);
        assert_eq!(query(&occ, Vec3::ZERO, Vec3::ONE), vec![0, 1]);
    }

    #[test]
    fn update_moves_the_entry() {
        let w = world_with(&[(Vec3::ZERO, Vec3::ONE, EntityKind::Solid)]);
        let mut occ = Occupancy::new(&w);
        let to = Aabb::new(Vec3::splat(20.0), Vec3::splat(21.0)).unwrap();
        occ.update(ObjectId(0), &to);
        assert!(query(&occ, Vec3::ZERO, Vec3::ONE).is_empty());
        assert_eq!(query(&occ, Vec3::splat(20.5), Vec3::splat(20.6)), vec![0]);
        // Unknown and decor ids are ignored, not a panic.
        occ.update(ObjectId(7), &to);
    }

    #[test]
    fn degenerate_world_bounds_give_one_cell() {
        let bounds = Aabb::new(Vec3::ZERO, Vec3::ZERO).unwrap();
        let w = World::new(bounds, Limits::default()).unwrap();
        let occ = Occupancy::new(&w);
        assert_eq!(occ.cell_count(), 1);
    }

    #[test]
    fn entities_mut_bumps_revision() {
        let mut w = world_with(&[(Vec3::ZERO, Vec3::ONE, EntityKind::Solid)]);
        let r = w.revision();
        let _ = w.entities_mut();
        assert_eq!(w.revision(), r + 1);
    }
}
