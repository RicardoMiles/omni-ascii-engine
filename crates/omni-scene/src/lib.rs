//! Omni ASCII Engine scene format: versioned, human-readable JSON describing
//! palette, materials, camera, frame and box entities (schema v1), plus
//! reusable visual assets, procedural surfaces, lights and entity visuals
//! (schema v2, optionally split into `omni-assets` library files), loaded
//! into an [`omni_core::World`]. Scenes are data only; the core never
//! branches on a scene's name.
//!
//! Owner of this file: integrator. Owners of the other files are listed in
//! `.kiro/specs/visual-quality-prototype/design.md`.

pub mod error;
pub mod load;
pub mod schema;
mod visual;

pub use error::SceneError;
pub use load::{build_world, build_world_with_assets, load, load_assets, load_path, LoadedScene};
pub use schema::{
    AssetLibrary, SceneDesc, ASSETS_SCHEMA_NAME, ASSETS_SCHEMA_VERSION, MAX_SCENE_BYTES,
    MIN_SCHEMA_VERSION, SCHEMA_NAME, SCHEMA_VERSION,
};
