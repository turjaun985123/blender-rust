//! Controller.cpp: mesh load, view-map computation and stroke drawing
//! orchestration. External engines (loader, edge detector, view-map
//! builder, canvas, renderer) are stand-in traits; every decision,
//! default, ordering and early-out of the upstream flow is preserved.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/application/Controller.cpp";
pub const ORIGINAL_LINES: u32 = 1123;
pub const STATUS: &str = "written";
pub mod nature {
    pub const SILHOUETTE: u16 = 1 << 0;
    pub const BORDER: u16 = 1 << 1;
    pub const CREASE: u16 = 1 << 2;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisibilityAlgo {
    RayCasting, RayCastingFast, RayCastingVeryFast,
    RayCastingCulledAdaptiveTraditional, RayCastingAdaptiveTraditional,
    RayCastingCulledAdaptiveCumulative, RayCastingAdaptiveCumulative,
}
impl VisibilityAlgo {
    pub fn dna_code(self) -> i32 {
        match self { Self::RayCasting => 1, Self::RayCastingFast => 2,
            Self::RayCastingVeryFast => 3,
            Self::RayCastingCulledAdaptiveTraditional => 4,
            Self::RayCastingAdaptiveTraditional => 5,
            Self::RayCastingCulledAdaptiveCumulative => 6,
            Self::RayCastingAdaptiveCumulative => 7 }
    }
    pub fn from_dna_code(code: i32) -> Option<Self> {
        Some(match code { 1 => Self::RayCasting, 2 => Self::RayCastingFast,
            3 => Self::RayCastingVeryFast,
            4 => Self::RayCastingCulledAdaptiveTraditional,
            5 => Self::RayCastingAdaptiveTraditional,
            6 => Self::RayCastingCulledAdaptiveCumulative,
            7 => Self::RayCastingAdaptiveCumulative, _ => return None })
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BBox3 { pub min: [f64; 3], pub max: [f64; 3] }
impl BBox3 {
    pub fn diagonal(&self) -> f64 {
        let d = [self.max[0] - self.min[0], self.max[1] - self.min[1],
                 self.max[2] - self.min[2]];
        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StyleModuleSlot { pub name: String, pub displayed: bool, pub modified: bool }
/// Camera/globals snapshot (g_freestyle upstream).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Globals {
    pub viewpoint: [f32; 3],
    pub mv: [[f32; 4]; 4],
    pub proj: [[f32; 4]; 4],
    pub viewport: [i32; 4],
}
impl Default for Globals {
    fn default() -> Self { Self { viewpoint: [0.0; 3], mv: [[0.0; 4]; 4],
        proj: [[0.0; 4]; 4], viewport: [0; 4] } }
}
impl Globals { pub fn orthographic(&self) -> bool { self.proj[3][3] != 0.0 } }
/// Result of the BlenderFileLoader step in LoadMesh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoadedScene {
    pub children: usize,
    pub num_faces_read: u32,
    pub bbox: BBox3,
    pub retained_faces: u32,
}
/// Settings handed to FEdgeXDetector in ComputeViewMap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EdgeDetectorSettings {
    pub viewpoint: [f32; 3],
    pub orthographic: bool,
    pub ridges_and_valleys: bool,
    pub suggestive_contours: bool,
    pub material_boundaries: bool,
    pub face_smoothness: bool,
    pub crease_angle: f32,
    pub sphere_radius: f32,
    pub kr_derivative_epsilon: f32,
}
/// Settings handed to ViewMapBuilder in ComputeViewMap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewMapBuilderSettings {
    pub enable_qi: bool,
    pub viewpoint: [f32; 3],
    pub focal_length: f64,
    pub aspect: f64,
    pub fovy_radian: f64,
    pub znear: f64,
    pub zfar: f64,
    pub algo: VisibilityAlgo,
    pub epsilon: f64,
    pub scene_bbox: BBox3,
    pub scene_num_faces: u32,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Controller {
    pub has_view_map: bool,
    pub view_map_cleaned: u32,
    pub has_view: bool,
    pub has_render_monitor: bool,
    pub break_requested: bool,
    pub has_winged_edge: bool,
    pub grid_cleared: u32,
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
    pub scene_hash_matches: bool,
    pub scene_hash_stored: u32,
    pub style_modules: Vec<StyleModuleSlot>,
    pub canvas_cleared: u32,
    pub canvas_stroke_count: i32,
    pub pass_diffuse: Option<(i32, i32)>,
    pub pass_z: Option<(i32, i32)>,
    pub interpreter_resets: u32,
    pub context_set: bool,
    pub steerable_computed: bool,
    pub patterns_path: String,
    pub brushes_path: String,
    pub current_shape_id: u32,
}
impl Default for Controller { fn default() -> Self { Self::new("", "") } }
impl Controller {
    /// Constructor defaults, then init_options().
    pub fn new(patterns_path: &str, models_path: &str) -> Self {
        let mut c = Self {
            has_view_map: false, view_map_cleaned: 0, has_view: false,
            has_render_monitor: false, break_requested: false,
            has_winged_edge: false, grid_cleared: 0,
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
            prev_scene_hash: -1.0, scene_hash_matches: false, scene_hash_stored: 0,
            style_modules: Vec::new(), canvas_cleared: 0, canvas_stroke_count: 0,
            pass_diffuse: None, pass_z: None, interpreter_resets: 0,
            context_set: false, steerable_computed: false,
            patterns_path: String::new(), brushes_path: String::new(),
            current_shape_id: 0,
        };
        c.init_options(patterns_path, models_path);
        c
    }
    /// Texture paths (brushes take the *models* path upstream), steerable
    /// off, QI on, canvas init, both passes cleared.
    pub fn init_options(&mut self, patterns_path: &str, models_path: &str) {
        self.patterns_path = patterns_path.to_string();
        self.brushes_path = models_path.to_string();
        self.set_compute_steerable_view_map_flag(false);
        self.set_quantitative_invisibility(true);
        self.set_pass_diffuse(None);
        self.set_pass_z(None);
    }
    pub fn set_view(&mut self, present: bool) {
        if !present { return; } // nullptr view is ignored
        self.has_view = true;
    }
    pub fn set_render_monitor(&mut self, present: bool) {
        self.has_render_monitor = present;
    }
    pub fn set_pass_diffuse(&mut self, dims: Option<(i32, i32)>) { self.pass_diffuse = dims; }
    pub fn set_pass_z(&mut self, dims: Option<(i32, i32)>) { self.pass_z = dims; }
    pub fn set_context(&mut self) { self.context_set = true; }
    pub fn hit_view_map_cache(&mut self) -> bool {
        if !self.enable_view_map_cache { return false; }
        if self.scene_hash_matches { return self.has_view_map; }
        self.scene_hash_stored += 1;
        false
    }
    /// LoadMesh flow. `loaded` is None when the loader returned nullptr.
    /// Returns 1 on failure, 0 on success / cache hit / break.
    pub fn load_mesh(&mut self, loaded: Option<LoadedScene>, globals: &Globals) -> i32 {
        let Some(scene) = loaded else { return 1 };
        if scene.children < 1 { return 1; } // empty scene
        self.scene_num_faces += scene.num_faces_read;
        if self.break_requested { return 0; }
        if self.enable_view_map_cache {
            let _orthographic_camera = globals.orthographic();
            self.scene_hash_stored += 1; // sceneHashFunc.reset + accept
            if self.hit_view_map_cache() {
                self.clear_root_node();
                return 0;
            }
            self.has_view_map = false; // delete cached view map
        }
        self.has_winged_edge = true; // WXEdgeBuilder result
        self.list_of_models.push("Blender_models".to_string());
        self.scene_3d_bbox = scene.bbox;
        self.bbox_diag = scene.bbox.diagonal();
        self.clear_root_node();
        self.scene_num_faces = scene.retained_faces;
        if self.scene_num_faces == 0 {
            self.delete_winged_edge();
            return 1;
        }
        0
    }
    pub fn close_file(&mut self) {
        self.current_shape_id = 0; // WShape::setCurrentId(0)
        self.list_of_models.clear();
        self.clear_root_node();
        self.delete_winged_edge();
        self.delete_view_map(false);
        self.canvas_cleared += 1;
        self.set_pass_diffuse(None);
        self.set_pass_z(None);
    }
    pub fn clear_root_node(&mut self) { /* view detach + root destroy/re-ref */ }
    pub fn delete_winged_edge(&mut self) {
        self.has_winged_edge = false;
        self.grid_cleared += 1;
        self.scene_3d_bbox = BBox3::default();
        self.scene_num_faces = 0;
    }
    /// With cache enabled and `free_cache` false the view map is only
    /// cleaned; otherwise it is deleted and the stored hash invalidated.
    pub fn delete_view_map(&mut self, free_cache: bool) {
        if self.has_view_map {
            if free_cache || !self.enable_view_map_cache {
                self.has_view_map = false;
                self.prev_scene_hash = -1.0;
            } else {
                self.view_map_cleaned += 1;
            }
        }
    }
    /// Assemble detector/builder settings and run the pipeline steps in
    /// upstream order. Returns None when there is nothing to compute or
    /// the render monitor requested a break after edge detection.
    pub fn compute_view_map(&mut self, globals: &Globals, focal_length: f64,
                            aspect: f64, fovy_radian: f64, znear: f64, zfar: f64)
        -> Option<(EdgeDetectorSettings, ViewMapBuilderSettings)> {
        if self.list_of_models.is_empty() { return None; }
        self.delete_view_map(true);
        let detector = EdgeDetectorSettings {
            viewpoint: globals.viewpoint,
            orthographic: globals.orthographic(),
            ridges_and_valleys: self.compute_ridges,
            suggestive_contours: self.compute_suggestive,
            material_boundaries: self.compute_material_boundaries,
            face_smoothness: self.enable_face_smoothness,
            crease_angle: self.crease_angle,
            sphere_radius: self.sphere_radius,
            kr_derivative_epsilon: self.suggestive_contour_kr_derivative_epsilon,
        };
        if self.break_requested { return None; }
        let builder = ViewMapBuilderSettings {
            enable_qi: self.enable_qi,
            viewpoint: globals.viewpoint,
            focal_length, aspect, fovy_radian, znear, zfar,
            algo: self.visibility_algo,
            epsilon: self.epsilon,
            scene_bbox: self.scene_3d_bbox,
            scene_num_faces: self.scene_num_faces,
        };
        self.has_view_map = true;
        if self.compute_steerable_view_map { self.compute_steerable_view_map(); }
        self.reset_modified(true);
        self.delete_winged_edge();
        Some((detector, builder))
    }
    /// Upstream body is `#if 0` (soc-era Qt code): a no-op.
    pub fn compute_steerable_view_map(&mut self) {}
    pub fn save_steerable_view_map_images(&self) -> Result<(), &'static str> {
        if !self.steerable_computed {
            return Err("the Steerable ViewMap has not been computed yet");
        }
        Ok(())
    }
    /// Cycles ray_casting -> fast -> very_fast -> ray_casting; any other
    /// algorithm also falls back to ray_casting.
    pub fn toggle_visibility_algo(&mut self) {
        self.visibility_algo = match self.visibility_algo {
            VisibilityAlgo::RayCasting => VisibilityAlgo::RayCastingFast,
            VisibilityAlgo::RayCastingFast => VisibilityAlgo::RayCastingVeryFast,
            _ => VisibilityAlgo::RayCasting,
        };
    }
    pub fn set_visibility_algo(&mut self, algo: i32) {
        if let Some(a) = VisibilityAlgo::from_dna_code(algo) { self.visibility_algo = a; }
    }
    pub fn get_visibility_algo(&self) -> i32 { self.visibility_algo.dna_code() }
    pub fn set_view_map_cache(&mut self, b: bool) { self.enable_view_map_cache = b; }
    pub fn get_view_map_cache(&self) -> bool { self.enable_view_map_cache }
    pub fn set_quantitative_invisibility(&mut self, b: bool) { self.enable_qi = b; }
    pub fn get_quantitative_invisibility(&self) -> bool { self.enable_qi }
    pub fn set_face_smoothness(&mut self, b: bool) { self.enable_face_smoothness = b; }
    pub fn get_face_smoothness(&self) -> bool { self.enable_face_smoothness }
    pub fn set_compute_ridges_and_valleys_flag(&mut self, b: bool) { self.compute_ridges = b; }
    pub fn get_compute_ridges_and_valleys_flag(&self) -> bool { self.compute_ridges }
    pub fn set_compute_suggestive_contours_flag(&mut self, b: bool) {
        self.compute_suggestive = b;
    }
    pub fn get_compute_suggestive_contours_flag(&self) -> bool { self.compute_suggestive }
    pub fn set_compute_material_boundaries_flag(&mut self, b: bool) {
        self.compute_material_boundaries = b;
    }
    pub fn get_compute_material_boundaries_flag(&self) -> bool {
        self.compute_material_boundaries
    }
    pub fn set_compute_steerable_view_map_flag(&mut self, b: bool) {
        self.compute_steerable_view_map = b;
    }
    pub fn get_compute_steerable_view_map_flag(&self) -> bool {
        self.compute_steerable_view_map
    }
    /// Draw strokes; 0 when there is no view map. Afterwards modified
    /// flags reset and the view map is deleted (cache rules apply).
    pub fn draw_strokes(&mut self) -> i32 {
        if !self.has_view_map { return 0; }
        let count = self.canvas_stroke_count;
        self.reset_modified(false);
        self.delete_view_map(false);
        count
    }
    pub fn reset_render_count(&mut self) { self.render_count = 0; }
    /// RenderStrokes: bumps the render count for the new renderer; when
    /// `render` is false no scene is generated (0 objects).
    pub fn render_strokes(&mut self, render: bool, generated_objects: i32) -> i32 {
        self.render_count += 1;
        if render { generated_objects } else { 0 }
    }
    /// File-backed module: rejected unless the name ends in ".py".
    pub fn insert_style_module_file(&mut self, index: usize, file_name: &str) -> bool {
        if !file_name.ends_with(".py") { return false; }
        self.insert_slot(index, file_name);
        true
    }
    pub fn insert_style_module_buffer(&mut self, index: usize, name: &str) {
        self.insert_slot(index, name);
    }
    pub fn insert_style_module_text(&mut self, index: usize, name: &str) {
        self.insert_slot(index, name);
    }
    fn insert_slot(&mut self, index: usize, name: &str) {
        let at = index.min(self.style_modules.len());
        self.style_modules.insert(at, StyleModuleSlot {
            name: name.to_string(), displayed: true, modified: false });
    }
    /// Empty upstream.
    pub fn add_style_module(&mut self, _file_name: &str) {}
    pub fn remove_style_module(&mut self, index: usize) {
        if index < self.style_modules.len() { self.style_modules.remove(index); }
    }
    pub fn clear(&mut self) { self.style_modules.clear(); self.canvas_cleared += 1; }
    pub fn reload_style_module(&mut self, index: usize, file_name: &str) {
        if index < self.style_modules.len() {
            self.style_modules[index].name = file_name.to_string();
        }
    }
    pub fn swap_style_modules(&mut self, i1: usize, i2: usize) {
        if i1 < self.style_modules.len() && i2 < self.style_modules.len() {
            self.style_modules.swap(i1, i2);
        }
    }
    pub fn toggle_layer(&mut self, index: usize, display: bool) {
        if let Some(m) = self.style_modules.get_mut(index) { m.displayed = display; }
    }
    /// Marking a module modified also marks every causal (later) module.
    pub fn set_modified(&mut self, index: usize, modified: bool) {
        if let Some(m) = self.style_modules.get_mut(index) { m.modified = modified; }
        self.update_causal_style_modules(index + 1);
    }
    pub fn update_causal_style_modules(&mut self, index: usize) {
        for m in self.style_modules.iter_mut().skip(index) { m.modified = true; }
    }
    pub fn reset_modified(&mut self, modified: bool) {
        for m in &mut self.style_modules { m.modified = modified; }
    }
    /// BuildRep material: diffuse (1, 1, 0.3, 1) yellow.
    pub fn build_rep_material() -> [f32; 4] { [1.0, 1.0, 0.3, 1.0] }
    pub fn toggle_edge_tesselation_nature(&mut self, nature_bit: u16) {
        self.edge_tesselation_nature ^= nature_bit;
        // upstream then recomputes the view map
    }
    /// Empty setters; getters return "." upstream.
    pub fn set_models_dir(&mut self, _dir: &str) {}
    pub fn get_models_dir(&self) -> &str { "." }
    pub fn set_modules_dir(&mut self, _dir: &str) {}
    pub fn get_modules_dir(&self) -> &str { "." }
    pub fn reset_interpreter(&mut self) { self.interpreter_resets += 1; }
    /// Density curves: (orientations+1) x pyramid-levels samples and the
    /// transposed direction curves; empty when there are no levels.
    pub fn display_density_curves(
        &self, orientations: usize, levels: usize,
        sample: impl Fn(usize, usize) -> f64) -> (Vec<Vec<[f64; 3]>>, Vec<Vec<[f64; 3]>>) {
        if levels == 0 { return (Vec::new(), Vec::new()); }
        let curves = (0..orientations + 1).map(|i|
            (0..levels).map(|j| [j as f64, sample(i, j), 0.0]).collect()).collect();
        let direction = (0..levels).map(|i|
            (0..orientations + 1).map(|j| [j as f64, sample(j, i), 0.0]).collect()).collect();
        (curves, direction)
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn defaults_and_options() {
        let c = Controller::new("/patterns/", "/models/");
        assert_eq!(c.patterns_path, "/patterns/");
        assert_eq!(c.brushes_path, "/models/"); // upstream quirk
        assert_eq!(c.edge_tesselation_nature, 7);
        assert_eq!(c.get_visibility_algo(), 5);
        assert!(c.get_quantitative_invisibility());
        assert!(!c.get_compute_steerable_view_map_flag()); }
    #[test] fn load_mesh_outcomes() {
        let g = Globals::default();
        let mut c = Controller::default();
        assert_eq!(c.load_mesh(None, &g), 1);
        let empty = LoadedScene { children: 0, num_faces_read: 0,
            bbox: BBox3::default(), retained_faces: 0 };
        assert_eq!(c.load_mesh(Some(empty), &g), 1);
        let scene = LoadedScene { children: 1, num_faces_read: 10,
            bbox: BBox3 { min: [0.0; 3], max: [3.0, 4.0, 0.0] }, retained_faces: 8 };
        assert_eq!(c.load_mesh(Some(scene), &g), 0);
        assert_eq!(c.scene_num_faces, 8);
        assert!((c.bbox_diag - 5.0).abs() < 1e-12);
        assert_eq!(c.list_of_models, vec!["Blender_models"]); }
    #[test] fn view_map_and_strokes() {
        let g = Globals::default();
        let mut c = Controller::default();
        assert!(c.compute_view_map(&g, 1.0, 1.0, 0.5, 0.1, 10.0).is_none());
        c.list_of_models.push("Blender_models".into());
        let (det, bld) = c.compute_view_map(&g, 1.0, 1.0, 0.5, 0.1, 10.0).unwrap();
        assert_eq!(det.crease_angle, 134.43);
        assert!(det.ridges_and_valleys && !det.face_smoothness);
        assert_eq!(bld.epsilon, 1.0e-6);
        assert!(c.has_view_map && !c.has_winged_edge);
        c.canvas_stroke_count = 42;
        assert_eq!(c.draw_strokes(), 42);
        assert!(!c.has_view_map); // cache disabled: deleted
        assert_eq!(c.draw_strokes(), 0); }
    #[test] fn cache_and_algo_cycle() {
        let mut c = Controller::default();
        assert!(!c.hit_view_map_cache());
        c.set_view_map_cache(true);
        c.has_view_map = true;
        c.delete_view_map(false);
        assert!(c.has_view_map && c.view_map_cleaned == 1);
        c.delete_view_map(true);
        assert!(!c.has_view_map && c.prev_scene_hash == -1.0);
        c.set_visibility_algo(1);
        c.toggle_visibility_algo(); assert_eq!(c.get_visibility_algo(), 2);
        c.toggle_visibility_algo(); assert_eq!(c.get_visibility_algo(), 3);
        c.toggle_visibility_algo(); assert_eq!(c.get_visibility_algo(), 1);
        c.set_visibility_algo(7);
        c.toggle_visibility_algo(); assert_eq!(c.get_visibility_algo(), 1); }
    #[test] fn style_modules() {
        let mut c = Controller::default();
        assert!(!c.insert_style_module_file(0, "mod.txt"));
        assert!(c.insert_style_module_file(0, "a.py"));
        c.insert_style_module_buffer(1, "b");
        c.insert_style_module_text(2, "c");
        c.set_modified(0, true);
        assert!(c.style_modules.iter().all(|m| m.modified));
        c.reset_modified(false);
        c.swap_style_modules(0, 2);
        assert_eq!(c.style_modules[0].name, "c");
        c.toggle_layer(1, false);
        assert!(!c.style_modules[1].displayed);
        c.remove_style_module(1);
        assert_eq!(c.style_modules.len(), 2);
        assert_eq!(c.render_strokes(true, 5), 5);
        assert_eq!(c.render_strokes(false, 5), 0);
        assert_eq!(c.render_count, 2);
        c.reset_render_count();
        assert_eq!(c.render_count, 0); } }
