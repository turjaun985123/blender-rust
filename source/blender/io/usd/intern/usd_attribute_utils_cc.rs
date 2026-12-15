//! Attribute type mapping between Blender and USD, and typed primvar copy dispatch in both directions including face-varying reversal and constant interpolation.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_attribute_utils.cc";
pub const ORIGINAL_LINES: u32 = 225;
pub const STATUS: &str = "written-partial: pxr SdfValueTypeName/primvar access modeled as type-name strings and records; mapping tables preserved";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttrType {
    Float, Int8, Int32, Float2, Float3, String, Bool,
    ColorFloat, ColorByte, Quaternion, Float4x4, Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttrDomain { Point, Edge, Face, Corner, Curve, Instance }

pub const DISPLAY_COLOR_TOKEN: &str = "displayColor";

pub fn convert_value_float2(v: [f32; 2]) -> [f32; 2] { v }
pub fn convert_value_float3(v: [f32; 3]) -> [f32; 3] { v }
pub fn convert_color_float_to_vec3(c: [f32; 4]) -> [f32; 3] { [c[0], c[1], c[2]] }
pub fn convert_color_float_to_vec4(c: [f32; 4]) -> [f32; 4] { c }
pub fn decode_byte_color(c: [u8; 4]) -> [f32; 4] {
    // sRGB byte color to scene-linear float color.
    let decode = |v: u8| {
        let s = v as f32 / 255.0;
        if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
    };
    [decode(c[0]), decode(c[1]), decode(c[2]), c[3] as f32 / 255.0]
}
pub fn convert_color_byte_to_vec3(c: [u8; 4]) -> [f32; 3] {
    let f = decode_byte_color(c);
    [f[0], f[1], f[2]]
}
pub fn convert_color_byte_to_vec4(c: [u8; 4]) -> [f32; 4] { decode_byte_color(c) }
/// Quaternion (w,x,y,z) is already the USD GfQuatf order.
pub fn convert_quaternion(q: [f32; 4]) -> [f32; 4] { q }
pub fn convert_vec3_to_color(v: [f32; 3]) -> [f32; 4] { [v[0], v[1], v[2], 1.0] }
pub fn convert_vec4_to_color(v: [f32; 4]) -> [f32; 4] { v }

/// Blender column-major float4x4 to USD row-major matrix4d (transpose).
pub fn convert_matrix_to_usd(m: &[[f32; 4]; 4]) -> [[f64; 4]; 4] {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[j][i] = m[i][j] as f64;
        }
    }
    out
}
pub fn convert_matrix_from_usd(m: &[[f64; 4]; 4]) -> [[f32; 4]; 4] {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[j][i] = m[i][j] as f32;
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq)]
pub enum AttributeValue {
    Floats(Vec<f32>),
    Ints(Vec<i32>),
    Bytes(Vec<u8>),
    Bools(Vec<bool>),
    Float2s(Vec<[f32; 2]>),
    Float3s(Vec<[f32; 3]>),
    Colors(Vec<[f32; 4]>),
    Quats(Vec<[f32; 4]>),
    Matrices(Vec<[[f64; 4]; 4]>),
    Strings(Vec<String>),
}

pub fn convert_blender_type_to_usd(
    blender_type: AttrType, use_color3f_type: bool,
) -> Option<&'static str> {
    Some(match blender_type {
        AttrType::Float => "float[]",
        AttrType::Int8 => "uchar[]",
        AttrType::Int32 => "int[]",
        AttrType::Float2 => "float2[]",
        AttrType::Float3 => "float3[]",
        AttrType::String => "string[]",
        AttrType::Bool => "bool[]",
        AttrType::ColorFloat | AttrType::ColorByte => {
            if use_color3f_type { "color3f[]" } else { "color4f[]" }
        }
        AttrType::Quaternion => "quatf[]",
        AttrType::Float4x4 => "matrix4d[]",
        AttrType::Other => return None,
    })
}

pub const USD_TO_BLENDER_TYPE_MAP: &[(&str, AttrType)] = &[
    ("float[]", AttrType::Float),
    ("double", AttrType::Float),
    ("uchar[]", AttrType::Int8),
    ("int[]", AttrType::Int32),
    ("float2[]", AttrType::Float2),
    ("texCoord2d[]", AttrType::Float2),
    ("texCoord2f[]", AttrType::Float2),
    ("texCoord2h[]", AttrType::Float2),
    ("texCoord3d[]", AttrType::Float2),
    ("texCoord3f[]", AttrType::Float2),
    ("texCoord3h[]", AttrType::Float2),
    ("float3[]", AttrType::Float3),
    ("point3f[]", AttrType::Float3),
    ("point3d[]", AttrType::Float3),
    ("point3h[]", AttrType::Float3),
    ("normal3f[]", AttrType::Float3),
    ("normal3d[]", AttrType::Float3),
    ("normal3h[]", AttrType::Float3),
    ("vector3f[]", AttrType::Float3),
    ("vector3h[]", AttrType::Float3),
    ("vector3d[]", AttrType::Float3),
    ("color3f[]", AttrType::ColorFloat),
    ("color3h[]", AttrType::ColorFloat),
    ("color3d[]", AttrType::ColorFloat),
    ("color4f[]", AttrType::ColorFloat),
    ("color4h[]", AttrType::ColorFloat),
    ("color4d[]", AttrType::ColorFloat),
    ("bool[]", AttrType::Bool),
    ("quatf[]", AttrType::Quaternion),
    ("quatd[]", AttrType::Quaternion),
    ("quath[]", AttrType::Quaternion),
    ("matrix4d[]", AttrType::Float4x4),
];

pub fn convert_usd_type_to_blender(usd_type: &str) -> Option<AttrType> {
    USD_TO_BLENDER_TYPE_MAP.iter()
        .find(|(name, _)| *name == usd_type)
        .map(|(_, attr_type)| *attr_type)
}

/// Which typed copy a Blender attribute type dispatches to on export.
pub fn blender_to_primvar_copy_kind(
    data_type: AttrType, primvar_type_name: &str,
) -> Option<&'static str> {
    Some(match data_type {
        AttrType::Float => "float->float",
        AttrType::Int8 => "int8->uchar",
        AttrType::Int32 => "int->int32",
        AttrType::Float2 => "float2->GfVec2f",
        AttrType::Float3 => "float3->GfVec3f",
        AttrType::Bool => "bool->bool",
        AttrType::ColorFloat => {
            if primvar_type_name == "color3f[]" { "Color4f->GfVec3f" }
            else { "Color4f->GfVec4f" }
        }
        AttrType::ColorByte => {
            if primvar_type_name == "color3f[]" { "Color4b->GfVec3f" }
            else { "Color4b->GfVec4f" }
        }
        AttrType::Quaternion => "Quaternion->GfQuatf",
        AttrType::Float4x4 => "float4x4->GfMatrix4d",
        _ => return None,
    })
}

pub fn primvar_to_blender_copy_kind(
    data_type: AttrType, primvar_type_name: &str,
) -> Option<&'static str> {
    Some(match data_type {
        AttrType::Float => "float->float",
        AttrType::Int8 => "uchar->int8",
        AttrType::Int32 => "int32->int",
        AttrType::Float2 => "GfVec2f->float2",
        AttrType::Float3 => "GfVec3f->float3",
        AttrType::ColorFloat => {
            if matches!(primvar_type_name,
                        "color3f[]" | "color3h[]" | "color3d[]") {
                "GfVec3f->Color4f"
            } else {
                "GfVec4f->Color4f"
            }
        }
        AttrType::Bool => "bool->bool",
        AttrType::Quaternion => "GfQuatf->Quaternion",
        AttrType::Float4x4 => "GfMatrix4d->float4x4",
        _ => return None,
    })
}

/// Reverse each face's corner order (USD/Blender winding conversion),
/// defaulting out-of-range indices.
pub fn reverse_face_varying<T: Clone + Default>(
    usd_data: &[T], faces: &[(usize, usize)],
) -> Vec<T> {
    let total: usize = faces.iter().map(|(_, len)| len).sum();
    let mut attribute = vec![T::default(); total];
    for &(start, len) in faces {
        for j in 0..len {
            let rev_index = start + (len - 1 - j);
            attribute[start + j] = usd_data.get(rev_index).cloned()
                .unwrap_or_default();
        }
    }
    attribute
}

/// Constant interpolation maps to a single-value attribute.
pub fn constant_value<T: Clone>(usd_data: &[T]) -> Option<T> {
    usd_data.first().cloned()
}

pub fn copy_blender_attribute_to_primvar(
    attribute: &AttributeValue,
    data_type: AttrType,
    primvar_type_name: &str,
) -> Option<AttributeValue> {
    blender_to_primvar_copy_kind(data_type, primvar_type_name)?;
    Some(match (data_type, attribute) {
        (AttrType::ColorFloat, AttributeValue::Colors(colors)) => {
            if primvar_type_name == "color3f[]" {
                AttributeValue::Float3s(colors.iter()
                    .map(|c| convert_color_float_to_vec3(*c)).collect())
            } else {
                attribute.clone()
            }
        }
        (AttrType::Float4x4, AttributeValue::Matrices(matrices)) => {
            // Values are already USD matrices in the stand-in record.
            AttributeValue::Matrices(matrices.clone())
        }
        _ => attribute.clone(),
    })
}

pub fn copy_primvar_to_blender_attribute(
    primvar_value: &AttributeValue,
    data_type: AttrType,
    primvar_type_name: &str,
    interpolation: &str,
    faces: &[(usize, usize)],
    domain_size: usize,
) -> Option<AttributeValue> {
    primvar_to_blender_copy_kind(data_type, primvar_type_name)?;
    if interpolation == "constant" {
        return Some(match primvar_value {
            AttributeValue::Floats(v) => AttributeValue::Floats(
                constant_value(v).into_iter().collect()),
            AttributeValue::Float3s(v) => AttributeValue::Colors(
                constant_value(v).map(convert_vec3_to_color)
                    .into_iter().collect()),
            other => other.clone(),
        });
    }
    if interpolation == "faceVarying" && !faces.is_empty() {
        return Some(match primvar_value {
            AttributeValue::Floats(v) =>
                AttributeValue::Floats(reverse_face_varying(v, faces)),
            AttributeValue::Float2s(v) =>
                AttributeValue::Float2s(reverse_face_varying(v, faces)),
            AttributeValue::Float3s(v) =>
                AttributeValue::Float3s(reverse_face_varying(v, faces)),
            AttributeValue::Colors(v) =>
                AttributeValue::Colors(reverse_face_varying(v, faces)),
            other => other.clone(),
        });
    }
    // Direct one-to-one mapping requires matching sizes.
    let len = match primvar_value {
        AttributeValue::Floats(v) => v.len(),
        AttributeValue::Ints(v) => v.len(),
        AttributeValue::Bytes(v) => v.len(),
        AttributeValue::Bools(v) => v.len(),
        AttributeValue::Float2s(v) => v.len(),
        AttributeValue::Float3s(v) => v.len(),
        AttributeValue::Colors(v) => v.len(),
        AttributeValue::Quats(v) => v.len(),
        AttributeValue::Matrices(v) => v.len(),
        AttributeValue::Strings(v) => v.len(),
    };
    if len != domain_size && domain_size != 0 {
        return None;
    }
    Some(primvar_value.clone())
}
