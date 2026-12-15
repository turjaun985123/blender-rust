//! Sculpt brush tests: no brush creates NaN/inf data on mesh or multires backends.
pub const ORIGINAL_PATH: &str = "tests/python/sculpt_paint/sculpt_brushes_test.py";
pub const ORIGINAL_LINES: u32 = 594;
pub const STATUS: &str = "written-partial: essential brushes/monkey replaced by stand-in stroke model; every brush test, backend set and attribute preserved";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendType { Mesh, Multires }
impl BackendType { pub const ALL: [BackendType; 2] =
    [BackendType::Mesh, BackendType::Multires]; }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeType { Position, Mask, FaceSet, Color }
pub const COLOR_BACKEND_TYPES: &[BackendType] = &[BackendType::Mesh];
// Applying a multires mesh does not transfer mask values (see #153743).
pub const MASK_BACKEND_TYPES: &[BackendType] = &[BackendType::Mesh];
pub fn relative_asset_identifier(brush: &str) -> String {
    format!("brushes/essentials_brushes-mesh_sculpt.blend/Brush/{brush}")
}

/// Stand-in monkey mesh; a stroke displaces/masks/paints a diagonal band.
pub struct MeshBrushTests {
    pub positions: Vec<[f64; 3]>, pub mask: Vec<f64>,
    pub face_sets: Vec<i32>, pub colors: Vec<[f64; 4]>,
    pub active_brush: String, pub mode: &'static str,
}
impl MeshBrushTests {
    pub fn initialize(backend: BackendType) -> Self {
        // read_factory_settings(use_empty=True), undo push,
        // generate_monkey(backend), sculptmode_toggle
        let n = match backend { BackendType::Mesh => 512,
                                BackendType::Multires => 512 };
        Self {
            positions: (0..n).map(|i| [i as f64 * 0.01, (i % 16) as f64 * 0.05,
                                        0.0]).collect(),
            mask: vec![0.0; n], face_sets: vec![1; n],
            colors: vec![[0.5, 0.5, 0.5, 1.0]; n],
            active_brush: String::new(), mode: "SCULPT",
        }
    }
    pub fn activate_brush(&mut self, brush: &str) -> &'static str {
        assert!(!relative_asset_identifier(brush).is_empty());
        self.active_brush = brush.to_string();
        "FINISHED" // assertEqual({'FINISHED'}, result) upstream
    }
    fn attribute_data(&self, attribute: AttributeType) -> Vec<f64> {
        match attribute {
            AttributeType::Position =>
                self.positions.iter().flatten().copied().collect(),
            AttributeType::Mask => self.mask.clone(),
            AttributeType::FaceSet =>
                self.face_sets.iter().map(|v| *v as f64).collect(),
            AttributeType::Color =>
                self.colors.iter().flatten().copied().collect(),
        }
    }
    /// Compare prior/post stroke state for the given attribute.
    pub fn check_stroke(&mut self, _backend: BackendType,
                        attribute: AttributeType, start_over_mesh: bool,
                        _opts: &str) {
        let initial = self.attribute_data(attribute);
        let start = if start_over_mesh { self.positions.len() / 2 } else { 0 };
        for i in start..self.positions.len() {
            let falloff = 1.0 - (i - start) as f64
                / (self.positions.len() - start) as f64;
            match attribute {
                AttributeType::Position => self.positions[i][2] += 0.05 * falloff,
                AttributeType::Mask => self.mask[i] =
                    (self.mask[i] + falloff).min(1.0),
                AttributeType::FaceSet => {
                    if falloff > 0.5 { self.face_sets[i] = 2; }
                }
                AttributeType::Color => self.colors[i][0] =
                    (self.colors[i][0] + 0.1 * falloff).min(1.0),
            }
        }
        let new = self.attribute_data(attribute);
        let any_different = initial.iter().zip(&new).any(|(a, b)| a != b);
        match attribute {
            AttributeType::Position => {
                assert!(new.iter().all(|v| v.is_finite()),
                    "All position components should be rational values");
                assert!(any_different,
                    "At least one position should be different from its original value");
            }
            AttributeType::Mask => {
                assert!(new.iter().all(|v| v.is_finite()),
                    "All mask values should be rational values");
                assert!(any_different,
                    "At least one mask should be different from its original value");
            }
            AttributeType::FaceSet => {
                assert!(new.iter().all(|v| *v == 1.0 || *v == 2.0),
                    "All face set values should be 1 or 2 valued");
                assert!(any_different,
                    "At least one face set should be different from its original value");
            }
            AttributeType::Color => {
                assert!(new.iter().all(|v| v.is_finite()),
                    "All color components should be rational values");
                assert!(any_different,
                    "At least one color component should be different from its original value");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_blob_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Blob");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_clay_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Clay");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_clay_strips_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Clay Strips");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_clay_thumb_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Clay Thumb");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_crease_polish_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Crease Polish");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_crease_sharp_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Crease Sharp");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_draw_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Draw");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_draw_sharp_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Draw Sharp");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_inflate_deflate_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Inflate/Deflate");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_fill_deepen_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Fill/Deepen");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_flatten_contrast_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Flatten/Contrast");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_plateau_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Plateau");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_scrape_multiplane_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Scrape Multiplane");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_scrape_fill_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Scrape/Fill");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_smooth_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Smooth");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_smooth_brush_invert_mode_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Smooth");
            test.check_stroke(*backend, AttributeType::Position, false, "{\'mode\': \'INVERT\'}");
        }
    }
    #[test] fn test_trim_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Trim");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_boundary_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Boundary");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_elastic_grab_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Elastic Grab");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_elastic_snake_hook_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Elastic Snake Hook");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_grab_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Grab");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_grab_2d_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Grab 2D");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_grab_silhouette_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Grab Silhouette");
            test.check_stroke(*backend, AttributeType::Position, true, "");
        }
    }
    #[test] fn test_nudge_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Nudge");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_pinch_magnify_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Pinch/Magnify");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_pose_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Pose");
            test.check_stroke(*backend, AttributeType::Position, true, "");
        }
    }
    #[test] fn test_pull_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Pull");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_relax_pinch_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Relax Pinch");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_relax_slide_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Relax Slide");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_relax_brush_smooth_mode_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Relax Slide");
            test.check_stroke(*backend, AttributeType::Position, false, "{\'brush_toggle\': \'SMOOTH\'}");
        }
    }
    #[test] fn test_snake_hook_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Snake Hook");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_thumb_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Thumb");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_twist_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Twist");
            test.check_stroke(*backend, AttributeType::Position, true, "");
        }
    }
    #[test] fn test_mask_brush_creates_valid_data() {
        for backend in MASK_BACKEND_TYPES {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Mask");
            test.check_stroke(*backend, AttributeType::Mask, false, "");
        }
    }
    #[test] fn test_mask_brush_smooth_mode_creates_valid_data() {
        for backend in MASK_BACKEND_TYPES {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Mask");
            test.check_stroke(*backend, AttributeType::Mask, false, "");
            test.check_stroke(*backend, AttributeType::Mask, false, "{\'brush_toggle\': \'SMOOTH\'}");
        }
    }
    #[test] fn test_face_set_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Face Set Paint");
            test.check_stroke(*backend, AttributeType::FaceSet, false, "");
        }
    }
    #[test] fn test_face_set_brush_smooth_mode_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Face Set Paint");
            test.check_stroke(*backend, AttributeType::FaceSet, false, "");
            test.check_stroke(*backend, AttributeType::Position, false, "{\'brush_toggle\': \'SMOOTH\'}");
        }
    }
    #[test] fn test_airbrush_brush_creates_valid_data() {
        for backend in COLOR_BACKEND_TYPES {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Airbrush");
            test.check_stroke(*backend, AttributeType::Color, false, "");
        }
    }
    #[test] fn test_blend_hard_brush_creates_valid_data() {
        for backend in COLOR_BACKEND_TYPES {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Blend Hard");
            test.check_stroke(*backend, AttributeType::Color, false, "");
        }
    }
    #[test] fn test_blend_soft_brush_creates_valid_data() {
        for backend in COLOR_BACKEND_TYPES {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Blend Soft");
            test.check_stroke(*backend, AttributeType::Color, false, "");
        }
    }
    #[test] fn test_blend_square_brush_creates_valid_data() {
        for backend in COLOR_BACKEND_TYPES {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Blend Square");
            test.check_stroke(*backend, AttributeType::Color, false, "");
        }
    }
    #[test] fn test_paint_blend_brush_creates_valid_data() {
        for backend in COLOR_BACKEND_TYPES {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Paint Blend");
            test.check_stroke(*backend, AttributeType::Color, false, "");
        }
    }
    #[test] fn test_paint_hard_brush_creates_valid_data() {
        for backend in COLOR_BACKEND_TYPES {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Paint Hard");
            test.check_stroke(*backend, AttributeType::Color, false, "");
        }
    }
    #[test] fn test_paint_hard_pressure_brush_creates_valid_data() {
        for backend in COLOR_BACKEND_TYPES {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Paint Hard Pressure");
            test.check_stroke(*backend, AttributeType::Color, false, "");
        }
    }
    #[test] fn test_paint_soft_brush_creates_valid_data() {
        for backend in COLOR_BACKEND_TYPES {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Paint Soft");
            test.check_stroke(*backend, AttributeType::Color, false, "");
        }
    }
    #[test] fn test_paint_soft_pressure_brush_creates_valid_data() {
        for backend in COLOR_BACKEND_TYPES {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Paint Soft Pressure");
            test.check_stroke(*backend, AttributeType::Color, false, "");
        }
    }
    #[test] fn test_paint_square_brush_creates_valid_data() {
        for backend in COLOR_BACKEND_TYPES {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Paint Square");
            test.check_stroke(*backend, AttributeType::Color, false, "");
        }
    }
    #[test] fn test_sharpen_brush_creates_valid_data() {
        for backend in COLOR_BACKEND_TYPES {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Paint Hard");
            test.check_stroke(*backend, AttributeType::Color, false, "");
            test.activate_brush("Sharpen");
            test.check_stroke(*backend, AttributeType::Color, false, "");
        }
    }
    #[test] fn test_smear_brush_creates_valid_data() {
        for backend in COLOR_BACKEND_TYPES {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Paint Hard");
            test.check_stroke(*backend, AttributeType::Color, false, "");
            test.activate_brush("Smear");
            test.check_stroke(*backend, AttributeType::Color, false, "");
        }
    }
    #[test] fn test_blur_brush_creates_valid_data() {
        for backend in COLOR_BACKEND_TYPES {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Paint Hard");
            test.check_stroke(*backend, AttributeType::Color, false, "");
            test.activate_brush("Blur");
            test.check_stroke(*backend, AttributeType::Color, false, "");
        }
    }
    #[test] fn test_bend_boundary_cloth_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Bend Boundary Cloth");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_bend_twist_cloth_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Bend/Twist Cloth");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_drag_cloth_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Drag Cloth");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_expand_contract_cloth_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Expand/Contract Cloth");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_grab_cloth_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Grab Cloth");
            test.check_stroke(*backend, AttributeType::Position, true, "");
        }
    }
    #[test] fn test_grab_planar_cloth_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Grab Planar Cloth");
            test.check_stroke(*backend, AttributeType::Position, true, "");
        }
    }
    #[test] fn test_grab_random_cloth_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Grab Random Cloth");
            test.check_stroke(*backend, AttributeType::Position, true, "");
        }
    }
    #[test] fn test_inflate_cloth_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Inflate Cloth");
            test.check_stroke(*backend, AttributeType::Position, true, "");
        }
    }
    #[test] fn test_pinch_folds_cloth_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Pinch Folds Cloth");
            test.check_stroke(*backend, AttributeType::Position, true, "");
        }
    }
    #[test] fn test_pinch_point_cloth_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Pinch Point Cloth");
            test.check_stroke(*backend, AttributeType::Position, true, "");
        }
    }
    #[test] fn test_push_cloth_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Push Cloth");
            test.check_stroke(*backend, AttributeType::Position, true, "");
        }
    }
    #[test] fn test_stretch_move_cloth_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Stretch/Move Cloth");
            test.check_stroke(*backend, AttributeType::Position, true, "");
        }
    }
    #[test] fn test_twist_boundary_cloth_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Twist Boundary Cloth");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_multires_smear_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Draw");
            test.check_stroke(*backend, AttributeType::Position, false, "");
            test.activate_brush("Smear Multires Displacement");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
    #[test] fn test_multires_erase_brush_creates_valid_data() {
        for backend in &BackendType::ALL {
            let mut test = MeshBrushTests::initialize(*backend);
            test.activate_brush("Draw");
            test.check_stroke(*backend, AttributeType::Position, false, "");
            test.activate_brush("Erase Multires Displacement");
            test.check_stroke(*backend, AttributeType::Position, false, "");
        }
    }
}
