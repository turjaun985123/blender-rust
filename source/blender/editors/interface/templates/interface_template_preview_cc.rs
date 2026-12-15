//! Interface template: `interface_template_preview.cc` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_template_preview.cc";
pub const ORIGINAL_LINES: u32 = 268;
pub const STATUS: &str = "written-partial: preview render job and button drawing omitted; preview-id derivation, region preview registry, dirty tagging and height clamping implemented over stand-ins";

//! ID preview template (material/texture/light/world/line-style).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewIdKind { Material, Texture, Light, World, LineStyle, Other }
impl PreviewIdKind {
    pub fn type_name(self) -> &'static str { match self {
        Self::Material=>"Material", Self::Texture=>"Texture", Self::Light=>"Light",
        Self::World=>"World", Self::LineStyle=>"LineStyle", Self::Other=>"ID" } }
    pub fn supported(self) -> bool { self != Self::Other }
}
pub const DEFAULT_HEIGHT_UNITS: f32 = 7.6;
pub const MIN_HEIGHT_UNITS: f32 = 1.0;
pub const MAX_HEIGHT_UNITS: f32 = 50.0;
#[derive(Clone, Debug, PartialEq)]
pub struct UiPreview { pub preview_id: String, pub height_units: f32,
    pub id_session_uid: u64, pub dirty: bool }
impl UiPreview {
    pub fn clamp_height(&mut self) {
        self.height_units = self.height_units.clamp(MIN_HEIGHT_UNITS, MAX_HEIGHT_UNITS); }
}
/// Default preview id when none supplied: `uiPreview_<TypeName>`.
pub fn default_preview_id(kind: PreviewIdKind, supplied: Option<&str>) -> String {
    match supplied { Some(s) if !s.is_empty() => s.to_string(),
        _ => format!("uiPreview_{}", kind.type_name()) } }
#[derive(Clone, Debug, Default)]
pub struct PreviewRegistry { pub previews: Vec<UiPreview> }
impl PreviewRegistry {
    /// Find-or-add in the region; a changed session uid tags dirty.
    pub fn template_preview(&mut self, kind: PreviewIdKind, session_uid: u64,
                            supplied_id: Option<&str>) -> Result<&UiPreview, String> {
        if !kind.supported() {
            return Err("Expected ID of type material, texture, light, world or line style".into()); }
        let preview_id = default_preview_id(kind, supplied_id);
        let idx = match self.previews.iter().position(|p| p.preview_id == preview_id) {
            Some(i) => { if self.previews[i].id_session_uid != session_uid {
                    self.previews[i].id_session_uid = session_uid;
                    self.previews[i].dirty = true; } i }
            None => { self.previews.push(UiPreview { preview_id,
                    height_units: DEFAULT_HEIGHT_UNITS, id_session_uid: session_uid, dirty: true });
                self.previews.len() - 1 } };
        self.previews[idx].clamp_height();
        Ok(&self.previews[idx])
    }
    pub fn mark_rendered(&mut self, preview_id: &str) {
        if let Some(p) = self.previews.iter_mut().find(|p| p.preview_id == preview_id) { p.dirty = false; } }
    pub fn dirty_ids(&self) -> Vec<&str> {
        self.previews.iter().filter(|p| p.dirty).map(|p| p.preview_id.as_str()).collect() }
}
/// Resize grip drag adjusts height within the same clamp.
pub fn resize_preview(p: &mut UiPreview, delta_units: f32) {
    p.height_units += delta_units; p.clamp_height(); }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn find_or_add_and_dirty_on_change() {
        let mut reg = PreviewRegistry::default();
        let p = reg.template_preview(PreviewIdKind::Material, 7, None).unwrap().clone();
        assert_eq!(p.preview_id, "uiPreview_Material"); assert!(p.dirty);
        reg.mark_rendered("uiPreview_Material");
        assert!(!reg.template_preview(PreviewIdKind::Material, 7, None).unwrap().dirty);
        assert!(reg.template_preview(PreviewIdKind::Material, 8, None).unwrap().dirty);
    }
    #[test] fn unsupported_and_clamp() {
        let mut reg = PreviewRegistry::default();
        assert!(reg.template_preview(PreviewIdKind::Other, 1, None).is_err());
        let mut p = UiPreview { preview_id: "x".into(), height_units: 999.0, id_session_uid: 1, dirty: false };
        resize_preview(&mut p, 0.0); assert_eq!(p.height_units, MAX_HEIGHT_UNITS);
    }
}
