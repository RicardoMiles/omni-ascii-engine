//! Schema v2 → core visual content: surfaces, assets (parts, carve roles,
//! walk joints by part name), entity visuals, lights and ambient.
//!
//! Owner: content worker (wt/vq-content). Frozen: `build_visuals` signature
//! and the rule that a scene without v2 content leaves the world untouched,
//! so v1 scenes and round-1 goldens stay byte-identical.

use omni_core::World;

use crate::error::SceneError;
use crate::schema::{AssetLibrary, SceneDesc};

/// Adds the v2 content of `scene` and `libraries` to `world` (already built
/// from the v1 part of the scene). Names resolve across the scene and all
/// libraries; a duplicate name is [`SceneError::DuplicateId`].
pub(crate) fn build_visuals(
    scene: &SceneDesc,
    libraries: &[AssetLibrary],
    world: &mut World,
) -> Result<(), SceneError> {
    let has_v2 = !scene.surfaces.is_empty()
        || !scene.assets.is_empty()
        || !scene.lights.is_empty()
        || scene.ambient.is_some()
        || scene.entities.iter().any(|e| e.visual.is_some())
        || libraries
            .iter()
            .any(|l| !l.surfaces.is_empty() || !l.assets.is_empty());
    if !has_v2 {
        return Ok(());
    }
    let _ = world;
    todo!("content worker (wt/vq-content): build v2 surfaces/assets/visuals/lights")
}
