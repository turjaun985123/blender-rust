//! AppView.cpp: construction, camera distances and frustum extents.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/application/AppView.cpp";
pub const ORIGINAL_LINES: u32 = 161;
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BBox3 { pub min: [f64; 3], pub max: [f64; 3] }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawingStyle { Lines, Filled }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeGroup { pub children: usize, pub bbox: BBox3, pub destroyed: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct NodeDrawingStyle {
    pub node: NodeGroup, pub style: DrawingStyle,
    pub lighting_enabled: bool, pub line_width: f32, pub point_size: f32,
}
impl Default for NodeDrawingStyle {
    fn default() -> Self { Self { node: NodeGroup::default(), style: DrawingStyle::Filled,
        lighting_enabled: true, line_width: 1.0, point_size: 1.0 } }
}
fn norm(v: [f64; 3]) -> f64 { (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt() }
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
/// The 8 bbox corners, in upstream w1..w8 order.
fn corners(b: BBox3) -> [[f64; 3]; 8] {
    let (u, v) = (b.min, b.max);
    [[u[0], u[1], u[2]], [v[0], u[1], u[2]], [u[0], v[1], u[2]], [v[0], v[1], u[2]],
     [u[0], u[1], v[2]], [v[0], u[1], v[2]], [u[0], v[1], v[2]], [v[0], v[1], v[2]]]
}
#[derive(Clone, Debug, PartialEq)]
pub struct AppView {
    pub fovy: f32,
    pub root_node: NodeGroup,
    pub model_root: NodeDrawingStyle,
    pub silhouette_root: NodeDrawingStyle,
    pub debug_root: NodeDrawingStyle,
    pub light: NodeGroup,
    pub node_2d: NodeGroup,
    pub selection_node_2d: NodeDrawingStyle,
    min_bbox: f64, max_bbox: f64, max_abs: f64, min_abs: f64,
    /// Camera viewpoint (g_freestyle.viewpoint upstream).
    pub viewpoint: [f64; 3],
}
impl Default for AppView { fn default() -> Self { Self::new() } }
impl AppView {
    pub fn new() -> Self {
        let mut v = Self {
            fovy: 30.0f32.to_radians(), // DEG2RADF(30.0f)
            root_node: NodeGroup::default(),
            model_root: NodeDrawingStyle::default(),
            silhouette_root: NodeDrawingStyle::default(),
            debug_root: NodeDrawingStyle::default(),
            light: NodeGroup::default(),
            node_2d: NodeGroup::default(),
            selection_node_2d: NodeDrawingStyle::default(),
            min_bbox: 0.0, max_bbox: 0.0, max_abs: 0.0, min_abs: 0.0,
            viewpoint: [0.0; 3],
        };
        v.root_node.children = 1; // model root
        v.silhouette_root.style = DrawingStyle::Lines;
        v.silhouette_root.lighting_enabled = false;
        v.silhouette_root.line_width = 2.0;
        v.silhouette_root.point_size = 3.0;
        v.root_node.children += 1;
        v.debug_root.style = DrawingStyle::Lines;
        v.debug_root.lighting_enabled = false;
        v.debug_root.line_width = 1.0;
        v.root_node.children += 1;
        let b = v.model_root.node.bbox;
        v.min_bbox = b.min[0].min(b.min[1]).min(b.min[2]);
        v.max_bbox = b.max[0].max(b.max[1]).max(b.max[2]);
        v.max_abs = v.min_bbox.abs().max(v.max_bbox.abs());
        v.min_abs = v.min_bbox.abs().min(v.max_bbox.abs());
        v.selection_node_2d.lighting_enabled = false;
        v.selection_node_2d.style = DrawingStyle::Lines;
        v.selection_node_2d.line_width = 5.0;
        v.node_2d.children = 1;
        v.light.children = 1; // one NodeLight
        v
    }
    /// Destructor destroys the light group.
    pub fn destroy(&mut self) { self.light.destroyed = true; self.light.children = 0; }
    pub fn set_model_bbox(&mut self, bbox: BBox3) {
        self.model_root.node.bbox = bbox;
        self.min_bbox = bbox.min[0].min(bbox.min[1]).min(bbox.min[2]);
        self.max_bbox = bbox.max[0].max(bbox.max[1]).max(bbox.max[2]);
        self.max_abs = self.min_bbox.abs().max(self.max_bbox.abs());
        self.min_abs = self.min_bbox.abs().min(self.max_bbox.abs());
    }
    pub fn max_abs(&self) -> f64 { self.max_abs }
    /// |viewpoint - bbox center|.
    pub fn distance_to_scene_center(&self) -> f64 {
        let b = self.model_root.node.bbox;
        let center = [0.5 * (b.min[0] + b.max[0]), 0.5 * (b.min[1] + b.max[1]),
                      0.5 * (b.min[2] + b.max[2])];
        norm(sub(self.viewpoint, center))
    }
    /// Nearest bbox-corner distance to the camera, floored at 0.001.
    pub fn znear(&self) -> f64 {
        let d = corners(self.model_root.node.bbox).iter()
            .map(|w| norm(sub(*w, self.viewpoint)))
            .fold(f64::INFINITY, f64::min);
        d.max(0.001)
    }
    /// Farthest bbox-corner distance to the camera.
    pub fn zfar(&self) -> f64 {
        corners(self.model_root.node.bbox).iter()
            .map(|w| norm(sub(*w, self.viewpoint)))
            .fold(0.0, f64::max)
    }
    /// max(0.1, -2*maxAbs + distance to scene center).
    pub fn focal_length(&self) -> f64 {
        0.1f64.max(-2.0 * self.max_abs + self.distance_to_scene_center())
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn construction() {
        let v = AppView::new();
        assert!((v.fovy - 30.0f32.to_radians()).abs() < 1e-7);
        assert_eq!(v.root_node.children, 3);
        assert_eq!(v.silhouette_root.line_width, 2.0);
        assert_eq!(v.debug_root.line_width, 1.0);
        assert!(!v.selection_node_2d.lighting_enabled); }
    #[test] fn distances() {
        let mut v = AppView::new();
        v.set_model_bbox(BBox3 { min: [-1.0; 3], max: [1.0; 3] });
        v.viewpoint = [0.0, 0.0, 10.0];
        assert!((v.distance_to_scene_center() - 10.0).abs() < 1e-12);
        assert!((v.znear() - (1.0f64 + 1.0 + 81.0).sqrt()).abs() < 1e-12);
        assert!((v.zfar() - (1.0f64 + 1.0 + 121.0).sqrt()).abs() < 1e-12);
        assert!((v.focal_length() - 8.0).abs() < 1e-12); // -2*1 + 10
        v.viewpoint = [0.0; 3]; // inside: focal floors at 0.1
        assert_eq!(v.focal_length(), 0.1); } }
