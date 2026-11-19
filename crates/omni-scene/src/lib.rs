//! Omni ASCII Engine scene format (schema v1): versioned, human-readable
//! JSON describing palette, materials, camera, frame and box entities, loaded
//! into an [`omni_core::World`]. Scenes are data only; the core never
//! branches on a scene's name.
//!
//! Owner of this file: integrator. W3 owns `schema.rs`, `load.rs`, `error.rs`.

pub mod error;
pub mod load;
pub mod schema;

pub use error::SceneError;
pub use load::{build_world, load};
pub use schema::{SceneDesc, MAX_SCENE_BYTES, SCHEMA_NAME, SCHEMA_VERSION};
