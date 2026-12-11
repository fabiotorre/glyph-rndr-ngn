use glam::Vec3;

use crate::{Rgb, SubCellCoverage};

/// Opaque material identifier for fragment shading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MaterialId(pub u32);

/// Inputs available when resolving a terminal cell from raster results.
#[derive(Debug, Clone)]
pub struct CellFragment {
    pub coverage: SubCellCoverage,
    pub depth: f32,
    pub normal: Vec3,
    pub world_position: Vec3,
    pub view_position: Vec3,
    pub uv: glam::Vec2,
    pub material_id: MaterialId,
    pub lighting: LightingSample,
    pub shaded_color: Rgb,
    pub background_hint: Rgb,
}

#[derive(Debug, Clone, Copy)]
pub struct LightingSample {
    pub ambient: f32,
    pub diffuse: f32,
    pub specular: f32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CellAttributes {
    pub bold: bool,
    pub dim: bool,
}
