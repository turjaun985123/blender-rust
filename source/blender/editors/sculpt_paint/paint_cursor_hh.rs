//! Paint cursor overlay context (editor stand-ins, no GPU drawing).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/paint_cursor.hh";
pub const ORIGINAL_LINES: u32 = 95;
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaintCursorDrawingType { Curve, #[default] Cursor2D, Cursor3D }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaintMode { #[default] Invalid, Sculpt, Vertex, Weight, Texture, CurvesSculpt, GreasePencil }
/// Opaque editor object identifiers replacing raw context pointers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EditorIds {
    pub region: Option<u64>, pub window: Option<u64>, pub window_manager: Option<u64>,
    pub screen: Option<u64>, pub depsgraph: Option<u64>, pub scene: Option<u64>,
    pub object: Option<u64>, pub base: Option<u64>, pub unified_settings: Option<u64>,
    pub brush: Option<u64>, pub paint: Option<u64>, pub sculpt: Option<u64>,
    pub sculpt_session: Option<u64>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PaintCursorOverlayContext {
    pub ids: EditorIds, pub mode: PaintMode, pub prev_active_vert_index: i32,
    pub is_brush_active: bool, pub is_stroke_active: bool, pub is_cursor_over_mesh: bool,
    pub radius: f32, pub location: [f32; 3], pub scene_space_location: [f32; 3],
    pub normal: [f32; 3], pub outline_col: [f32; 3], pub outline_alpha: f32,
    pub pos_attribute: u32, pub cursor_type: PaintCursorDrawingType,
    pub alpha_overlay_drawn: bool, pub zoomx: f32, pub mval: [i32; 2],
    pub translation: [f32; 2], pub tilt: [f32; 2], pub final_radius: f32, pub pixel_radius: i32,
}
impl PaintCursorOverlayContext {
    pub fn new() -> Self { Self { prev_active_vert_index: -1, ..Self::default() } }
    pub fn has_brush(&self) -> bool { self.ids.brush.is_some() }
    pub fn can_draw(&self) -> bool { self.is_brush_active && self.has_brush() && self.mode != PaintMode::Invalid }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorDrawKind { GreasePencil, MeshActive, MeshInactive, None }
pub fn grease_pencil_cursor_draw(ctx: &PaintCursorOverlayContext) -> CursorDrawKind {
    if ctx.can_draw() { CursorDrawKind::GreasePencil } else { CursorDrawKind::None }
}
pub fn mesh_cursor_update_and_init(ctx: &mut PaintCursorOverlayContext, over_mesh: bool, radius: f32) {
    ctx.is_cursor_over_mesh = over_mesh; ctx.radius = radius.max(0.0);
    ctx.final_radius = ctx.radius * ctx.zoomx.abs().max(f32::EPSILON);
    ctx.pixel_radius = ctx.final_radius.round() as i32;
}
pub fn mesh_cursor_active_draw(ctx: &PaintCursorOverlayContext) -> CursorDrawKind {
    if ctx.can_draw() && ctx.is_cursor_over_mesh { CursorDrawKind::MeshActive } else { CursorDrawKind::None }
}
pub fn mesh_cursor_inactive_draw(ctx: &PaintCursorOverlayContext) -> CursorDrawKind {
    if ctx.can_draw() && !ctx.is_cursor_over_mesh { CursorDrawKind::MeshInactive } else { CursorDrawKind::None }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults_match_header() {
        let c = PaintCursorOverlayContext::new();
        assert_eq!(c.prev_active_vert_index, -1);
        assert_eq!(c.cursor_type, PaintCursorDrawingType::Cursor2D);
        assert!(!c.can_draw());
    }
    #[test] fn mesh_init_scales_radius() {
        let mut c = PaintCursorOverlayContext::new(); c.zoomx = 2.0;
        mesh_cursor_update_and_init(&mut c, true, 10.0);
        assert_eq!(c.pixel_radius, 20); assert!(c.is_cursor_over_mesh);
    }
}
