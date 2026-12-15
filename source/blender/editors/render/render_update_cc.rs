//! Render update flushing: change classification, viewport engine registry, pause handling.
//!
//! Original: `source/blender/editors/render/render_update.cc` (462 lines, upstream commit 7d892b4e).
//! Self-contained Rust re-implementation over stand-in types; no upstream
//! code copied. Host integration (DNA/RNA/window-manager/GPU) is modelled
//! by the plain data types below so the logic is testable in isolation.

pub const ORIGINAL_PATH: &str = "source/blender/editors/render/render_update.cc";
pub const ORIGINAL_LINES: u32 = 462;
pub const STATUS: &str = "written-partial: depsgraph flushing and render-engine callbacks omitted; change classification and engine registry logic over stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangedKind { Material, Lamp, Texture, World, Image, Scene, Object, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FlushAction { UpdateView3dEngines, UpdateCompositor, UpdateSequencer,
    TagScene, TagViewLayer, PauseViewport, NotifyPause }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UpdateContext { pub has_view3d_engine: bool, pub compositor_enabled: bool,
    pub sequencer_has_scene_strips: bool, pub viewport_rendering: bool, pub auto_pause: bool }
/// Flush actions per change kind: shading IDs refresh viewport engines +
/// compositor; scene changes also hit sequencer scene strips/view layers.
pub fn flush_actions(kind: ChangedKind, ctx: UpdateContext) -> Vec<FlushAction> {
    let mut out = Vec::new();
    match kind {
        ChangedKind::Material|ChangedKind::Lamp|ChangedKind::Texture
        |ChangedKind::World|ChangedKind::Image => {
            if ctx.has_view3d_engine { out.push(FlushAction::UpdateView3dEngines); }
            if ctx.compositor_enabled { out.push(FlushAction::UpdateCompositor); }
        }
        ChangedKind::Scene => {
            out.push(FlushAction::TagScene); out.push(FlushAction::TagViewLayer);
            if ctx.has_view3d_engine { out.push(FlushAction::UpdateView3dEngines); }
            if ctx.compositor_enabled { out.push(FlushAction::UpdateCompositor); }
            if ctx.sequencer_has_scene_strips { out.push(FlushAction::UpdateSequencer); }
        }
        ChangedKind::Object => {
            out.push(FlushAction::TagViewLayer);
            if ctx.has_view3d_engine { out.push(FlushAction::UpdateView3dEngines); }
        }
        ChangedKind::Other => {}
    }
    if ctx.viewport_rendering && ctx.auto_pause {
        out.push(FlushAction::PauseViewport); out.push(FlushAction::NotifyPause);
    }
    out.sort(); out.dedup(); out
}
pub fn material_changed(c: UpdateContext) -> Vec<FlushAction> { flush_actions(ChangedKind::Material, c) }
pub fn lamp_changed(c: UpdateContext) -> Vec<FlushAction> { flush_actions(ChangedKind::Lamp, c) }
pub fn texture_changed(c: UpdateContext) -> Vec<FlushAction> { flush_actions(ChangedKind::Texture, c) }
pub fn world_changed(c: UpdateContext) -> Vec<FlushAction> { flush_actions(ChangedKind::World, c) }
pub fn image_changed(c: UpdateContext) -> Vec<FlushAction> { flush_actions(ChangedKind::Image, c) }
pub fn scene_changed(c: UpdateContext) -> Vec<FlushAction> { flush_actions(ChangedKind::Scene, c) }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View3dEngine { pub area_id: u32, pub engine: String, pub paused: bool, pub needs_update: bool }
#[derive(Clone, Debug, Default)]
pub struct EngineRegistry { pub engines: Vec<View3dEngine> }
impl EngineRegistry {
    pub fn register(&mut self, area_id: u32, engine: &str) {
        self.engines.retain(|e| e.area_id != area_id);
        self.engines.push(View3dEngine{area_id,engine:engine.into(),paused:false,needs_update:true});
    }
    pub fn view3d_update(&mut self) -> usize {
        for e in &mut self.engines { e.needs_update = true; } self.engines.len()
    }
    pub fn foreach_engine<F: FnMut(&mut View3dEngine)>(&mut self, mut f: F) {
        for e in &mut self.engines { f(e); }
    }
    pub fn auto_pause(&mut self, pause: bool) -> usize {
        let mut changed = 0;
        for e in &mut self.engines { if e.paused != pause { e.paused = pause; changed += 1; } }
        changed
    }
    pub fn area_exit(&mut self, area_id: u32) -> bool {
        let before = self.engines.len();
        self.engines.retain(|e| e.area_id != area_id);
        self.engines.len() != before
    }
    pub fn engine_changed(&mut self, area_id: u32, engine: &str) -> bool {
        match self.engines.iter_mut().find(|e| e.area_id == area_id) {
            Some(e) if e.engine != engine => {
                e.engine = engine.into(); e.paused = false; e.needs_update = true; true }
            Some(_) => false,
            None => { self.register(area_id, engine); true }
        }
    }
    pub fn view_layer_changed(&mut self) { self.view3d_update(); }
    pub fn any_paused(&self) -> bool { self.engines.iter().any(|e| e.paused) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn flush_and_registry() {
        let ctx = UpdateContext{has_view3d_engine:true,compositor_enabled:true,
            sequencer_has_scene_strips:true,viewport_rendering:false,auto_pause:false};
        assert_eq!(material_changed(ctx),
            vec![FlushAction::UpdateView3dEngines, FlushAction::UpdateCompositor]);
        assert!(scene_changed(ctx).contains(&FlushAction::UpdateSequencer));
        assert!(flush_actions(ChangedKind::Other, ctx).is_empty());
        let mut r = EngineRegistry::default();
        r.register(1, "CYCLES"); r.register(2, "EEVEE");
        assert_eq!(r.auto_pause(true), 2); assert!(r.any_paused());
        assert!(r.engine_changed(1, "EEVEE")); assert!(!r.engine_changed(1, "EEVEE"));
        assert!(r.area_exit(2)); assert!(!r.area_exit(99));
    }
}
