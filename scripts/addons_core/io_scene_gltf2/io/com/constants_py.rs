//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! glTF component/data types, sampler constants and legacy defines.
//! Logic is modelled over plain Rust data; `bpy` scene/datablock
//! mutation is the named omission where `STATUS` says partial.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/io/com/constants.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 160;
/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum ComponentType {
    Byte = 5120, UnsignedByte = 5121, Short = 5122,
    UnsignedShort = 5123, UnsignedInt = 5125, Float = 5126,
}
impl ComponentType {
    pub fn from_value(v: i64) -> Option<Self> {
        Some(match v {
            5120 => Self::Byte, 5121 => Self::UnsignedByte,
            5122 => Self::Short, 5123 => Self::UnsignedShort,
            5125 => Self::UnsignedInt, 5126 => Self::Float,
            _ => return None,
        })
    }
    pub fn value(self) -> i64 { self as i64 }
    /// Python array/struct type code.
    pub fn to_type_code(self) -> char {
        match self {
            Self::Byte => 'b', Self::UnsignedByte => 'B',
            Self::Short => 'h', Self::UnsignedShort => 'H',
            Self::UnsignedInt => 'I', Self::Float => 'f',
        }
    }
    /// Numpy dtype name.
    pub fn to_numpy_dtype(self) -> &'static str {
        match self {
            Self::Byte => "int8", Self::UnsignedByte => "uint8",
            Self::Short => "int16", Self::UnsignedShort => "uint16",
            Self::UnsignedInt => "uint32", Self::Float => "float32",
        }
    }
    pub fn from_legacy_define(define: &str) -> Option<Self> {
        Some(match define {
            GLTF_COMPONENT_TYPE_BYTE => Self::Byte,
            GLTF_COMPONENT_TYPE_UNSIGNED_BYTE => Self::UnsignedByte,
            GLTF_COMPONENT_TYPE_SHORT => Self::Short,
            GLTF_COMPONENT_TYPE_UNSIGNED_SHORT => Self::UnsignedShort,
            GLTF_COMPONENT_TYPE_UNSIGNED_INT => Self::UnsignedInt,
            GLTF_COMPONENT_TYPE_FLOAT => Self::Float,
            _ => return None,
        })
    }
    pub fn get_size(self) -> usize {
        match self {
            Self::Byte | Self::UnsignedByte => 1,
            Self::Short | Self::UnsignedShort => 2,
            Self::UnsignedInt | Self::Float => 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataType { Scalar, Vec2, Vec3, Vec4, Mat2, Mat3, Mat4 }
impl DataType {
    pub fn identifier(self) -> &'static str {
        match self {
            Self::Scalar => "SCALAR", Self::Vec2 => "VEC2",
            Self::Vec3 => "VEC3", Self::Vec4 => "VEC4",
            Self::Mat2 => "MAT2", Self::Mat3 => "MAT3", Self::Mat4 => "MAT4",
        }
    }
    pub fn from_identifier(s: &str) -> Option<Self> {
        Some(match s {
            "SCALAR" => Self::Scalar, "VEC2" => Self::Vec2,
            "VEC3" => Self::Vec3, "VEC4" => Self::Vec4,
            "MAT2" => Self::Mat2, "MAT3" => Self::Mat3, "MAT4" => Self::Mat4,
            _ => return None,
        })
    }
    pub fn num_elements(self) -> usize {
        match self {
            Self::Scalar => 1, Self::Vec2 => 2, Self::Vec3 => 3,
            Self::Vec4 | Self::Mat2 => 4, Self::Mat3 => 9, Self::Mat4 => 16,
        }
    }
    pub fn vec_type_from_num(num_elems: usize) -> Result<Self, String> {
        match num_elems {
            1 => Ok(Self::Scalar), 2 => Ok(Self::Vec2),
            3 => Ok(Self::Vec3), 4 => Ok(Self::Vec4),
            n => Err(format!("No vector type with {n} elements")),
        }
    }
    pub fn mat_type_from_num(num_elems: usize) -> Result<Self, String> {
        match num_elems {
            4 => Ok(Self::Mat2), 9 => Ok(Self::Mat3), 16 => Ok(Self::Mat4),
            n => Err(format!("No matrix type with {n} elements")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum TextureFilter {
    Nearest = 9728, Linear = 9729, NearestMipmapNearest = 9984,
    LinearMipmapNearest = 9985, NearestMipmapLinear = 9986,
    LinearMipmapLinear = 9987,
}
impl TextureFilter {
    pub fn from_value(v: i64) -> Option<Self> {
        Some(match v {
            9728 => Self::Nearest, 9729 => Self::Linear,
            9984 => Self::NearestMipmapNearest,
            9985 => Self::LinearMipmapNearest,
            9986 => Self::NearestMipmapLinear,
            9987 => Self::LinearMipmapLinear,
            _ => return None,
        })
    }
    pub fn value(self) -> i64 { self as i64 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum TextureWrap { ClampToEdge = 33071, MirroredRepeat = 33648, Repeat = 10497 }
impl TextureWrap {
    pub fn from_value(v: i64) -> Option<Self> {
        Some(match v {
            33071 => Self::ClampToEdge, 33648 => Self::MirroredRepeat,
            10497 => Self::Repeat, _ => return None,
        })
    }
    pub fn value(self) -> i64 { self as i64 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum BufferViewTarget { ArrayBuffer = 34962, ElementArrayBuffer = 34963 }
impl BufferViewTarget {
    pub fn value(self) -> i64 { self as i64 }
    pub fn identifier(self) -> &'static str {
        match self {
            Self::ArrayBuffer => "ARRAY_BUFFER",
            Self::ElementArrayBuffer => "ELEMENT_ARRAY_BUFFER",
        }
    }
}

// Legacy defines.
pub const GLTF_VERSION: &str = "2.0";
pub const GLTF_COMPONENT_TYPE_BYTE: &str = "BYTE";
pub const GLTF_COMPONENT_TYPE_UNSIGNED_BYTE: &str = "UNSIGNED_BYTE";
pub const GLTF_COMPONENT_TYPE_SHORT: &str = "SHORT";
pub const GLTF_COMPONENT_TYPE_UNSIGNED_SHORT: &str = "UNSIGNED_SHORT";
pub const GLTF_COMPONENT_TYPE_UNSIGNED_INT: &str = "UNSIGNED_INT";
pub const GLTF_COMPONENT_TYPE_FLOAT: &str = "FLOAT";
pub const GLTF_DATA_TYPE_SCALAR: &str = "SCALAR";
pub const GLTF_DATA_TYPE_VEC2: &str = "VEC2";
pub const GLTF_DATA_TYPE_VEC3: &str = "VEC3";
pub const GLTF_DATA_TYPE_VEC4: &str = "VEC4";
pub const GLTF_DATA_TYPE_MAT2: &str = "MAT2";
pub const GLTF_DATA_TYPE_MAT3: &str = "MAT3";
pub const GLTF_DATA_TYPE_MAT4: &str = "MAT4";
pub const GLTF_IOR: f64 = 1.5;
pub const GLTF_IRIDESCENCE_IOR: f64 = 1.3;
pub const BLENDER_COAT_ROUGHNESS: f64 = 0.03;
/// Rounding digit used for normal/tangent rounding.
pub const ROUNDING_DIGIT: u32 = 4;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn component_types() {
        assert_eq!(ComponentType::Float.value(), 5126);
        assert_eq!(ComponentType::from_legacy_define("UNSIGNED_SHORT"),
                   Some(ComponentType::UnsignedShort));
        assert_eq!(ComponentType::Short.get_size(), 2);
        assert_eq!(ComponentType::UnsignedInt.to_type_code(), 'I');
    }
    #[test]
    fn data_types() {
        assert_eq!(DataType::Mat3.num_elements(), 9);
        assert_eq!(DataType::vec_type_from_num(3), Ok(DataType::Vec3));
        assert!(DataType::vec_type_from_num(5).is_err());
        assert!(DataType::mat_type_from_num(5).is_err());
    }
}
