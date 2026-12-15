//! Paint brush cursor overlay: texture snapshot cache, overlay choice,
//! rake/anchored state and a draw-plan instead of GPU submission.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/paint_cursor.cc";
pub const ORIGINAL_LINES: u32 = 1313;
pub const STATUS: &str = "written-partial: GPU texture upload/drawing, ViewContext raycast, DNA brush/paint access";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaintMode { #[default] Invalid, Sculpt, Vertex, Weight, Texture, CurvesSculpt, GreasePencil }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CursorType { Curve, #[default] Cursor2D, Cursor3D }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TexSnapshot {
    pub brush_id: u64, pub texture_id: u64, pub zoom_bits: u32,
    pub color: bool, pub primary: bool, pub width: u32, pub height: u32,
    pub pixels: Vec<f32>,
}
impl TexSnapshot {
    pub fn same_tex_snap(&self, brush_id: u64, texture_id: u64, zoom: f32, color: bool, primary: bool) -> bool {
        self.brush_id == brush_id && self.texture_id == texture_id
            && self.zoom_bits == zoom.to_bits() && self.color == color && self.primary == primary
    }
}
pub fn make_tex_snap(brush_id: u64, texture_id: u64, zoom: f32, color: bool, primary: bool,
                     width: u32, height: u32, pixels: Vec<f32>) -> TexSnapshot {
    TexSnapshot { brush_id, texture_id, zoom_bits: zoom.to_bits(), color, primary, width, height, pixels }
}
#[derive(Clone, Debug, Default)]
pub struct LoadTexData { pub snapshot: Option<TexSnapshot>, pub loaded: bool }
impl LoadTexData {
    /// Synchronous stand-in for the threaded load task callback.
    pub fn load_tex(&mut self, snap: TexSnapshot) -> bool {
        let changed = self.snapshot.as_ref().map_or(true, |s| !s.same_tex_snap(
            snap.brush_id, snap.texture_id, f32::from_bits(snap.zoom_bits), snap.color, snap.primary));
        if changed { self.snapshot = Some(snap); self.loaded = true; }
        changed
    }
    pub fn load_tex_cursor(&mut self, brush_id: u64, texture_id: u64, zoom: f32) -> bool {
        self.load_tex(make_tex_snap(brush_id, texture_id, zoom, false, true, 0, 0, Vec::new()))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BrushCursorState {
    pub mode: PaintMode, pub has_brush: bool, pub is_brush_active: bool,
    pub is_stroke_active: bool, pub navigating_3d: bool, pub cursor_enabled: bool,
    pub over_mesh: bool, pub use_curve: bool, pub anchored: bool,
    pub rake_angle: f32, pub last_mouse: [f32; 2], pub anchored_location: [f32; 3],
    pub location: [f32; 3], pub normal: [f32; 3], pub radius: f32,
    pub outline_alpha: f32, pub alpha_overlay_enabled: bool, pub tex_overlay_enabled: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CursorDrawPlan {
    pub cursor_type: CursorType, pub draw_tex_overlay: bool, pub draw_cursor_overlay: bool,
    pub draw_alpha_overlay: bool, pub draw_curve_cursor: bool, pub mouse_cursor_hidden: bool,
    pub radius: f32, pub rake_angle: f32, pub location: [f32; 3],
}
pub fn paint_use_2d_cursor(mode: PaintMode, space_is_2d: bool) -> bool {
    space_is_2d || matches!(mode, PaintMode::Texture | PaintMode::GreasePencil)
}
pub fn paint_cursor_is_3d_view_navigating(s: &BrushCursorState) -> bool { s.navigating_3d }
pub fn paint_cursor_is_brush_cursor_enabled(s: &BrushCursorState) -> bool {
    s.cursor_enabled && s.has_brush && s.is_brush_active && !s.navigating_3d
}
pub fn paint_cursor_update_rake_rotation(s: &mut BrushCursorState, mouse: [f32; 2]) {
    let d = [mouse[0] - s.last_mouse[0], mouse[1] - s.last_mouse[1]];
    if d[0] * d[0] + d[1] * d[1] > 1.0 { s.rake_angle = d[1].atan2(d[0]); }
    s.last_mouse = mouse;
}
pub fn paint_cursor_update_anchored_location(s: &mut BrushCursorState) {
    if s.anchored && !s.is_stroke_active { s.anchored_location = s.location; }
}
pub fn paint_draw_tex_overlay(s: &BrushCursorState, has_snapshot: bool) -> bool {
    paint_cursor_is_brush_cursor_enabled(s) && s.tex_overlay_enabled && has_snapshot
}
pub fn paint_draw_cursor_overlay(s: &BrushCursorState) -> bool {
    paint_cursor_is_brush_cursor_enabled(s) && s.radius > 0.0
}
pub fn paint_draw_alpha_overlay(s: &BrushCursorState) -> bool {
    paint_cursor_is_brush_cursor_enabled(s) && s.alpha_overlay_enabled
}
/// Context-init + setup + draw, collapsed into a pure plan builder.
pub fn paint_draw_cursor(s: &BrushCursorState, space_is_2d: bool, has_snapshot: bool) -> CursorDrawPlan {
    if !paint_cursor_is_brush_cursor_enabled(s) { return CursorDrawPlan::default(); }
    let cursor_type = if s.use_curve { CursorType::Curve }
        else if paint_use_2d_cursor(s.mode, space_is_2d) { CursorType::Cursor2D }
        else { CursorType::Cursor3D };
    CursorDrawPlan {
        cursor_type,
        draw_tex_overlay: paint_draw_tex_overlay(s, has_snapshot),
        draw_cursor_overlay: paint_draw_cursor_overlay(s),
        draw_alpha_overlay: paint_draw_alpha_overlay(s),
        draw_curve_cursor: s.use_curve,
        mouse_cursor_hidden: true,
        radius: s.radius, rake_angle: s.rake_angle, location: s.location,
    }
}
#[derive(Clone, Debug, Default)]
pub struct PaintCursorRegistration { pub started: bool, pub poll_name: Option<&'static str> }
pub fn ed_paint_cursor_start(reg: &mut PaintCursorRegistration, poll_name: &'static str) {
    reg.started = true; reg.poll_name = Some(poll_name);
}
#[cfg(test)]
mod tests {
    use super::*;
    fn active() -> BrushCursorState {
        BrushCursorState { mode: PaintMode::Sculpt, has_brush: true, is_brush_active: true,
            cursor_enabled: true, radius: 25.0, ..Default::default() }
    }
    #[test] fn snapshot_identity() {
        let s = make_tex_snap(1, 2, 1.5, true, true, 4, 4, vec![]);
        assert!(s.same_tex_snap(1, 2, 1.5, true, true));
        assert!(!s.same_tex_snap(1, 2, 2.0, true, true));
    }
    #[test] fn navigating_suppresses_cursor() {
        let mut s = active(); s.navigating_3d = true;
        assert!(!paint_draw_cursor(&s, false, true).mouse_cursor_hidden);
    }
    #[test] fn plan_3d_and_rake() {
        let mut s = active(); paint_cursor_update_rake_rotation(&mut s, [10.0, 0.0]);
        let p = paint_draw_cursor(&s, false, false);
        assert_eq!(p.cursor_type, CursorType::Cursor3D); assert!(p.draw_cursor_overlay);
    }
}
