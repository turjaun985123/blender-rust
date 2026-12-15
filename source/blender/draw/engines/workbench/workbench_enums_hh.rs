//! Port of upstream Blender `source/blender/draw/engines/workbench/workbench_enums.hh` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/workbench_enums.hh";
pub const ORIGINAL_LINES: u32 = 100;
pub const STATUS: &str = "written";

//! Workbench classification enums and their conversions from viewport state.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GeometryType { Mesh = 0, Curves, PointCloud, GSplat }
pub const GEOMETRY_TYPE_LEN: usize = GeometryType::GSplat as usize + 1;

impl GeometryType {
    pub fn name(self) -> &'static str {
        match self { Self::Mesh => "Mesh", Self::Curves => "Curves",
                     Self::PointCloud => "PointCloud", Self::GSplat => "GSplat" }
    }
    pub fn from_index(i: i32) -> Option<Self> {
        Some(match i { 0 => Self::Mesh, 1 => Self::Curves, 2 => Self::PointCloud,
                       3 => Self::GSplat, _ => return None })
    }
}

/// Object-type stand-in (DNA `Object::type` values are supplied by the caller).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectKind { Curves, PointCloud, Other }

pub fn geometry_type_from_object(kind: ObjectKind, pointcloud_is_gsplat: bool) -> GeometryType {
    match kind {
        ObjectKind::Curves => GeometryType::Curves,
        ObjectKind::PointCloud if pointcloud_is_gsplat => GeometryType::GSplat,
        ObjectKind::PointCloud => GeometryType::PointCloud,
        ObjectKind::Other => GeometryType::Mesh,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PipelineType { Opaque = 0, Transparent }
pub const PIPELINE_TYPE_LEN: usize = PipelineType::Transparent as usize + 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum LightingType { Flat = 0, Studio, Matcap }
pub const LIGHTING_TYPE_LEN: usize = LightingType::Matcap as usize + 1;

/// View3D lighting char stand-ins, in upstream declaration order of use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum V3dLighting { Flat, Matcap, Studio }

pub fn lighting_type_from_v3d(lighting: V3dLighting) -> LightingType {
    match lighting { V3dLighting::Flat => LightingType::Flat,
                     V3dLighting::Matcap => LightingType::Matcap,
                     V3dLighting::Studio => LightingType::Studio }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ShaderType { Material = 0, Texture }
pub const SHADER_TYPE_LEN: usize = ShaderType::Texture as usize + 1;

impl ShaderType {
    pub fn name(self) -> &'static str {
        match self { Self::Material => "Material", Self::Texture => "Texture" }
    }
}

/// `V3D_SHADING_TEXTURE_COLOR` selects the texture shader; all else material.
pub fn shader_type_from_v3d_shading(is_texture_color: bool) -> ShaderType {
    if is_texture_color { ShaderType::Texture } else { ShaderType::Material }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lengths_and_names() {
        assert_eq!((GEOMETRY_TYPE_LEN, PIPELINE_TYPE_LEN, LIGHTING_TYPE_LEN, SHADER_TYPE_LEN), (4, 2, 3, 2));
        assert_eq!(GeometryType::GSplat.name(), "GSplat");
        assert_eq!(ShaderType::Texture.name(), "Texture");
    }
    #[test] fn object_mapping() {
        assert_eq!(geometry_type_from_object(ObjectKind::PointCloud, true), GeometryType::GSplat);
        assert_eq!(geometry_type_from_object(ObjectKind::Other, true), GeometryType::Mesh);
        assert_eq!(lighting_type_from_v3d(V3dLighting::Matcap), LightingType::Matcap);
    }
}
