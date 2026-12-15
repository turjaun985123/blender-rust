//! Shader node type template list.
//! Rust conversion of upstream Cycles `svm/node_types_template.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/node_types_template.h";
pub const ORIGINAL_LINES: u32 = 116;
pub const STATUS: &str = "written";

/// (name, is_derivative_variant) in exact template order; derivative
/// variants directly follow their regular node type.
pub const SHADER_NODE_TYPES: &[(&str, bool)] = &[
    ("NODE_END", false),
    ("NODE_SHADER_JUMP", false),
    ("NODE_CLOSURE_BSDF", false),
    ("NODE_CLOSURE_EMISSION", false),
    ("NODE_CLOSURE_BACKGROUND", false),
    ("NODE_CLOSURE_SET_WEIGHT", false),
    ("NODE_CLOSURE_WEIGHT", false),
    ("NODE_EMISSION_WEIGHT", false),
    ("NODE_MIX_CLOSURE", false),
    ("NODE_JUMP_IF_ZERO", false),
    ("NODE_JUMP_IF_ONE", false),
    ("NODE_GEOMETRY", true),
    ("NODE_GEOMETRY_DERIVATIVE", true),
    ("NODE_CONVERT", true),
    ("NODE_CONVERT_DERIVATIVE", true),
    ("NODE_TEX_COORD", true),
    ("NODE_TEX_COORD_DERIVATIVE", true),
    ("NODE_VALUE_F", true),
    ("NODE_VALUE_F_DERIVATIVE", true),
    ("NODE_VALUE_V", true),
    ("NODE_VALUE_V_DERIVATIVE", true),
    ("NODE_ATTR", true),
    ("NODE_ATTR_DERIVATIVE", true),
    ("NODE_SET_DISPLACEMENT", false),
    ("NODE_DISPLACEMENT", false),
    ("NODE_VECTOR_DISPLACEMENT", false),
    ("NODE_TEX_IMAGE", true),
    ("NODE_TEX_IMAGE_DERIVATIVE", true),
    ("NODE_TEX_IMAGE_BOX", true),
    ("NODE_TEX_IMAGE_BOX_DERIVATIVE", true),
    ("NODE_TEX_NOISE", false),
    ("NODE_SET_BUMP", false),
    ("NODE_CLOSURE_SET_NORMAL", false),
    ("NODE_ENTER_BUMP_EVAL", false),
    ("NODE_LEAVE_BUMP_EVAL", false),
    ("NODE_HSV", false),
    ("NODE_CLOSURE_HOLDOUT", false),
    ("NODE_FRESNEL", false),
    ("NODE_LAYER_WEIGHT", false),
    ("NODE_CLOSURE_VOLUME", false),
    ("NODE_VOLUME_COEFFICIENTS", false),
    ("NODE_PRINCIPLED_VOLUME", false),
    ("NODE_MATH", false),
    ("NODE_BOOLEAN_MATH", false),
    ("NODE_INTEGER_MATH", false),
    ("NODE_VECTOR_MATH", true),
    ("NODE_VECTOR_MATH_DERIVATIVE", true),
    ("NODE_RGB_RAMP", false),
    ("NODE_GAMMA", false),
    ("NODE_BRIGHTCONTRAST", false),
    ("NODE_LIGHT_PATH", false),
    ("NODE_OBJECT_INFO", false),
    ("NODE_PARTICLE_INFO", false),
    ("NODE_HAIR_INFO", false),
    ("NODE_POINT_INFO", false),
    ("NODE_TEXTURE_MAPPING", true),
    ("NODE_TEXTURE_MAPPING_DERIVATIVE", true),
    ("NODE_MAPPING", true),
    ("NODE_MAPPING_DERIVATIVE", true),
    ("NODE_MIN_MAX", false),
    ("NODE_CAMERA", false),
    ("NODE_TEX_ENVIRONMENT", true),
    ("NODE_TEX_ENVIRONMENT_DERIVATIVE", true),
    ("NODE_TEX_SKY", false),
    ("NODE_TEX_GRADIENT", false),
    ("NODE_TEX_VORONOI", false),
    ("NODE_TEX_GABOR", false),
    ("NODE_TEX_WAVE", false),
    ("NODE_TEX_MAGIC", false),
    ("NODE_TEX_CHECKER", false),
    ("NODE_TEX_BRICK", false),
    ("NODE_TEX_WHITE_NOISE", false),
    ("NODE_NORMAL", false),
    ("NODE_LIGHT_FALLOFF", false),
    ("NODE_IES", false),
    ("NODE_CURVES", false),
    ("NODE_TANGENT", true),
    ("NODE_TANGENT_DERIVATIVE", true),
    ("NODE_NORMAL_MAP", false),
    ("NODE_RADIAL_TILING", false),
    ("NODE_INVERT", false),
    ("NODE_MIX", false),
    ("NODE_SEPARATE_COLOR", false),
    ("NODE_COMBINE_COLOR", false),
    ("NODE_SEPARATE_VECTOR", true),
    ("NODE_SEPARATE_VECTOR_DERIVATIVE", true),
    ("NODE_COMBINE_VECTOR", true),
    ("NODE_COMBINE_VECTOR_DERIVATIVE", true),
    ("NODE_GET_VECTOR_COMPONENT", true),
    ("NODE_GET_VECTOR_COMPONENT_DERIVATIVE", true),
    ("NODE_VECTOR_ROTATE", false),
    ("NODE_VECTOR_TRANSFORM", false),
    ("NODE_WIREFRAME", false),
    ("NODE_WAVELENGTH", false),
    ("NODE_BLACKBODY", false),
    ("NODE_MAP_RANGE", false),
    ("NODE_VECTOR_MAP_RANGE", false),
    ("NODE_CLAMP", false),
    ("NODE_BEVEL", false),
    ("NODE_AMBIENT_OCCLUSION", false),
    ("NODE_RAYCAST", false),
    ("NODE_AOV_START", false),
    ("NODE_AOV_COLOR", false),
    ("NODE_AOV_VALUE", false),
    ("NODE_FLOAT_CURVE", false),
    ("NODE_MIX_COLOR", false),
    ("NODE_MIX_FLOAT", false),
    ("NODE_MIX_VECTOR", false),
    ("NODE_MIX_VECTOR_NON_UNIFORM", false),
    ("NODE_SCENE_TIME", false),
    ("NODE_NONE", false),
    ("NODE_PAD1", false),
];
pub const NODE_NUM: usize = 112;

pub fn node_type_name(value: usize) -> Option<&'static str> {
    SHADER_NODE_TYPES.get(value).map(|e| e.0)
}
pub fn node_type_value(name: &str) -> Option<usize> {
    SHADER_NODE_TYPES.iter().position(|e| e.0 == name)
}
pub fn is_derivative(value: usize) -> bool {
    SHADER_NODE_TYPES.get(value).map(|e| e.1).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { assert_eq!(node_type_name(0),Some("NODE_END")); assert_eq!(node_type_value("NODE_END"),Some(0)); }
}
