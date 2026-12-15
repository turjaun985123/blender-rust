//! Rust port of upstream Blender file `source/blender/gpu/GPU_state.hh`.
//! Upstream commit: 7d892b4e. Pipeline state: write mask, blend, depth/stencil, culling, scissor/viewport, barriers, fences.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_state.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 251;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: backend state application, flush/finish and fence synchronization omitted";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WriteMask(pub u32);
impl WriteMask {
    pub const NONE: Self = Self(0);
    pub const RED: Self = Self(1 << 0);
    pub const GREEN: Self = Self(1 << 1);
    pub const BLUE: Self = Self(1 << 2);
    pub const ALPHA: Self = Self(1 << 3);
    pub const DEPTH: Self = Self(1 << 4);
    pub const STENCIL: Self = Self(1 << 5);
    pub const COLOR: Self = Self(Self::RED.0 | Self::GREEN.0
                                 | Self::BLUE.0 | Self::ALPHA.0);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub fn from_color_depth(r: bool, g: bool, b: bool, a: bool, depth: bool) -> Self {
        let mut mask = Self::NONE;
        if r { mask = mask | Self::RED; }
        if g { mask = mask | Self::GREEN; }
        if b { mask = mask | Self::BLUE; }
        if a { mask = mask | Self::ALPHA; }
        if depth { mask = mask | Self::DEPTH; }
        mask
    }
}
impl std::ops::BitOr for WriteMask {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl std::ops::BitAnd for WriteMask {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Barrier(pub u32);
impl Barrier {
    pub const NONE: Self = Self(0);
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
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl std::ops::BitOr for Barrier {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StageBarrier(pub u32);
impl StageBarrier {
    pub const VERTEX: Self = Self(1 << 0);
    pub const FRAGMENT: Self = Self(1 << 1);
    pub const COMPUTE: Self = Self(1 << 2);
    pub const ANY_GRAPHICS: Self = Self(Self::VERTEX.0 | Self::FRAGMENT.0);
    pub const ANY: Self = Self(Self::ANY_GRAPHICS.0 | Self::COMPUTE.0);
}
impl std::ops::BitOr for StageBarrier {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Blend {
    #[default]
    None = 0, Alpha, AlphaPremult, Additive, AdditivePremult, Multiply,
    Subtract, Invert, Min, Max, Oit, Background, Custom,
    AlphaUnderPremul, OverlayMaskFromAlpha, Transparency,
}
impl Blend {
    pub fn is_premultiplied(self) -> bool {
        matches!(self, Self::AlphaPremult | Self::AdditivePremult
                 | Self::AlphaUnderPremul)
    }
    /// CPU evaluation of the common modes for one fragment over a
    /// destination, both non-premultiplied RGBA in [0, 1].
    pub fn apply(self, src: [f32; 4], dst: [f32; 4]) -> [f32; 4] {
        let a = src[3];
        let mix = |s: f32, d: f32| s * a + d * (1.0 - a);
        match self {
            Self::None => src,
            Self::Alpha | Self::Transparency => {
                [mix(src[0], dst[0]), mix(src[1], dst[1]),
                 mix(src[2], dst[2]), a + dst[3] * (1.0 - a)]
            }
            Self::Additive => [
                (src[0] * a + dst[0]).min(1.0), (src[1] * a + dst[1]).min(1.0),
                (src[2] * a + dst[2]).min(1.0), dst[3]],
            Self::Multiply => [
                src[0] * dst[0], src[1] * dst[1], src[2] * dst[2], dst[3]],
            Self::Subtract => [
                (dst[0] - src[0] * a).max(0.0), (dst[1] - src[1] * a).max(0.0),
                (dst[2] - src[2] * a).max(0.0), dst[3]],
            Self::Min => [
                src[0].min(dst[0]), src[1].min(dst[1]),
                src[2].min(dst[2]), src[3].min(dst[3])],
            Self::Max => [
                src[0].max(dst[0]), src[1].max(dst[1]),
                src[2].max(dst[2]), src[3].max(dst[3])],
            _ => src,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum DepthTest {
    #[default]
    None = 0, Always, Less, LessEqual, Equal, Greater, GreaterEqual,
}
impl DepthTest {
    pub fn passes(self, incoming: f32, stored: f32) -> bool {
        match self {
            Self::None | Self::Always => true,
            Self::Less => incoming < stored,
            Self::LessEqual => incoming <= stored,
            Self::Equal => incoming == stored,
            Self::Greater => incoming > stored,
            Self::GreaterEqual => incoming >= stored,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum StencilTest { #[default] None = 0, Always, Equal, NotEqual }
impl StencilTest {
    pub fn passes(self, reference: u32, stored: u32, compare_mask: u32) -> bool {
        match self {
            Self::None | Self::Always => true,
            Self::Equal => reference & compare_mask == stored & compare_mask,
            Self::NotEqual => reference & compare_mask != stored & compare_mask,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum StencilOp {
    #[default]
    None = 0, Replace, CountDepthPass, CountDepthFail,
}
impl StencilOp {
    pub fn apply(self, stored: u32, reference: u32, write_mask: u32,
                 depth_passed: bool) -> u32 {
        let value = match self {
            Self::None => stored,
            Self::Replace => reference,
            Self::CountDepthPass => {
                if depth_passed { stored.wrapping_add(1) } else { stored }
            }
            Self::CountDepthFail => {
                if depth_passed { stored } else { stored.wrapping_add(1) }
            }
        };
        (stored & !write_mask) | (value & write_mask)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum FaceCullTest { #[default] None = 0, Front, Back }
impl FaceCullTest {
    pub fn culls(self, is_front_face: bool) -> bool {
        match self {
            Self::None => false,
            Self::Front => is_front_face,
            Self::Back => !is_front_face,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum ProvokingVertex { #[default] Last = 0, First = 1 }

#[derive(Clone, Debug, PartialEq)]
pub enum StateAction {
    ApplyState,
    Flush,
    Finish,
    MemoryBarrier(Barrier),
    FenceCreate(u32),
    FenceFree(u32),
    FenceSignal(u32),
    FenceWait(u32),
}

/// Full pipeline state mirror.
#[derive(Clone, Debug)]
pub struct GpuState {
    pub write_mask: WriteMask,
    pub blend: Blend,
    pub culling: FaceCullTest,
    pub depth_test: DepthTest,
    pub stencil_test: StencilTest,
    pub stencil_op: StencilOp,
    pub provoking_vertex: ProvokingVertex,
    pub front_facing_inverted: bool,
    pub scissor_test: bool,
    pub scissor: [i32; 4],
    pub viewport: [i32; 4],
    pub line_smooth: bool,
    pub line_width: f32,
    pub point_size: f32,
    pub polygon_smooth: bool,
    pub program_point_size: bool,
    pub clip_distances_enabled: i32,
    pub stencil_reference: u32,
    pub stencil_write_mask: u32,
    pub stencil_compare_mask: u32,
    pub clip_control_unit_range: bool,
    pub dirty: bool,
    pub actions: Vec<StateAction>,
}
impl Default for GpuState {
    fn default() -> Self {
        Self {
            write_mask: WriteMask::COLOR | WriteMask::DEPTH,
            blend: Blend::None, culling: FaceCullTest::None,
            depth_test: DepthTest::None, stencil_test: StencilTest::None,
            stencil_op: StencilOp::None,
            provoking_vertex: ProvokingVertex::Last,
            front_facing_inverted: false, scissor_test: false,
            scissor: [0; 4], viewport: [0; 4],
            line_smooth: false, line_width: 1.0, point_size: 1.0,
            polygon_smooth: false, program_point_size: false,
            clip_distances_enabled: 0, stencil_reference: 0,
            stencil_write_mask: 0xFF, stencil_compare_mask: 0xFF,
            clip_control_unit_range: false, dirty: true, actions: Vec::new(),
        }
    }
}
impl GpuState {
    fn touch(&mut self) { self.dirty = true; }
    pub fn blend_set(&mut self, blend: Blend) { self.blend = blend; self.touch(); }
    pub fn blend_get(&self) -> Blend { self.blend }
    pub fn face_culling_set(&mut self, culling: FaceCullTest) {
        self.culling = culling; self.touch();
    }
    pub fn face_culling_get(&self) -> FaceCullTest { self.culling }
    pub fn depth_test_set(&mut self, test: DepthTest) {
        self.depth_test = test; self.touch();
    }
    pub fn depth_test_get(&self) -> DepthTest { self.depth_test }
    pub fn stencil_test_set(&mut self, test: StencilTest) {
        self.stencil_test = test; self.touch();
    }
    pub fn stencil_test_get(&self) -> StencilTest { self.stencil_test }
    pub fn provoking_vertex_set(&mut self, vert: ProvokingVertex) {
        self.provoking_vertex = vert; self.touch();
    }
    pub fn front_facing(&mut self, invert: bool) {
        self.front_facing_inverted = invert; self.touch();
    }
    pub fn scissor_test_set(&mut self, enable: bool) {
        self.scissor_test = enable; self.touch();
    }
    pub fn line_smooth_set(&mut self, enable: bool) {
        self.line_smooth = enable; self.touch();
    }
    pub fn line_smooth_get(&self) -> bool { self.line_smooth }
    pub fn line_width_set(&mut self, width: f32) {
        self.line_width = width; self.touch();
    }
    pub fn line_width_get(&self) -> f32 { self.line_width }
    pub fn point_size_set(&mut self, size: f32) {
        self.point_size = size; self.touch();
    }
    pub fn polygon_smooth_set(&mut self, enable: bool) {
        self.polygon_smooth = enable; self.touch();
    }
    pub fn program_point_size_set(&mut self, enable: bool) {
        self.program_point_size = enable; self.touch();
    }
    pub fn scissor_set(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.scissor = [x, y, w, h]; self.touch();
    }
    pub fn scissor_get(&self) -> [i32; 4] { self.scissor }
    pub fn viewport_set(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.viewport = [x, y, w, h]; self.touch();
    }
    pub fn viewport_size_get_f(&self) -> [f32; 4] {
        self.viewport.map(|v| v as f32)
    }
    pub fn viewport_size_get_i(&self) -> [i32; 4] { self.viewport }
    pub fn write_mask_set(&mut self, mask: WriteMask) {
        self.write_mask = mask; self.touch();
    }
    pub fn write_mask_get(&self) -> WriteMask { self.write_mask }
    pub fn color_mask(&mut self, r: bool, g: bool, b: bool, a: bool) {
        let depth = self.write_mask.contains(WriteMask::DEPTH);
        let stencil = self.write_mask.contains(WriteMask::STENCIL);
        self.write_mask = WriteMask::from_color_depth(r, g, b, a, depth);
        if stencil { self.write_mask = self.write_mask | WriteMask::STENCIL; }
        self.touch();
    }
    pub fn depth_mask(&mut self, depth: bool) {
        if depth {
            self.write_mask = self.write_mask | WriteMask::DEPTH;
        } else {
            self.write_mask = WriteMask(self.write_mask.0 & !WriteMask::DEPTH.0);
        }
        self.touch();
    }
    pub fn depth_mask_get(&self) -> bool {
        self.write_mask.contains(WriteMask::DEPTH)
    }
    pub fn clip_distances(&mut self, distances_enabled: i32) {
        self.clip_distances_enabled = distances_enabled; self.touch();
    }
    /// Set the whole fixed-function state in one call.
    pub fn state_set(&mut self, write_mask: WriteMask, blend: Blend,
                     culling: FaceCullTest, depth_test: DepthTest,
                     stencil_test: StencilTest, stencil_op: StencilOp,
                     provoking_vert: ProvokingVertex) {
        self.write_mask = write_mask;
        self.blend = blend;
        self.culling = culling;
        self.depth_test = depth_test;
        self.stencil_test = stencil_test;
        self.stencil_op = stencil_op;
        self.provoking_vertex = provoking_vert;
        self.touch();
    }
    pub fn stencil_reference_set(&mut self, reference: u32) {
        self.stencil_reference = reference; self.touch();
    }
    pub fn stencil_write_mask_set(&mut self, write_mask: u32) {
        self.stencil_write_mask = write_mask; self.touch();
    }
    pub fn stencil_compare_mask_set(&mut self, compare_mask: u32) {
        self.stencil_compare_mask = compare_mask; self.touch();
    }
    pub fn stencil_mask_get(&self) -> u32 { self.stencil_write_mask }
    pub fn clip_control_unit_range_set(&mut self, enable: bool) {
        self.clip_control_unit_range = enable; self.touch();
    }
    pub fn flush(&mut self) { self.actions.push(StateAction::Flush); }
    pub fn finish(&mut self) { self.actions.push(StateAction::Finish); }
    pub fn apply_state(&mut self) {
        self.dirty = false;
        self.actions.push(StateAction::ApplyState);
    }
    pub fn memory_barrier(&mut self, barrier: Barrier) {
        self.actions.push(StateAction::MemoryBarrier(barrier));
    }
}

/// Fence mirror: signal/wait are state transitions.
#[derive(Clone, Debug, Default)]
pub struct Fence {
    pub id: u32,
    pub signaled: bool,
    pub freed: bool,
    pub actions: Vec<StateAction>,
}
impl Fence {
    pub fn create(id: u32) -> Self {
        Self { id, signaled: false, freed: false,
               actions: vec![StateAction::FenceCreate(id)] }
    }
    pub fn signal(&mut self) {
        self.signaled = true;
        self.actions.push(StateAction::FenceSignal(self.id));
    }
    /// Returns whether the fence was signaled (mirror never blocks).
    pub fn wait(&mut self) -> bool {
        self.actions.push(StateAction::FenceWait(self.id));
        self.signaled
    }
    pub fn free(&mut self) {
        self.freed = true;
        self.actions.push(StateAction::FenceFree(self.id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn state_and_tests() {
        let mut s = GpuState::default();
        s.state_set(WriteMask::COLOR, Blend::Alpha, FaceCullTest::Back,
                    DepthTest::LessEqual, StencilTest::Equal,
                    StencilOp::Replace, ProvokingVertex::First);
        assert_eq!(s.blend_get(), Blend::Alpha);
        assert!(!s.depth_mask_get());
        s.depth_mask(true);
        assert!(s.depth_mask_get());
        s.color_mask(true, false, false, true);
        assert!(s.write_mask_get().contains(WriteMask::RED | WriteMask::ALPHA));
        assert!(!s.write_mask_get().contains(WriteMask::GREEN));
        assert!(DepthTest::Less.passes(0.4, 0.5));
        assert!(!DepthTest::Less.passes(0.5, 0.5));
        assert_eq!(StencilOp::Replace.apply(0xFF00, 0x12, 0xFF, true), 0xFF12);
        let out = Blend::Alpha.apply([1.0, 0.0, 0.0, 0.5], [0.0, 0.0, 1.0, 1.0]);
        assert_eq!(out, [0.5, 0.0, 0.5, 1.0]);
        let mut fence = Fence::create(1);
        assert!(!fence.wait());
        fence.signal();
        assert!(fence.wait());
    }
}
