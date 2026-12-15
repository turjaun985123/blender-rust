//! Private bridge from shader-source metadata builtins to descriptor builtin bits.
//!
//! Backend logic over stand-in handles. Native GPU work is recorded as
//! action values for a future backend to replay; nothing here talks to a
//! device. Shader text, where present, is an own-word descriptor string
//! paired with binding descriptors and a CPU mirror of the logic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_shader_metadata_private.hh";
pub const ORIGINAL_LINES: u32 = 21;
pub const STATUS: &str = "written";


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuiltinBits(pub u64);
impl BuiltinBits {
    pub const MODEL_MATRIX: u64 = 1 << 0;
    pub const VIEW_MATRIX: u64 = 1 << 1;
    pub const PROJECTION_MATRIX: u64 = 1 << 2;
    pub const MODEL_VIEW_MATRIX: u64 = 1 << 3;
    pub const MODEL_VIEW_PROJECTION_MATRIX: u64 = 1 << 4;
    pub const NORMAL_MATRIX: u64 = 1 << 5;
    pub const CLIP_PLANES: u64 = 1 << 6;
    pub const POINT_SIZE: u64 = 1 << 7;
    pub const SRGB_TRANSFORM: u64 = 1 << 8;
    pub const PRINT: u64 = 1 << 9;
    pub fn contains(&self, bit: u64) -> bool { self.0 & bit != 0 }
    pub fn union(self, other: BuiltinBits) -> BuiltinBits { BuiltinBits(self.0 | other.0) }
}
/// Builtin kinds as recorded by the shader-source metadata tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetadataBuiltin {
    ModelMatrix, ViewMatrix, ProjectionMatrix, ModelViewMatrix,
    ModelViewProjectionMatrix, NormalMatrix, ClipPlanes, PointSize,
    SrgbTransform, Print, Unknown,
}
impl MetadataBuiltin {
    pub fn from_name(name: &str) -> MetadataBuiltin {
        match name {
            "ModelMatrix" => Self::ModelMatrix,
            "ViewMatrix" => Self::ViewMatrix,
            "ProjectionMatrix" => Self::ProjectionMatrix,
            "ModelViewMatrix" => Self::ModelViewMatrix,
            "ModelViewProjectionMatrix" => Self::ModelViewProjectionMatrix,
            "NormalMatrix" => Self::NormalMatrix,
            "clipPlanes" => Self::ClipPlanes,
            "pointSize" => Self::PointSize,
            "srgbTransform" => Self::SrgbTransform,
            "gpu_print" => Self::Print,
            _ => Self::Unknown,
        }
    }
}
pub fn convert_builtin_bit(builtin: MetadataBuiltin) -> BuiltinBits {
    BuiltinBits(match builtin {
        MetadataBuiltin::ModelMatrix => BuiltinBits::MODEL_MATRIX,
        MetadataBuiltin::ViewMatrix => BuiltinBits::VIEW_MATRIX,
        MetadataBuiltin::ProjectionMatrix => BuiltinBits::PROJECTION_MATRIX,
        MetadataBuiltin::ModelViewMatrix => BuiltinBits::MODEL_VIEW_MATRIX,
        MetadataBuiltin::ModelViewProjectionMatrix =>
            BuiltinBits::MODEL_VIEW_PROJECTION_MATRIX,
        MetadataBuiltin::NormalMatrix => BuiltinBits::NORMAL_MATRIX,
        MetadataBuiltin::ClipPlanes => BuiltinBits::CLIP_PLANES,
        MetadataBuiltin::PointSize => BuiltinBits::POINT_SIZE,
        MetadataBuiltin::SrgbTransform => BuiltinBits::SRGB_TRANSFORM,
        MetadataBuiltin::Print => BuiltinBits::PRINT,
        MetadataBuiltin::Unknown => 0,
    })
}
pub fn convert_builtin_names(names: &[&str]) -> BuiltinBits {
    names.iter().fold(BuiltinBits(0), |acc, n| {
        acc.union(convert_builtin_bit(MetadataBuiltin::from_name(n)))
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn conversion() {
        let bits = convert_builtin_names(&["ModelMatrix", "pointSize", "mystery"]);
        assert!(bits.contains(BuiltinBits::MODEL_MATRIX));
        assert!(bits.contains(BuiltinBits::POINT_SIZE));
        assert_eq!(convert_builtin_bit(MetadataBuiltin::Unknown), BuiltinBits(0));
    }
}

