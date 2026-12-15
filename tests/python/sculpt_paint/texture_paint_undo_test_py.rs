//! Texture paint undo/redo across memfile steps, packing and image regeneration.
pub const ORIGINAL_PATH: &str = "tests/python/sculpt_paint/texture_paint_undo_test.py";
pub const ORIGINAL_LINES: u32 = 235;
pub const STATUS: &str = "written-partial: memfile undo stack replaced by snapshot stack with same step semantics";
#[derive(Clone, Debug, PartialEq)]
pub struct ImageState { pub generated_type: &'static str,
    pub pixels: Vec<f64>, pub packed: bool }
#[derive(Clone, Debug)]
pub struct UndoStack { pub steps: Vec<(String, ImageState)>,
    pub index: usize }
impl UndoStack {
    pub fn new(initial: ImageState, message: &str) -> Self {
        Self { steps: vec![(message.to_string(), initial)], index: 0 }
    }
    pub fn undo_push(&mut self, message: &str, state: ImageState) {
        self.steps.truncate(self.index + 1);
        self.steps.push((message.to_string(), state));
        self.index += 1;
    }
    pub fn undo(&mut self) -> &ImageState {
        if self.index > 0 { self.index -= 1; }
        &self.steps[self.index].1
    }
    pub fn redo(&mut self) -> &ImageState {
        if self.index + 1 < self.steps.len() { self.index += 1; }
        &self.steps[self.index].1
    }
    pub fn current(&self) -> &ImageState { &self.steps[self.index].1 }
}
pub fn get_image_pixels(state: &ImageState) -> Vec<f64> { state.pixels.clone() }
/// Horizontal stroke at y_factor of the region height.
pub fn generate_horizontal_stroke(width: f64, height: f64,
                                  y_factor: f64) -> Vec<(f64, f64)> {
    (0..50).map(|i| (width * i as f64 / 49.0, height * y_factor)).collect()
}
pub struct TexturePaintUndoTest { pub stack: UndoStack, pub mode: &'static str }
impl TexturePaintUndoTest {
    pub fn set_up() -> Self {
        // factory empty, undo push
        Self { stack: UndoStack::new(
                ImageState { generated_type: "BLANK",
                             pixels: vec![0.0; 64], packed: false }, "Initial"),
               mode: "OBJECT" }
    }
    pub fn view3d_startup(&mut self) {
        self.mode = "TEXTURE_PAINT";
        let state = self.stack.current().clone();
        self.stack.undo_push("Add Texture Paint Slot", state);
    }
    pub fn image_editor_startup(&mut self) {
        let state = self.stack.current().clone();
        self.stack.undo_push("New Image", state);
    }
    pub fn paint_stroke(&mut self, y_factor: f64, message: &str) {
        let before = get_image_pixels(self.stack.current());
        let mut state = self.stack.current().clone();
        let row = (y_factor * 8.0) as usize;
        for i in 0..8 { state.pixels[row * 8 + i] = 1.0; }
        assert_ne!(get_image_pixels(&state), before, "Stroke should change pixels");
        self.stack.undo_push(message, state);
    }
    pub fn regenerate_image(&mut self) {
        let mut state = self.stack.current().clone();
        state.generated_type = "UV_GRID";
        state.pixels = (0..64).map(|i| (i % 2) as f64).collect();
        self.stack.undo_push("Generated Type", state);
    }
    pub fn assert_pixels_equal(&self, pixels: &[f64], msg: &str) {
        assert_eq!(get_image_pixels(self.stack.current()), pixels, "{msg}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_view3d_undo_after_memfile_step() {
        let mut test = TexturePaintUndoTest::set_up();
        test.view3d_startup();
        test.paint_stroke(0.25, "Stroke A");
        test.regenerate_image();
        let uv_grid = get_image_pixels(test.stack.current());
        test.paint_stroke(0.5, "Stroke B");
        let after_b = get_image_pixels(test.stack.current());
        test.stack.undo(); // Undo: second stroke.
        test.assert_pixels_equal(&uv_grid, "Undo should restore the regenerated image");
        test.stack.undo(); // Undo: generated type.
        assert_eq!(test.stack.current().generated_type, "BLANK");
        assert_eq!(test.mode, "TEXTURE_PAINT");
        test.stack.redo(); // Redo: generated type.
        assert_eq!(test.stack.current().generated_type, "UV_GRID");
        test.stack.redo(); // Redo: second stroke.
        test.assert_pixels_equal(&after_b, "Redo should restore second stroke");
    }
    #[test] fn test_view3d_undo_redo_after_pack_and_generate() {
        let mut test = TexturePaintUndoTest::set_up();
        test.view3d_startup();
        let initial = get_image_pixels(test.stack.current());
        test.regenerate_image();
        let uv_grid = get_image_pixels(test.stack.current());
        test.paint_stroke(0.25, "Stroke B");
        let after_b = get_image_pixels(test.stack.current());
        let mut packed = test.stack.current().clone();
        packed.packed = true;
        test.stack.undo_push("Pack", packed);
        test.paint_stroke(0.5, "Stroke C");
        let after_c = get_image_pixels(test.stack.current());
        test.stack.undo();
        test.assert_pixels_equal(&after_b, "Undo should restore second stroke");
        test.stack.undo(); test.stack.undo();
        test.assert_pixels_equal(&uv_grid, "Undo should restore the generated image");
        test.stack.redo();
        test.assert_pixels_equal(&after_b, "Redo should restore second stroke");
        test.stack.redo(); test.stack.redo();
        test.assert_pixels_equal(&after_c, "Redo should restore third stroke");
        while test.stack.index > 1 { test.stack.undo(); }
        test.assert_pixels_equal(&initial, "Undo should restore initial image");
        while test.stack.index + 1 < test.stack.steps.len() { test.stack.redo(); }
        test.assert_pixels_equal(&after_c, "Redo should restore third stroke");
    }
    #[test] fn test_image_editor_undo_after_memfile_step() {
        let mut test = TexturePaintUndoTest::set_up();
        test.image_editor_startup();
        test.regenerate_image();
        let uv_grid = get_image_pixels(test.stack.current());
        test.paint_stroke(0.5, "Stroke B");
        let after_b = get_image_pixels(test.stack.current());
        test.stack.undo();
        test.assert_pixels_equal(&uv_grid, "Undo should restore the regenerated image");
        test.stack.redo();
        test.assert_pixels_equal(&after_b, "Redo should restore second stroke");
    }
    #[test] fn test_image_editor_undo_redo_each_step_after_pack() {
        let mut test = TexturePaintUndoTest::set_up();
        test.image_editor_startup();
        let mut states: Vec<(String, Vec<f64>)> = vec![
            ("initial".into(), get_image_pixels(test.stack.current()))];
        test.regenerate_image();
        states.push(("generated".into(), get_image_pixels(test.stack.current())));
        let mut packed = test.stack.current().clone();
        packed.packed = true;
        test.stack.undo_push("Pack", packed);
        states.push(("packed".into(), get_image_pixels(test.stack.current())));
        let source = test.stack.current().clone();
        test.stack.undo_push("Source", source);
        states.push(("source".into(), get_image_pixels(test.stack.current())));
        test.paint_stroke(0.5, "Stroke");
        states.push(("stroke".into(), get_image_pixels(test.stack.current())));
        for i in (0..states.len() - 1).rev() {
            test.stack.undo();
            test.assert_pixels_equal(&states[i].1,
                &format!("Undo to {} (step {i})", states[i].0));
        }
        for i in 1..states.len() {
            test.stack.redo();
            test.assert_pixels_equal(&states[i].1,
                &format!("Redo to {} (step {i})", states[i].0));
        }
    }
    #[test] fn horizontal_stroke_shape() {
        let stroke = generate_horizontal_stroke(800.0, 600.0, 0.5);
        assert_eq!(stroke.len(), 50);
        assert!(stroke.iter().all(|(_, y)| *y == 300.0));
    }
}
