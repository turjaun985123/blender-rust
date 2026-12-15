//! Rust port of the draw pipeline state bits and their translation to
//! GPU-module enums.
//!
//! Several fields are multi-bit selectors (depth test, blend mode,
//! stencil operation/test, stencil write kind) packed into one word;
//! the `to_*` functions decode exactly one field each, falling back to
//! the "none" value for unrecognized combinations, as upstream does.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_state.hh";
pub const ORIGINAL_LINES: u32 = 225;
pub const STATUS: &str = "written";

pub type DrwState = u32;

pub const DRW_STATE_NO_DRAW: DrwState = 0;
pub const DRW_STATE_WRITE_DEPTH: DrwState = 1 << 0;
pub const DRW_STATE_WRITE_COLOR: DrwState = 1 << 1;
pub const DRW_STATE_WRITE_STENCIL: DrwState = 1 << 2;
pub const DRW_STATE_WRITE_STENCIL_SHADOW_PASS: DrwState = 2 << 2;
pub const DRW_STATE_WRITE_STENCIL_SHADOW_FAIL: DrwState = 3 << 2;

pub const DRW_STATE_DEPTH_ALWAYS: DrwState = 1 << 4;
pub const DRW_STATE_DEPTH_LESS: DrwState = 2 << 4;
pub const DRW_STATE_DEPTH_LESS_EQUAL: DrwState = 3 << 4;
pub const DRW_STATE_DEPTH_EQUAL: DrwState = 4 << 4;
pub const DRW_STATE_DEPTH_GREATER: DrwState = 5 << 4;
pub const DRW_STATE_DEPTH_GREATER_EQUAL: DrwState = 6 << 4;

pub const DRW_STATE_CULL_BACK: DrwState = 1 << 7;
pub const DRW_STATE_CULL_FRONT: DrwState = 1 << 8;

pub const DRW_STATE_STENCIL_ALWAYS: DrwState = 1 << 9;
pub const DRW_STATE_STENCIL_EQUAL: DrwState = 2 << 9;
pub const DRW_STATE_STENCIL_NEQUAL: DrwState = 3 << 9;

pub const DRW_STATE_BLEND_ADD: DrwState = 1 << 11;
pub const DRW_STATE_BLEND_ADD_FULL: DrwState = 2 << 11;
pub const DRW_STATE_BLEND_ALPHA: DrwState = 3 << 11;
pub const DRW_STATE_BLEND_ALPHA_PREMUL: DrwState = 4 << 11;
pub const DRW_STATE_BLEND_BACKGROUND: DrwState = 5 << 11;
pub const DRW_STATE_BLEND_OIT: DrwState = 6 << 11;
pub const DRW_STATE_BLEND_MUL: DrwState = 7 << 11;
pub const DRW_STATE_BLEND_SUB: DrwState = 8 << 11;
pub const DRW_STATE_BLEND_CUSTOM: DrwState = 9 << 11;
pub const DRW_STATE_LOGIC_INVERT: DrwState = 10 << 11;
pub const DRW_STATE_BLEND_ALPHA_UNDER_PREMUL: DrwState = 11 << 11;
pub const DRW_STATE_BLEND_TRANSPARENCY: DrwState = 12 << 11;

pub const DRW_STATE_CLIP_CONTROL_UNIT_RANGE: DrwState = 1 << 28;
pub const DRW_STATE_CLIP_PLANES: DrwState = 1 << 29;
pub const DRW_STATE_FIRST_VERTEX_CONVENTION: DrwState = 1 << 30;
pub const DRW_STATE_PROGRAM_POINT_SIZE: DrwState = 1 << 31;

pub const DRW_STATE_DEFAULT: DrwState =
    DRW_STATE_WRITE_DEPTH | DRW_STATE_WRITE_COLOR | DRW_STATE_DEPTH_LESS_EQUAL;

/// Mask covering every blend-mode selector value. Note this is the OR
/// of the selector values, which is wider than any single value.
pub const DRW_STATE_BLEND_ENABLED: DrwState = DRW_STATE_BLEND_ADD
    | DRW_STATE_BLEND_ADD_FULL
    | DRW_STATE_BLEND_ALPHA
    | DRW_STATE_BLEND_ALPHA_PREMUL
    | DRW_STATE_BLEND_BACKGROUND
    | DRW_STATE_BLEND_OIT
    | DRW_STATE_BLEND_MUL
    | DRW_STATE_BLEND_SUB
    | DRW_STATE_BLEND_CUSTOM
    | DRW_STATE_LOGIC_INVERT
    | DRW_STATE_BLEND_ALPHA_UNDER_PREMUL
    | DRW_STATE_BLEND_TRANSPARENCY;

pub const DRW_STATE_RASTERIZER_ENABLED: DrwState = DRW_STATE_WRITE_DEPTH
    | DRW_STATE_WRITE_COLOR
    | DRW_STATE_WRITE_STENCIL
    | DRW_STATE_WRITE_STENCIL_SHADOW_PASS
    | DRW_STATE_WRITE_STENCIL_SHADOW_FAIL;

pub const DRW_STATE_DEPTH_TEST_ENABLED: DrwState = DRW_STATE_DEPTH_ALWAYS
    | DRW_STATE_DEPTH_LESS
    | DRW_STATE_DEPTH_LESS_EQUAL
    | DRW_STATE_DEPTH_EQUAL
    | DRW_STATE_DEPTH_GREATER
    | DRW_STATE_DEPTH_GREATER_EQUAL;

pub const DRW_STATE_STENCIL_TEST_ENABLED: DrwState =
    DRW_STATE_STENCIL_ALWAYS | DRW_STATE_STENCIL_EQUAL | DRW_STATE_STENCIL_NEQUAL;

pub const DRW_STATE_WRITE_STENCIL_ENABLED: DrwState = DRW_STATE_WRITE_STENCIL
    | DRW_STATE_WRITE_STENCIL_SHADOW_PASS
    | DRW_STATE_WRITE_STENCIL_SHADOW_FAIL;

// GPU-module stand-ins, named after the upstream enumerators.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuWriteMask(pub u32);
pub const GPU_WRITE_NONE: GpuWriteMask = GpuWriteMask(0);
pub const GPU_WRITE_DEPTH: GpuWriteMask = GpuWriteMask(1 << 0);
pub const GPU_WRITE_COLOR: GpuWriteMask = GpuWriteMask(1 << 1);
pub const GPU_WRITE_STENCIL: GpuWriteMask = GpuWriteMask(1 << 2);

impl std::ops::BitOr for GpuWriteMask {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}
impl std::ops::BitOrAssign for GpuWriteMask {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GpuFaceCullTest {
    #[default]
    None,
    Back,
    Front,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GpuDepthTest {
    #[default]
    None,
    Always,
    Less,
    LessEqual,
    Equal,
    Greater,
    GreaterEqual,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GpuStencilOp {
    #[default]
    None,
    Replace,
    CountDepthPass,
    CountDepthFail,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GpuStencilTest {
    #[default]
    None,
    Always,
    Equal,
    NotEqual,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GpuBlend {
    #[default]
    None,
    Additive,
    AdditivePremult,
    Alpha,
    AlphaPremult,
    Background,
    Oit,
    Multiply,
    Subtract,
    Custom,
    Invert,
    AlphaUnderPremul,
    Transparency,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GpuProvokingVertex {
    First,
    #[default]
    Last,
}

pub fn to_write_mask(state: DrwState) -> GpuWriteMask {
    let mut mask = GPU_WRITE_NONE;
    if state & DRW_STATE_WRITE_DEPTH != 0 {
        mask |= GPU_WRITE_DEPTH;
    }
    if state & DRW_STATE_WRITE_COLOR != 0 {
        mask |= GPU_WRITE_COLOR;
    }
    if state & DRW_STATE_WRITE_STENCIL_ENABLED != 0 {
        mask |= GPU_WRITE_STENCIL;
    }
    mask
}

pub fn to_face_cull_test(state: DrwState) -> GpuFaceCullTest {
    match state & (DRW_STATE_CULL_BACK | DRW_STATE_CULL_FRONT) {
        DRW_STATE_CULL_BACK => GpuFaceCullTest::Back,
        DRW_STATE_CULL_FRONT => GpuFaceCullTest::Front,
        _ => GpuFaceCullTest::None,
    }
}

pub fn to_depth_test(state: DrwState) -> GpuDepthTest {
    match state & DRW_STATE_DEPTH_TEST_ENABLED {
        DRW_STATE_DEPTH_LESS => GpuDepthTest::Less,
        DRW_STATE_DEPTH_LESS_EQUAL => GpuDepthTest::LessEqual,
        DRW_STATE_DEPTH_EQUAL => GpuDepthTest::Equal,
        DRW_STATE_DEPTH_GREATER => GpuDepthTest::Greater,
        DRW_STATE_DEPTH_GREATER_EQUAL => GpuDepthTest::GreaterEqual,
        DRW_STATE_DEPTH_ALWAYS => GpuDepthTest::Always,
        _ => GpuDepthTest::None,
    }
}

pub fn to_stencil_op(state: DrwState) -> GpuStencilOp {
    match state & DRW_STATE_WRITE_STENCIL_ENABLED {
        DRW_STATE_WRITE_STENCIL => GpuStencilOp::Replace,
        DRW_STATE_WRITE_STENCIL_SHADOW_PASS => GpuStencilOp::CountDepthPass,
        DRW_STATE_WRITE_STENCIL_SHADOW_FAIL => GpuStencilOp::CountDepthFail,
        _ => GpuStencilOp::None,
    }
}

pub fn to_stencil_test(state: DrwState) -> GpuStencilTest {
    match state & DRW_STATE_STENCIL_TEST_ENABLED {
        DRW_STATE_STENCIL_ALWAYS => GpuStencilTest::Always,
        DRW_STATE_STENCIL_EQUAL => GpuStencilTest::Equal,
        DRW_STATE_STENCIL_NEQUAL => GpuStencilTest::NotEqual,
        _ => GpuStencilTest::None,
    }
}

pub fn to_blend(state: DrwState) -> GpuBlend {
    match state & DRW_STATE_BLEND_ENABLED {
        DRW_STATE_BLEND_ADD => GpuBlend::Additive,
        DRW_STATE_BLEND_ADD_FULL => GpuBlend::AdditivePremult,
        DRW_STATE_BLEND_ALPHA => GpuBlend::Alpha,
        DRW_STATE_BLEND_ALPHA_PREMUL => GpuBlend::AlphaPremult,
        DRW_STATE_BLEND_BACKGROUND => GpuBlend::Background,
        DRW_STATE_BLEND_OIT => GpuBlend::Oit,
        DRW_STATE_BLEND_MUL => GpuBlend::Multiply,
        DRW_STATE_BLEND_SUB => GpuBlend::Subtract,
        DRW_STATE_BLEND_CUSTOM => GpuBlend::Custom,
        DRW_STATE_LOGIC_INVERT => GpuBlend::Invert,
        DRW_STATE_BLEND_ALPHA_UNDER_PREMUL => GpuBlend::AlphaUnderPremul,
        DRW_STATE_BLEND_TRANSPARENCY => GpuBlend::Transparency,
        _ => GpuBlend::None,
    }
}

pub fn to_provoking_vertex(state: DrwState) -> GpuProvokingVertex {
    if state & DRW_STATE_FIRST_VERTEX_CONVENTION != 0 {
        GpuProvokingVertex::First
    } else {
        GpuProvokingVertex::Last
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bit_positions_match_header() {
        assert_eq!(DRW_STATE_WRITE_STENCIL_SHADOW_FAIL, 12);
        assert_eq!(DRW_STATE_DEPTH_GREATER_EQUAL, 6 << 4);
        assert_eq!(DRW_STATE_BLEND_TRANSPARENCY, 12 << 11);
        assert_eq!(DRW_STATE_PROGRAM_POINT_SIZE, 1 << 31);
        assert_eq!(DRW_STATE_DEFAULT, 1 | 2 | (3 << 4));
    }

    #[test]
    fn decoders_pick_their_field() {
        let state = DRW_STATE_DEFAULT | DRW_STATE_CULL_BACK | DRW_STATE_BLEND_ALPHA
            | DRW_STATE_WRITE_STENCIL | DRW_STATE_STENCIL_EQUAL
            | DRW_STATE_FIRST_VERTEX_CONVENTION;
        assert_eq!(to_depth_test(state), GpuDepthTest::LessEqual);
        assert_eq!(to_face_cull_test(state), GpuFaceCullTest::Back);
        assert_eq!(to_blend(state), GpuBlend::Alpha);
        assert_eq!(to_stencil_op(state), GpuStencilOp::Replace);
        assert_eq!(to_stencil_test(state), GpuStencilTest::Equal);
        assert_eq!(to_provoking_vertex(state), GpuProvokingVertex::First);
        assert_eq!(
            to_write_mask(state),
            GPU_WRITE_DEPTH | GPU_WRITE_COLOR | GPU_WRITE_STENCIL
        );
    }

    #[test]
    fn empty_state_decodes_to_none() {
        assert_eq!(to_depth_test(0), GpuDepthTest::None);
        assert_eq!(to_blend(0), GpuBlend::None);
        assert_eq!(to_face_cull_test(DRW_STATE_CULL_BACK | DRW_STATE_CULL_FRONT), GpuFaceCullTest::None);
        assert_eq!(to_provoking_vertex(0), GpuProvokingVertex::Last);
    }
}
