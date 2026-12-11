//! Loads model files into glyph-rndr-ngn scene types.
//!
//! Wavefront OBJ (with optional MTL) is the only supported format so far; see [`load_obj`].

mod model;
mod mtl;
mod obj;
mod text;
mod triangulate;

pub use glyphray_math::Aabb;
pub use model::LoadedModel;
pub use obj::load_obj;
