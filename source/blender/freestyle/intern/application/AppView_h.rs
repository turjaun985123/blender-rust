//! AppView.h: view state (size, border, thickness, scene bbox, fov).
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/application/AppView.h";
pub const ORIGINAL_LINES: u32 = 257;
pub const STATUS: &str = "written";
pub const MEM_TAG: &str = "Freestyle:AppView";
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BBox2i { pub min: [i32; 2], pub max: [i32; 2] }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BBox3 { pub min: [f64; 3], pub max: [f64; 3] }
/// Drawing style of a root node (NodeDrawingStyle stand-in).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawingStyle { Lines, Filled }
/// Scene-graph node stand-in: child count plus accumulated bbox.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeGroup {
    pub children: usize,
    pub bbox: BBox3,
    pub destroyed: bool,
}
impl NodeGroup {
    pub fn add_child(&mut self, child_bbox: BBox3) {
        if self.children == 0 { self.bbox = child_bbox; }
        else { for i in 0..3 {
            self.bbox.min[i] = self.bbox.min[i].min(child_bbox.min[i]);
            self.bbox.max[i] = self.bbox.max[i].max(child_bbox.max[i]); } }
        self.children += 1;
    }
    pub fn detach_children(&mut self) { self.children = 0; }
    pub fn clear_bbox(&mut self) { self.bbox = BBox3::default(); }
    pub fn destroy(&mut self) { self.destroyed = true; self.children = 0; }
}
#[derive(Clone, Debug, PartialEq)]
pub struct NodeDrawingStyle {
    pub node: NodeGroup,
    pub style: DrawingStyle,
    pub lighting_enabled: bool,
    pub line_width: f32,
    pub point_size: f32,
}
impl Default for NodeDrawingStyle {
    fn default() -> Self { Self { node: NodeGroup::default(), style: DrawingStyle::Filled,
        lighting_enabled: true, line_width: 1.0, point_size: 1.0 } }
}
fn rabs(x: f64) -> f64 { x.abs() }
#[derive(Clone, Debug, PartialEq)]
pub struct AppView {
    width: u32,
    height: u32,
    border: BBox2i,
    thickness: f32,
    fovy: f32,
    pub root_node: NodeGroup,
    pub model_root: NodeDrawingStyle,
    pub silhouette_root: NodeDrawingStyle,
    pub debug_root: NodeDrawingStyle,
    pub light: NodeGroup,
    min_bbox: f64,
    max_bbox: f64,
    max_abs: f64,
    min_abs: f64,
    pub draw_2d_scene: bool,
    pub draw_3d_scene: bool,
    pub node_2d: NodeGroup,
    pub selection_node_2d: NodeDrawingStyle,
}
impl Default for AppView { fn default() -> Self { Self::new() } }
impl AppView {
    /// Defaults from AppView.cpp: 30-degree fovy, styled silhouette/debug
    /// roots (lines, no lighting, widths 2.0/1.0, point size 3.0) and a
    /// 2D selection node (lines, no lighting, width 5.0).
    pub fn new() -> Self {
        let mut v = Self {
            width: 0, height: 0, border: BBox2i::default(), thickness: 1.0,
            fovy: 30.0f32.to_radians(),
            root_node: NodeGroup::default(),
            model_root: NodeDrawingStyle::default(),
            silhouette_root: NodeDrawingStyle::default(),
            debug_root: NodeDrawingStyle::default(),
            light: NodeGroup::default(),
            min_bbox: 0.0, max_bbox: 0.0, max_abs: 0.0, min_abs: 0.0,
            draw_2d_scene: false, draw_3d_scene: false,
            node_2d: NodeGroup::default(),
            selection_node_2d: NodeDrawingStyle::default(),
        };
        v.root_node.children = 3; // model + silhouette + debug roots
        v.silhouette_root.style = DrawingStyle::Lines;
        v.silhouette_root.lighting_enabled = false;
        v.silhouette_root.line_width = 2.0;
        v.silhouette_root.point_size = 3.0;
        v.debug_root.style = DrawingStyle::Lines;
        v.debug_root.lighting_enabled = false;
        v.debug_root.line_width = 1.0;
        v.refresh_bbox_extremes();
        v.selection_node_2d.lighting_enabled = false;
        v.selection_node_2d.style = DrawingStyle::Lines;
        v.selection_node_2d.line_width = 5.0;
        v.node_2d.children = 1;
        v.light.children = 1; // one NodeLight
        v
    }
    pub fn width(&self) -> u32 { self.width }
    pub fn height(&self) -> u32 { self.height }
    pub fn border(&self) -> BBox2i { self.border }
    pub fn thickness(&self) -> f32 { self.thickness }
    pub fn set_width(&mut self, w: u32) { self.width = w; }
    pub fn set_height(&mut self, h: u32) { self.height = h; }
    pub fn set_border(&mut self, xmin: i32, ymin: i32, xmax: i32, ymax: i32) {
        self.border = BBox2i { min: [xmin, ymin], max: [xmax, ymax] };
    }
    pub fn set_thickness(&mut self, t: f32) { self.thickness = t; }
    fn refresh_bbox_extremes(&mut self) {
        let b = self.model_root.node.bbox;
        self.min_bbox = b.min[0].min(b.min[1]).min(b.min[2]);
        self.max_bbox = b.max[0].max(b.max[1]).max(b.max[2]);
        self.max_abs = rabs(self.min_bbox).max(rabs(self.max_bbox));
        self.min_abs = rabs(self.min_bbox).min(rabs(self.max_bbox));
    }
    pub fn set_model(&mut self, model_bbox: BBox3) {
        if self.model_root.node.children != 0 {
            self.model_root.node.detach_children();
            self.model_root.node.clear_bbox();
        }
        self.add_model(model_bbox);
    }
    pub fn add_model(&mut self, model_bbox: BBox3) {
        self.model_root.node.add_child(model_bbox);
        self.refresh_bbox_extremes();
    }
    pub fn add_silhouette(&mut self, bbox: BBox3) {
        self.silhouette_root.node.add_child(bbox);
    }
    /// Upstream no-ops (empty bodies).
    pub fn add_2d_silhouette(&mut self) {}
    pub fn add_2d_visible_silhouette(&mut self) {}
    pub fn set_debug(&mut self, bbox: BBox3) {
        if self.debug_root.node.children != 0 {
            self.debug_root.node.detach_children();
            self.debug_root.node.clear_bbox();
        }
        self.add_debug(bbox);
    }
    pub fn add_debug(&mut self, bbox: BBox3) { self.debug_root.node.add_child(bbox); }
    pub fn detach_model_child(&mut self, remaining_bbox: BBox3) {
        self.model_root.node.children = self.model_root.node.children.saturating_sub(1);
        self.model_root.node.bbox = remaining_bbox;
        self.refresh_bbox_extremes();
    }
    pub fn detach_model(&mut self) {
        self.model_root.node.detach_children();
        self.model_root.node.clear_bbox();
    }
    pub fn detach_silhouette(&mut self) {
        self.silhouette_root.node.detach_children();
        self.selection_node_2d.node.destroy();
    }
    pub fn detach_visible_silhouette(&mut self) { self.selection_node_2d.node.destroy(); }
    pub fn detach_debug(&mut self) { self.debug_root.node.detach_children(); }
    pub fn aspect(&self) -> f64 { self.width as f64 / self.height as f64 }
    /// fovy from horizontal fov: 2*atan(tan(hfov/2)/aspect).
    pub fn set_horizontal_fov(&mut self, hfov: f32) {
        self.fovy = (2.0 * ((hfov / 2.0).tan() as f64 / self.aspect()).atan()) as f32;
    }
    pub fn fovy_radian(&self) -> f32 { self.fovy }
    pub fn fovy_degrees(&self) -> f32 { self.fovy * 180.0 / std::f32::consts::PI }
    pub fn scene_3d_bbox(&self) -> BBox3 { self.model_root.node.bbox }
    pub fn min_abs(&self) -> f64 { self.min_abs }
    pub fn max_abs(&self) -> f64 { self.max_abs }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn defaults_and_fov() {
        let mut v = AppView::new();
        assert!((v.fovy_degrees() - 30.0).abs() < 1e-4);
        assert_eq!(v.silhouette_root.line_width, 2.0);
        assert_eq!(v.silhouette_root.point_size, 3.0);
        assert_eq!(v.debug_root.line_width, 1.0);
        assert_eq!(v.selection_node_2d.line_width, 5.0);
        v.set_width(800); v.set_height(600);
        assert!((v.aspect() - 4.0 / 3.0).abs() < 1e-12);
        v.set_horizontal_fov(60.0f32.to_radians());
        let expect = 2.0 * ((30.0f32.to_radians().tan() as f64) / (4.0 / 3.0)).atan();
        assert!((v.fovy_radian() as f64 - expect).abs() < 1e-6); }
    #[test] fn model_bbox_extremes() {
        let mut v = AppView::new();
        v.set_model(BBox3 { min: [-2.0, 0.0, 1.0], max: [3.0, 4.0, 5.0] });
        assert_eq!(v.max_abs(), 5.0);
        assert_eq!(v.min_abs(), 2.0);
        v.detach_model();
        assert_eq!(v.model_root.node.children, 0); } }
