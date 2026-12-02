//! Camera projection and terminal cell aspect correction.

mod aspect;
mod projection;

pub use aspect::CellAspectRatio;
pub use projection::{ndc_to_screen, perspective, view_matrix};

pub use glam::{Mat4, Vec2, Vec3, Vec4};
