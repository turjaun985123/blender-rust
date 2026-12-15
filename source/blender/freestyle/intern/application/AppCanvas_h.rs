//! AppCanvas.h: canvas bound to an AppView plus diffuse/Z render passes.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/application/AppCanvas.h";
pub const ORIGINAL_LINES: u32 = 82;
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BBox2i { pub min: [i32; 2], pub max: [i32; 2] }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BBox3 { pub min: [f64; 3], pub max: [f64; 3] }
/// Viewer stand-in carrying the values AppCanvas forwards to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AppView {
    pub width: i32,
    pub height: i32,
    pub border: BBox2i,
    pub thickness: f32,
    pub scene_bbox: BBox3,
}
impl Default for AppView {
    fn default() -> Self { Self { width: 0, height: 0, border: BBox2i::default(),
        thickness: 1.0, scene_bbox: BBox3::default() } }
}
/// One render pass buffer (`_pass_diffuse` / `_pass_z` upstream: raw
/// pointer + dimensions; owned here).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PassBuffer {
    pub buf: Option<Vec<f32>>,
    pub width: i32,
    pub height: i32,
}
impl PassBuffer {
    pub fn set(&mut self, buf: Option<Vec<f32>>, width: i32, height: i32) {
        self.buf = buf; self.width = width; self.height = height;
    }
}
/// Style-module layer state used by postDraw thickness scaling.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Layer { pub displayed: bool, pub present: bool, pub thickness_scale: f32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AppCanvas {
    pub viewer: Option<AppView>,
    pub maps_path: String,
    pub basic: bool,
    pub layers: Vec<Layer>,
    pub pass_diffuse: PassBuffer,
    pub pass_z: PassBuffer,
    pub erased: u32,
    pub pre_draws: u32,
    pub post_draws: u32,
}
impl AppCanvas {
    pub fn new(maps_dir: &str) -> Self {
        Self { maps_path: maps_dir.to_string(), ..Self::default() }
    }
    pub fn with_viewer(viewer: AppView) -> Self {
        Self { viewer: Some(viewer), ..Self::default() }
    }
    pub fn set_viewer(&mut self, viewer: Option<AppView>) { self.viewer = viewer; }
    pub fn viewer(&self) -> Option<&AppView> { self.viewer.as_ref() }
    pub fn set_pass_diffuse(&mut self, buf: Option<Vec<f32>>, width: i32, height: i32) {
        self.pass_diffuse.set(buf, width, height);
    }
    pub fn set_pass_z(&mut self, buf: Option<Vec<f32>>, width: i32, height: i32) {
        self.pass_z.set(buf, width, height);
    }
    // Forwarded viewer queries (upstream dereferences _pViewer directly).
    pub fn width(&self) -> i32 { self.viewer.map(|v| v.width).unwrap_or(0) }
    pub fn height(&self) -> i32 { self.viewer.map(|v| v.height).unwrap_or(0) }
    pub fn border(&self) -> BBox2i { self.viewer.map(|v| v.border).unwrap_or_default() }
    pub fn thickness(&self) -> f32 { self.viewer.map(|v| v.thickness).unwrap_or(1.0) }
    pub fn scene_3d_bbox(&self) -> BBox3 {
        self.viewer.map(|v| v.scene_bbox).unwrap_or_default()
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn forwarding_and_passes() {
        let mut c = AppCanvas::new("/maps/");
        assert_eq!(c.maps_path, "/maps/");
        assert_eq!(c.width(), 0);
        c.set_viewer(Some(AppView { width: 640, height: 480, thickness: 1.5,
            border: BBox2i { min: [0, 0], max: [640, 480] }, ..AppView::default() }));
        assert_eq!((c.width(), c.height()), (640, 480));
        assert_eq!(c.thickness(), 1.5);
        c.set_pass_z(Some(vec![0.5; 4]), 2, 2);
        assert_eq!(c.pass_z.width, 2);
        c.set_pass_z(None, 0, 0);
        assert!(c.pass_z.buf.is_none()); } }
