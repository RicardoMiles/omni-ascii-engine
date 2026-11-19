//! API-shape test for the frozen omni-scene interface. Owner: integrator.
//! Functions are referenced, not called, so this passes before W3 lands.

use omni_core::{CameraDesc, FaceStyle, GridSize, World};
use omni_scene::{build_world, load, SceneDesc, SceneError};

#[test]
fn frozen_signatures_compile() {
    let _: fn(&str) -> Result<SceneDesc, SceneError> = load;
    let _: fn(&SceneDesc) -> Result<World, SceneError> = build_world;
    let _: fn(&SceneDesc) -> CameraDesc = SceneDesc::camera_desc;
    let _: fn(&SceneDesc) -> GridSize = SceneDesc::frame_size;
    let _: fn(&SceneDesc) -> Result<FaceStyle, SceneError> = SceneDesc::background;
}
