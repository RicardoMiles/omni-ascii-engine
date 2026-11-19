//! Parsing and world construction.
//!
//! Owner: W3 scene. Frozen in P0: the `pub` function and method signatures.
//! Bodies are implemented by W3 (design.md §9). Validation split: this crate
//! checks schema, names, references and string syntax; omni-core checks
//! numbers, bounds and limits.

use omni_core::{CameraDesc, FaceStyle, GridSize, World};

use crate::error::SceneError;
use crate::schema::SceneDesc;

/// Parses scene text (≤ `MAX_SCENE_BYTES`) and checks schema and version.
///
/// # Errors
/// [`SceneError::TooLarge`], [`SceneError::Json`], [`SceneError::Schema`],
/// [`SceneError::Version`].
///
/// To be implemented by W3.
pub fn load(_text: &str) -> Result<SceneDesc, SceneError> {
    todo!("W3: size check, serde_json parse, schema/version check")
}

/// Builds a validated core [`World`]: palette, materials and entities in
/// array order, names resolved to ids.
///
/// # Errors
/// Name/reference errors from this crate, [`SceneError::Core`] for values
/// the core rejects.
///
/// To be implemented by W3.
pub fn build_world(_scene: &SceneDesc) -> Result<World, SceneError> {
    todo!("W3: resolve names and build the world through the core API")
}

impl SceneDesc {
    /// Start camera: scene values over core defaults (degrees → radians).
    /// The result is validated by `Camera::new`.
    ///
    /// To be implemented by W3.
    pub fn camera_desc(&self) -> CameraDesc {
        todo!("W3: camera spec to CameraDesc")
    }

    /// Character grid size (default 160×90). Validated by `CharacterFrame::new`.
    ///
    /// To be implemented by W3.
    pub fn frame_size(&self) -> GridSize {
        todo!("W3: frame spec to GridSize")
    }

    /// Empty-cell style (default `" "`, fg 0, bg 0).
    ///
    /// # Errors
    /// [`SceneError::BadGlyph`].
    ///
    /// To be implemented by W3.
    pub fn background(&self) -> Result<FaceStyle, SceneError> {
        todo!("W3: background spec to FaceStyle")
    }
}
