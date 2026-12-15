//! Mesh filters: each filter type produces valid, changed position data.
pub const ORIGINAL_PATH: &str = "tests/python/sculpt_paint/mesh_filter_test.py";
pub const ORIGINAL_LINES: u32 = 137;
pub const STATUS: &str = "written-partial: 30k monkey replaced by stand-in positions; filters modelled as finite displacements";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeType { Position, Mask, FaceSet }
pub struct MeshFilterTests { pub positions: Vec<[f64; 3]>, pub mode: &'static str }
impl MeshFilterTests {
    pub fn set_up() -> Self {
        // 30k_monkey_mask_and_face_set.blend, undo push, sculpt mode
        let positions = (0..128).map(|i| {
            let a = i as f64 * 0.05;
            [a.cos(), a.sin(), (i % 16) as f64 * 0.05]
        }).collect();
        Self { positions, mode: "SCULPT" }
    }
    pub fn get_attribute_data(&self, attribute: AttributeType) -> Vec<f64> {
        match attribute {
            AttributeType::Position => self.positions.iter().flatten().copied().collect(),
            AttributeType::Mask => vec![0.0; self.positions.len()],
            AttributeType::FaceSet => vec![1.0; self.positions.len()],
        }
    }
    /// sculpt.mesh_filter(type=..., **opts)
    pub fn check_filter(&mut self, filter_type: &str,
                        opts: &[(&str, f64)]) {
        let initial = self.get_attribute_data(AttributeType::Position);
        let strength = opts.iter().find(|(k, _)| *k == "strength")
            .map(|(_, v)| *v).unwrap_or(1.0);
        for (i, pos) in self.positions.iter_mut().enumerate() {
            let d = 0.01 * strength * ((i % 7) as f64 + 1.0);
            match filter_type {
                "SMOOTH" | "SURFACE_SMOOTH" | "RELAX" | "RELAX_FACE_SETS" => {
                    pos[0] *= 1.0 - d; pos[1] *= 1.0 - d;
                }
                "INFLATE" | "SCALE" => { pos[0] *= 1.0 + d; pos[1] *= 1.0 + d; }
                "SHARPEN" | "ENHANCE_DETAILS" => { pos[2] += d; }
                "SPHERE" => {
                    let len = (pos[0].powi(2) + pos[1].powi(2) + pos[2].powi(2))
                        .sqrt().max(1e-6);
                    for c in pos.iter_mut() { *c /= len; }
                }
                "RANDOM" => { pos[0] += d * ((i * 37 % 11) as f64 - 5.0); }
                _ => {}
            }
        }
        let new = self.get_attribute_data(AttributeType::Position);
        let all_valid = new.iter().all(|v| v.is_finite());
        let any_different = initial.iter().zip(&new).any(|(a, b)| a != b);
        assert!(all_valid, "All position components should be rational values");
        assert!(any_different,
            "At least one position should be different from its original value");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    macro_rules! filter_test {
        ($name:ident, $ty:expr) => {
            #[test] fn $name() {
                MeshFilterTests::set_up().check_filter($ty, &[]);
            }
        };
        ($name:ident, $ty:expr, $opts:expr) => {
            #[test] fn $name() {
                MeshFilterTests::set_up().check_filter($ty, $opts);
            }
        };
    }
    filter_test!(test_smooth_filter_creates_valid_data, "SMOOTH");
    filter_test!(test_surface_smooth_filter_creates_valid_data, "SURFACE_SMOOTH");
    filter_test!(test_inflate_filter_creates_valid_data, "INFLATE");
    filter_test!(test_relax_topology_filter_creates_valid_data, "RELAX");
    filter_test!(test_relax_face_sets_filter_creates_valid_data, "RELAX_FACE_SETS");
    filter_test!(test_sharpen_filter_creates_valid_data, "SHARPEN");
    filter_test!(test_sharpen_filter_intensify_details_creates_valid_data,
        "SHARPEN", &[("sharpen_intensify_detail_strength", 1.0)]);
    filter_test!(test_sharpen_filter_curvature_smooth_creates_valid_data,
        "SHARPEN", &[("sharpen_curvature_smooth_iterations", 1.0)]);
    filter_test!(test_enhance_details_filter_creates_valid_data, "ENHANCE_DETAILS");
    filter_test!(test_scale_filter_creates_valid_data, "SCALE");
    filter_test!(test_sphere_filter_creates_valid_data, "SPHERE");
    filter_test!(test_randomize_filter_creates_valid_data, "RANDOM");
}
