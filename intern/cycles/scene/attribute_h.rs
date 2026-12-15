//! Rust mirror of upstream `intern/cycles/scene/attribute.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/attribute.h";
pub const ORIGINAL_LINES: u32 = 321;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum AttrKernelDataType { #[default] Float = 0, Float2 = 1, Float3 = 2, Float4 = 3,
    Uchar4 = 4, Normal = 5, Quaternion = 6, SphericalHarmonicsRest = 7 }
pub const ATTR_KERNEL_DATA_TYPE_NUM: i32 = 8;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum AttributePrimitive { #[default] Geometry = 0, Subd = 1 }
pub const ATTR_PRIM_TYPES: i32 = 2;
pub const ATTR_ELEMENT_NONE: u32 = 0;
pub const ATTR_ELEMENT_OBJECT: u32 = 1 << 0;
pub const ATTR_ELEMENT_MESH: u32 = 1 << 1;
pub const ATTR_ELEMENT_FACE: u32 = 1 << 2;
pub const ATTR_ELEMENT_VERTEX: u32 = 1 << 3;
pub const ATTR_ELEMENT_CORNER: u32 = 1 << 4;
pub const ATTR_ELEMENT_CURVE: u32 = 1 << 5;
pub const ATTR_ELEMENT_CURVE_KEY: u32 = 1 << 6;
pub const ATTR_ELEMENT_VOXEL: u32 = 1 << 7;
pub const ATTR_ELEMENT_IS_MOTION: u32 = 1 << 8;
pub const ATTR_ELEMENT_IS_NORMAL: u32 = 1 << 9;
pub const ATTR_ELEMENT_IS_BYTE: u32 = 1 << 10;
pub const ATTR_ELEMENT_VERTEX_NORMAL: u32 = ATTR_ELEMENT_VERTEX | ATTR_ELEMENT_IS_NORMAL;
pub const ATTR_ELEMENT_CORNER_BYTE: u32 = ATTR_ELEMENT_CORNER | ATTR_ELEMENT_IS_BYTE;
pub const ATTR_ELEMENT_CORNER_NORMAL: u32 = ATTR_ELEMENT_CORNER | ATTR_ELEMENT_IS_NORMAL;
pub const ATTR_ELEMENT_CURVE_KEY_NORMAL: u32 = ATTR_ELEMENT_CURVE_KEY | ATTR_ELEMENT_IS_NORMAL;
pub const ATTR_SUBDIVIDE_SMOOTH_FVAR: u32 = 1 << 0;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum AttributeStandard { #[default] None = 0, Position, Radius, VertexNormal, CornerNormal,
    Uv, UvTangent, UvTangentSign, UvTangentUndisplaced, UvTangentSignUndisplaced, VertexColor,
    Generated, GeneratedTransform, PositionUndeformed, PositionUndisplaced, NormalUndisplaced,
    Particle, CurveIntercept, CurveLength, CurveRandom, PointRandom, PtexFaceId, PtexUv,
    VolumeDensity, VolumeColor, VolumeFlame, VolumeHeat, VolumeTemperature, VolumeVelocity,
    VolumeVelocityX, VolumeVelocityY, VolumeVelocityZ, Pointiness, RandomPerIsland,
    ShadowTransparency, GsplatRadianceBase, GsplatRadianceSphericalHarmonicsRest,
    GsplatRadiance, GsplatRotation, GsplatScale }
pub const ATTR_STD_NUM: i32 = 40;
pub const ATTR_STD_NOT_FOUND: i32 = -0x7FFF_FFFF;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TypeDesc { #[default] Float, Color, Point, Vector, Normal, Matrix, Float2, Float4,
    Rgba, Quaternion, PackedSphericalHarmonicsRest }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeBuffer { pub data: Vec<u8>, pub shared: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct Attribute {
    pub name: String, pub std: AttributeStandard, pub ty: TypeDesc,
    pub center: AttributeBuffer, pub motion: Vec<AttributeBuffer>,
    pub size: usize, pub element: u32, pub flags: u32, pub modified: bool,
}
impl Attribute {
    pub fn has_motion(&self) -> bool { !self.motion.is_empty() }
    pub fn num_motion_steps(&self) -> usize {
        if self.has_motion() { self.motion.len() + 1 } else { 1 }
    }
    pub fn time_step_to_attr_step(&self, step: i32, num_time_steps: i32) -> i32 {
        let center = (num_time_steps - 1) / 2;
        if step == center { 0 } else if step < center { step + 1 } else { step }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GeometryCounts {
    pub num_vertices: usize, pub num_triangles: usize, pub num_corners: usize,
    pub num_curves: usize, pub num_curve_keys: usize, pub num_points: usize,
    pub motion_steps: u32, pub is_mesh: bool, pub is_hair: bool,
    pub is_pointcloud: bool, pub is_volume: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeRequest {
    pub name: String, pub std: AttributeStandard, pub ty: TypeDesc,
    pub desc_element: u32, pub desc_offset: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AttributeSet {
    pub modified_flag: u32, pub prim: AttributePrimitive, pub attributes: Vec<Attribute>,
}
impl AttributeSet {
    pub fn new(prim: AttributePrimitive) -> Self {
        Self { modified_flag: !0, prim, attributes: Vec::new() }
    }
    pub fn find(&self, name: &str) -> Option<usize> {
        self.attributes.iter().position(|a| a.name == name)
    }
    pub fn find_std(&self, std: AttributeStandard) -> Option<usize> {
        self.attributes.iter().position(|a| a.std == std && std != AttributeStandard::None)
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttributeRequestSet { pub requests: Vec<AttributeRequest> }
impl AttributeRequestSet {
    pub fn size(&self) -> usize { self.requests.len() }
    pub fn clear(&mut self) { self.requests.clear(); }
    pub fn find_name(&self, name: &str) -> bool { self.requests.iter().any(|r| r.name == name) }
    pub fn find_std(&self, std: AttributeStandard) -> bool {
        self.requests.iter().any(|r| r.std == std)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enum_values() {
        assert_eq!(AttrKernelDataType::SphericalHarmonicsRest as i32, 7);
        assert_eq!(AttributeStandard::GsplatScale as i32, 39);
        assert_eq!(ATTR_ELEMENT_CORNER_BYTE, (1 << 4) | (1 << 10));
    }
}
