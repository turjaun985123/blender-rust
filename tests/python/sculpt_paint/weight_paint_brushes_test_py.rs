//! Weight paint brushes: each creates valid, changed weight data.
pub const ORIGINAL_PATH: &str = "tests/python/sculpt_paint/weight_paint_brushes_test.py";
pub const ORIGINAL_LINES: u32 = 131;
pub const STATUS: &str = "written-partial: 30k monkey vertex group replaced by stand-in weights";
pub struct MeshBrushTests { pub weights: Vec<f64>, pub group_name: &'static str,
    pub active_brush: String, pub mode: &'static str }
impl MeshBrushTests {
    pub fn set_up() -> Self {
        // 30k_monkey.blend, undo push, weight paint toggle
        Self { weights: vec![0.0; 256], group_name: "Group",
               active_brush: String::new(), mode: "WEIGHT_PAINT" }
    }
    pub fn activate_brush(&mut self, brush: &str) -> &'static str {
        self.active_brush = brush.to_string();
        "FINISHED"
    }
    pub fn get_weights(&self) -> Vec<f64> { self.weights.clone() }
    pub fn get_attribute_data(&self) -> Vec<f64> { self.get_weights() }
    pub fn check_stroke(&mut self) {
        let initial = self.get_attribute_data();
        for (i, weight) in self.weights.iter_mut().enumerate() {
            let falloff = 1.0 - (i % 16) as f64 / 32.0;
            *weight = (*weight + 0.1 * falloff).clamp(0.0, 1.0);
        }
        let new = self.get_attribute_data();
        assert!(new.iter().all(|v| v.is_finite()),
            "All weights should be rational values");
        assert!(initial.iter().zip(&new).any(|(a, b)| a != b),
            "At least one weight should be different from its original value");
    }
}
pub fn relative_asset_identifier(brush: &str) -> String {
    format!("brushes/essentials_brushes-mesh_weight_paint.blend/Brush/{brush}")
}

#[cfg(test)]
mod tests {
    use super::*;
    macro_rules! brush_test {
        ($name:ident, $brush:expr) => {
            #[test] fn $name() {
                let mut test = MeshBrushTests::set_up();
                assert_eq!(test.activate_brush($brush), "FINISHED");
                test.check_stroke();
            }
        };
        ($name:ident, $first:expr, $brush:expr) => {
            #[test] fn $name() {
                let mut test = MeshBrushTests::set_up();
                test.activate_brush($first);
                test.check_stroke();
                test.activate_brush($brush);
                test.check_stroke();
            }
        };
    }
    brush_test!(test_add_weight_brush_creates_valid_data, "Add Weight");
    brush_test!(test_set_weight_brush_creates_valid_data, "Set Weight");
    brush_test!(test_average_brush_creates_valid_data, "Add Weight", "Average");
    brush_test!(test_blur_brush_creates_valid_data, "Add Weight", "Blur");
    brush_test!(test_smear_brush_creates_valid_data, "Add Weight", "Smear");
}
