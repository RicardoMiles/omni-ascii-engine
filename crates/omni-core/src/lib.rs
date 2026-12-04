//! Omni ASCII Engine core.
//!
//! A right-handed, Z-up 3D [`World`] is seen through an orthographic
//! [`Camera`]; [`render`] decides, per character cell, which surface is
//! visible and writes glyph and colours straight into a [`CharacterFrame`].
//! No pixel image of the 3D scene is ever produced. The core performs no
//! I/O and creates no window.
//!
//! Entities keep an axis-aligned collision box. Since schema v2 an entity
//! may also carry a [`VisualInstance`] of a reusable [`VisualAsset`]
//! (analytic primitives, procedural [`ProcMaterial`]s, optional
//! [`WalkCycle`] rig), lit by [`PointLight`]s and [`Ambient`] light.
//!
//! Owner of this file: integrator. Module ownership and the frozen API are
//! listed in `.kiro/specs/visual-quality-prototype/design.md`.

pub mod camera;
pub mod collision;
pub mod error;
pub mod frame;
pub mod light;
pub mod material;
pub mod render;
pub mod rig;
pub mod shading;
pub mod shape;
pub mod simulation;
pub mod surface;
pub mod types;
pub mod world;

pub use camera::{Basis, Camera, CameraDesc};
pub use error::CoreError;
pub use frame::{Cell, CharacterFrame};
pub use light::{
    irradiance, Ambient, LightMount, PointLight, Spot, MAX_LIGHTS, MAX_LIGHTS_PER_HIT,
    MAX_SPOT_ANGLE, SHADOW_EPSILON,
};
pub use material::{FaceStyle, Material, Palette};
pub use render::{render, RenderStats};
pub use rig::{Joint, Pose, WalkCycle, MAX_JOINTS};
pub use shading::{Anchor, Pattern, ProcMaterial, MAX_RAMP};
pub use shape::{Part, PartRole, Shape, Span, VisualAsset, VisualInstance, MAX_PARTS, MAX_VISUALS};
pub use simulation::{Input, SimConfig, Simulation, FIXED_DT};
pub use surface::{occluded, raycast, SurfaceHit};
pub use types::{
    Aabb, Face, GridSize, LightId, MaterialId, ObjectId, Ray, Rgb, SurfaceMaterialId, Vec2, Vec3,
    VisualId,
};
pub use world::{Entity, EntityDesc, EntityKind, EntityPose, Limits, Motion, World, MAX_TURN_RATE};
