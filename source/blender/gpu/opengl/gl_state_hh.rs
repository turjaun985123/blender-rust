//! Rust mirror of `source/blender/gpu/opengl/gl_state.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_state.hh";
pub const ORIGINAL_LINES: u32 = 156;
pub const STATUS: &str = "written";

pub type GlEnum = u32;
pub type GlUint = u32;
pub type GlSync = u64;
pub const TEXTURE_UNITS: usize = 64;
pub const IMAGE_UNITS: usize = 8;
pub const GL_TEXTURE_2D: GlEnum = 0x0DE1;
pub const GL_SHADER_IMAGE_ACCESS_BARRIER_BIT: u32 = 0x0000_0020;
pub const GL_SHADER_STORAGE_BARRIER_BIT: u32 = 0x0000_2000;
pub const GL_TEXTURE_FETCH_BARRIER_BIT: u32 = 0x0000_0008;
pub const GL_TEXTURE_UPDATE_BARRIER_BIT: u32 = 0x0000_0100;
pub const GL_COMMAND_BARRIER_BIT: u32 = 0x0000_0040;
pub const GL_FRAMEBUFFER_BARRIER_BIT: u32 = 0x0000_0400;
pub const GL_VERTEX_ATTRIB_ARRAY_BARRIER_BIT: u32 = 0x0000_0001;
pub const GL_ELEMENT_ARRAY_BARRIER_BIT: u32 = 0x0000_0002;
pub const GL_UNIFORM_BARRIER_BIT: u32 = 0x0000_0004;
pub const GL_BUFFER_UPDATE_BARRIER_BIT: u32 = 0x0000_0200;

/// `GPUBarrier` bits (GPU_state.hh values).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuBarrier(pub u32);
impl GpuBarrier {
    pub const FRAMEBUFFER: Self = Self(1 << 0);
    pub const SHADER_IMAGE_ACCESS: Self = Self(1 << 1);
    pub const TEXTURE_FETCH: Self = Self(1 << 2);
    pub const TEXTURE_UPDATE: Self = Self(1 << 3);
    pub const COMMAND: Self = Self(1 << 10);
    pub const SHADER_STORAGE: Self = Self(1 << 11);
    pub const VERTEX_ATTRIB_ARRAY: Self = Self(1 << 12);
    pub const ELEMENT_ARRAY: Self = Self(1 << 13);
    pub const UNIFORM: Self = Self(1 << 14);
    pub const BUFFER_UPDATE: Self = Self(1 << 15);
    pub fn has(self, o: Self) -> bool { self.0 & o.0 != 0 }
}
impl std::ops::BitOr for GpuBarrier { type Output = Self;
    fn bitor(self, r: Self) -> Self { Self(self.0 | r.0) } }

/// Mirror of `to_gl(GPUBarrier)`.
pub fn barrier_to_gl(bits: GpuBarrier) -> u32 {
    let mut barrier = 0;
    if bits.has(GpuBarrier::SHADER_IMAGE_ACCESS) { barrier |= GL_SHADER_IMAGE_ACCESS_BARRIER_BIT; }
    if bits.has(GpuBarrier::SHADER_STORAGE) { barrier |= GL_SHADER_STORAGE_BARRIER_BIT; }
    if bits.has(GpuBarrier::TEXTURE_FETCH) { barrier |= GL_TEXTURE_FETCH_BARRIER_BIT; }
    if bits.has(GpuBarrier::TEXTURE_UPDATE) { barrier |= GL_TEXTURE_UPDATE_BARRIER_BIT; }
    if bits.has(GpuBarrier::COMMAND) { barrier |= GL_COMMAND_BARRIER_BIT; }
    if bits.has(GpuBarrier::FRAMEBUFFER) { barrier |= GL_FRAMEBUFFER_BARRIER_BIT; }
    if bits.has(GpuBarrier::VERTEX_ATTRIB_ARRAY) { barrier |= GL_VERTEX_ATTRIB_ARRAY_BARRIER_BIT; }
    if bits.has(GpuBarrier::ELEMENT_ARRAY) { barrier |= GL_ELEMENT_ARRAY_BARRIER_BIT; }
    if bits.has(GpuBarrier::UNIFORM) { barrier |= GL_UNIFORM_BARRIER_BIT; }
    if bits.has(GpuBarrier::BUFFER_UPDATE) { barrier |= GL_BUFFER_UPDATE_BARRIER_BIT; }
    barrier
}

/// Packed draw state (`GPUState` stand-in; field-wise xor = changed set).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuState {
    pub blend: u32, pub write_mask: u32, pub depth_test: u32,
    pub stencil_test: u32, pub stencil_op: u32, pub clip_distances: u32,
    pub culling_test: u32, pub invert_facing: bool, pub provoking_vert: u32,
    pub clip_control: bool, pub polygon_smooth: bool, pub line_smooth: bool,
}
impl GpuState {
    pub fn inverted(self) -> Self {
        Self { blend: !self.blend, write_mask: !self.write_mask,
               depth_test: !self.depth_test, stencil_test: !self.stencil_test,
               stencil_op: !self.stencil_op, clip_distances: !self.clip_distances,
               culling_test: !self.culling_test, invert_facing: !self.invert_facing,
               provoking_vert: !self.provoking_vert, clip_control: !self.clip_control,
               polygon_smooth: !self.polygon_smooth, line_smooth: !self.line_smooth }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GpuStateMutable {
    pub line_width: f32, pub point_size: f32,
    pub stencil_compare_mask: u32, pub stencil_reference: u32,
    pub stencil_write_mask: u32,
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

/// Declaration mirror of `GLStateManager`: current GL state cache plus
/// texture/image bind stacks (targets kept so unbinding knows the target;
/// slot 0 starts as `GL_TEXTURE_2D` for `texture_bind_temp`).
#[derive(Clone, Debug)]
pub struct GlStateManagerDecl {
    pub current: GpuState,
    pub current_mutable: GpuStateMutable,
    pub line_width_range: [f32; 2],
    pub targets: [GlEnum; TEXTURE_UNITS],
    pub textures: [GlUint; TEXTURE_UNITS],
    pub samplers: [GlUint; TEXTURE_UNITS],
    pub dirty_texture_binds: u64,
    pub images: [GlUint; IMAGE_UNITS],
    pub formats: [GlEnum; IMAGE_UNITS],
    pub dirty_image_binds: u8,
}
impl Default for GlStateManagerDecl {
    fn default() -> Self {
        let mut targets = [0; TEXTURE_UNITS];
        targets[0] = GL_TEXTURE_2D;
        Self { current: GpuState::default(), current_mutable: GpuStateMutable::default(),
               line_width_range: [1.0, 1.0], targets, textures: [0; TEXTURE_UNITS],
               samplers: [0; TEXTURE_UNITS], dirty_texture_binds: 0,
               images: [0; IMAGE_UNITS], formats: [0; IMAGE_UNITS], dirty_image_binds: 0 }
    }
}

/// Declaration mirror of `GLFence`.
#[derive(Clone, Copy, Debug, Default)]
pub struct GlFenceDecl { pub gl_sync: GlSync, pub signalled: bool }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn barrier_conversion_and_defaults() {
        assert_eq!(barrier_to_gl(GpuBarrier::FRAMEBUFFER | GpuBarrier::SHADER_STORAGE),
                   GL_FRAMEBUFFER_BARRIER_BIT | GL_SHADER_STORAGE_BARRIER_BIT);
        assert_eq!(barrier_to_gl(GpuBarrier::default()), 0);
        let d = GlStateManagerDecl::default();
        assert_eq!(d.targets[0], GL_TEXTURE_2D);
        assert_eq!(d.targets[1], 0);
    }
}
