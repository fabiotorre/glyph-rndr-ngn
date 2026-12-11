//! Camera projection and terminal cell aspect correction.

mod aabb;
mod aspect;
mod projection;

pub use aabb::Aabb;
pub use aspect::CellAspectRatio;
pub use projection::{ndc_to_screen, perspective, view_matrix};

pub use glam::{Mat4, Vec2, Vec3, Vec4};
