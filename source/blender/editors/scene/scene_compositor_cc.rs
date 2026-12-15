//! Scene compositor effects: stack editing, node-group assignment, asset effects.
//!
//! Original: `source/blender/editors/scene/scene_compositor.cc` (825 lines, upstream commit 7d892b4e).
//! Self-contained Rust re-implementation over stand-in types; no upstream
//! code copied. Host integration (DNA/RNA/window-manager/GPU) is modelled
//! by the plain data types below so the logic is testable in isolation.

pub const ORIGINAL_PATH: &str = "source/blender/editors/scene/scene_compositor.cc";
pub const ORIGINAL_LINES: u32 = 825;
pub const STATUS: &str = "written-partial: node-group datablocks, asset catalog UI and hover picking omitted; effect-stack logic and operator table over stand-ins";

/// Static operator definition mirroring the upstream `wmOperatorType` setup:
/// identity, callbacks (by name, resolved by the host), flags and RNA props.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str, pub name: &'static str, pub description: &'static str,
    pub exec: Option<&'static str>, pub poll: Option<&'static str>,
    pub invoke: Option<&'static str>, pub modal: Option<&'static str>,
    pub cancel: Option<&'static str>, pub ui: Option<&'static str>,
    pub flags: &'static [&'static str],
    pub properties: &'static [(&'static str, &'static str)],
}
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "SCENE_OT_add_compositor_effect", name: "Add Scene Effect",
        description: "Add a compositor effect to the scene", exec: Some("add_compositor_effect_exec"), poll: None,
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_remove_compositor_effect", name: "Remove Scene Effect",
        description: "Remove a scene effect from the scene", exec: Some("remove_compositor_effect_exec"), poll: None,
        invoke: Some("remove_compositor_effect_invoke"), modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], properties: &[("name", "string")] },
    OperatorDef { idname: "SCENE_OT_duplicate_compositor_effect", name: "Duplicate Scene Effect",
        description: "Duplicate the active or the given scene effect", exec: Some("duplicate_compositor_effect_exec"), poll: None,
        invoke: Some("duplicate_compositor_effect_invoke"), modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], properties: &[("name", "string")] },
    OperatorDef { idname: "SCENE_OT_move_compositor_effect_to_index", name: "Move Active Scene Effect to Index",
        description: "Change the scene effect's index in the stack so it evaluates after the set number of others", exec: Some("move_compositor_effect_to_index_exec"), poll: None,
        invoke: Some("move_compositor_effect_to_index_invoke"), modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[("name", "string"), ("index", "int")] },
    OperatorDef { idname: "SCENE_OT_set_active_compositor_effect", name: "Set Active Scene Effect",
        description: "Set the given scene effect as the active one", exec: Some("set_active_compositor_effect_exec"), poll: None,
        invoke: Some("set_active_compositor_effect_invoke"), modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[("name", "string")] },
    OperatorDef { idname: "SCENE_OT_new_compositor_effect_node_group", name: "New Scene Effect Node Group",
        description: "Create a new compositor node group and assign it to the scene effect", exec: Some("new_compositor_effect_node_group_exec"), poll: None,
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_duplicate_compositor_effect_node_group", name: "Duplicate Scene Effect Node Group",
        description: "Duplicate the scene effect node group and assign the new node group to the effect", exec: Some("duplicate_compositor_effect_node_group_exec"), poll: None,
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_add_compositor_effect_node_group_asset", name: "Add Scene Effect Node Group Asset",
        description: "Add a scene effect with a node group asset", exec: Some("add_compositor_effect_node_group_asset_exec"), poll: None,
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], properties: &[] },
];
pub fn operator_by_idname(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|op| op.idname == idname)
}
pub fn operator_ids() -> Vec<&'static str> { OPERATORS.iter().map(|op| op.idname).collect() }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompositorEffect { pub name: String, pub node_group: Option<String>, pub enabled: bool }
/// Scene effect stack + active index (valid whenever non-empty).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EffectStack { pub effects: Vec<CompositorEffect>, pub active: usize }
impl EffectStack {
    fn unique_name(&self, base: &str) -> String {
        if !self.effects.iter().any(|e| e.name == base) { return base.into(); }
        for i in 1..1000 { let c = format!("{base}.{i:03}");
            if !self.effects.iter().any(|e| e.name == c) { return c; } }
        format!("{base}.999")
    }
    pub fn add(&mut self, name: &str, node_group: Option<String>) -> usize {
        let name = self.unique_name(if name.is_empty() { "Effect" } else { name });
        self.effects.push(CompositorEffect{name,node_group,enabled:true});
        self.active = self.effects.len() - 1; self.active
    }
    /// Empty name targets the active effect (invoke resolves hover first).
    pub fn remove(&mut self, name: &str) -> bool {
        let index = if name.is_empty() {
            if self.effects.is_empty() { return false; } self.active
        } else { match self.effects.iter().position(|e| e.name == name) {
            Some(i) => i, None => return false } };
        self.effects.remove(index);
        if self.active >= self.effects.len() && self.active > 0 { self.active -= 1; }
        true
    }
    pub fn duplicate(&mut self, name: &str) -> Option<usize> {
        let index = if name.is_empty() { self.active }
            else { self.effects.iter().position(|e| e.name == name)? };
        let src = self.effects.get(index)?.clone();
        let copy = CompositorEffect{name:self.unique_name(&src.name),..src};
        self.effects.insert(index + 1, copy); self.active = index + 1; Some(self.active)
    }
    /// Move so the effect evaluates after `index` others (clamped).
    pub fn move_to_index(&mut self, name: &str, index: i32) -> bool {
        let from = if name.is_empty() { self.active }
            else { match self.effects.iter().position(|e| e.name == name) {
                Some(i) => i, None => return false } };
        if from >= self.effects.len() { return false; }
        let effect = self.effects.remove(from);
        let to = index.clamp(0, self.effects.len() as i32) as usize;
        self.effects.insert(to, effect); self.active = to; true
    }
    pub fn set_active(&mut self, name: &str) -> bool {
        match self.effects.iter().position(|e| e.name == name) {
            Some(i) => { self.active = i; true } None => false }
    }
    pub fn active_effect(&self) -> Option<&CompositorEffect> { self.effects.get(self.active) }
    pub fn new_node_group(&mut self, group_name: &str) -> Option<String> {
        let effect = self.effects.get_mut(self.active)?;
        let name = if group_name.is_empty() { format!("{} Group", effect.name) }
                   else { group_name.to_string() };
        effect.node_group = Some(name.clone()); Some(name)
    }
    pub fn duplicate_node_group(&mut self) -> Option<String> {
        let effect = self.effects.get_mut(self.active)?;
        let name = format!("{}.001", effect.node_group.clone()?);
        effect.node_group = Some(name.clone()); Some(name)
    }
    pub fn add_asset(&mut self, asset_name: &str) -> usize {
        self.add(asset_name, Some(asset_name.to_string()))
    }
}
pub fn invoke_target<'a>(hovered: Option<&'a str>, stack: &'a EffectStack) -> Option<&'a str> {
    hovered.or_else(|| stack.active_effect().map(|e| e.name.as_str()))
}
pub fn ed_operatortypes_scene_compositor() -> Vec<&'static str> { operator_ids() }
pub const MENUS: &[(&str, &str)] = &[("SCENE_MT_compositor_effect_add", "Add Scene Effect")];
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn stack() {
        let mut s = EffectStack::default();
        s.add("", None); s.add("Glow", Some("GlowGroup".into())); s.add_asset("Vignette");
        assert!(s.set_active("Glow"));
        assert_eq!(s.duplicate(""), Some(2));
        assert!(s.move_to_index("", 0));
        assert_eq!(s.effects[0].name, "Glow.001");
        assert!(s.remove("Effect") && !s.remove("Missing"));
        assert_eq!(OPERATORS.len(), 8);
    }
    #[test] fn groups() {
        let mut s = EffectStack::default(); s.add("Blur", None);
        assert_eq!(s.new_node_group("").as_deref(), Some("Blur Group"));
        assert_eq!(s.duplicate_node_group().as_deref(), Some("Blur Group.001"));
    }
}
