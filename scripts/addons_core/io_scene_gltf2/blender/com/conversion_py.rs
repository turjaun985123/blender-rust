//! Rust port of `blender/com/conversion.py`: texture-transform conversion,
//! Blender attribute type <-> glTF accessor type tables, animation target
//! mapping, camera FOV and batch quaternion/scale axis conversion.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/com/conversion.py";
pub const ORIGINAL_LINES: u32 = 247;
pub const STATUS: &str = "written";

/// Industry convention (biological peak at 555 nm; SI candela definition).
pub const PBR_WATTS_TO_LUMENS: f64 = 683.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextureTransform {
    pub offset: [f64; 2],
    pub rotation: f64,
    pub scale: [f64; 2],
}

impl Default for TextureTransform {
    fn default() -> Self { Self { offset: [0.0, 0.0], rotation: 0.0, scale: [1.0, 1.0] } }
}

/// Inverse of a mapping-node TRS, when it is representable as a TRS.
/// Returns `None` for rotated non-uniform scale or near-zero scale.
pub fn inverted_trs_mapping_node(m: &TextureTransform) -> Option<TextureTransform> {
    let (offset, rotation, scale) = (m.offset, m.rotation, m.scale);
    if rotation.abs() > 1e-5 && (scale[0] - scale[1]).abs() > 1e-5 {
        return None;
    }
    if scale[0].abs() < 1e-5 || scale[1].abs() < 1e-5 {
        return None;
    }
    // Rotation(-rotation, Z) applied to (-offset.x, -offset.y)
    let (s, c) = (-rotation).sin_cos();
    let mut new_offset = [c * -offset[0] - s * -offset[1], s * -offset[0] + c * -offset[1]];
    new_offset[0] /= scale[0];
    new_offset[1] /= scale[1];
    Some(TextureTransform {
        offset: new_offset,
        rotation: -rotation,
        scale: [1.0 / scale[0], 1.0 / scale[1]],
    })
}

pub fn texture_transform_blender_to_gltf(m: &TextureTransform) -> TextureTransform {
    TextureTransform {
        offset: [
            m.offset[0] - m.scale[1] * m.rotation.sin(),
            1.0 - m.offset[1] - m.scale[1] * m.rotation.cos(),
        ],
        rotation: m.rotation,
        scale: m.scale,
    }
}

pub fn texture_transform_gltf_to_blender(m: &TextureTransform) -> TextureTransform {
    TextureTransform {
        offset: [
            m.offset[0] + m.scale[1] * m.rotation.sin(),
            1.0 - m.offset[1] - m.scale[1] * m.rotation.cos(),
        ],
        rotation: m.rotation,
        scale: m.scale,
    }
}

/// Blender animated property -> glTF animation channel target path.
pub fn get_target(property: &str) -> Option<&'static str> {
    Some(match property {
        "delta_location" | "location" => "translation",
        "delta_rotation_euler" | "delta_rotation_quaternion" | "rotation_axis_angle"
        | "rotation_euler" | "rotation_quaternion" => "rotation",
        "delta_scale" | "scale" => "scale",
        "value" => "weights",
        _ => return None,
    })
}

pub fn get_channel_from_target(target: &str) -> Option<&'static str> {
    Some(match target {
        "rotation" => "rotation_quaternion",
        "translation" => "location",
        "scale" => "scale",
        _ => return None,
    })
}

/// glTF accessor component types (numeric values from the glTF spec).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComponentType {
    Byte = 5120,
    UnsignedByte = 5121,
    Short = 5122,
    UnsignedShort = 5123,
    UnsignedInt = 5125,
    Float = 5126,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataType {
    Scalar,
    Vec2,
    Vec3,
    Vec4,
    Mat2,
    Mat3,
    Mat4,
}

impl DataType {
    pub fn num_elements(self) -> usize {
        match self {
            DataType::Scalar => 1,
            DataType::Vec2 => 2,
            DataType::Vec3 => 3,
            DataType::Vec4 => 4,
            DataType::Mat2 => 4,
            DataType::Mat3 => 9,
            DataType::Mat4 => 16,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            DataType::Scalar => "SCALAR",
            DataType::Vec2 => "VEC2",
            DataType::Vec3 => "VEC3",
            DataType::Vec4 => "VEC4",
            DataType::Mat2 => "MAT2",
            DataType::Mat3 => "MAT3",
            DataType::Mat4 => "MAT4",
        }
    }
}

pub fn get_component_type(attribute_component_type: &str) -> Option<ComponentType> {
    Some(match attribute_component_type {
        "BYTE_COLOR" => ComponentType::UnsignedShort,
        "UNSIGNED_BYTE" => ComponentType::UnsignedByte,
        // INT8/INT/BOOLEAN have no signed-int glTF accessor: widened to float.
        "INT8" | "FLOAT2" | "FLOAT_COLOR" | "FLOAT_VECTOR" | "FLOAT_VECTOR_4" | "FLOAT4"
        | "QUATERNION" | "FLOAT4X4" | "INT" | "FLOAT" | "BOOLEAN" => ComponentType::Float,
        _ => return None,
    })
}

pub fn get_data_type(attribute_component_type: &str) -> Option<DataType> {
    Some(match attribute_component_type {
        "INT8" | "INT" | "FLOAT" | "BOOLEAN" => DataType::Scalar,
        "FLOAT2" => DataType::Vec2,
        "FLOAT_VECTOR" => DataType::Vec3,
        "BYTE_COLOR" | "FLOAT_COLOR" | "FLOAT_VECTOR_4" | "FLOAT4" | "QUATERNION" => {
            DataType::Vec4
        }
        "FLOAT4X4" => DataType::Mat4,
        _ => return None,
    })
}

pub fn get_data_length(attribute_component_type: &str) -> Option<usize> {
    Some(match attribute_component_type {
        "INT8" | "INT" | "FLOAT" | "BOOLEAN" => 1,
        "FLOAT2" => 2,
        "FLOAT_VECTOR" => 3,
        "BYTE_COLOR" | "FLOAT_COLOR" | "FLOAT_VECTOR_4" | "FLOAT4" | "QUATERNION" => 4,
        "FLOAT4X4" => 16,
        _ => return None,
    })
}

/// NumPy dtype the original converts through, as a name.
pub fn get_numpy_type(attribute_component_type: &str) -> Option<&'static str> {
    Some(match attribute_component_type {
        "UNSIGNED_BYTE" => "uint8",
        "INT8" | "BYTE_COLOR" | "FLOAT2" | "FLOAT_COLOR" | "FLOAT_VECTOR"
        | "FLOAT_VECTOR_4" | "FLOAT4" | "QUATERNION" | "FLOAT4X4" | "INT" | "FLOAT"
        | "BOOLEAN" => "float32",
        _ => return None,
    })
}

/// Reverse mapping: glTF accessor type -> Blender attribute data type.
pub fn get_attribute_type(component_type: ComponentType, data_type: DataType) -> Option<&'static str> {
    Some(match (data_type.num_elements(), component_type) {
        (1, ComponentType::Float) => "FLOAT",
        (1, ComponentType::UnsignedByte) => "INT",
        (2, ComponentType::Float) => "FLOAT2",
        (3, ComponentType::Float) => "FLOAT_VECTOR",
        (4, ComponentType::Float) => "FLOAT_COLOR",
        (4, ComponentType::UnsignedShort) | (4, ComponentType::UnsignedByte) => "BYTE_COLOR",
        (16, ComponentType::Float) => "FLOAT4X4",
        _ => return None,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct AttributeInfo {
    pub name: String,
    pub data_type: String,
    pub domain: String,
}

/// `get_attribute`: the named attribute iff type and domain both match.
pub fn get_attribute<'a>(
    attributes: &'a [AttributeInfo],
    name: &str,
    data_type: &str,
    domain: &str,
) -> Option<&'a AttributeInfo> {
    attributes
        .iter()
        .find(|a| a.name == name && a.data_type == data_type && a.domain == domain)
}

pub fn get_gltf_interpolation<'a>(interpolation: &str, fallback: &'a str) -> &'a str {
    match interpolation {
        "BEZIER" => "CUBICSPLINE",
        "LINEAR" => "LINEAR",
        "CONSTANT" => "STEP",
        _ => fallback,
    }
}

/// glTF anisotropy rotation is radians; Blender's is 0..1 turns.
pub fn get_anisotropy_rotation_gltf_to_blender(rotation: f64) -> f64 {
    rotation / (2.0 * std::f64::consts::PI)
}
pub fn get_anisotropy_rotation_blender_to_gltf(rotation: f64) -> f64 {
    rotation * (2.0 * std::f64::consts::PI)
}

pub fn yfov_blender_to_gltf(angle: f64, width: f64, height: f64, sensor_fit: &str) -> f64 {
    let aspect_ratio = width / height;
    let convert = width >= height && sensor_fit != "VERTICAL"
        || width < height && sensor_fit == "HORIZONTAL";
    if convert {
        2.0 * ((angle * 0.5).tan() / aspect_ratio).atan()
    } else {
        angle
    }
}

/// In-place batch conversion. Blender quat is (w,x,y,z); glTF is (x,y,z,w),
/// with axis change mapping to (x,z,-y,w).
pub fn convert_quats_batch(rotations: &mut [[f32; 4]], change_axis: bool) {
    for q in rotations.iter_mut() {
        let [w, x, y, z] = *q;
        *q = if change_axis { [x, z, -y, w] } else { [x, y, z, w] };
    }
}

/// In-place batch scale conversion: (x,y,z) -> (x,z,y) when changing axis.
pub fn convert_scales_batch(scales: &mut [[f32; 3]], change_axis: bool) {
    if change_axis {
        for s in scales.iter_mut() {
            s.swap(1, 2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn texture_transform_round_trip() {
        let m = TextureTransform { offset: [0.25, 0.5], rotation: 0.3, scale: [2.0, 3.0] };
        let back = texture_transform_gltf_to_blender(&texture_transform_blender_to_gltf(&m));
        assert!((back.offset[0] - m.offset[0]).abs() < 1e-12);
        assert!((back.offset[1] - m.offset[1]).abs() < 1e-12);
        assert!(inverted_trs_mapping_node(&m).is_none()); // rotated, non-uniform
        let inv = inverted_trs_mapping_node(&TextureTransform {
            offset: [1.0, 2.0], rotation: 0.0, scale: [2.0, 4.0],
        }).unwrap();
        assert_eq!(inv.offset, [-0.5, -0.5]);
        assert_eq!(inv.scale, [0.5, 0.25]);
    }
    #[test]
    fn tables_and_batches() {
        assert_eq!(get_target("rotation_euler"), Some("rotation"));
        assert_eq!(get_component_type("BYTE_COLOR"), Some(ComponentType::UnsignedShort));
        assert_eq!(get_attribute_type(ComponentType::Float, DataType::Vec3), Some("FLOAT_VECTOR"));
        let mut q = [[1.0f32, 2.0, 3.0, 4.0]];
        convert_quats_batch(&mut q, true);
        assert_eq!(q[0], [2.0, 4.0, -3.0, 1.0]);
        assert_eq!(get_gltf_interpolation("BEZIER", "LINEAR"), "CUBICSPLINE");
        assert_eq!(get_gltf_interpolation("WEIRD", "STEP"), "STEP");
    }
}
