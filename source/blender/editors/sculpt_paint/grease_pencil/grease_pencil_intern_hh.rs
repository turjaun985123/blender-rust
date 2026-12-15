//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/grease_pencil_intern.hh`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/grease_pencil_intern.hh";
pub const ORIGINAL_LINES: u32 = 259;
pub const STATUS: &str = "written-partial: context/depsgraph/drawing types are stand-ins; declarations only in original, implementations live in paint_common";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 { pub x: f32, pub y: f32 }
impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y } }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x - o.x, self.y - o.y) }
    pub fn add(self, o: Self) -> Self { Self::new(self.x + o.x, self.y + o.y) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x * s, self.y * s) }
    pub fn length(self) -> f32 { (self.x * self.x + self.y * self.y).sqrt() }
    pub fn distance(self, o: Self) -> f32 { self.sub(o).length() }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn add(self, o: Self) -> Self { Self::new(self.x + o.x, self.y + o.y, self.z + o.z) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x * s, self.y * s, self.z * s) }
}
/// Screen-space position parked far away for points outside clip planes.
pub const INVALID_SCREEN_POSITION: f32 = -1e10;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InputSample { pub mouse_position: Vec2, pub pressure: f32 }
impl InputSample { pub fn new(mouse_position: Vec2, pressure: f32) -> Self { Self { mouse_position, pressure } } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrushStrokeMode { Normal, Invert }
/// Projects a screen-space displacement into layer space at a position.
pub type DeltaProjectionFn = fn(Vec3, Vec2) -> Vec3;
pub fn identity_projection(position: Vec3, delta: Vec2) -> Vec3 {
    position.add(Vec3::new(delta.x, delta.y, 0.0))
}
pub trait GreasePencilStrokeOperation {
    fn on_stroke_begin(&mut self, start_sample: &InputSample);
    fn on_stroke_extended(&mut self, extension_sample: &InputSample);
    fn on_stroke_done(&mut self) {}
}
#[derive(Clone, Debug, Default)]
pub struct AutoMaskingInfo { pub point_mask: Vec<usize> }
#[derive(Clone, Debug)]
pub struct GreasePencilStrokeParams {
    pub layer_index: i32, pub frame_number: i32, pub multi_frame_falloff: f32,
}
impl GreasePencilStrokeParams {
    pub fn new(layer_index: i32, frame_number: i32, multi_frame_falloff: f32) -> Self {
        Self { layer_index, frame_number, multi_frame_falloff }
    }
}
/// Common stroke-operation state: mode, start/previous mouse, auto-masking.
#[derive(Clone, Debug)]
pub struct GreasePencilStrokeOperationCommon {
    pub stroke_mode: BrushStrokeMode,
    pub start_mouse_position: Vec2,
    pub prev_mouse_position: Vec2,
    pub auto_masking_info_per_drawing: Vec<AutoMaskingInfo>,
}
impl GreasePencilStrokeOperationCommon {
    pub fn new(stroke_mode: BrushStrokeMode) -> Self {
        Self { stroke_mode, start_mouse_position: Vec2::default(),
               prev_mouse_position: Vec2::default(), auto_masking_info_per_drawing: Vec::new() }
    }
    pub fn is_inverted(&self, brush_invert: bool) -> bool {
        brush_invert ^ (self.stroke_mode == BrushStrokeMode::Invert)
    }
    pub fn mouse_delta(&self, sample: &InputSample) -> Vec2 {
        sample.mouse_position.sub(self.prev_mouse_position)
    }
    pub fn init_stroke(&mut self, start_sample: &InputSample) {
        self.start_mouse_position = start_sample.mouse_position;
        self.prev_mouse_position = start_sample.mouse_position;
    }
    pub fn stroke_extended(&mut self, sample: &InputSample) {
        self.prev_mouse_position = sample.mouse_position;
    }
}
/// Factory names declared by the header (constructors live in sibling files).
pub const OPERATION_FACTORIES: &[&str] = &[
    "new_paint_operation", "new_erase_operation", "new_tint_operation",
    "new_weight_paint_draw_operation", "new_weight_paint_blur_operation",
    "new_weight_paint_average_operation", "new_weight_paint_smear_operation",
    "new_smooth_operation", "new_thickness_operation", "new_strength_operation",
    "new_randomize_operation", "new_grab_operation", "new_push_operation",
    "new_pinch_operation", "new_twist_operation", "new_clone_operation",
    "new_vertex_average_operation", "new_vertex_blur_operation",
    "new_vertex_paint_operation", "new_vertex_replace_operation",
    "new_vertex_smear_operation",
];
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn delta_and_invert() {
        let mut op = GreasePencilStrokeOperationCommon::new(BrushStrokeMode::Invert);
        op.init_stroke(&InputSample::new(Vec2::new(1.0, 2.0), 1.0));
        assert_eq!(op.mouse_delta(&InputSample::new(Vec2::new(4.0, 2.0), 1.0)), Vec2::new(3.0, 0.0));
        assert!(op.is_inverted(false)); assert!(!op.is_inverted(true));
        assert_eq!(OPERATION_FACTORIES.len(), 21);
    }
}
