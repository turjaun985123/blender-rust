//! Grease-pencil editor logic mirroring upstream `source/blender/editors/sculpt_paint/grease_pencil/sculpt_strength.cc`.
//! Operator/brush logic over local stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/grease_pencil/sculpt_strength.cc";
pub const ORIGINAL_LINES: u32 = 79;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 { pub x: f32, pub y: f32 }
/// Brush influence is mapped to opacity by this factor (upstream 0.125).
pub const OPACITY_FACTOR: f32 = 0.125;
pub const GRAIN_SIZE: usize = 4096;
#[derive(Clone, Debug, Default)]
pub struct StrengthOperation { pub invert: bool, pub started: bool, pub prev: Vec2 }
impl StrengthOperation {
    pub fn new(invert: bool) -> Self { Self { invert, started: false, prev: Vec2::default() } }
    pub fn on_stroke_begin(&mut self, mouse: Vec2) { self.started = true; self.prev = mouse; }
    pub fn on_stroke_done(&mut self) { self.started = false; }
    /// Apply per-point influences to opacities; returns whether anything changed.
    pub fn on_stroke_extended(&mut self, opacities: &mut [f32], influences: &[f32],
                              point_mask: &[usize], mouse: Vec2) -> bool {
        let mut changed = false;
        for &i in point_mask {
            if i >= opacities.len() || i >= influences.len() { continue; }
            let delta = if self.invert { -influences[i] } else { influences[i] } * OPACITY_FACTOR;
            let new = (opacities[i] + delta).clamp(0.0, 1.0);
            if new != opacities[i] { opacities[i] = new; changed = true; }
        }
        self.prev = mouse;
        changed
    }
}
pub fn new_strength_operation(invert: bool) -> StrengthOperation { StrengthOperation::new(invert) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn clamps_and_inverts() {
        let mut op = new_strength_operation(false);
        let mut o = vec![0.5, 0.99];
        assert!(op.on_stroke_extended(&mut o, &[1.0, 1.0], &[0, 1], Vec2::default()));
        assert!((o[0] - 0.625).abs() < 1e-6); assert_eq!(o[1], 1.0);
        let mut inv = new_strength_operation(true);
        inv.on_stroke_extended(&mut o, &[1.0], &[0], Vec2::default());
        assert!((o[0] - 0.5).abs() < 1e-6);
    }
}
