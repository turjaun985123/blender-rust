//! Builder configuration: viewpoint/transform state, algorithm choices and
//! id counters used while constructing a view map.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/ViewMapBuilder.h";
pub const ORIGINAL_LINES: u32 = 268;
pub const STATUS: &str = "written-partial: progress-bar/render-monitor/grid collaborators represented as plain state flags and counters";
pub type Vec3 = [f64; 3];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum IntersectionAlgo { SweepLine = 0 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VisibilityAlgo {
    RayCasting = 0,
    RayCastingFast = 1,
    RayCastingVeryFast = 2,
    RayCastingCulledAdaptiveTraditional = 3,
    RayCastingAdaptiveTraditional = 4,
    RayCastingCulledAdaptiveCumulative = 5,
    RayCastingAdaptiveCumulative = 6,
}
impl VisibilityAlgo {
    pub fn is_adaptive(self) -> bool { (self as i32) >= 3 }
    pub fn is_culled(self) -> bool {
        matches!(self, Self::RayCastingCulledAdaptiveTraditional
            | Self::RayCastingCulledAdaptiveCumulative)
    }
    pub fn is_cumulative(self) -> bool {
        matches!(self, Self::RayCastingCulledAdaptiveCumulative
            | Self::RayCastingAdaptiveCumulative)
    }
}
#[derive(Clone, Debug)]
pub struct ViewMapBuilder {
    pub viewpoint: Vec3,
    pub orthographic_projection: bool,
    pub enable_qi: bool,
    pub epsilon: f64,
    pub current_id: i32,
    pub current_f_id: i32,
    pub current_svertex_id: i32,
    pub model_view: [[f64; 4]; 4],
    pub projection: [[f64; 4]; 4],
    pub viewport: [i32; 4],
    pub focal_length: f64,
    pub znear: f64,
    pub zfar: f64,
    pub has_grid: bool,
    pub progress: f64,
    pub break_requested: bool,
}
impl Default for ViewMapBuilder {
    fn default() -> Self {
        Self { viewpoint: [0.0; 3], orthographic_projection: false, enable_qi: true,
            epsilon: 1.0e-6, current_id: 1, current_f_id: 0, current_svertex_id: 0,
            model_view: [[0.0; 4]; 4], projection: [[0.0; 4]; 4], viewport: [0; 4],
            focal_length: 0.0, znear: 0.0, zfar: 0.0, has_grid: false,
            progress: 0.0, break_requested: false }
    }
}
impl ViewMapBuilder {
    pub fn new() -> Self { Self::default() }
    pub fn set_viewpoint(&mut self, vp: Vec3) { self.viewpoint = vp; }
    /// Orthographic iff projection[3][3] != 0, as upstream tests it.
    pub fn set_transform(&mut self, model_view: [[f64; 4]; 4], projection: [[f64; 4]; 4],
        viewport: [i32; 4], focal_length: f64) {
        self.orthographic_projection = projection[3][3] != 0.0;
        self.model_view = model_view; self.projection = projection;
        self.viewport = viewport; self.focal_length = focal_length;
    }
    pub fn set_frustum(&mut self, znear: f64, zfar: f64) { self.znear = znear; self.zfar = zfar; }
    pub fn next_id(&mut self) -> i32 { let id = self.current_id; self.current_id += 1; id }
    pub fn next_f_id(&mut self) -> i32 { let id = self.current_f_id; self.current_f_id += 1; id }
    pub fn next_svertex_id(&mut self) -> i32 {
        let id = self.current_svertex_id; self.current_svertex_id += 1; id
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_match_header() {
        let b = ViewMapBuilder::new();
        assert_eq!((b.current_id, b.current_f_id, b.current_svertex_id), (1, 0, 0));
        assert!(b.enable_qi);
    }
    #[test]
    fn orthographic_detection_and_algo_classes() {
        let mut b = ViewMapBuilder::new();
        let mut proj = [[0.0; 4]; 4]; proj[3][3] = 1.0;
        b.set_transform([[0.0; 4]; 4], proj, [0, 0, 800, 600], 35.0);
        assert!(b.orthographic_projection);
        assert!(VisibilityAlgo::RayCastingCulledAdaptiveCumulative.is_culled());
        assert!(VisibilityAlgo::RayCastingAdaptiveCumulative.is_cumulative());
        assert!(!VisibilityAlgo::RayCastingFast.is_adaptive());
        assert_eq!(IntersectionAlgo::SweepLine as i32, 0);
    }
}
