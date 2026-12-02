mod camera;
mod corridor;
mod light;
mod material;
mod mesh;
mod scene;

pub use camera::Camera;
pub use corridor::corridor_scene;
pub use light::{DirectionalLight, LightingModel};
pub use material::Material;
pub use mesh::{cube_face_quad, cube_mesh, Mesh, Vertex};
pub use scene::{Scene, SceneObject, Transform};

pub use glam::{Mat4, Quat, Vec3};
