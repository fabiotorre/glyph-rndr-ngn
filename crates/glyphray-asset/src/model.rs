use glyphray_math::Aabb;
use glyphray_scene::{Material, Mesh, Scene, SceneObject, Transform};

/// Geometry and materials read from a model file, in the file's own coordinates.
#[derive(Debug, Clone)]
pub struct LoadedModel {
    /// One entry per object/group/material combination, in order of first use in the file.
    pub meshes: Vec<(Mesh, Material)>,
    /// Box around all vertices in `meshes`.
    pub bounds: Aabb,
}

impl LoadedModel {
    /// Append the model to `scene`, one [`SceneObject`] per entry in [`Self::meshes`].
    ///
    /// Every object gets the same `transform`, so the parts stay in place relative to each other.
    /// The scene's camera and light are left alone; use [`Self::bounds`] to frame the model.
    pub fn add_to_scene(self, scene: &mut Scene, transform: Transform) {
        for (mesh, material) in self.meshes {
            scene.push_object(SceneObject {
                mesh,
                transform,
                material,
            });
        }
    }
}
