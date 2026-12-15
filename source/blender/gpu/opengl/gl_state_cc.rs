// Rust mirror of `source/blender/gpu/opengl/gl_state.cc`.
// Diff-based state application, blend/depth/stencil tables, texture and
// image bind stacks with multi-bind, barriers and fences. GL calls
// recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_state.cc";
pub const ORIGINAL_LINES: u32 = 655;
pub const STATUS: &str =
    "written-partial: real GL state/driver calls replaced by recorded actions over stand-in state and textures";

pub type GlEnum = u32;
pub type GlUint = u32;
pub type GlSync = u64;
// Capabilities / fixed state.
pub const GL_PROGRAM_POINT_SIZE: GlEnum = 0x8642;
pub const GL_TEXTURE_CUBE_MAP_SEAMLESS: GlEnum = 0x884F;
pub const GL_MULTISAMPLE: GlEnum = 0x809D;
pub const GL_DITHER: GlEnum = 0x0BD0;
pub const GL_PRIMITIVE_RESTART_FIXED_INDEX: GlEnum = 0x8D69;
pub const GL_UNPACK_ALIGNMENT: GlEnum = 0x0CF5;
pub const GL_PACK_ALIGNMENT: GlEnum = 0x0D05;
pub const GL_UNPACK_ROW_LENGTH: GlEnum = 0x0CF2;
pub const GL_POLYGON_SMOOTH: GlEnum = 0x0B41;
pub const GL_LINE_SMOOTH: GlEnum = 0x0B20;
pub const GL_DEPTH_TEST: GlEnum = 0x0B71;
pub const GL_STENCIL_TEST: GlEnum = 0x0B90;
pub const GL_CULL_FACE: GlEnum = 0x0B44;
pub const GL_BLEND: GlEnum = 0x0BE2;
pub const GL_CLIP_DISTANCE0: GlEnum = 0x3000;
pub const GL_TEXTURE0: GlEnum = 0x84C0;
pub const GL_TEXTURE_2D: GlEnum = 0x0DE1;
// Compare functions.
pub const GL_NEVER: GlEnum = 0x0200;
pub const GL_LESS: GlEnum = 0x0201;
pub const GL_EQUAL: GlEnum = 0x0202;
pub const GL_LEQUAL: GlEnum = 0x0203;
pub const GL_GREATER: GlEnum = 0x0204;
pub const GL_NOTEQUAL: GlEnum = 0x0205;
pub const GL_GEQUAL: GlEnum = 0x0206;
pub const GL_ALWAYS: GlEnum = 0x0207;
// Stencil ops / faces.
pub const GL_KEEP: GlEnum = 0x1E00;
pub const GL_REPLACE: GlEnum = 0x1E01;
pub const GL_INCR_WRAP: GlEnum = 0x8507;
pub const GL_DECR_WRAP: GlEnum = 0x8508;
pub const GL_FRONT: GlEnum = 0x0404;
pub const GL_BACK: GlEnum = 0x0405;
pub const GL_CW: GlEnum = 0x0900;
pub const GL_CCW: GlEnum = 0x0901;
pub const GL_FIRST_VERTEX_CONVENTION: GlEnum = 0x8E4D;
pub const GL_LAST_VERTEX_CONVENTION: GlEnum = 0x8E4E;
pub const GL_LOWER_LEFT: GlEnum = 0x8CA1;
pub const GL_ZERO_TO_ONE: GlEnum = 0x935F;
pub const GL_NEGATIVE_ONE_TO_ONE: GlEnum = 0x935E;
// Blend factors / equations.
pub const GL_ZERO: GlEnum = 0;
pub const GL_ONE: GlEnum = 1;
pub const GL_SRC_COLOR: GlEnum = 0x0300;
pub const GL_ONE_MINUS_SRC_COLOR: GlEnum = 0x0301;
pub const GL_SRC_ALPHA: GlEnum = 0x0302;
pub const GL_ONE_MINUS_SRC_ALPHA: GlEnum = 0x0303;
pub const GL_DST_ALPHA: GlEnum = 0x0304;
pub const GL_ONE_MINUS_DST_ALPHA: GlEnum = 0x0305;
pub const GL_DST_COLOR: GlEnum = 0x0306;
pub const GL_ONE_MINUS_DST_COLOR: GlEnum = 0x0307;
pub const GL_SRC1_COLOR: GlEnum = 0x88F9;
pub const GL_SRC1_ALPHA: GlEnum = 0x8589;
pub const GL_FUNC_ADD: GlEnum = 0x8006;
pub const GL_MIN: GlEnum = 0x8007;
pub const GL_MAX: GlEnum = 0x8008;
pub const GL_FUNC_REVERSE_SUBTRACT: GlEnum = 0x800B;
pub const GL_READ_WRITE: GlEnum = 0x88BA;
pub const GL_SYNC_GPU_COMMANDS_COMPLETE: u32 = 0x9117;
pub const GL_TIMEOUT_IGNORED: u64 = u64::MAX;

/// GPU enums (GPU_state.hh order/values).
pub mod gpu {
    pub const WRITE_RED: u32 = 1 << 0;
    pub const WRITE_GREEN: u32 = 1 << 1;
    pub const WRITE_BLUE: u32 = 1 << 2;
    pub const WRITE_ALPHA: u32 = 1 << 3;
    pub const WRITE_DEPTH: u32 = 1 << 4;
    pub const BLEND_NONE: u32 = 0;
    pub const BLEND_ALPHA: u32 = 1;
    pub const BLEND_ALPHA_PREMULT: u32 = 2;
    pub const BLEND_ADDITIVE: u32 = 3;
    pub const BLEND_ADDITIVE_PREMULT: u32 = 4;
    pub const BLEND_MULTIPLY: u32 = 5;
    pub const BLEND_SUBTRACT: u32 = 6;
    pub const BLEND_INVERT: u32 = 7;
    pub const BLEND_MIN: u32 = 8;
    pub const BLEND_MAX: u32 = 9;
    pub const BLEND_OIT: u32 = 10;
    pub const BLEND_BACKGROUND: u32 = 11;
    pub const BLEND_CUSTOM: u32 = 12;
    pub const BLEND_ALPHA_UNDER_PREMUL: u32 = 13;
    pub const BLEND_OVERLAY_MASK_FROM_ALPHA: u32 = 14;
    pub const BLEND_TRANSPARENCY: u32 = 15;
    pub const DEPTH_NONE: u32 = 0;
    pub const DEPTH_ALWAYS: u32 = 1;
    pub const DEPTH_LESS: u32 = 2;
    pub const DEPTH_LESS_EQUAL: u32 = 3;
    pub const DEPTH_EQUAL: u32 = 4;
    pub const DEPTH_GREATER: u32 = 5;
    pub const DEPTH_GREATER_EQUAL: u32 = 6;
    pub const STENCIL_NONE: u32 = 0;
    pub const STENCIL_ALWAYS: u32 = 1;
    pub const STENCIL_EQUAL: u32 = 2;
    pub const STENCIL_NEQUAL: u32 = 3;
    pub const STENCIL_OP_NONE: u32 = 0;
    pub const STENCIL_OP_REPLACE: u32 = 1;
    pub const STENCIL_OP_COUNT_DEPTH_PASS: u32 = 2;
    pub const STENCIL_OP_COUNT_DEPTH_FAIL: u32 = 3;
    pub const CULL_NONE: u32 = 0;
    pub const CULL_FRONT: u32 = 1;
    pub const CULL_BACK: u32 = 2;
    pub const VERTEX_LAST: u32 = 0;
    pub const VERTEX_FIRST: u32 = 1;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuState {
    pub blend: u32, pub write_mask: u32, pub depth_test: u32,
    pub stencil_test: u32, pub stencil_op: u32, pub clip_distances: u32,
    pub culling_test: u32, pub invert_facing: bool, pub provoking_vert: u32,
    pub clip_control: bool, pub polygon_smooth: bool, pub line_smooth: bool,
}
impl GpuState {
    /// Upstream `operator~` flips the packed union, but each field is a
    /// narrow bitfield (gpu_state_private.hh), so reads truncate to the
    /// field width. Masking here reproduces that: unmasked, the widened
    /// `u32` fields invert to `u32::MAX` -- notably `clip_distances`
    /// (3 bits upstream), which made the constructor's force-apply loop
    /// over ~4.3 billion clip-distance disables and hang.
    pub fn inverted(self) -> Self {
        Self { blend: !self.blend & 0xF, write_mask: !self.write_mask & 0x1FFF,
               depth_test: !self.depth_test & 0x7,
               stencil_test: !self.stencil_test & 0x7, stencil_op: !self.stencil_op & 0x7,
               clip_distances: !self.clip_distances & 0x7, culling_test: !self.culling_test & 0x3,
               invert_facing: !self.invert_facing, provoking_vert: !self.provoking_vert & 0x1,
               clip_control: !self.clip_control, polygon_smooth: !self.polygon_smooth,
               line_smooth: !self.line_smooth }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GpuStateMutable {
    pub line_width: f32, pub point_size: f32, pub stencil_compare_mask: u32,
    pub stencil_reference: u32, pub stencil_write_mask: u32,
}
impl GpuStateMutable {
    pub fn inverted(self) -> Self {
        Self { line_width: f32::from_bits(!self.line_width.to_bits()),
               point_size: f32::from_bits(!self.point_size.to_bits()),
               stencil_compare_mask: !self.stencil_compare_mask,
               stencil_reference: !self.stencil_reference,
               stencil_write_mask: !self.stencil_write_mask }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GlAction {
    Enable { cap: GlEnum },
    Disable { cap: GlEnum },
    PixelStoreI { pname: GlEnum, value: i32 },
    DepthMask { write: bool },
    ColorMask { rgba: [bool; 4] },
    DepthFunc { func: GlEnum },
    StencilOp { sfail: GlEnum, dpfail: GlEnum, dppass: GlEnum },
    StencilOpSeparate { face: GlEnum, sfail: GlEnum, dpfail: GlEnum, dppass: GlEnum },
    StencilMask { mask: u32 },
    StencilFunc { func: GlEnum, reference: u32, mask: u32 },
    FrontFace { mode: GlEnum },
    CullFace { mode: GlEnum },
    ProvokingVertex { mode: GlEnum },
    ClipControl { origin: GlEnum, depth: GlEnum },
    BlendEquation { mode: GlEnum },
    BlendFuncSeparate { src_rgb: GlEnum, dst_rgb: GlEnum, src_alpha: GlEnum, dst_alpha: GlEnum },
    LineWidth { width: f32 },
    ActiveTexture { unit: GlEnum },
    BindTexture { target: GlEnum, tex: GlUint },
    BindSampler { unit: u32, sampler: GlUint },
    BindTextures { first: u32, textures: Vec<GlUint> },
    BindSamplers { first: u32, samplers: Vec<GlUint> },
    BindImageTexture { unit: u32, tex: GlUint, level: i32, layered: bool,
                       layer: i32, access: GlEnum, format: GlEnum },
    BindImageTextures { first: u32, textures: Vec<GlUint> },
    MemoryBarrier { bits: u32 },
    ApplyFramebufferState,
    DeleteSync { fence: GlSync },
    FenceSync { fence: GlSync },
    WaitSync { fence: GlSync, flags: u32, timeout: u64 },
}

/// Blend factor table: `(src_rgb, dst_rgb, src_alpha, dst_alpha, equation)`.
pub fn blend_table(value: u32) -> (GlEnum, GlEnum, GlEnum, GlEnum, GlEnum) {
    use gpu::*;
    let (s, d, sa, da) = match value {
        BLEND_ALPHA_PREMULT => (GL_ONE, GL_ONE_MINUS_SRC_ALPHA, GL_ONE, GL_ONE_MINUS_SRC_ALPHA),
        BLEND_ADDITIVE => (GL_SRC_ALPHA, GL_ONE, GL_ZERO, GL_ONE),
        BLEND_MIN | BLEND_MAX | BLEND_SUBTRACT | BLEND_ADDITIVE_PREMULT =>
            (GL_ONE, GL_ONE, GL_ONE, GL_ONE),
        BLEND_MULTIPLY => (GL_DST_COLOR, GL_ZERO, GL_DST_ALPHA, GL_ZERO),
        BLEND_INVERT => (GL_ONE_MINUS_DST_COLOR, GL_ZERO, GL_ZERO, GL_ONE),
        BLEND_OIT => (GL_ONE, GL_ONE, GL_ZERO, GL_ONE_MINUS_SRC_ALPHA),
        BLEND_BACKGROUND => (GL_ONE_MINUS_DST_ALPHA, GL_SRC_ALPHA, GL_ZERO, GL_SRC_ALPHA),
        BLEND_ALPHA_UNDER_PREMUL =>
            (GL_ONE_MINUS_DST_ALPHA, GL_ONE, GL_ONE_MINUS_DST_ALPHA, GL_ONE),
        BLEND_CUSTOM => (GL_ONE, GL_SRC1_COLOR, GL_ONE, GL_SRC1_ALPHA),
        BLEND_OVERLAY_MASK_FROM_ALPHA =>
            (GL_ZERO, GL_ONE_MINUS_SRC_ALPHA, GL_ZERO, GL_ONE_MINUS_SRC_ALPHA),
        BLEND_TRANSPARENCY => (GL_ONE, GL_SRC_ALPHA, GL_ZERO, GL_SRC_ALPHA),
        // BLEND_ALPHA and default (incl. NONE: factors still set upstream).
        _ => (GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA, GL_ONE, GL_ONE_MINUS_SRC_ALPHA),
    };
    let equation = match value {
        BLEND_MIN => GL_MIN,
        BLEND_MAX => GL_MAX,
        BLEND_SUBTRACT => GL_FUNC_REVERSE_SUBTRACT,
        _ => GL_FUNC_ADD,
    };
    (s, d, sa, da, equation)
}

/// Texture stand-in for bind-stack operations.
#[derive(Clone, Copy, Debug, Default)]
pub struct TextureStandIn {
    pub tex_id: GlUint, pub target: GlEnum, pub internal_format: GlEnum,
    pub is_bound: bool, pub is_bound_image: bool,
}

/// `GLStateManager`.
#[derive(Clone, Debug)]
pub struct GlStateManager {
    pub state: GpuState,
    pub mutable_state: GpuStateMutable,
    current: GpuState,
    current_mutable: GpuStateMutable,
    pub line_width_range: [f32; 2],
    targets: [GlEnum; 64],
    textures: [GlUint; 64],
    samplers: [GlUint; 64],
    dirty_texture_binds: u64,
    images: [GlUint; 8],
    formats: [GlEnum; 8],
    pub image_formats: [u32; 8], // TextureWriteFormat stand-in; 0 = Invalid
    dirty_image_binds: u8,
    pub multi_bind_support: bool,
    pub multi_bind_image_support: bool,
    pub debug_gpu: bool,
    pub actions: Vec<GlAction>,
}
impl GlStateManager {
    /// Constructor: fixed enables, pixel-store alignment, line-width
    /// limits, then force-apply the default state from its inverse.
    pub fn new(state: GpuState, mutable_state: GpuStateMutable,
               line_width_range: [f32; 2]) -> Self {
        let mut targets = [0; 64];
        targets[0] = GL_TEXTURE_2D;
        let mut mgr = Self { state, mutable_state, current: state.inverted(),
            current_mutable: mutable_state.inverted(), line_width_range,
            targets, textures: [0; 64], samplers: [0; 64], dirty_texture_binds: 0,
            images: [0; 8], formats: [0; 8], image_formats: [0; 8],
            dirty_image_binds: 0, multi_bind_support: false,
            multi_bind_image_support: false, debug_gpu: false, actions: Vec::new() };
        for cap in [GL_PROGRAM_POINT_SIZE, GL_TEXTURE_CUBE_MAP_SEAMLESS,
                    GL_MULTISAMPLE, GL_PRIMITIVE_RESTART_FIXED_INDEX] {
            mgr.actions.push(GlAction::Enable { cap });
        }
        mgr.actions.push(GlAction::Disable { cap: GL_DITHER });
        mgr.actions.push(GlAction::PixelStoreI { pname: GL_UNPACK_ALIGNMENT, value: 1 });
        mgr.actions.push(GlAction::PixelStoreI { pname: GL_PACK_ALIGNMENT, value: 1 });
        mgr.actions.push(GlAction::PixelStoreI { pname: GL_UNPACK_ROW_LENGTH, value: 0 });
        mgr.set_state(state);
        mgr.set_mutable_state(mutable_state);
        mgr
    }
    pub fn apply_state(&mut self) {
        let (s, m) = (self.state, self.mutable_state);
        self.set_state(s);
        self.set_mutable_state(m);
        self.texture_bind_apply();
        self.image_bind_apply();
        self.actions.push(GlAction::ApplyFramebufferState); // gpu_py_offscreen
    }
    /// Force re-apply, preserving the clip-distance count bookkeeping.
    pub fn force_state(&mut self) {
        let clip = self.current.clip_distances;
        self.current = self.state.inverted();
        self.current.clip_distances = clip;
        self.current_mutable = self.mutable_state.inverted();
        let (s, m) = (self.state, self.mutable_state);
        self.set_state(s);
        self.set_mutable_state(m);
    }
    fn set_state(&mut self, state: GpuState) {
        let c = self.current;
        if state.blend != c.blend { self.set_blend(state.blend); }
        if state.write_mask != c.write_mask { Self::set_write_mask(state.write_mask, &mut self.actions); }
        if state.depth_test != c.depth_test { Self::set_depth_test(state.depth_test, &mut self.actions); }
        if state.stencil_test != c.stencil_test || state.stencil_op != c.stencil_op {
            Self::set_stencil_test(state.stencil_test, state.stencil_op, &mut self.actions);
            Self::set_stencil_mask(state.stencil_test, self.mutable_state, &mut self.actions);
        }
        if state.clip_distances != c.clip_distances {
            Self::set_clip_distances(state.clip_distances, c.clip_distances, &mut self.actions);
        }
        if state.culling_test != c.culling_test {
            Self::set_backface_culling(state.culling_test, &mut self.actions);
        }
        if state.invert_facing != c.invert_facing {
            self.actions.push(GlAction::FrontFace {
                mode: if state.invert_facing { GL_CW } else { GL_CCW } });
        }
        if state.provoking_vert != c.provoking_vert {
            self.actions.push(GlAction::ProvokingVertex { mode:
                if state.provoking_vert == gpu::VERTEX_FIRST {
                    GL_FIRST_VERTEX_CONVENTION
                } else { GL_LAST_VERTEX_CONVENTION } });
        }
        if state.clip_control != c.clip_control {
            self.actions.push(GlAction::ClipControl { origin: GL_LOWER_LEFT, depth:
                if state.clip_control { GL_ZERO_TO_ONE } else { GL_NEGATIVE_ONE_TO_ONE } });
        }
        if state.polygon_smooth != c.polygon_smooth {
            self.actions.push(if state.polygon_smooth {
                GlAction::Enable { cap: GL_POLYGON_SMOOTH }
            } else { GlAction::Disable { cap: GL_POLYGON_SMOOTH } });
        }
        if state.line_smooth != c.line_smooth {
            self.actions.push(if state.line_smooth {
                GlAction::Enable { cap: GL_LINE_SMOOTH }
            } else { GlAction::Disable { cap: GL_LINE_SMOOTH } });
        }
        self.current = state;
    }
    fn set_mutable_state(&mut self, state: GpuStateMutable) {
        if state.line_width.to_bits() != self.current_mutable.line_width.to_bits() {
            let w = state.line_width.clamp(self.line_width_range[0], self.line_width_range[1]);
            self.actions.push(GlAction::LineWidth { width: w });
        }
        if state.stencil_compare_mask != self.current_mutable.stencil_compare_mask
            || state.stencil_reference != self.current_mutable.stencil_reference
            || state.stencil_write_mask != self.current_mutable.stencil_write_mask {
            Self::set_stencil_mask(self.current.stencil_test, state, &mut self.actions);
        }
        self.current_mutable = state;
    }
    fn set_write_mask(value: u32, actions: &mut Vec<GlAction>) {
        actions.push(GlAction::DepthMask { write: value & gpu::WRITE_DEPTH != 0 });
        actions.push(GlAction::ColorMask { rgba: [
            value & gpu::WRITE_RED != 0, value & gpu::WRITE_GREEN != 0,
            value & gpu::WRITE_BLUE != 0, value & gpu::WRITE_ALPHA != 0] });
    }
    fn set_depth_test(value: u32, actions: &mut Vec<GlAction>) {
        let func = match value {
            gpu::DEPTH_LESS => GL_LESS,
            gpu::DEPTH_LESS_EQUAL => GL_LEQUAL,
            gpu::DEPTH_EQUAL => GL_EQUAL,
            gpu::DEPTH_GREATER => GL_GREATER,
            gpu::DEPTH_GREATER_EQUAL => GL_GEQUAL,
            _ => GL_ALWAYS,
        };
        if value != gpu::DEPTH_NONE {
            actions.push(GlAction::Enable { cap: GL_DEPTH_TEST });
            actions.push(GlAction::DepthFunc { func });
        } else {
            actions.push(GlAction::Disable { cap: GL_DEPTH_TEST });
        }
    }
    fn set_stencil_test(test: u32, operation: u32, actions: &mut Vec<GlAction>) {
        match operation {
            gpu::STENCIL_OP_REPLACE => actions.push(GlAction::StencilOp {
                sfail: GL_KEEP, dpfail: GL_KEEP, dppass: GL_REPLACE }),
            gpu::STENCIL_OP_COUNT_DEPTH_PASS => {
                actions.push(GlAction::StencilOpSeparate { face: GL_BACK,
                    sfail: GL_KEEP, dpfail: GL_KEEP, dppass: GL_INCR_WRAP });
                actions.push(GlAction::StencilOpSeparate { face: GL_FRONT,
                    sfail: GL_KEEP, dpfail: GL_KEEP, dppass: GL_DECR_WRAP });
            }
            gpu::STENCIL_OP_COUNT_DEPTH_FAIL => {
                actions.push(GlAction::StencilOpSeparate { face: GL_BACK,
                    sfail: GL_KEEP, dpfail: GL_DECR_WRAP, dppass: GL_KEEP });
                actions.push(GlAction::StencilOpSeparate { face: GL_FRONT,
                    sfail: GL_KEEP, dpfail: GL_INCR_WRAP, dppass: GL_KEEP });
            }
            _ => actions.push(GlAction::StencilOp {
                sfail: GL_KEEP, dpfail: GL_KEEP, dppass: GL_KEEP }),
        }
        actions.push(if test != gpu::STENCIL_NONE {
            GlAction::Enable { cap: GL_STENCIL_TEST }
        } else { GlAction::Disable { cap: GL_STENCIL_TEST } });
    }
    fn set_stencil_mask(test: u32, state: GpuStateMutable, actions: &mut Vec<GlAction>) {
        let func = match test {
            gpu::STENCIL_NEQUAL => GL_NOTEQUAL,
            gpu::STENCIL_EQUAL => GL_EQUAL,
            gpu::STENCIL_ALWAYS => GL_ALWAYS,
            _ => {
                actions.push(GlAction::StencilMask { mask: 0 });
                actions.push(GlAction::StencilFunc { func: GL_ALWAYS, reference: 0, mask: 0 });
                return;
            }
        };
        actions.push(GlAction::StencilMask { mask: state.stencil_write_mask });
        actions.push(GlAction::StencilFunc { func,
            reference: state.stencil_reference, mask: state.stencil_compare_mask });
    }
    fn set_clip_distances(new_len: u32, old_len: u32, actions: &mut Vec<GlAction>) {
        // 3-bit field upstream: assignment truncates, so counts are 0..=7.
        let (new_len, old_len) = (new_len & 0x7, old_len & 0x7);
        for i in 0..new_len { actions.push(GlAction::Enable { cap: GL_CLIP_DISTANCE0 + i }); }
        for i in new_len..old_len { actions.push(GlAction::Disable { cap: GL_CLIP_DISTANCE0 + i }); }
    }
    fn set_backface_culling(test: u32, actions: &mut Vec<GlAction>) {
        if test != gpu::CULL_NONE {
            actions.push(GlAction::Enable { cap: GL_CULL_FACE });
            actions.push(GlAction::CullFace {
                mode: if test == gpu::CULL_FRONT { GL_FRONT } else { GL_BACK } });
        } else {
            actions.push(GlAction::Disable { cap: GL_CULL_FACE });
        }
    }
    fn set_blend(&mut self, value: u32) {
        let (src_rgb, dst_rgb, src_alpha, dst_alpha, equation) = blend_table(value);
        self.actions.push(GlAction::BlendEquation { mode: equation });
        // Always set factors: avoids errors after CUSTOM with >1 target.
        self.actions.push(GlAction::BlendFuncSeparate { src_rgb, dst_rgb, src_alpha, dst_alpha });
        self.actions.push(if value != gpu::BLEND_NONE {
            GlAction::Enable { cap: GL_BLEND }
        } else { GlAction::Disable { cap: GL_BLEND } });
    }

    // Texture bind stack.
    pub fn texture_bind(&mut self, tex: &mut TextureStandIn, sampler: GlUint, unit: usize) {
        if self.textures[unit] == tex.tex_id && self.samplers[unit] == sampler {
            return; // redundant bind eliminated
        }
        self.targets[unit] = tex.target;
        self.textures[unit] = tex.tex_id;
        self.samplers[unit] = sampler;
        tex.is_bound = true;
        self.dirty_texture_binds |= 1u64 << unit;
    }
    /// Bind to slot 0 for editing; restored before drawing via dirty bit.
    pub fn texture_bind_temp(&mut self, tex: &TextureStandIn) {
        self.actions.push(GlAction::ActiveTexture { unit: GL_TEXTURE0 });
        self.actions.push(GlAction::BindTexture { target: tex.target, tex: tex.tex_id });
        self.dirty_texture_binds |= 1;
    }
    pub fn texture_unbind(&mut self, tex: &mut TextureStandIn) {
        if !tex.is_bound { return; }
        for i in 0..64 {
            if self.textures[i] == tex.tex_id {
                self.textures[i] = 0;
                self.samplers[i] = 0;
                self.dirty_texture_binds |= 1u64 << i;
            }
        }
        tex.is_bound = false;
    }
    pub fn texture_unbind_all(&mut self) {
        for i in 0..64 {
            if self.textures[i] != 0 {
                self.textures[i] = 0;
                self.samplers[i] = 0;
                self.dirty_texture_binds |= 1u64 << i;
            }
        }
        self.texture_bind_apply();
    }
    fn texture_bind_apply(&mut self) {
        if self.dirty_texture_binds == 0 { return; }
        let dirty = self.dirty_texture_binds;
        self.dirty_texture_binds = 0;
        let first = dirty.trailing_zeros();
        let last = 64 - dirty.leading_zeros();
        if self.multi_bind_support {
            self.actions.push(GlAction::BindTextures { first,
                textures: self.textures[first as usize..last as usize].to_vec() });
            self.actions.push(GlAction::BindSamplers { first,
                samplers: self.samplers[first as usize..last as usize].to_vec() });
        } else {
            for unit in first..last {
                if dirty >> unit & 1 != 0 {
                    self.actions.push(GlAction::ActiveTexture { unit: GL_TEXTURE0 + unit });
                    self.actions.push(GlAction::BindTexture {
                        target: self.targets[unit as usize],
                        tex: self.textures[unit as usize] });
                    self.actions.push(GlAction::BindSampler {
                        unit, sampler: self.samplers[unit as usize] });
                }
            }
        }
    }
    pub fn bound_texture_slots(&self) -> u64 {
        self.textures.iter().enumerate()
            .fold(0, |acc, (i, t)| if *t != 0 { acc | 1 << i } else { acc })
    }

    // Image bind stack (8 units).
    pub fn image_bind(&mut self, tex: &mut TextureStandIn, unit: usize, write_format: u32) {
        debug_assert!(unit < 8);
        self.images[unit] = tex.tex_id;
        self.formats[unit] = tex.internal_format;
        self.image_formats[unit] = write_format;
        tex.is_bound_image = true;
        self.dirty_image_binds |= 1 << unit;
    }
    pub fn image_unbind(&mut self, tex: &mut TextureStandIn) {
        if !tex.is_bound_image { return; }
        for i in 0..8 {
            if self.images[i] == tex.tex_id {
                self.images[i] = 0;
                self.image_formats[i] = 0;
                self.dirty_image_binds |= 1 << i;
            }
        }
        tex.is_bound_image = false;
    }
    pub fn image_unbind_all(&mut self) {
        for i in 0..8 {
            if self.images[i] != 0 {
                self.images[i] = 0;
                self.dirty_image_binds |= 1 << i;
            }
        }
        self.image_formats = [0; 8];
        self.image_bind_apply();
    }
    fn image_bind_apply(&mut self) {
        if self.dirty_image_binds == 0 { return; }
        let dirty = self.dirty_image_binds as u32;
        self.dirty_image_binds = 0;
        let first = dirty.trailing_zeros();
        let last = 32 - dirty.leading_zeros();
        if self.multi_bind_image_support {
            self.actions.push(GlAction::BindImageTextures { first,
                textures: self.images[first as usize..last as usize].to_vec() });
        } else {
            for unit in first..last {
                if dirty >> unit & 1 != 0 {
                    self.actions.push(GlAction::BindImageTexture { unit,
                        tex: self.images[unit as usize], level: 0, layered: true,
                        layer: 0, access: GL_READ_WRITE,
                        format: self.formats[unit as usize] });
                }
            }
        }
    }
    pub fn bound_image_slots(&self) -> u8 {
        self.images.iter().enumerate()
            .fold(0u8, |acc, (i, t)| if *t != 0 { acc | 1 << i } else { acc })
    }
    pub fn issue_barrier(&mut self, gl_bits: u32) {
        self.actions.push(GlAction::MemoryBarrier { bits: gl_bits });
    }
}

/// `GLFence`.
#[derive(Clone, Debug, Default)]
pub struct GlFence {
    gl_sync: GlSync,
    pub signalled: bool,
    next_fence: GlSync,
    pub actions: Vec<GlAction>,
}
impl GlFence {
    pub fn new() -> Self { Self { next_fence: 1, ..Self::default() } }
    pub fn destroy(&mut self) {
        if self.gl_sync != 0 {
            self.actions.push(GlAction::DeleteSync { fence: self.gl_sync });
            self.gl_sync = 0;
        }
    }
    pub fn signal(&mut self) {
        if self.gl_sync != 0 {
            self.actions.push(GlAction::DeleteSync { fence: self.gl_sync });
        }
        self.gl_sync = self.next_fence;
        self.next_fence += 1;
        self.actions.push(GlAction::FenceSync { fence: self.gl_sync });
        self.signalled = true;
    }
    pub fn wait(&mut self) {
        if self.gl_sync == 0 { return; }
        self.actions.push(GlAction::WaitSync {
            fence: self.gl_sync, flags: 0, timeout: GL_TIMEOUT_IGNORED });
        self.signalled = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diff_only_applies_changes() {
        let mut mgr = GlStateManager::new(GpuState::default(),
                                          GpuStateMutable::default(), [1.0, 8.0]);
        let n = mgr.actions.len();
        mgr.apply_state(); // nothing changed except framebuffer apply
        assert_eq!(mgr.actions.len(), n + 1);
        mgr.state.blend = gpu::BLEND_ADDITIVE;
        mgr.apply_state();
        assert!(mgr.actions.iter().any(|a| matches!(a,
            GlAction::BlendFuncSeparate { src_rgb: GL_SRC_ALPHA, dst_rgb: GL_ONE, .. })));
        mgr.mutable_state.line_width = 100.0;
        mgr.apply_state();
        assert!(mgr.actions.contains(&GlAction::LineWidth { width: 8.0 })); // clamped
    }
    #[test]
    fn blend_table_spot_checks() {
        assert_eq!(blend_table(gpu::BLEND_MIN).4, GL_MIN);
        assert_eq!(blend_table(gpu::BLEND_SUBTRACT).4, GL_FUNC_REVERSE_SUBTRACT);
        assert_eq!(blend_table(gpu::BLEND_CUSTOM).1, GL_SRC1_COLOR);
        assert_eq!(blend_table(gpu::BLEND_MULTIPLY).0, GL_DST_COLOR);
    }
    #[test]
    fn texture_stack_multi_bind_range() {
        let mut mgr = GlStateManager::new(GpuState::default(),
                                          GpuStateMutable::default(), [1.0, 1.0]);
        mgr.multi_bind_support = true;
        let mut a = TextureStandIn { tex_id: 10, target: GL_TEXTURE_2D, ..Default::default() };
        let mut b = TextureStandIn { tex_id: 11, target: GL_TEXTURE_2D, ..Default::default() };
        mgr.texture_bind(&mut a, 100, 2);
        mgr.texture_bind(&mut b, 101, 5);
        mgr.texture_bind(&mut a, 100, 2); // redundant
        assert_eq!(mgr.bound_texture_slots(), (1 << 2) | (1 << 5));
        mgr.apply_state();
        assert!(mgr.actions.iter().any(|x| matches!(x,
            GlAction::BindTextures { first: 2, textures } if textures.len() == 4)));
        mgr.texture_unbind(&mut a);
        assert_eq!(mgr.bound_texture_slots(), 1 << 5);
    }
    #[test]
    fn fence_lifecycle() {
        let mut f = GlFence::new();
        f.wait(); // no fence yet: no-op
        assert!(f.actions.is_empty());
        f.signal();
        f.signal(); // replaces
        f.wait();
        assert!(!f.signalled);
        f.destroy();
        assert_eq!(f.actions.iter()
            .filter(|a| matches!(a, GlAction::DeleteSync { .. })).count(), 2);
    }
}
