//! Omni ASCII Engine core.
//!
//! A right-handed, Z-up 3D [`World`] of axis-aligned boxes is seen through an
//! orthographic [`Camera`]; [`render`] decides, per character cell, which
//! surface is visible and writes glyph and colours straight into a
//! [`CharacterFrame`]. No pixel image of the 3D scene is ever produced. The
//! core performs no I/O and creates no window.
//!
//! Owner of this file: integrator. Module ownership and the frozen API are
//! listed in the P0 handover and `.kiro/specs/native-character-prototype/design.md`.

pub mod camera;
pub mod collision;
pub mod error;
pub mod frame;
pub mod material;
pub mod render;
pub mod simulation;
pub mod types;
pub mod world;

pub use camera::{Basis, Camera, CameraDesc};
pub use error::CoreError;
pub use frame::{Cell, CharacterFrame};
pub use material::{FaceStyle, Material, Palette};
pub use render::{render, RenderStats};
pub use simulation::{Input, SimConfig, Simulation, FIXED_DT};
pub use types::{Aabb, Face, GridSize, MaterialId, ObjectId, Ray, Rgb, Vec2, Vec3};
pub use world::{Entity, EntityDesc, EntityKind, Limits, Motion, World};
