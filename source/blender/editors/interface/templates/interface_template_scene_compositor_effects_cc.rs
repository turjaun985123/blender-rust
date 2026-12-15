//! Interface template: `interface_template_scene_compositor_effects.cc` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_template_scene_compositor_effects.cc";
pub const ORIGINAL_LINES: u32 = 501;
pub const STATUS: &str = "written-partial: panel registration/drawing and eval-log access omitted; effect stack, reorder, expand flags, socket rows and warning logic implemented over stand-ins";

//! Scene compositor effects panel-stack template.
pub const EFFECT_PANEL_IDNAME: &str = "SCENE_COMPOSITOR_EFFECT_PT";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffectSocket { pub name: String, pub kind: String, pub linked: bool, pub hide_value: bool }
impl EffectSocket { pub fn shows_value(&self) -> bool { !self.linked && !self.hide_value } }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompositorEffect { pub name: String, pub effect_type: String, pub enabled: bool,
    pub expand_flag: i16, pub inputs: Vec<EffectSocket>, pub warnings: Vec<String> }
impl CompositorEffect {
    pub fn new(name: &str, effect_type: &str) -> Self { Self { name: name.into(),
        effect_type: effect_type.into(), enabled: true, expand_flag: 0,
        inputs: Vec::new(), warnings: Vec::new() } }
    pub fn panel_id(&self) -> String { format!("{EFFECT_PANEL_IDNAME}_{}", self.effect_type) }
}
pub mod expand_flags { pub const EXPANDED: i16 = 1 << 0; pub const INPUTS: i16 = 1 << 1; }
pub fn get_expand_flag(effect: &CompositorEffect) -> i16 { effect.expand_flag }
pub fn set_expand_flag(effect: &mut CompositorEffect, flag: i16) { effect.expand_flag = flag; }
pub fn is_expanded(effect: &CompositorEffect) -> bool {
    effect.expand_flag & expand_flags::EXPANDED != 0 }
/// reorder_effect: move panel's effect to a new stack index.
pub fn reorder_effect(effects: &mut Vec<CompositorEffect>, from: usize, new_index: usize) -> bool {
    if from >= effects.len() || new_index >= effects.len() || from == new_index { return false; }
    let e = effects.remove(from); effects.insert(new_index, e); true }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EffectRow { Header { name: String, enabled: bool, expanded: bool },
    Socket { name: String, shows_value: bool }, WarningPanel { title: String, messages: Vec<String> } }
/// Warning panel title from error count.
pub fn warning_panel_name(num_errors: usize) -> String {
    match num_errors { 0 => "No Warnings".into(), 1 => "1 Warning".into(),
        n => format!("{n} Warnings") } }
pub fn draw_effect_panel(effect: &CompositorEffect) -> Vec<EffectRow> {
    let mut rows = vec![EffectRow::Header { name: effect.name.clone(),
        enabled: effect.enabled, expanded: is_expanded(effect) }];
    if is_expanded(effect) {
        for s in &effect.inputs { rows.push(EffectRow::Socket {
            name: s.name.clone(), shows_value: s.shows_value() }); }
        if !effect.warnings.is_empty() { rows.push(EffectRow::WarningPanel {
            title: warning_panel_name(effect.warnings.len()),
            messages: effect.warnings.clone() }); } }
    rows }
/// Extra menu actions for an effect.
pub fn effect_extra_menu(effect: &CompositorEffect, index: usize, total: usize) -> Vec<&'static str> {
    let mut v = vec!["Duplicate", "Delete"];
    if index > 0 { v.push("Move Up"); }
    if index + 1 < total { v.push("Move Down"); }
    if effect.enabled { v.push("Disable"); } else { v.push("Enable"); }
    v }
pub fn template_scene_compositor_effects(effects: &[CompositorEffect]) -> Vec<Vec<EffectRow>> {
    effects.iter().map(draw_effect_panel).collect() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn expand_and_warnings() {
        let mut e = CompositorEffect::new("Blur", "Blur");
        e.inputs.push(EffectSocket { name: "Size".into(), kind: "Float".into(), linked: false, hide_value: false });
        e.warnings.push("Missing input".into());
        assert_eq!(draw_effect_panel(&e).len(), 1);
        set_expand_flag(&mut e, expand_flags::EXPANDED);
        assert_eq!(draw_effect_panel(&e).len(), 3);
        assert_eq!(warning_panel_name(1), "1 Warning");
    }
    #[test] fn reorder_and_menu() {
        let mut v = vec![CompositorEffect::new("A", "A"), CompositorEffect::new("B", "B")];
        assert!(reorder_effect(&mut v, 1, 0)); assert_eq!(v[0].name, "B");
        assert!(effect_extra_menu(&v[0], 0, 2).contains(&"Move Down"));
    }
}
