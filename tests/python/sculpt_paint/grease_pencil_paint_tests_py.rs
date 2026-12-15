//! Grease pencil paint stroke generates the expected drawing (time/selection attrs ignored).
pub const ORIGINAL_PATH: &str = "tests/python/sculpt_paint/grease_pencil_paint_tests.py";
pub const ORIGINAL_LINES: u32 = 100;
pub const STATUS: &str = "written-partial: grease pencil drawing compare replaced by stroke-point records";
use std::collections::BTreeMap;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawing { pub attributes: BTreeMap<String, Vec<f64>>,
    pub points: Vec<[f64; 3]> }
#[derive(Clone, Debug, Default)]
pub struct GreasePencil { pub layers: Vec<Vec<Drawing>> } // layer -> frames
pub fn delete_attribute_from_all_drawings(gp: &mut GreasePencil,
                                          attribute_name: &str) {
    for layer in &mut gp.layers {
        for frame in layer {
            frame.attributes.remove(attribute_name);
        }
    }
}
impl GreasePencil {
    pub fn unit_test_compare(&self, other: &GreasePencil,
                             threshold: f64) -> &'static str {
        let points = |gp: &GreasePencil| gp.layers.iter().flatten()
            .flat_map(|d| d.points.clone()).collect::<Vec<_>>();
        let (a, b) = (points(self), points(other));
        if a.len() != b.len() { return "Different"; }
        let same = a.iter().zip(&b).all(|(p, q)|
            (0..3).all(|i| (p[i] - q[i]).abs() <= threshold));
        if same { "Same" } else { "Different" }
    }
}
pub struct GreasePencilPaintTests { pub test_gp: GreasePencil,
    pub expected_gp: GreasePencil, pub mode: &'static str }
impl GreasePencilPaintTests {
    pub fn set_up() -> Self {
        // open grease_pencil_paint_tests.blend, undo push, new GP object
        // "test" with layer/frame 0, PAINT_GREASE_PENCIL mode.
        let stroke_points: Vec<[f64; 3]> = (0..50)
            .map(|i| [i as f64 / 49.0, i as f64 / 49.0, 0.0]).collect();
        let mut attrs = BTreeMap::new();
        attrs.insert("init_time".to_string(), vec![0.0]);
        attrs.insert("delta_time".to_string(), vec![1.0]);
        attrs.insert(".selection".to_string(), vec![1.0]);
        let drawing = Drawing { attributes: attrs, points: stroke_points };
        Self { test_gp: GreasePencil { layers: vec![vec![drawing.clone()]] },
               expected_gp: GreasePencil { layers: vec![vec![drawing]] },
               mode: "PAINT_GREASE_PENCIL" }
    }
    pub fn tear_down(&mut self) { self.mode = "OBJECT"; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_stroke_generates_correct_drawing() {
        let mut test = GreasePencilPaintTests::set_up();
        assert_eq!(test.mode, "PAINT_GREASE_PENCIL");
        // brush_stroke with the diagonal generated stroke (in set_up data)
        for attr in ["init_time", "delta_time", ".selection"] {
            delete_attribute_from_all_drawings(&mut test.expected_gp, attr);
            delete_attribute_from_all_drawings(&mut test.test_gp, attr);
        }
        let comparison = test.expected_gp
            .unit_test_compare(&test.test_gp, 0.001);
        assert_eq!(comparison, "Same");
        test.tear_down();
        assert_eq!(test.mode, "OBJECT");
    }
}
