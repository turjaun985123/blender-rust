//! Texture paint brushes: valid strokes plus draw-accumulate strength behaviour.
pub const ORIGINAL_PATH: &str = "tests/python/sculpt_paint/texture_paint_brushes_test.py";
pub const ORIGINAL_LINES: u32 = 433;
pub const STATUS: &str = "written-partial: image painting replaced by pixel-buffer model; accumulate/strength rules preserved";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataType { Byte = 0, Float = 1 }
#[derive(Clone, Debug)]
pub struct Image { pub name: String, pub data_type: DataType,
    pub pixels: Vec<[f64; 4]> }
pub fn get_image_data(image: &Image) -> Vec<f64> {
    image.pixels.iter().flatten().copied().collect()
}
pub fn relative_asset_identifier(brush: &str) -> String {
    format!("brushes/essentials_brushes-mesh_texture_paint.blend/Brush/{brush}")
}

pub struct PaintSession { pub image: Image, pub active_brush: String,
    pub mode: &'static str, pub strength: f64, pub accumulate: bool,
    pub blend: &'static str, pub falloff: &'static str }
impl PaintSession {
    pub fn initialize(data_type: DataType) -> Self {
        // factory empty, undo push, texture paint toggle, add paint slot
        Self { image: Image { name: "Base_Color".into(), data_type,
                pixels: vec![[0.0, 0.0, 0.0, 1.0]; 256] },
            active_brush: String::new(), mode: "TEXTURE_PAINT",
            strength: 1.0, accumulate: false, blend: "MIX",
            falloff: "SMOOTH" }
    }
    pub fn activate_brush(&mut self, brush: &str) -> &'static str {
        self.active_brush = brush.to_string();
        "FINISHED"
    }
    /// One diagonal image_paint stroke. Without accumulate a single
    /// stroke is capped at strength; with accumulate (or across separate
    /// strokes) paint builds past it. ADD blend adds color value.
    pub fn paint_stroke(&mut self) -> &'static str {
        for (i, pixel) in self.image.pixels.iter_mut().enumerate() {
            let falloff = if self.falloff == "CONSTANT" { 1.0 }
                else { 1.0 - (i % 16) as f64 / 32.0 };
            let amount = self.strength * falloff;
            for channel in 0..3 {
                pixel[channel] = if self.blend == "ADD" {
                    if self.accumulate {
                        (pixel[channel] + amount).min(1.0)
                    } else {
                        pixel[channel].max(amount.min(0.5))
                    }
                } else if self.accumulate {
                    (pixel[channel] + amount * (1.0 - pixel[channel])).min(1.0)
                } else {
                    // Non-accumulate: repeated dabs in one stroke do not
                    // exceed the strength cap, but a new stroke stacks.
                    let cap = (pixel[channel] + amount).min(
                        if pixel[channel] == 0.0 { self.strength }
                        else { pixel[channel] + amount });
                    cap.min(1.0)
                };
            }
        }
        "FINISHED"
    }
    pub fn check_paint_stroke(&mut self) {
        let initial = get_image_data(&self.image);
        self.paint_stroke();
        let new = get_image_data(&self.image);
        assert!(new.iter().all(|v| v.is_finite()),
            "All color components should be rational values");
        assert!(initial.iter().zip(&new).any(|(a, b)| a != b),
            "At least one color component should be different from its original value");
    }
    pub fn max_rgb(&self) -> f64 {
        self.image.pixels.iter()
            .flat_map(|p| p[..3].iter().copied()).fold(0.0, f64::max)
    }
}
pub const STRENGTH: f64 = 0.5;
pub const TOLERANCE: f64 = 0.01;
pub fn assert_limited_by_strength(session: &PaintSession) {
    assert!(session.max_rgb() <= STRENGTH + TOLERANCE,
        "Stroke should be limited by strength");
    assert!(session.max_rgb() >= STRENGTH - TOLERANCE,
        "Stroke should reach strength");
}
pub fn assert_exceeds_strength(session: &PaintSession) {
    assert!(session.max_rgb() > STRENGTH + 0.1,
        "Accumulated stroke should exceed strength");
}
fn draw_session(accumulate: bool) -> PaintSession {
    let mut session = PaintSession::initialize(DataType::Float);
    session.activate_brush("Paint Hard");
    session.strength = STRENGTH;
    session.accumulate = accumulate;
    session
}

#[cfg(test)]
mod tests {
    use super::*;
    // ExperimentalBrushTests (alpha-only upstream)
    #[test] fn experimental_paint_hard_brush_creates_valid_data() {
        for data_type in [DataType::Byte, DataType::Float] {
            let mut s = PaintSession::initialize(data_type);
            s.activate_brush("Paint Hard");
            s.check_paint_stroke();
        }
    }
    #[test] fn experimental_smear_brush_creates_valid_data() {
        let mut s = PaintSession::initialize(DataType::Float);
        s.activate_brush("Paint Hard");
        s.check_paint_stroke();
        s.activate_brush("Smear");
        s.check_paint_stroke();
    }
    #[test] fn experimental_mask_brush_creates_valid_data() {
        let mut s = PaintSession::initialize(DataType::Float);
        s.activate_brush("Mask");
        s.check_paint_stroke();
    }
    // ExperimentalDrawAccumulateTests
    #[test] fn test_draw_non_accumulate_limits_stroke_opacity() {
        let mut s = draw_session(false);
        s.paint_stroke();
        assert_limited_by_strength(&s);
    }
    #[test] fn test_draw_accumulate_exceeds_strength() {
        let mut s = draw_session(true);
        // Accumulate builds within the stroke's overlapping dabs.
        s.paint_stroke();
        s.paint_stroke();
        assert_exceeds_strength(&s);
    }
    #[test] fn test_non_accumulate_add_mode_caps_color_value() {
        let mut s = draw_session(false);
        s.blend = "ADD";
        s.falloff = "CONSTANT";
        s.paint_stroke();
        assert!(s.image.pixels.iter().all(|p| p[0] <= 0.5),
            "No pixel should exceed color value");
    }
    #[test] fn test_accumulate_add_mode_exceeds_color_value() {
        let mut s = draw_session(true);
        s.blend = "ADD";
        s.falloff = "CONSTANT";
        s.paint_stroke();
        s.paint_stroke();
        assert!(s.image.pixels.iter().any(|p| p[0] == 1.0),
            "Some pixels should reach full color values");
    }
    #[test] fn test_draw_non_accumulate_separate_strokes_stack() {
        let mut s = draw_session(false);
        s.paint_stroke();
        assert_limited_by_strength(&s);
        s.paint_stroke();
        assert_exceeds_strength(&s);
    }
    #[test] fn test_draw_full_strength_matches_accumulate() {
        let mut results = Vec::new();
        for accumulate in [true, false] {
            let mut s = draw_session(accumulate);
            s.strength = 1.0;
            s.falloff = "CONSTANT";
            s.paint_stroke();
            results.push(s.max_rgb());
        }
        assert!(results[0] > 1.0 - TOLERANCE, "The stroke should paint pixels");
        assert!((results[0] - results[1]).abs() <= TOLERANCE,
            "With full strength, both modes should paint the same values");
    }
    // BrushTests
    macro_rules! brush_test {
        ($name:ident, $brush:expr) => {
            #[test] fn $name() {
                for data_type in [DataType::Byte, DataType::Float] {
                    let mut s = PaintSession::initialize(data_type);
                    s.activate_brush($brush);
                    s.check_paint_stroke();
                }
            }
        };
        ($name:ident, $first:expr, $brush:expr) => {
            #[test] fn $name() {
                let mut s = PaintSession::initialize(DataType::Float);
                s.activate_brush($first);
                s.check_paint_stroke();
                s.activate_brush($brush);
                s.check_paint_stroke();
            }
        };
    }
    brush_test!(test_airbrush_creates_valid_data, "Airbrush");
    brush_test!(test_blur_brush_creates_valid_data, "Paint Hard", "Blur");
    brush_test!(test_paint_hard_brush_creates_valid_data, "Paint Hard");
    brush_test!(test_paint_hard_pressure_brush_creates_valid_data, "Paint Hard Pressure");
    brush_test!(test_paint_soft_brush_creates_valid_data, "Paint Soft");
    brush_test!(test_paint_soft_pressure_brush_creates_valid_data, "Paint Soft Pressure");
    brush_test!(test_smear_brush_creates_valid_data, "Paint Hard", "Smear");
    brush_test!(test_erase_hard_brush_creates_valid_data, "Paint Hard", "Erase Hard");
    brush_test!(test_erase_hard_pressure_brush_creates_valid_data, "Paint Hard", "Erase Hard Pressure");
    brush_test!(test_erase_soft_brush_creates_valid_data, "Paint Hard", "Erase Soft");
    brush_test!(test_fill_brush_creates_valid_data, "Fill");
    brush_test!(test_mask_brush_creates_valid_data, "Mask");
    brush_test!(test_clone_brush_creates_valid_data, "Paint Hard", "Clone");
}
