//! Rust port of the draw shader accessor declarations.
//!
//! Each accessor returns a lazily compiled shader identified by its
//! create-info name; here a shader is that name plus a stable id.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_shader.hh";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written";

/// Stand-in GPU shader handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Shader {
    pub info_name: &'static str,
}

impl Shader {
    pub const fn new(info_name: &'static str) -> Self {
        Self { info_name }
    }
}

/// Curves evaluation shader kinds, upstream `CurvesEvalShader` order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum CurvesEvalShader {
    #[default]
    Position = 0,
    Float = 1,
    Float2 = 2,
    Float3 = 3,
    Float4 = 4,
    LengthIntercept = 5,
}

/// Gaussian-splat evaluation shader kinds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GSplatEvalShader {
    #[default]
    Ellipses = 0,
    Radiance = 1,
    EllipsesRadiance = 2,
}

/// Vertex component types, upstream `GPUVertCompType` order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum GpuVertCompType {
    #[default]
    I8 = 0,
    U8 = 1,
    I16 = 2,
    U16 = 3,
    I32 = 4,
    U32 = 5,
    F32 = 6,
    I10 = 7,
}

pub const GPU_COMP_MAX: usize = 8;

/// Subdivision compute shader kinds, in upstream order. The custom-data
/// interpolation kind is served by a separate parameterized accessor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum SubdivShaderType {
    #[default]
    BufferLines = 0,
    BufferLinesLoose = 1,
    BufferEdgeFac = 2,
    BufferLnor = 3,
    BufferTris = 4,
    BufferTrisMultipleMaterials = 5,
    BufferNormalsAccumulate = 6,
    BufferPaintOverlayFlag = 7,
    PatchEvaluation = 8,
    PatchEvaluationFvar = 9,
    PatchEvaluationFaceDots = 10,
    PatchEvaluationFaceDotsWithNormals = 11,
    PatchEvaluationOrco = 12,
    CompCustomDataInterp = 13,
    BufferSculptData = 14,
    BufferUvStretchAngle = 15,
    BufferUvStretchArea = 16,
}

pub const SUBDIVISION_MAX_SHADERS: usize = 17;

impl SubdivShaderType {
    pub fn from_index(index: usize) -> Option<Self> {
        use SubdivShaderType::*;
        Some(match index {
            0 => BufferLines,
            1 => BufferLinesLoose,
            2 => BufferEdgeFac,
            3 => BufferLnor,
            4 => BufferTris,
            5 => BufferTrisMultipleMaterials,
            6 => BufferNormalsAccumulate,
            7 => BufferPaintOverlayFlag,
            8 => PatchEvaluation,
            9 => PatchEvaluationFvar,
            10 => PatchEvaluationFaceDots,
            11 => PatchEvaluationFaceDotsWithNormals,
            12 => PatchEvaluationOrco,
            13 => CompCustomDataInterp,
            14 => BufferSculptData,
            15 => BufferUvStretchAngle,
            16 => BufferUvStretchArea,
            _ => return None,
        })
    }
    pub fn index(self) -> usize {
        self as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_values_match_headers() {
        assert_eq!(CurvesEvalShader::LengthIntercept as i32, 5);
        assert_eq!(GSplatEvalShader::EllipsesRadiance as i32, 2);
        assert_eq!(GpuVertCompType::U16 as i32, 3);
        assert_eq!(GpuVertCompType::F32 as i32, 6);
        assert_eq!(SubdivShaderType::BufferUvStretchArea as i32, 16);
        assert_eq!(SUBDIVISION_MAX_SHADERS, 17);
    }

    #[test]
    fn subdiv_index_round_trips() {
        for i in 0..SUBDIVISION_MAX_SHADERS {
            assert_eq!(SubdivShaderType::from_index(i).unwrap().index(), i);
        }
        assert_eq!(SubdivShaderType::from_index(17), None);
    }
}
