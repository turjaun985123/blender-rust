//! FRS_freestyle.h: public Freestyle entry points and globals (stand-ins).
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/FRS_freestyle.h";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written";
/// Opaque stand-ins for the forward-declared Blender structs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FreestyleLineStyle { pub name: String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Material { pub name: String }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SceneRef(pub u64);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderRef(pub u64);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContextRef(pub u64);
/// `FreestyleGlobals`: scene plus camera information (viewpoint, model-view
/// and projection matrices, viewport rectangle).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FreestyleGlobals {
    pub scene: Option<SceneRef>,
    pub viewpoint: [f32; 3],
    pub mv: [[f32; 4]; 4],
    pub proj: [[f32; 4]; 4],
    pub viewport: [i32; 4],
}
impl Default for FreestyleGlobals {
    fn default() -> Self { Self { scene: None, viewpoint: [0.0; 3],
        mv: [[0.0; 4]; 4], proj: [[0.0; 4]; 4], viewport: [0; 4] } }
}
impl FreestyleGlobals {
    /// Orthographic when proj[3][3] != 0 (the test used across Freestyle).
    pub fn is_orthographic(&self) -> bool { self.proj[3][3] != 0.0 }
    pub fn viewport_width(&self) -> i32 { self.viewport[2] }
    pub fn viewport_height(&self) -> i32 { self.viewport[3] }
}
/// One lineset plus the config's active index (stand-in for the DNA list).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FreestyleConfig {
    pub linesets: Vec<String>,
    pub active_lineset: Option<usize>,
    pub clipboard: Option<String>,
}
impl FreestyleConfig {
    pub fn copy_active_lineset(&mut self) {
        self.clipboard = self.active_lineset.and_then(|i| self.linesets.get(i).cloned());
    }
    /// Paste inserts after the active lineset and makes the copy active.
    pub fn paste_active_lineset(&mut self) {
        if let Some(item) = self.clipboard.clone() {
            let at = self.active_lineset.map(|i| i + 1).unwrap_or(self.linesets.len());
            let at = at.min(self.linesets.len());
            self.linesets.insert(at, item);
            self.active_lineset = Some(at);
        }
    }
    pub fn delete_active_lineset(&mut self) {
        if let Some(i) = self.active_lineset {
            if i < self.linesets.len() {
                self.linesets.remove(i);
                self.active_lineset = if self.linesets.is_empty() { None }
                    else { Some(i.min(self.linesets.len() - 1)) };
            }
        }
    }
    /// Reinsert the active lineset `direction` places away; returns whether
    /// its position changed (clamped at both ends of the list).
    pub fn move_active_lineset(&mut self, direction: i32) -> bool {
        let Some(i) = self.active_lineset else { return false };
        if i >= self.linesets.len() || direction == 0 { return false; }
        let target = (i as i64 + direction as i64)
            .clamp(0, self.linesets.len() as i64 - 1) as usize;
        if target == i { return false; }
        let item = self.linesets.remove(i);
        self.linesets.insert(target, item);
        self.active_lineset = Some(target);
        true
    }
}
/// Rendering lifecycle declared by the header, as a trait over stand-ins.
pub trait FreestyleRenderer {
    fn init(&mut self);
    fn set_context(&mut self, context: Option<ContextRef>);
    fn is_freestyle_enabled(&self, view_layer: u64) -> bool;
    fn init_stroke_renderer(&mut self, render: RenderRef);
    fn begin_stroke_rendering(&mut self, render: RenderRef);
    fn do_stroke_rendering(&mut self, render: RenderRef, view_layer: u64);
    fn end_stroke_rendering(&mut self, render: RenderRef);
    fn free_view_map_cache(&mut self);
    fn composite_result(&mut self, render: RenderRef, view_layer: u64,
                        freestyle_render: RenderRef);
    fn exit(&mut self);
    /// Testing helper: material created for a line style.
    fn create_stroke_material(&mut self, linestyle: &FreestyleLineStyle) -> Material;
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn lineset_ops() {
        let mut c = FreestyleConfig { linesets: vec!["a".into(), "b".into(), "c".into()],
            active_lineset: Some(0), clipboard: None };
        assert!(c.move_active_lineset(1));
        assert_eq!(c.linesets, vec!["b", "a", "c"]);
        assert!(c.move_active_lineset(-5)); // clamped to front
        assert_eq!(c.linesets, vec!["a", "b", "c"]);
        assert!(!c.move_active_lineset(-1)); // already first
        c.copy_active_lineset(); c.paste_active_lineset();
        assert_eq!(c.linesets, vec!["a", "a", "b", "c"]);
        assert_eq!(c.active_lineset, Some(1));
        c.delete_active_lineset();
        assert_eq!(c.linesets, vec!["a", "b", "c"]);
    }
    #[test] fn globals() {
        let mut g = FreestyleGlobals::default();
        assert!(!g.is_orthographic());
        g.proj[3][3] = 1.0;
        assert!(g.is_orthographic()); } }
