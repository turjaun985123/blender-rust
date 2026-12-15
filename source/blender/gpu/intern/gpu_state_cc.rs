//! Render-state setters over a state stack: blend, culling, depth/stencil, masks, line/point size and scissor/viewport.
//!
//! Backend logic over stand-in handles. Native GPU work is recorded as
//! action values for a future backend to replay; nothing here talks to a
//! device. Shader text, where present, is an own-word descriptor string
//! paired with binding descriptors and a CPU mirror of the logic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_state.cc";
pub const ORIGINAL_LINES: u32 = 365;
pub const STATUS: &str = "written";


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blend { None, Alpha, AlphaPremult, Additive, Subtractive, Multiply, Invert, Oit, Custom }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaceCullTest { None, Front, Back }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepthTest { None, Always, Less, LessEqual, Equal, Greater, GreaterEqual }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StencilTest { None, Always, Equal, NotEqual }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StencilOp { None, Increment, Decrement, Invert, Replace }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProvokingVertex { First, Last }
pub mod write_mask {
    pub const RED: u32 = 1 << 0;
    pub const GREEN: u32 = 1 << 1;
    pub const BLUE: u32 = 1 << 2;
    pub const ALPHA: u32 = 1 << 3;
    pub const COLOR: u32 = RED | GREEN | BLUE | ALPHA;
    pub const DEPTH: u32 = 1 << 4;
    pub const STENCIL: u32 = 1 << 5;
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GpuState {
    pub write_mask: u32, pub blend: Blend, pub culling_test: FaceCullTest,
    pub depth_test: DepthTest, pub stencil_test: StencilTest,
    pub stencil_op: StencilOp, pub provoking_vert: ProvokingVertex,
    pub line_smooth: bool, pub polygon_smooth: bool,
    pub clip_distances: i32, pub clip_control_unit_range: bool,
    pub line_width: f32, pub point_size: f32,
    pub stencil_reference: u8, pub stencil_write_mask: u8,
    pub stencil_compare_mask: u8, pub front_facing_clockwise: bool,
}
impl Default for GpuState {
    fn default() -> Self {
        Self { write_mask: write_mask::COLOR, blend: Blend::None,
            culling_test: FaceCullTest::None, depth_test: DepthTest::None,
            stencil_test: StencilTest::None, stencil_op: StencilOp::None,
            provoking_vert: ProvokingVertex::Last,
            line_smooth: false, polygon_smooth: false,
            clip_distances: 0, clip_control_unit_range: false,
            line_width: 1.0, point_size: -1.0,
            stencil_reference: 0, stencil_write_mask: 0xff,
            stencil_compare_mask: 0xff, front_facing_clockwise: false }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect { pub x: i32, pub y: i32, pub width: i32, pub height: i32 }
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    ApplyState(GpuState), SetScissorTest(bool), SetScissor(Rect), SetViewport(Rect),
}
/// State stack: mutable fields update the top entry and record an apply;
/// immutable fields (clip distances/control) are set once per frame setup.
#[derive(Debug)]
pub struct StateManager {
    stack: Vec<GpuState>,
    pub pixel_size: f32,
    pub scissor_test: bool, pub scissor: Rect, pub viewport: Rect,
    pub actions: Vec<Action>,
}
impl Default for StateManager {
    fn default() -> Self {
        Self { stack: vec![GpuState::default()], pixel_size: 1.0,
            scissor_test: false, scissor: Rect::default(),
            viewport: Rect::default(), actions: Vec::new() }
    }
}
impl StateManager {
    pub fn new() -> Self { Self::default() }
    pub fn current(&self) -> &GpuState { self.stack.last().unwrap() }
    fn mutate(&mut self, change: impl FnOnce(&mut GpuState)) {
        if let Some(state) = self.stack.last_mut() { change(state); }
        self.actions.push(Action::ApplyState(*self.current()));
    }
    pub fn push(&mut self) { let top = *self.current(); self.stack.push(top); }
    pub fn pop(&mut self) {
        if self.stack.len() > 1 { self.stack.pop(); }
        self.actions.push(Action::ApplyState(*self.current()));
    }
    pub fn blend(&mut self, blend: Blend) { self.mutate(|s| s.blend = blend); }
    pub fn face_culling(&mut self, test: FaceCullTest) {
        self.mutate(|s| s.culling_test = test);
    }
    pub fn face_culling_get(&self) -> FaceCullTest { self.current().culling_test }
    pub fn front_facing(&mut self, clockwise: bool) {
        self.mutate(|s| s.front_facing_clockwise = clockwise);
    }
    pub fn provoking_vertex(&mut self, vert: ProvokingVertex) {
        self.mutate(|s| s.provoking_vert = vert);
    }
    pub fn depth_test(&mut self, test: DepthTest) { self.mutate(|s| s.depth_test = test); }
    pub fn stencil_test(&mut self, test: StencilTest) {
        self.mutate(|s| s.stencil_test = test);
    }
    pub fn line_smooth(&mut self, enable: bool) { self.mutate(|s| s.line_smooth = enable); }
    pub fn polygon_smooth(&mut self, enable: bool) {
        self.mutate(|s| s.polygon_smooth = enable);
    }
    pub fn write_mask(&mut self, mask: u32) { self.mutate(|s| s.write_mask = mask); }
    pub fn color_mask(&mut self, r: bool, g: bool, b: bool, a: bool) {
        self.mutate(|s| {
            let set = |mask: &mut u32, on: bool, bit: u32| {
                if on { *mask |= bit; } else { *mask &= !bit; }
            };
            set(&mut s.write_mask, r, write_mask::RED);
            set(&mut s.write_mask, g, write_mask::GREEN);
            set(&mut s.write_mask, b, write_mask::BLUE);
            set(&mut s.write_mask, a, write_mask::ALPHA);
        });
    }
    pub fn depth_mask(&mut self, depth: bool) {
        self.mutate(|s| {
            if depth { s.write_mask |= write_mask::DEPTH; }
            else { s.write_mask &= !write_mask::DEPTH; }
        });
    }
    pub fn clip_distances(&mut self, enabled: i32) {
        self.mutate(|s| s.clip_distances = enabled);
    }
    pub fn clip_control_unit_range(&mut self, enable: bool) {
        self.mutate(|s| s.clip_control_unit_range = enable);
    }
    pub fn state_set(&mut self, write_mask_value: u32, blend: Blend,
                     culling_test: FaceCullTest, depth_test: DepthTest,
                     stencil_test: StencilTest, stencil_op: StencilOp,
                     provoking_vert: ProvokingVertex) {
        self.mutate(|s| {
            s.write_mask = write_mask_value; s.blend = blend;
            s.culling_test = culling_test; s.depth_test = depth_test;
            s.stencil_test = stencil_test; s.stencil_op = stencil_op;
            s.provoking_vert = provoking_vert;
        });
    }
    pub fn line_width(&mut self, width: f32) {
        let scaled = (width * self.pixel_size).max(1.0);
        self.mutate(|s| s.line_width = scaled);
    }
    /// Sign of point size encodes program point size; magnitude is the size.
    pub fn point_size(&mut self, size: f32) {
        self.mutate(|s| {
            let sign = if s.point_size > 0.0 { 1.0 } else { -1.0 };
            s.point_size = size * sign;
        });
    }
    pub fn program_point_size(&mut self, enable: bool) {
        self.mutate(|s| {
            s.point_size = s.point_size.abs() * if enable { 1.0 } else { -1.0 };
        });
    }
    pub fn scissor_test(&mut self, enable: bool) {
        self.scissor_test = enable;
        self.actions.push(Action::SetScissorTest(enable));
    }
    pub fn scissor(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.scissor = Rect { x, y, width, height };
        self.actions.push(Action::SetScissor(self.scissor));
    }
    pub fn viewport(&mut self, x: i32, y: i32, width: i32, height: i32) {
        self.viewport = Rect { x, y, width, height };
        self.actions.push(Action::SetViewport(self.viewport));
    }
    pub fn stencil_reference_set(&mut self, reference: u32) {
        self.mutate(|s| s.stencil_reference = reference as u8);
    }
    pub fn stencil_write_mask_set(&mut self, mask: u32) {
        self.mutate(|s| s.stencil_write_mask = mask as u8);
    }
    pub fn stencil_compare_mask_set(&mut self, mask: u32) {
        self.mutate(|s| s.stencil_compare_mask = mask as u8);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn masks_and_stack() {
        let mut m = StateManager::new();
        m.color_mask(true, false, true, true);
        assert_eq!(m.current().write_mask & write_mask::GREEN, 0);
        m.depth_mask(true);
        assert_ne!(m.current().write_mask & write_mask::DEPTH, 0);
        m.push();
        m.blend(Blend::Alpha);
        assert_eq!(m.current().blend, Blend::Alpha);
        m.pop();
        assert_eq!(m.current().blend, Blend::None);
    }
    #[test] fn point_size_sign_and_line_width() {
        let mut m = StateManager::new();
        m.point_size(4.0);
        assert_eq!(m.current().point_size, -4.0);
        m.program_point_size(true);
        assert_eq!(m.current().point_size, 4.0);
        m.pixel_size = 2.0;
        m.line_width(0.25);
        assert_eq!(m.current().line_width, 1.0);
        m.line_width(3.0);
        assert_eq!(m.current().line_width, 6.0);
    }
    #[test] fn scissor_viewport_actions() {
        let mut m = StateManager::new();
        m.scissor_test(true);
        m.viewport(0, 0, 800, 600);
        assert!(m.scissor_test);
        assert_eq!(m.viewport.width, 800);
        assert_eq!(m.actions.len(), 2);
    }
}

