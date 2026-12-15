//! Rust counterpart of upstream Blender file
//! `intern/draco_bridge/intern/common.cpp`.
//!
//! The three stride helpers declared in `common.h`: how many
//! components a glTF data type has, how many bytes one component of
//! a glTF component type occupies, and the resulting per-vertex
//! attribute stride. Unknown inputs yield 0, exactly as in the
//! original — callers downstream treat a 0 stride as an error.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/draco_bridge/intern/common.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 59;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// glTF accessor component types, duplicated from `common.h`'s
/// counterpart so this file stands alone. Discriminants are the
/// glTF codes; 5124 (INT) is absent, as in the original.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum ComponentType {
    Byte = 5120,
    UnsignedByte = 5121,
    Short = 5122,
    UnsignedShort = 5123,
    UnsignedInt = 5125,
    Float = 5126,
}

/// Counterpart of `getNumberOfComponents`: components per value for
/// a glTF accessor data type string. The comparison is exact and
/// case-sensitive, like the original's `strcmp` chain; anything
/// else (including lowercase spellings) returns 0.
pub fn get_number_of_components(data_type: &str) -> usize {
    match data_type {
        "SCALAR" => 1,
        "VEC2" => 2,
        "VEC3" => 3,
        "VEC4" => 4,
        "MAT2" => 4,
        "MAT3" => 9,
        "MAT4" => 16,
        _ => 0,
    }
}

/// Counterpart of `getComponentByteLength`: bytes per component for
/// a glTF component-type code; 0 for codes the bridge does not
/// handle.
pub fn get_component_byte_length(component_type: usize) -> usize {
    match component_type {
        code if code == ComponentType::Byte as usize
            || code == ComponentType::UnsignedByte as usize =>
        {
            1
        }
        code if code == ComponentType::Short as usize
            || code == ComponentType::UnsignedShort as usize =>
        {
            2
        }
        code if code == ComponentType::UnsignedInt as usize
            || code == ComponentType::Float as usize =>
        {
            4
        }
        _ => 0,
    }
}

/// Counterpart of `getAttributeStride`: bytes per attribute value,
/// component byte length times number of components. Either factor
/// being unknown makes the stride 0.
pub fn get_attribute_stride(component_type: usize, data_type: &str) -> usize {
    get_component_byte_length(component_type) * get_number_of_components(data_type)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_of_components() {
        assert_eq!(get_number_of_components("SCALAR"), 1);
        assert_eq!(get_number_of_components("VEC2"), 2);
        assert_eq!(get_number_of_components("VEC3"), 3);
        assert_eq!(get_number_of_components("VEC4"), 4);
        assert_eq!(get_number_of_components("MAT2"), 4);
        assert_eq!(get_number_of_components("MAT3"), 9);
        assert_eq!(get_number_of_components("MAT4"), 16);
        assert_eq!(get_number_of_components("vec3"), 0);
        assert_eq!(get_number_of_components(""), 0);
        assert_eq!(get_number_of_components("VEC5"), 0);
    }

    #[test]
    fn component_byte_lengths() {
        assert_eq!(get_component_byte_length(5120), 1);
        assert_eq!(get_component_byte_length(5121), 1);
        assert_eq!(get_component_byte_length(5122), 2);
        assert_eq!(get_component_byte_length(5123), 2);
        assert_eq!(get_component_byte_length(5125), 4);
        assert_eq!(get_component_byte_length(5126), 4);
        assert_eq!(get_component_byte_length(5124), 0);
        assert_eq!(get_component_byte_length(0), 0);
    }

    #[test]
    fn attribute_strides() {
        // POSITION: VEC3 of float.
        assert_eq!(get_attribute_stride(5126, "VEC3"), 12);
        // TEXCOORD: VEC2 of float.
        assert_eq!(get_attribute_stride(5126, "VEC2"), 8);
        // COLOR: VEC4 of unsigned byte.
        assert_eq!(get_attribute_stride(5121, "VEC4"), 4);
        // JOINTS: VEC4 of unsigned short.
        assert_eq!(get_attribute_stride(5123, "VEC4"), 8);
        // Unknown factor zeroes the stride.
        assert_eq!(get_attribute_stride(5124, "VEC3"), 0);
        assert_eq!(get_attribute_stride(5126, "QUAT"), 0);
    }
}
