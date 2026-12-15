//! Brush strength curve presets each produce a valid (finite) stroke.
pub const ORIGINAL_PATH: &str = "tests/python/sculpt_paint/brush_strength_curves_test.py";
pub const ORIGINAL_LINES: u32 = 115;
pub const STATUS: &str = "written-partial: monkey mesh + brush stroke replaced by falloff-curve displacement model";
/// Falloff preset -> strength at normalized distance t in [0, 1].
pub fn curve_strength(preset: &str, t: f64) -> f64 {
    let x = 1.0 - t.clamp(0.0, 1.0);
    match preset {
        "SMOOTH" => x * x * (3.0 - 2.0 * x),
        "SMOOTHER" => x * x * x * (x * (x * 6.0 - 15.0) + 10.0),
        "SPHERE" => (1.0 - t * t).max(0.0).sqrt(),
        "ROOT" => x.sqrt(),
        "SHARP" => x * x,
        "LIN" => x,
        "POW4" => x.powi(4),
        "INVSQUARE" => 1.0 / (1.0 + 9.0 * t * t),
        "CONSTANT" => 1.0,
        _ => 0.0,
    }
}
pub struct BrushCurvesTest { pub positions: Vec<[f64; 3]>, pub mode: &'static str }
impl BrushCurvesTest {
    pub fn set_up() -> Self {
        // read_factory_settings(use_empty=True), undo push, monkey, sculpt mode
        let positions = (0..64).map(|i| {
            let a = i as f64 * 0.1;
            [a.cos(), a.sin(), (i % 8) as f64 * 0.1]
        }).collect();
        Self { positions, mode: "SCULPT" }
    }
    pub fn check_stroke(&mut self, preset: &str) {
        for (i, pos) in self.positions.iter_mut().enumerate() {
            let t = (i % 16) as f64 / 15.0;
            pos[2] += 0.1 * curve_strength(preset, t);
        }
        let all_valid = self.positions.iter().flatten()
            .all(|v| v.is_finite());
        assert!(all_valid, "All position components should be rational values");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    macro_rules! curve_test {
        ($name:ident, $preset:expr) => {
            #[test] fn $name() {
                let mut test = BrushCurvesTest::set_up();
                let before = test.positions.clone();
                test.check_stroke($preset);
                assert_ne!(test.positions, before);
            }
        };
    }
    curve_test!(test_smooth_preset_curve_creates_valid_stroke, "SMOOTH");
    curve_test!(test_smoother_preset_curve_creates_valid_stroke, "SMOOTHER");
    curve_test!(test_sphere_preset_curve_creates_valid_stroke, "SPHERE");
    curve_test!(test_root_preset_curve_creates_valid_stroke, "ROOT");
    curve_test!(test_sharp_preset_curve_creates_valid_stroke, "SHARP");
    curve_test!(test_linear_preset_curve_creates_valid_stroke, "LIN");
    curve_test!(test_sharper_preset_curve_creates_valid_stroke, "POW4");
    curve_test!(test_inverse_square_preset_curve_creates_valid_stroke, "INVSQUARE");
    curve_test!(test_constant_preset_curve_creates_valid_stroke, "CONSTANT");
    #[test] fn curves_are_monotone_falloff() {
        for preset in ["SMOOTH", "SPHERE", "ROOT", "SHARP", "LIN", "POW4",
                       "INVSQUARE"] {
            assert!(curve_strength(preset, 0.0) >= curve_strength(preset, 0.5));
            assert!(curve_strength(preset, 0.5) >= curve_strength(preset, 1.0));
        }
        assert_eq!(curve_strength("CONSTANT", 0.9), 1.0);
    }
}
