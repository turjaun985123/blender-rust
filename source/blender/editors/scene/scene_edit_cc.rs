//! Scene editing: add/copy/delete scenes, sequencer scenes, view layers, frame clamping.
//!
//! Original: `source/blender/editors/scene/scene_edit.cc` (734 lines, upstream commit 7d892b4e).
//! Self-contained Rust re-implementation over stand-in types; no upstream
//! code copied. Host integration (DNA/RNA/window-manager/GPU) is modelled
//! by the plain data types below so the logic is testable in isolation.

pub const ORIGINAL_PATH: &str = "source/blender/editors/scene/scene_edit.cc";
pub const ORIGINAL_LINES: u32 = 734;
pub const STATUS: &str = "written-partial: DNA scene copying, sequencer strip mutation and asset import omitted; scene-list/view-layer/frame logic and operator table over stand-ins";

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
    OperatorDef { idname: "SCENE_OT_new", name: "New Scene",
        description: "Add new scene by type", exec: Some("scene_new_exec"), poll: Some("WM_operator_winactive"),
        invoke: Some("WM_menu_invoke"), modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], properties: &[("type", "enum")] },
    OperatorDef { idname: "DYNAMIC_OVERRIDE_OT_new", name: "New Dynamic Override",
        description: "Add a new dynamic override", exec: Some("new_dynamic_override_exec"), poll: Some("WM_operator_winactive"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_new_sequencer", name: "New Scene",
        description: "Add new scene by type in the sequence editor and assign to active strip", exec: Some("scene_new_sequencer_exec"), poll: Some("scene_new_sequencer_poll"),
        invoke: Some("WM_menu_invoke"), modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], properties: &[("type", "enum")] },
    OperatorDef { idname: "SCENE_OT_new_sequencer_scene", name: "New Sequencer Scene",
        description: "Add new scene to be used by the sequencer", exec: Some("new_sequencer_scene_exec"), poll: Some("ED_operator_screenactive"),
        invoke: Some("new_sequencer_scene_invoke"), modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], properties: &[("type", "enum")] },
    OperatorDef { idname: "SCENE_OT_delete", name: "Delete Scene",
        description: "Delete active scene", exec: Some("scene_delete_exec"), poll: Some("scene_delete_poll"),
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], properties: &[] },
    OperatorDef { idname: "SCENE_OT_drop_scene_asset", name: "Drop Scene",
        description: "Import scene and set it as the active one in the window", exec: Some("drop_scene_asset_exec"), poll: None,
        invoke: None, modal: None, cancel: None, ui: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO", "OPTYPE_INTERNAL"], properties: &[] },
];
pub fn operator_by_idname(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|op| op.idname == idname)
}
pub fn operator_ids() -> Vec<&'static str> { OPERATORS.iter().map(|op| op.idname).collect() }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewSceneType { New, Copy, LinkedCopy, FullCopy }
impl NewSceneType {
    pub fn from_id(id: &str) -> Option<Self> {
        match id { "NEW" => Some(Self::New), "COPY" => Some(Self::Copy),
                   "LINK_COPY" => Some(Self::LinkedCopy), "FULL_COPY" => Some(Self::FullCopy),
                   _ => None }
    }
    pub fn copies_objects(self) -> bool { self != Self::New }
    pub fn deep_copies_data(self) -> bool { self == Self::FullCopy }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SceneInfo { pub name: String, pub view_layers: Vec<String>,
    pub active_view_layer: usize, pub frame_start: i32, pub frame_end: i32,
    pub frame_current: i32, pub sequencer_scene: Option<String> }
impl SceneInfo {
    pub fn new(name: &str) -> Self {
        Self{name:name.into(),view_layers:vec!["ViewLayer".into()],active_view_layer:0,
             frame_start:1,frame_end:250,frame_current:1,sequencer_scene:None}
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SceneList { pub scenes: Vec<SceneInfo>, pub active: usize }
impl SceneList {
    fn unique_name(&self, base: &str) -> String {
        if !self.scenes.iter().any(|s| s.name == base) { return base.into(); }
        for i in 1..1000 { let c = format!("{base}.{i:03}");
            if !self.scenes.iter().any(|s| s.name == c) { return c; } }
        format!("{base}.999")
    }
    pub fn add(&mut self, kind: NewSceneType) -> String {
        let base = self.scenes.get(self.active).map(|s| s.name.clone())
            .unwrap_or_else(|| "Scene".into());
        let name = self.unique_name(if kind == NewSceneType::New { "Scene" } else { &base });
        let mut scene = SceneInfo::new(&name);
        if kind.copies_objects() { if let Some(src) = self.scenes.get(self.active) {
            scene.view_layers = src.view_layers.clone();
            scene.frame_start = src.frame_start; scene.frame_end = src.frame_end;
            scene.frame_current = src.frame_current;
        } }
        self.scenes.push(scene); self.active = self.scenes.len() - 1; name
    }
    pub fn add_sequencer_scene(&mut self) -> String {
        let name = self.add(NewSceneType::New); let active = self.active;
        if let Some(scene) = self.scenes.get_mut(active) {
            scene.sequencer_scene = Some(name.clone());
        }
        name
    }
    pub fn poll_delete(&self) -> bool { self.scenes.len() > 1 }
    pub fn replacement_active(&self, index: usize) -> Option<usize> {
        if self.scenes.len() <= 1 || index >= self.scenes.len() { return None; }
        Some(if index > 0 { index - 1 } else { 1 })
    }
    pub fn delete(&mut self, index: usize) -> bool {
        let Some(replacement) = self.replacement_active(index) else { return false; };
        let was_active = self.active == index;
        self.scenes.remove(index);
        self.active = if was_active {
            if replacement > index { replacement - 1 } else { replacement }
        } else if self.active > index { self.active - 1 } else { self.active };
        true
    }
    pub fn drop_scene_asset(&mut self, name: &str) -> usize {
        if let Some(i) = self.scenes.iter().position(|s| s.name == name) {
            self.active = i; return i;
        }
        self.scenes.push(SceneInfo::new(name));
        self.active = self.scenes.len() - 1; self.active
    }
    pub fn active_scene(&self) -> Option<&SceneInfo> { self.scenes.get(self.active) }
}
pub fn view_layer_delete(scene: &mut SceneInfo, index: usize) -> bool {
    if scene.view_layers.len() <= 1 || index >= scene.view_layers.len() { return false; }
    scene.view_layers.remove(index);
    if scene.active_view_layer >= scene.view_layers.len() {
        scene.active_view_layer = scene.view_layers.len() - 1;
    }
    true
}
pub fn view_layer_remove_poll(scene: &SceneInfo) -> bool { scene.view_layers.len() > 1 }
pub fn scene_change_update(scene: &mut SceneInfo) -> bool {
    let clamped = scene.frame_current.clamp(
        scene.frame_start.min(scene.frame_end), scene.frame_start.max(scene.frame_end));
    let changed = clamped != scene.frame_current;
    scene.frame_current = clamped; changed
}
pub fn frame_clamp_for_playback(frame: i32, start: i32, end: i32, forward: bool) -> i32 {
    if forward { if frame > end { start } else { frame.max(start) } }
    else if frame < start { end } else { frame.min(end) }
}
pub fn ed_operatortypes_scene() -> Vec<&'static str> { operator_ids() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lifecycle() {
        let mut list = SceneList::default();
        list.scenes.push(SceneInfo::new("Scene"));
        assert!(!list.poll_delete() && !list.delete(0));
        assert_eq!(list.add(NewSceneType::Copy), "Scene.001");
        assert_eq!(list.add(NewSceneType::New), "Scene.002");
        assert!(list.delete(2));
        assert_eq!(list.active_scene().unwrap().name, "Scene.001");
        assert_eq!(list.drop_scene_asset("Scene"), 0);
        assert_eq!(list.drop_scene_asset("Imported"), 2);
    }
    #[test] fn layers_frames_ops() {
        let mut scene = SceneInfo::new("S");
        assert!(!view_layer_delete(&mut scene, 0));
        scene.view_layers.push("Alt".into()); scene.active_view_layer = 1;
        assert!(view_layer_delete(&mut scene, 1));
        scene.frame_current = 999; assert!(scene_change_update(&mut scene));
        assert_eq!(scene.frame_current, 250);
        assert_eq!(frame_clamp_for_playback(251, 1, 250, true), 1);
        assert!(operator_by_idname("DYNAMIC_OVERRIDE_OT_new").is_some());
    }
}
