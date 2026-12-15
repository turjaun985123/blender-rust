//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_attribute_legacy_convert.hh` (commit 7d892b4e).
//! Conversion between legacy CustomData layers and attribute storage.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_attribute_legacy_convert.hh";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written-partial: CustomData/AttrType mapping tables covered for common types; geometry conversion operates on name/type layer lists instead of full Mesh/Curves/PointCloud/GreasePencil; interpolator copies/mixes f32 layers";

/// Attribute type (duplicated from BKE_attribute_enums.hh).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum AttrType {
    Bool = 0, Int8 = 1, Int16_2d = 2, Int32 = 3, Int32_2d = 4,
    Float = 5, Float2 = 6, Float3 = 7, Float4x4 = 8,
    ColorByte = 9, ColorFloat = 10, Quaternion = 11, String = 12, Float4 = 13,
}
/// Attribute domain (duplicated).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum AttrDomain { Point = 0, Edge = 1, Face = 2, Corner = 3, Curve = 4, Instance = 5, Layer = 6 }
/// Legacy CustomData layer type (DNA `eCustomDataType`, common values).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum CustomDataType {
    MVert = 0, MEdge = 1, MDeformVert = 2, MFace = 5, MLoopUv = 16,
    MLoopCol = 17, OrigIndex = 18, Float = 25, Int32 = 26, String = 27,
    Float2 = 28, Float3 = 29, ColorByte = 30, ColorFloat = 31,
    Int8 = 32, Bool = 33, Int32_2d = 34, Int16_2d = 35, Quaternion = 36, Float4 = 37,
}
/// Runtime type descriptor (duplicated minimal `CPPType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CppType { pub name: &'static str, pub size: usize, pub attr_type: Option<AttrType> }

pub fn custom_data_type_to_cpp_type(ty: CustomDataType) -> Option<CppType> {
    let (name, size, attr) = match ty {
        CustomDataType::Float => ("float", 4, Some(AttrType::Float)),
        CustomDataType::Float2 => ("float2", 8, Some(AttrType::Float2)),
        CustomDataType::Float3 => ("float3", 12, Some(AttrType::Float3)),
        CustomDataType::Float4 => ("float4", 16, Some(AttrType::Float4)),
        CustomDataType::Int32 => ("int", 4, Some(AttrType::Int32)),
        CustomDataType::Int8 => ("int8_t", 1, Some(AttrType::Int8)),
        CustomDataType::Bool => ("bool", 1, Some(AttrType::Bool)),
        CustomDataType::ColorByte => ("ColorGeometry4b", 4, Some(AttrType::ColorByte)),
        CustomDataType::ColorFloat => ("ColorGeometry4f", 16, Some(AttrType::ColorFloat)),
        CustomDataType::Quaternion => ("Quaternion", 16, Some(AttrType::Quaternion)),
        CustomDataType::String => ("std::string", 32, Some(AttrType::String)),
        CustomDataType::Int32_2d => ("int2", 8, Some(AttrType::Int32_2d)),
        CustomDataType::Int16_2d => ("short2", 4, Some(AttrType::Int16_2d)),
        _ => return None,
    };
    Some(CppType { name, size, attr_type: attr })
}
pub fn cpp_type_to_custom_data_type(ty: &CppType) -> Option<CustomDataType> {
    ty.attr_type.and_then(attr_type_to_custom_data_type)
}
pub fn custom_data_type_to_attr_type(data_type: CustomDataType) -> Option<AttrType> {
    custom_data_type_to_cpp_type(data_type).and_then(|t| t.attr_type)
}
pub fn attr_type_to_custom_data_type(attr_type: AttrType) -> Option<CustomDataType> {
    Some(match attr_type {
        AttrType::Bool => CustomDataType::Bool, AttrType::Int8 => CustomDataType::Int8,
        AttrType::Int16_2d => CustomDataType::Int16_2d, AttrType::Int32 => CustomDataType::Int32,
        AttrType::Int32_2d => CustomDataType::Int32_2d, AttrType::Float => CustomDataType::Float,
        AttrType::Float2 => CustomDataType::Float2, AttrType::Float3 => CustomDataType::Float3,
        AttrType::ColorByte => CustomDataType::ColorByte, AttrType::ColorFloat => CustomDataType::ColorFloat,
        AttrType::Quaternion => CustomDataType::Quaternion, AttrType::String => CustomDataType::String,
        AttrType::Float4 => CustomDataType::Float4,
        AttrType::Float4x4 => return None,
    })
}
/// One legacy layer / converted attribute (name + type).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegacyLayer { pub name: String, pub data_type: CustomDataType, pub domain: AttrDomain }
/// Geometry reduced to its legacy layers plus converted attributes.
#[derive(Clone, Debug, Default)]
pub struct LegacyGeometry {
    pub custom_data: Vec<LegacyLayer>,
    pub attributes: Vec<(String, AttrType, AttrDomain)>,
}
fn convert(geo: &mut LegacyGeometry) {
    for layer in geo.custom_data.drain(..) {
        if let Some(attr) = custom_data_type_to_attr_type(layer.data_type) {
            geo.attributes.push((layer.name, attr, layer.domain));
        }
    }
}
pub fn mesh_convert_customdata_to_storage(mesh: &mut LegacyGeometry) { convert(mesh); }
pub fn curves_convert_customdata_to_storage(curves: &mut LegacyGeometry) { convert(curves); }
pub fn pointcloud_convert_customdata_to_storage(pointcloud: &mut LegacyGeometry) { convert(pointcloud); }
pub fn grease_pencil_convert_customdata_to_storage(grease_pencil: &mut LegacyGeometry) { convert(grease_pencil); }

/// Copies/mixes attribute values between two meshes on one domain.
/// Here layers are flat `f32` buffers of equal element stride.
#[derive(Debug)]
pub struct LegacyMeshInterpolator<'a> {
    pub attrs_src: Vec<&'a [f32]>,
    pub attrs_dst: Vec<&'a mut [f32]>,
    pub domain: AttrDomain,
    pub stride: usize,
}
impl LegacyMeshInterpolator<'_> {
    pub fn copy(&mut self, src_index: usize, dst_index: usize, count: usize) {
        for (src, dst) in self.attrs_src.iter().zip(self.attrs_dst.iter_mut()) {
            let s = src_index * self.stride;
            let d = dst_index * self.stride;
            let n = count * self.stride;
            dst[d..d + n].copy_from_slice(&src[s..s + n]);
        }
    }
    pub fn mix(&mut self, src_indices: &[i32], weights: Option<&[f32]>, dst_index: usize) {
        let total: f32 = weights.map(|w| w.iter().sum()).unwrap_or(src_indices.len() as f32);
        for (src, dst) in self.attrs_src.iter().zip(self.attrs_dst.iter_mut()) {
            for k in 0..self.stride {
                let mut acc = 0.0;
                for (i, &si) in src_indices.iter().enumerate() {
                    let w = weights.map(|w| w[i]).unwrap_or(1.0);
                    acc += src[si as usize * self.stride + k] * w;
                }
                dst[dst_index * self.stride + k] = if total != 0.0 { acc / total } else { 0.0 };
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mapping_and_convert() {
        assert_eq!(custom_data_type_to_attr_type(CustomDataType::Float3), Some(AttrType::Float3));
        assert_eq!(attr_type_to_custom_data_type(AttrType::Float4x4), None);
        let mut mesh = LegacyGeometry { custom_data: vec![
            LegacyLayer { name: "uv".into(), data_type: CustomDataType::Float2, domain: AttrDomain::Corner },
        ], attributes: Vec::new() };
        mesh_convert_customdata_to_storage(&mut mesh);
        assert_eq!(mesh.attributes.len(), 1);
        assert!(mesh.custom_data.is_empty());
    }
    #[test]
    fn interpolator_mix() {
        let src = [0.0f32, 10.0];
        let mut dst = [0.0f32];
        let mut interp = LegacyMeshInterpolator {
            attrs_src: vec![&src], attrs_dst: vec![&mut dst], domain: AttrDomain::Point, stride: 1,
        };
        interp.mix(&[0, 1], None, 0);
        assert_eq!(dst[0], 5.0);
    }
}
