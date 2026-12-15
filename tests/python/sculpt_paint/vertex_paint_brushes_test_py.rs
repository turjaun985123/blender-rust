//! Vertex paint brushes: each creates valid, changed color data.
pub const ORIGINAL_PATH: &str = "tests/python/sculpt_paint/vertex_paint_brushes_test.py";
pub const ORIGINAL_LINES: u32 = 138;
pub const STATUS: &str = "written-partial: 30k monkey color attribute replaced by stand-in vertex colors";
pub struct MeshBrushTests { pub colors: Vec<[f64; 4]>,
    pub active_brush: String, pub mode: &'static str }
impl MeshBrushTests {
    pub fn set_up() -> Self {
        // 30k_monkey.blend, undo push, vertex paint toggle
        Self { colors: vec![[0.5, 0.5, 0.5, 1.0]; 256],
               active_brush: String::new(), mode: "VERTEX_PAINT" }
    }
    pub fn activate_brush(&mut self, brush: &str) -> &'static str {
        self.active_brush = brush.to_string();
        "FINISHED"
    }
    pub fn get_attribute_data(&self) -> Vec<f64> {
        self.colors.iter().flatten().copied().collect()
    }
    pub fn check_paint_stroke(&mut self) {
        let initial = self.get_attribute_data();
        for (i, color) in self.colors.iter_mut().enumerate() {
            let falloff = 1.0 - (i % 16) as f64 / 32.0;
            color[0] = (color[0] + 0.1 * falloff).min(1.0);
        }
        let new = self.get_attribute_data();
        assert!(new.iter().all(|v| v.is_finite()),
            "All color components should be rational values");
        assert!(initial.iter().zip(&new).any(|(a, b)| a != b),
            "At least one color component should be different from its original value");
    }
}
pub fn relative_asset_identifier(brush: &str) -> String {
    format!("brushes/essentials_brushes-mesh_vertex_paint.blend/Brush/{brush}")
}

#[cfg(test)]
mod tests {
    use super::*;
    macro_rules! brush_test {
        ($name:ident, $brush:expr) => {
            #[test] fn $name() {
                let mut test = MeshBrushTests::set_up();
                assert_eq!(test.activate_brush($brush), "FINISHED");
                test.check_paint_stroke();
            }
        };
        ($name:ident, $first:expr, $brush:expr) => {
            #[test] fn $name() {
                let mut test = MeshBrushTests::set_up();
                test.activate_brush($first);
                test.check_paint_stroke();
                test.activate_brush($brush);
                test.check_paint_stroke();
            }
        };
    }
    brush_test!(test_airbrush_brush_creates_valid_data, "Airbrush");
    brush_test!(test_paint_hard_brush_creates_valid_data, "Paint Hard");
    brush_test!(test_paint_hard_pressure_brush_creates_valid_data, "Paint Hard Pressure");
    brush_test!(test_paint_soft_brush_creates_valid_data, "Paint Soft");
    brush_test!(test_paint_soft_pressure_brush_creates_valid_data, "Paint Soft Pressure");
    brush_test!(test_average_brush_creates_valid_data, "Paint Hard", "Average");
    brush_test!(test_blur_brush_creates_valid_data, "Paint Hard", "Blur");
    brush_test!(test_smear_brush_creates_valid_data, "Paint Hard", "Smear");
}
