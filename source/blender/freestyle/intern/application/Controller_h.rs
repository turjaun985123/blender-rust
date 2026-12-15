//! Controller.h: Freestyle pipeline controller state and interface.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/application/Controller.h";
pub const ORIGINAL_LINES: u32 = 269;
pub const STATUS: &str = "written";
pub const MEM_TAG: &str = "Freestyle:Controller";
/// Nature::EdgeNature bits (winged_edge/Nature.h).
pub mod nature {
    pub const NO_FEATURE: u16 = 0;
    pub const SILHOUETTE: u16 = 1 << 0;
    pub const BORDER: u16 = 1 << 1;
    pub const CREASE: u16 = 1 << 2;
    pub const RIDGE: u16 = 1 << 3;
    pub const VALLEY: u16 = 1 << 4;
    pub const SUGGESTIVE_CONTOUR: u16 = 1 << 5;
    pub const MATERIAL_BOUNDARY: u16 = 1 << 6;
    pub const EDGE_MARK: u16 = 1 << 7;
}
/// ViewMapBuilder::visibility_algo, with DNA FREESTYLE_ALGO_* codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisibilityAlgo {
    RayCasting, RayCastingFast, RayCastingVeryFast,
    RayCastingCulledAdaptiveTraditional, RayCastingAdaptiveTraditional,
    RayCastingCulledAdaptiveCumulative, RayCastingAdaptiveCumulative,
}
impl VisibilityAlgo {
    pub fn dna_code(self) -> i32 {
        match self {
            Self::RayCasting => 1, Self::RayCastingFast => 2,
            Self::RayCastingVeryFast => 3,
            Self::RayCastingCulledAdaptiveTraditional => 4,
            Self::RayCastingAdaptiveTraditional => 5,
            Self::RayCastingCulledAdaptiveCumulative => 6,
            Self::RayCastingAdaptiveCumulative => 7,
        }
    }
    pub fn from_dna_code(code: i32) -> Option<Self> {
        Some(match code {
            1 => Self::RayCasting, 2 => Self::RayCastingFast,
            3 => Self::RayCastingVeryFast,
            4 => Self::RayCastingCulledAdaptiveTraditional,
            5 => Self::RayCastingAdaptiveTraditional,
            6 => Self::RayCastingCulledAdaptiveCumulative,
            7 => Self::RayCastingAdaptiveCumulative,
            _ => return None,
        })
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BBox3 { pub min: [f64; 3], pub max: [f64; 3] }
/// One style module slot on the canvas.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StyleModuleSlot {
    pub name: String,
    pub displayed: bool,
    pub modified: bool,
}
/// Controller state; defaults are the constructor values in Controller.cpp.
#[derive(Clone, Debug, PartialEq)]
pub struct Controller {
    pub has_view_map: bool,
    pub has_canvas: bool,
    pub has_view: bool,
    pub has_render_monitor: bool,
    pub has_winged_edge: bool,
    pub list_of_models: Vec<String>,
    pub edge_tesselation_nature: u16,
    pub scene_3d_bbox: BBox3,
    pub scene_num_faces: u32,
    pub epsilon: f64,
    pub bbox_diag: f64,
    pub render_count: i32,
    pub visibility_algo: VisibilityAlgo,
    pub enable_view_map_cache: bool,
    pub enable_qi: bool,
    pub enable_face_smoothness: bool,
    pub compute_ridges: bool,
    pub compute_suggestive: bool,
    pub compute_material_boundaries: bool,
    pub compute_steerable_view_map: bool,
    pub crease_angle: f32,
    pub sphere_radius: f32,
    pub suggestive_contour_kr_derivative_epsilon: f32,
    pub prev_scene_hash: f64,
    pub style_modules: Vec<StyleModuleSlot>,
    pub pass_diffuse_set: bool,
    pub pass_z_set: bool,
    pub interpreter_resets: u32,
    pub context_set: bool,
}
impl Default for Controller { fn default() -> Self { Self::new() } }
impl Controller {
    pub fn new() -> Self {
        Self {
            has_view_map: false, has_canvas: true, has_view: false,
            has_render_monitor: false, has_winged_edge: false,
            list_of_models: Vec::new(),
            edge_tesselation_nature: nature::SILHOUETTE | nature::BORDER | nature::CREASE,
            scene_3d_bbox: BBox3::default(), scene_num_faces: 0,
            epsilon: 1.0e-6, bbox_diag: 0.0, render_count: 0,
            visibility_algo: VisibilityAlgo::RayCastingAdaptiveTraditional,
            enable_view_map_cache: false, enable_qi: true,
            enable_face_smoothness: false, compute_ridges: true,
            compute_suggestive: true, compute_material_boundaries: true,
            compute_steerable_view_map: false,
            crease_angle: 134.43, sphere_radius: 1.0,
            suggestive_contour_kr_derivative_epsilon: 0.0,
            prev_scene_hash: -1.0,
            style_modules: Vec::new(),
            pass_diffuse_set: false, pass_z_set: false,
            interpreter_resets: 0, context_set: false,
        }
    }
    // Inline accessors declared in the header.
    pub fn set_crease_angle(&mut self, a: f32) { self.crease_angle = a; }
    pub fn get_crease_angle(&self) -> f32 { self.crease_angle }
    pub fn set_sphere_radius(&mut self, s: f32) { self.sphere_radius = s; }
    pub fn get_sphere_radius(&self) -> f32 { self.sphere_radius }
    pub fn set_suggestive_contour_kr_derivative_epsilon(&mut self, d: f32) {
        self.suggestive_contour_kr_derivative_epsilon = d;
    }
    pub fn get_suggestive_contour_kr_derivative_epsilon(&self) -> f32 {
        self.suggestive_contour_kr_derivative_epsilon
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn defaults() {
        let c = Controller::new();
        assert_eq!(c.edge_tesselation_nature, 1 | 2 | 4);
        assert_eq!(c.epsilon, 1.0e-6);
        assert_eq!(c.crease_angle, 134.43);
        assert_eq!(c.sphere_radius, 1.0);
        assert!(c.enable_qi && c.compute_ridges && c.compute_suggestive);
        assert!(!c.enable_view_map_cache && !c.enable_face_smoothness);
        assert_eq!(c.prev_scene_hash, -1.0); }
    #[test] fn algo_codes() {
        for code in 1..=7 {
            assert_eq!(VisibilityAlgo::from_dna_code(code).unwrap().dna_code(), code);
        }
        assert_eq!(VisibilityAlgo::from_dna_code(0), None);
        assert_eq!(VisibilityAlgo::RayCastingAdaptiveTraditional.dna_code(), 5); } }
