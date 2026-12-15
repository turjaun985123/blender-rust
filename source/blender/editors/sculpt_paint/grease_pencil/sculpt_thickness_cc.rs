//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/sculpt_thickness.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/sculpt_thickness.cc";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 { pub x: f32, pub y: f32 }
/// Factor mapping brush influence to a sensible radius delta (upstream 1/1000).
pub const RADIUS_FACTOR: f32 = 0.001;
pub const GRAIN_SIZE: usize = 4096;
#[derive(Clone, Debug, Default)]
pub struct ThicknessOperation { pub invert: bool, pub started: bool, pub prev: Vec2,
                                pub radii_changed: bool }
impl ThicknessOperation {
    pub fn new(invert: bool) -> Self {
        Self { invert, started: false, prev: Vec2::default(), radii_changed: false }
    }
    pub fn on_stroke_begin(&mut self, mouse: Vec2) { self.started = true; self.prev = mouse; }
    pub fn on_stroke_done(&mut self) { self.started = false; }
    pub fn on_stroke_extended(&mut self, radii: &mut [f32], influences: &[f32],
                              point_mask: &[usize], mouse: Vec2) -> bool {
        for &i in point_mask {
            if i >= radii.len() || i >= influences.len() { continue; }
            let delta = if self.invert { -influences[i] } else { influences[i] } * RADIUS_FACTOR;
            radii[i] = (radii[i] + delta).max(0.0);
        }
        self.radii_changed = true; // upstream tags radii changed unconditionally
        self.prev = mouse;
        true
    }
}
pub fn new_thickness_operation(invert: bool) -> ThicknessOperation { ThicknessOperation::new(invert) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn radius_floor() {
        let mut op = new_thickness_operation(true);
        let mut r = vec![0.0005];
        op.on_stroke_extended(&mut r, &[1.0], &[0], Vec2::default());
        assert_eq!(r[0], 0.0); assert!(op.radii_changed);
    }
}
