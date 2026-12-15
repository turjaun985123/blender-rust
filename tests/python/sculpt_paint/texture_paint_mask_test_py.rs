//! Texture paint mask restriction: none/partial/full mask limits painted pixels.
pub const ORIGINAL_PATH: &str = "tests/python/sculpt_paint/texture_paint_mask_test.py";
pub const ORIGINAL_LINES: u32 = 159;
pub const STATUS: &str = "written-partial: mask texture painting replaced by per-pixel mask factor model";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataType { Byte = 0, Float = 1 }
#[derive(Clone, Debug)]
pub struct MaskedPaint { pub pixels: Vec<[f64; 4]>, pub mask: Vec<f64>,
    pub data_type: DataType, pub active_brush: String }
impl MaskedPaint {
    pub fn initialize(data_type: DataType, mask_color: f64) -> Self {
        // factory empty, undo push, texture paint toggle, add slot,
        // mask image filled with mask_color
        Self { pixels: vec![[0.0, 0.0, 0.0, 1.0]; 256],
               mask: vec![mask_color; 256], data_type,
               active_brush: String::new() }
    }
    pub fn activate_brush(&mut self, brush: &str) -> &'static str {
        self.active_brush = brush.to_string();
        "FINISHED"
    }
    pub fn do_stroke(&mut self) {
        for (pixel, mask) in self.pixels.iter_mut().zip(&self.mask) {
            for channel in 0..3 {
                pixel[channel] = (pixel[channel] + mask).min(1.0);
            }
        }
    }
    pub fn is_pixel_fully_painted(&self, index: usize) -> bool {
        self.pixels[index][..3].iter().all(|c| *c >= 0.999)
    }
}
pub fn get_image_data(paint: &MaskedPaint) -> Vec<f64> {
    paint.pixels.iter().flatten().copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(mask_color: f64) -> (Vec<f64>, MaskedPaint) {
        let mut paint = MaskedPaint::initialize(DataType::Float, mask_color);
        paint.activate_brush("Paint Hard");
        let initial = get_image_data(&paint);
        paint.do_stroke();
        (initial, paint)
    }
    #[test] fn test_mask_no_restriction() {
        let (initial, paint) = run(1.0);
        let new = get_image_data(&paint);
        assert!(initial.iter().zip(&new).any(|(a, b)| a != b),
            "At least one color component should be different from its original value");
        assert!((0..paint.pixels.len()).any(|i| paint.is_pixel_fully_painted(i)),
            "Mask should allow at least one pixel to be fully painted");
    }
    #[test] fn test_mask_partial_restriction() {
        let (initial, paint) = run(0.5);
        let new = get_image_data(&paint);
        assert!(initial.iter().zip(&new).any(|(a, b)| a != b),
            "At least one color component should be different from its original value");
        assert!(!(0..paint.pixels.len()).any(|i| paint.is_pixel_fully_painted(i)),
            "Mask should prevent all pixels from being fully painted");
    }
    #[test] fn test_mask_full_restriction() {
        let (initial, paint) = run(0.0);
        let new = get_image_data(&paint);
        assert_eq!(initial, new,
            "Mask should prevent any changes to color components");
    }
}
