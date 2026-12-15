//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_volume_grid_type_traits.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Traits mapping Blender types to OpenVDB tree/grid types.
//! Omissions: OpenVDB types themselves; trait mapping and value
//! conversion (incl. bool/int/float/float3) ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_volume_grid_type_traits.hh";
pub const ORIGINAL_LINES: u32 = 118;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] #[repr(i8)]
pub enum VolumeGridType { #[default] Unknown = 0, Boolean, Float, Double, Int, Int64,
    Mask, VectorFloat, VectorDouble, VectorInt, Points }
pub trait VolumeGridTraits {
    type Primitive;
    const ENUM_TYPE: VolumeGridType;
    const TREE_NAME: &'static str;
    fn to_primitive(value: Self) -> Self::Primitive;
    fn from_primitive(value: Self::Primitive) -> Self;
}
impl VolumeGridTraits for bool {
    type Primitive = bool;
    const ENUM_TYPE: VolumeGridType = VolumeGridType::Boolean;
    const TREE_NAME: &'static str = "BoolTree";
    fn to_primitive(v: Self) -> bool { v }
    fn from_primitive(v: bool) -> Self { v }
}
impl VolumeGridTraits for i32 {
    type Primitive = i32;
    const ENUM_TYPE: VolumeGridType = VolumeGridType::Int;
    const TREE_NAME: &'static str = "Int32Tree";
    fn to_primitive(v: Self) -> i32 { v }
    fn from_primitive(v: i32) -> Self { v }
}
impl VolumeGridTraits for f32 {
    type Primitive = f32;
    const ENUM_TYPE: VolumeGridType = VolumeGridType::Float;
    const TREE_NAME: &'static str = "FloatTree";
    fn to_primitive(v: Self) -> f32 { v }
    fn from_primitive(v: f32) -> Self { v }
}
impl VolumeGridTraits for [f32; 3] {
    type Primitive = [f32; 3]; // openvdb::Vec3f
    const ENUM_TYPE: VolumeGridType = VolumeGridType::VectorFloat;
    const TREE_NAME: &'static str = "Vec3STree";
    fn to_primitive(v: Self) -> [f32; 3] { v }
    fn from_primitive(v: [f32; 3]) -> Self { v }
}
pub fn grid_type_of<T: VolumeGridTraits>() -> VolumeGridType { T::ENUM_TYPE }
pub fn tree_name_of<T: VolumeGridTraits>() -> &'static str { T::TREE_NAME }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn traits() {
        assert_eq!(grid_type_of::<f32>(), VolumeGridType::Float);
        assert_eq!(tree_name_of::<[f32; 3]>(), "Vec3STree");
        assert_eq!(<i32 as VolumeGridTraits>::from_primitive(4), 4);
    }
}
