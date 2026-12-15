//! Edit-armature undo: snapshot/restore of edit bones plus bone
//! collections for every armature in edit mode in the view layer.
//! Membership is stored by collection name so restore remaps onto the
//! freshly copied collections; the `expanded` UI flag is preserved from
//! the live armature. Scene validation/depsgraph recorded as actions.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/editors/armature/editarmature_undo.cc";
pub const ORIGINAL_LINES: u32 = 331;
pub const STATUS: &str = "written-partial: undo-system registration, scene/view-layer validation and depsgraph/notifier execution recorded as actions; EditBone payload reduced to transform/selection fields";
pub const MAX_NAME: usize = 64;
pub const UNDO_IDENTIFIER: &str = "EDIT_ARMATURE";
pub const UNDO_FLAGS: &[&str] = &["NEED_CONTEXT_FOR_ENCODE", "ENCODE_PRE_MEMFILE_SUPPORTED"];

#[derive(Clone, Debug, PartialEq)]
pub struct EditBone {
    pub name: String,
    pub parent: Option<String>,
    pub head: [f32; 3],
    pub tail: [f32; 3],
    pub roll: f32,
    pub connected: bool,
    pub selected: bool,
    pub hidden: bool,
    pub bone_collections: Vec<String>,
}
impl EditBone {
    pub fn new(name: impl Into<String>, head: [f32; 3], tail: [f32; 3]) -> Self {
        Self { name: name.into(), parent: None, head, tail, roll: 0.0, connected: false,
               selected: false, hidden: false, bone_collections: Vec::new() }
    }
    fn approx_size(&self) -> usize { 256 + self.name.len() + self.bone_collections.len() * 16 }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoneCollection {
    pub name: String,
    pub parent: Option<String>,
    pub child_number: i32,
    pub is_visible: bool,
    pub is_solo: bool,
    pub expanded: bool,
}
impl BoneCollection {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), parent: None, child_number: 0, is_visible: true,
               is_solo: false, expanded: true }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Armature {
    pub name: String,
    pub edit_bones: Option<Vec<EditBone>>,
    pub active_bone: Option<String>,
    pub collections: Vec<BoneCollection>,
    pub collection_root_count: usize,
    pub active_collection_name: String,
    pub needs_flush_to_id: bool,
}
impl Armature {
    pub fn in_edit_mode(&self) -> bool { self.edit_bones.is_some() }
    fn refresh_root_count(&mut self) {
        self.collection_root_count = self.collections.iter().filter(|c| c.parent.is_none()).count();
    }
}

/// Deep-copy edit bones, dropping dangling parents and (when known
/// collections are given) memberships in unknown collections.
pub fn ebone_listbase_copy(source: &[EditBone], known: Option<&[BoneCollection]>) -> Vec<EditBone> {
    let names: std::collections::HashSet<&str> = source.iter().map(|b| b.name.as_str()).collect();
    source.iter().map(|bone| {
        let mut copy = bone.clone();
        if copy.parent.as_deref().is_some_and(|p| !names.contains(p)) {
            copy.parent = None;
            copy.connected = false;
        }
        if let Some(known) = known {
            copy.bone_collections.retain(|c| known.iter().any(|k| &k.name == c));
        }
        copy
    }).collect()
}

#[derive(Clone, Debug, Default)]
pub struct UndoArmature {
    pub active_bone: Option<String>,
    pub active_collection_name: String,
    pub edit_bones: Vec<EditBone>,
    pub collections: Vec<BoneCollection>,
    pub collection_root_count: usize,
    pub undo_size: usize,
}
impl UndoArmature {
    pub fn from_editarm(arm: &Armature) -> Self {
        let collections = arm.collections.clone();
        let edit_bones = ebone_listbase_copy(arm.edit_bones.as_deref().unwrap_or(&[]), Some(&collections));
        let active_bone = arm.active_bone.clone()
            .filter(|n| edit_bones.iter().any(|b| &b.name == n));
        let undo_size = edit_bones.iter().map(EditBone::approx_size).sum::<usize>()
            + collections.len() * (128 + 8);
        Self { active_bone,
               active_collection_name: truncate_utf8(&arm.active_collection_name, MAX_NAME),
               edit_bones, collections,
               collection_root_count: arm.collection_root_count, undo_size }
    }
    pub fn to_editarm(&self, arm: &mut Armature) {
        let expanded: HashMap<&str, bool> =
            arm.collections.iter().map(|c| (c.name.as_str(), c.expanded)).collect();
        let mut collections = self.collections.clone();
        for coll in &mut collections {
            if let Some(&e) = expanded.get(coll.name.as_str()) { coll.expanded = e; }
        }
        arm.edit_bones = Some(ebone_listbase_copy(&self.edit_bones, Some(&collections)));
        arm.active_bone = self.active_bone.clone().filter(|n| {
            arm.edit_bones.as_ref().is_some_and(|bs| bs.iter().any(|b| &b.name == n))
        });
        arm.collections = collections;
        arm.collection_root_count = self.collection_root_count;
        arm.refresh_root_count();
        // Always look up by name: collection order may have changed.
        arm.active_collection_name =
            if arm.collections.iter().any(|c| c.name == self.active_collection_name) {
                self.active_collection_name.clone()
            } else {
                arm.collections.first().map_or_else(String::new, |c| c.name.clone())
            };
    }
    pub fn free_data(&mut self) {
        self.edit_bones.clear();
        self.collections.clear();
        self.undo_size = 0;
    }
}

/// Truncate to `max` bytes incl. NUL without splitting a UTF-8 char.
pub fn truncate_utf8(text: &str, max: usize) -> String {
    let limit = max.saturating_sub(1);
    if text.len() <= limit { return text.to_string(); }
    let mut end = limit;
    while end > 0 && !text.is_char_boundary(end) { end -= 1; }
    text[..end].to_string()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    TagGeometryRecalc(String),
    NotifyGeometryData,
    SetActiveObject(String),
    LogError(String),
    FlushMemfileUndo,
}

#[derive(Clone, Debug)]
pub struct UndoStepElem { pub object_name: String, pub data: UndoArmature }

#[derive(Clone, Debug, Default)]
pub struct ArmatureUndoStep {
    pub name: String,
    pub scene_name: String,
    pub elems: Vec<UndoStepElem>,
    pub data_size: usize,
}

#[derive(Clone, Debug)]
pub struct EditObject {
    pub object_name: String,
    pub is_armature: bool,
    pub armature: Armature,
}

pub fn armature_undosys_poll(active: Option<&EditObject>) -> bool {
    active.is_some_and(|ob| ob.is_armature && ob.armature.in_edit_mode())
}

/// Encode from all edit-mode armatures; others are skipped and each
/// encoded armature is marked as needing a flush to its ID.
pub fn step_encode(scene: &str, step_name: &str, objects: &mut [EditObject],
                   actions: &mut Vec<Action>) -> Option<ArmatureUndoStep> {
    let mut step = ArmatureUndoStep { name: step_name.into(), scene_name: scene.into(),
                                      ..Default::default() };
    for object in objects.iter_mut() {
        if !object.is_armature || !object.armature.in_edit_mode() { continue; }
        let data = UndoArmature::from_editarm(&object.armature);
        step.data_size += data.undo_size;
        object.armature.needs_flush_to_id = true;
        step.elems.push(UndoStepElem { object_name: object.object_name.clone(), data });
    }
    if step.elems.is_empty() { return None; }
    actions.push(Action::FlushMemfileUndo);
    Some(step)
}

/// Decode into matching live objects; objects that failed to re-enter
/// edit mode are logged and skipped, first element becomes active.
pub fn step_decode(step: &ArmatureUndoStep, objects: &mut [EditObject],
                   actions: &mut Vec<Action>) -> bool {
    if step.elems.is_empty() { return false; }
    for elem in &step.elems {
        let Some(object) = objects.iter_mut().find(|o| o.object_name == elem.object_name)
        else {
            actions.push(Action::LogError(format!(
                "name='{}', object '{}' not found, undo state invalid", step.name, elem.object_name)));
            continue;
        };
        if !object.armature.in_edit_mode() {
            actions.push(Action::LogError(format!(
                "name='{}', failed to enter edit-mode for object '{}', undo state invalid",
                step.name, elem.object_name)));
            continue;
        }
        elem.data.to_editarm(&mut object.armature);
        object.armature.needs_flush_to_id = true;
        actions.push(Action::TagGeometryRecalc(object.armature.name.clone()));
    }
    actions.push(Action::SetActiveObject(step.elems[0].object_name.clone()));
    actions.push(Action::FlushMemfileUndo);
    actions.push(Action::NotifyGeometryData);
    true
}

pub fn step_free(step: &mut ArmatureUndoStep) {
    for elem in &mut step.elems { elem.data.free_data(); }
    step.elems.clear();
    step.data_size = 0;
}

pub fn step_foreach_id_ref(step: &ArmatureUndoStep) -> Vec<String> {
    let mut refs = vec![format!("scene:{}", step.scene_name)];
    refs.extend(step.elems.iter().map(|e| format!("object:{}", e.object_name)));
    refs
}

#[derive(Clone, Copy, Debug)]
pub struct UndoTypeDef {
    pub identifier: &'static str,
    pub flags: &'static [&'static str],
    pub callbacks: &'static [&'static str],
}
pub const UNDO_TYPE: UndoTypeDef = UndoTypeDef {
    identifier: UNDO_IDENTIFIER, flags: UNDO_FLAGS,
    callbacks: &["poll", "step_encode", "step_decode", "step_free", "step_foreach_ID_ref"],
};

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> EditObject {
        let mut spine = EditBone::new("spine", [0.0; 3], [0.0, 0.0, 1.0]);
        spine.bone_collections = vec!["Body".into(), "Gone".into()];
        let mut arm = Armature { name: "Armature".into(), edit_bones: Some(vec![spine]),
            active_bone: Some("spine".into()), collections: vec![BoneCollection::new("Body")],
            active_collection_name: "Body".into(), ..Default::default() };
        arm.refresh_root_count();
        EditObject { object_name: "Rig".into(), is_armature: true, armature: arm }
    }
    #[test]
    fn round_trip_preserves_live_expanded() {
        let mut objects = vec![fixture()];
        assert!(armature_undosys_poll(objects.first()));
        let mut actions = Vec::new();
        let step = step_encode("Scene", "Move", &mut objects, &mut actions).unwrap();
        assert!(step.data_size > 0);
        assert_eq!(step.elems[0].data.edit_bones[0].bone_collections, ["Body"]);
        objects[0].armature.edit_bones.as_mut().unwrap()[0].head[2] = 5.0;
        objects[0].armature.collections[0].expanded = false;
        assert!(step_decode(&step, &mut objects, &mut actions));
        let arm = &objects[0].armature;
        assert_eq!(arm.edit_bones.as_ref().unwrap()[0].head[2], 0.0);
        assert!(!arm.collections[0].expanded);
        assert_eq!(step_foreach_id_ref(&step), ["scene:Scene", "object:Rig"]);
    }
    #[test]
    fn decode_skips_non_edit_object() {
        let mut objects = vec![fixture()];
        let mut actions = Vec::new();
        let step = step_encode("Scene", "Move", &mut objects, &mut actions).unwrap();
        objects[0].armature.edit_bones = None;
        assert!(step_decode(&step, &mut objects, &mut actions));
        assert!(actions.iter().any(|a| matches!(a, Action::LogError(_))));
    }
    #[test]
    fn truncate_respects_utf8() {
        assert_eq!(truncate_utf8("abcdef", 4), "abc");
        assert_eq!(truncate_utf8("ééé", 4), "é");
    }
}
