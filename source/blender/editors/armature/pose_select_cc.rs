//! Pose bone selection: pick selection, (de)select all, linked /
//! parent / hierarchy / grouped / mirror selection, and selection by
//! constraint relation, scale, or deform flag. Viewport picking
//! buffers, RNA and depsgraph tagging are recorded as actions; the
//! selection logic over the bone hierarchy is implemented directly.

use std::collections::{BTreeSet, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/editors/armature/pose_select.cc";
pub const ORIGINAL_LINES: u32 = 1747;
pub const STATUS: &str = "written-partial: viewport pick-buffer/raycast selection, RNA property registration and depsgraph/notifier execution recorded as actions; constraint targets and keying sets are stand-in name lists";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    NotifyBoneSelect,
    TagSelectRecalc(String),
    TagSyncToEval(String),
    ReportError(String),
    PickBone { extend: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled, Interface }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectOp { Set, Add, Sub, Xor, And }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoneScale { NonUniform, NonUnit }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoneDeform { Deform, NoDeform }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectRelatedMode {
    SameCollection, SameColor, SameKeyingSet, Children, ImmediateChildren, Parent, Siblings,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HierarchyDirection { Parent, Child }

#[derive(Clone, Debug)]
pub struct Constraint {
    pub target_object: String,
    pub target_bone: Option<String>,
}

#[derive(Clone, Debug)]
pub struct PoseBone {
    pub name: String,
    pub parent: Option<usize>,
    pub connected: bool,
    pub selected: bool,
    pub selectable: bool,
    pub hidden: bool,
    pub deform: bool,
    /// Final-matrix scale (parenting/constraints included upstream).
    pub scale: [f32; 3],
    pub color: Option<(u8, u8, u8)>,
    pub collections: BTreeSet<String>,
    pub constraints: Vec<Constraint>,
}
impl PoseBone {
    pub fn new(name: impl Into<String>, parent: Option<usize>) -> Self {
        Self { name: name.into(), parent, connected: false, selected: false,
               selectable: true, hidden: false, deform: true, scale: [1.0; 3],
               color: None, collections: BTreeSet::new(), constraints: Vec::new() }
    }
    pub fn visible(&self) -> bool { !self.hidden }
    pub fn can_select(&self) -> bool { self.selectable && self.visible() }
}

#[derive(Clone, Debug)]
pub struct PoseObject {
    pub name: String,
    pub in_pose_mode: bool,
    pub in_weight_paint: bool,
    pub bones: Vec<PoseBone>,
    pub active_bone: Option<usize>,
}
impl PoseObject {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), in_pose_mode: true, in_weight_paint: false,
               bones: Vec::new(), active_bone: None }
    }
    pub fn bone_index(&self, name: &str) -> Option<usize> {
        self.bones.iter().position(|b| b.name == name)
    }
    pub fn children(&self, index: usize) -> Vec<usize> {
        self.bones.iter().enumerate()
            .filter(|(_, b)| b.parent == Some(index)).map(|(i, _)| i).collect()
    }
    pub fn descendants(&self, index: usize) -> Vec<usize> {
        let mut out = Vec::new();
        let mut stack = self.children(index);
        while let Some(child) = stack.pop() {
            out.push(child);
            stack.extend(self.children(child));
        }
        out
    }
    pub fn ancestors(&self, mut index: usize) -> Vec<usize> {
        let mut out = Vec::new();
        while let Some(parent) = self.bones.get(index).and_then(|b| b.parent) {
            out.push(parent);
            index = parent;
        }
        out
    }
    pub fn selected(&self) -> Vec<usize> {
        self.bones.iter().enumerate().filter(|(_, b)| b.selected).map(|(i, _)| i).collect()
    }
    pub fn is_below_one_of(&self, index: usize, roots: &HashSet<usize>) -> bool {
        self.ancestors(index).iter().any(|a| roots.contains(a))
    }
}

/// Apply a selection operation to one bone; returns whether it changed.
pub fn do_bone_select(object: &mut PoseObject, index: usize, op: SelectOp) -> bool {
    let Some(bone) = object.bones.get_mut(index) else { return false };
    if !bone.can_select() { return false; }
    let new = match op {
        SelectOp::Set | SelectOp::Add => true,
        SelectOp::Sub => false,
        SelectOp::Xor => !bone.selected,
        SelectOp::And => bone.selected,
    };
    let changed = bone.selected != new;
    bone.selected = new;
    changed
}

pub fn deselect_all(object: &mut PoseObject, op: SelectOp, select: bool) -> bool {
    // SEL_SELECT / SEL_DESELECT / SEL_INVERT style bulk operation.
    let mut changed = false;
    for i in 0..object.bones.len() {
        if !object.bones[i].can_select() { continue; }
        let new = match op {
            SelectOp::Xor => !object.bones[i].selected,
            _ => select,
        };
        changed |= object.bones[i].selected != new;
        object.bones[i].selected = new;
    }
    if !select && op != SelectOp::Xor {
        // Active bone stays active upstream even when deselected.
    }
    changed
}

pub fn is_any_selected(objects: &[PoseObject]) -> bool {
    objects.iter().flat_map(|o| &o.bones).any(|b| b.selected)
}

pub fn deselect_all_multi(objects: &mut [PoseObject], op: SelectOp, select: bool,
                          actions: &mut Vec<Action>) {
    for object in objects.iter_mut() {
        if deselect_all(object, op, select) {
            actions.push(Action::TagSelectRecalc(object.name.clone()));
        }
    }
}

/// Select a single picked bone (viewport picking itself is an action;
/// this is the state change it drives), honouring extend/toggle.
pub fn bone_select(object: &mut PoseObject, index: usize, extend: bool, toggle: bool,
                   actions: &mut Vec<Action>) -> bool {
    if object.bones.get(index).is_none_or(|b| !b.can_select()) { return false; }
    if !extend {
        deselect_all(object, SelectOp::Set, false);
    }
    let op = if toggle && extend { SelectOp::Xor } else { SelectOp::Set };
    do_bone_select(object, index, op);
    if object.bones[index].selected {
        object.active_bone = Some(index);
    }
    actions.push(Action::NotifyBoneSelect);
    actions.push(Action::TagSelectRecalc(object.name.clone()));
    true
}

pub fn select_pick_invoke(extend: bool, actions: &mut Vec<Action>) -> OpStatus {
    actions.push(Action::PickBone { extend });
    OpStatus::Interface
}

/// Connected-component selection through connected parent/child links.
pub fn select_linked(object: &mut PoseObject, extend: bool) -> bool {
    let seeds: HashSet<usize> = object.selected().into_iter().collect();
    if seeds.is_empty() { return false; }
    let mut component: HashSet<usize> = seeds.clone();
    let mut stack: Vec<usize> = seeds.into_iter().collect();
    while let Some(index) = stack.pop() {
        let mut neighbours = Vec::new();
        if object.bones[index].connected {
            if let Some(parent) = object.bones[index].parent { neighbours.push(parent); }
        }
        neighbours.extend(object.children(index).into_iter()
            .filter(|&c| object.bones[c].connected));
        for neighbour in neighbours {
            if component.insert(neighbour) {
                stack.push(neighbour);
            }
        }
    }
    apply_selection(object, &component, extend)
}

fn apply_selection(object: &mut PoseObject, targets: &HashSet<usize>, extend: bool) -> bool {
    let mut changed = false;
    for i in 0..object.bones.len() {
        if !object.bones[i].can_select() { continue; }
        let new = targets.contains(&i) || (extend && object.bones[i].selected);
        changed |= object.bones[i].selected != new;
        object.bones[i].selected = new;
    }
    changed
}

pub fn select_all_exec(objects: &mut [PoseObject], action: &str,
                       actions: &mut Vec<Action>) -> OpStatus {
    // action: SELECT / DESELECT / INVERT; default toggles.
    let any = is_any_selected(objects);
    let (op, select) = match action {
        "SELECT" => (SelectOp::Set, true),
        "DESELECT" => (SelectOp::Set, false),
        "INVERT" => (SelectOp::Xor, false),
        _ => (SelectOp::Set, !any),
    };
    deselect_all_multi(objects, op, select, actions);
    actions.push(Action::NotifyBoneSelect);
    OpStatus::Finished
}

pub fn select_parents(object: &mut PoseObject, extend: bool, stop_at_root: bool,
                      modify_active: bool) -> bool {
    let selected = object.selected();
    let parents: HashSet<usize> = selected.iter()
        .filter_map(|&i| object.bones[i].parent).collect();
    if parents.is_empty() {
        // At the roots: with stop_at_root nothing changes.
        return !stop_at_root && false;
    }
    let changed = apply_selection(object, &parents, extend);
    if modify_active {
        if let Some(&active) = selected.first() {
            if let Some(parent) = object.bones[active].parent {
                object.active_bone = Some(parent);
            }
        }
    }
    changed
}

pub fn select_children(object: &mut PoseObject, all: bool, extend: bool,
                       stop_at_leaf: bool, modify_active: bool) -> bool {
    let selected = object.selected();
    let mut targets: HashSet<usize> = HashSet::new();
    for &index in &selected {
        if all {
            targets.extend(object.descendants(index));
        } else {
            targets.extend(object.children(index));
        }
    }
    if targets.is_empty() {
        return !stop_at_leaf && false;
    }
    let changed = apply_selection(object, &targets, extend);
    if modify_active {
        // New active: first child of the old active bone, if any.
        if let Some(active) = object.active_bone {
            if let Some(&child) = object.children(active).first() {
                object.active_bone = Some(child);
            }
        }
    }
    changed
}

pub fn select_hierarchy_exec(object: &mut PoseObject, direction: HierarchyDirection,
                             extend: bool, actions: &mut Vec<Action>) -> OpStatus {
    let changed = match direction {
        HierarchyDirection::Parent => select_parents(object, extend, true, true),
        HierarchyDirection::Child => select_children(object, false, extend, true, true),
    };
    if !changed { return OpStatus::Cancelled; }
    actions.push(Action::NotifyBoneSelect);
    OpStatus::Finished
}

pub fn select_parent_exec(objects: &mut [PoseObject], extend: bool,
                          actions: &mut Vec<Action>) -> OpStatus {
    let mut changed = false;
    for object in objects.iter_mut() {
        changed |= select_parents(object, extend, false, false);
    }
    if changed { actions.push(Action::NotifyBoneSelect); }
    OpStatus::Finished
}

/// Select owners of constraints targeting selected bones (any object).
pub fn select_constrained_by_selection(objects: &mut [PoseObject],
                                       actions: &mut Vec<Action>) -> OpStatus {
    let selected_names: HashSet<(String, String)> = objects.iter()
        .flat_map(|o| o.bones.iter().filter(|b| b.selected)
            .map(move |b| (o.name.clone(), b.name.clone())))
        .collect();
    let mut changed = false;
    for object in objects.iter_mut() {
        let targets: HashSet<usize> = object.bones.iter().enumerate()
            .filter(|(_, bone)| bone.constraints.iter().any(|c| {
                c.target_bone.as_ref().is_some_and(|tb| {
                    selected_names.contains(&(c.target_object.clone(), tb.clone()))
                })
            }))
            .map(|(i, _)| i).collect();
        changed |= apply_selection(object, &targets, false);
    }
    if changed { actions.push(Action::NotifyBoneSelect); }
    OpStatus::Finished
}

/// Select bones targeted by constraints of selected bones.
pub fn select_constraint_target(objects: &mut [PoseObject],
                                actions: &mut Vec<Action>) -> OpStatus {
    let targets: HashSet<(String, String)> = objects.iter()
        .flat_map(|o| o.bones.iter().filter(|b| b.selected))
        .flat_map(|b| b.constraints.iter())
        .filter_map(|c| c.target_bone.clone().map(|tb| (c.target_object.clone(), tb)))
        .collect();
    let mut changed = false;
    for object in objects.iter_mut() {
        let indices: HashSet<usize> = object.bones.iter().enumerate()
            .filter(|(_, b)| targets.contains(&(object.name.clone(), b.name.clone())))
            .map(|(i, _)| i).collect();
        changed |= apply_selection(object, &indices, false);
    }
    if changed { actions.push(Action::NotifyBoneSelect); }
    OpStatus::Finished
}

pub fn select_scaled_exec(object: &mut PoseObject, mode: BoneScale,
                          actions: &mut Vec<Action>) -> OpStatus {
    let targets: HashSet<usize> = object.bones.iter().enumerate()
        .filter(|(_, bone)| {
            let s = bone.scale;
            match mode {
                BoneScale::NonUniform => {
                    (s[0] - s[1]).abs() > 1e-4 || (s[1] - s[2]).abs() > 1e-4
                }
                BoneScale::NonUnit => s.iter().any(|v| (v - 1.0).abs() > 1e-4),
            }
        })
        .map(|(i, _)| i).collect();
    apply_selection(object, &targets, false);
    actions.push(Action::NotifyBoneSelect);
    OpStatus::Finished
}

pub fn select_deform_exec(objects: &mut [PoseObject], mode: BoneDeform,
                          actions: &mut Vec<Action>) -> OpStatus {
    for object in objects.iter_mut() {
        let targets: HashSet<usize> = object.bones.iter().enumerate()
            .filter(|(_, b)| b.deform == (mode == BoneDeform::Deform))
            .map(|(i, _)| i).collect();
        apply_selection(object, &targets, false);
    }
    actions.push(Action::NotifyBoneSelect);
    OpStatus::Finished
}

fn select_same_collection(object: &mut PoseObject, extend: bool) -> bool {
    let collections: HashSet<String> = object.bones.iter()
        .filter(|b| b.selected)
        .flat_map(|b| b.collections.iter().cloned()).collect();
    if collections.is_empty() { return false; }
    let targets: HashSet<usize> = object.bones.iter().enumerate()
        .filter(|(_, b)| b.collections.iter().any(|c| collections.contains(c)))
        .map(|(i, _)| i).collect();
    apply_selection(object, &targets, extend)
}

fn select_same_color(object: &mut PoseObject, extend: bool) -> bool {
    // Matches the active bone's color (upstream behaviour).
    let Some(color) = object.active_bone
        .and_then(|i| object.bones.get(i)).and_then(|b| b.color) else { return false };
    let targets: HashSet<usize> = object.bones.iter().enumerate()
        .filter(|(_, b)| b.color == Some(color)).map(|(i, _)| i).collect();
    apply_selection(object, &targets, extend)
}

fn select_siblings(object: &mut PoseObject, extend: bool) -> bool {
    let parents: HashSet<Option<usize>> = object.bones.iter()
        .filter(|b| b.selected).map(|b| b.parent).collect();
    let targets: HashSet<usize> = object.bones.iter().enumerate()
        .filter(|(_, b)| parents.contains(&b.parent)).map(|(i, _)| i).collect();
    apply_selection(object, &targets, extend)
}

/// `keying_set_bones`: bone names in the active absolute keying set;
/// empty means the keying set is unusable and an error is reported.
pub fn select_grouped_exec(object: &mut PoseObject, mode: SelectRelatedMode, extend: bool,
                           keying_set_bones: &[String], actions: &mut Vec<Action>) -> OpStatus {
    let changed = match mode {
        SelectRelatedMode::SameCollection => select_same_collection(object, extend),
        SelectRelatedMode::SameColor => select_same_color(object, extend),
        SelectRelatedMode::SameKeyingSet => {
            if keying_set_bones.is_empty() {
                actions.push(Action::ReportError(
                    "Use another Keying Set, as the active one depends on the currently \
                     selected items or cannot find any targets".into()));
                return OpStatus::Cancelled;
            }
            let names: HashSet<&str> = keying_set_bones.iter().map(String::as_str).collect();
            let targets: HashSet<usize> = object.bones.iter().enumerate()
                .filter(|(_, b)| names.contains(b.name.as_str())).map(|(i, _)| i).collect();
            apply_selection(object, &targets, extend)
        }
        SelectRelatedMode::Children => select_children(object, true, extend, false, false),
        SelectRelatedMode::ImmediateChildren => {
            select_children(object, false, extend, false, false)
        }
        SelectRelatedMode::Parent => select_parents(object, extend, false, false),
        SelectRelatedMode::Siblings => select_siblings(object, extend),
    };
    if changed {
        actions.push(Action::NotifyBoneSelect);
        actions.push(Action::TagSyncToEval(object.name.clone()));
    }
    OpStatus::Finished
}

pub fn flip_bone_name(name: &str) -> Option<String> {
    for (l, r) in [(".L", ".R"), ("_L", "_R"), ("-L", "-R"), (".l", ".r"),
                   ("_l", "_r"), (".Left", ".Right"), ("_left", "_right")] {
        if let Some(stem) = name.strip_suffix(l) { return Some(format!("{stem}{r}")); }
        if let Some(stem) = name.strip_suffix(r) { return Some(format!("{stem}{l}")); }
    }
    None
}

/// Mirror selection: selected bones become their flipped counterparts;
/// `extend` keeps the original selection too.
pub fn select_mirror_exec(object: &mut PoseObject, extend: bool,
                          actions: &mut Vec<Action>) -> OpStatus {
    let mirrored: HashSet<usize> = object.bones.iter()
        .filter(|b| b.selected)
        .filter_map(|b| flip_bone_name(&b.name))
        .filter_map(|name| object.bone_index(&name))
        .collect();
    if mirrored.is_empty() && !extend {
        // Nothing mirrored: upstream leaves selection untouched-ish but
        // still finishes; keep selection to avoid losing work.
        return OpStatus::Finished;
    }
    apply_selection(object, &mirrored, extend);
    if let Some(active) = object.active_bone {
        if let Some(name) = flip_bone_name(&object.bones[active].name) {
            if let Some(index) = object.bone_index(&name) {
                object.active_bone = Some(index);
            }
        }
    }
    actions.push(Action::NotifyBoneSelect);
    OpStatus::Finished
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub properties: &'static [&'static str],
}
const REG_UNDO: &[&str] = &["REGISTER", "UNDO"];
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "POSE_OT_select_linked_pick", name: "Select Connected", description: "Select bones linked by connected parent/child relationships under the mouse cursor", flags: REG_UNDO, properties: &["extend:bool(skip_save)"] },
    OperatorDef { idname: "POSE_OT_select_linked", name: "Select Connected", description: "Select all bones linked by connected parent/child relationships from the current selection", flags: REG_UNDO, properties: &[] },
    OperatorDef { idname: "POSE_OT_select_all", name: "(De)select All", description: "Toggle selection status of all bones", flags: REG_UNDO, properties: &["action:enum(SELECT,DESELECT,INVERT)"] },
    OperatorDef { idname: "POSE_OT_select_parent", name: "Select Parent Bone", description: "Select bones that are parents of the currently selected bones", flags: REG_UNDO, properties: &["extend:bool"] },
    OperatorDef { idname: "POSE_OT_select_constrained_by_selection", name: "Select Constraint Owners", description: "Select owners of constraints that target the currently selected bones", flags: REG_UNDO, properties: &[] },
    OperatorDef { idname: "POSE_OT_select_constraint_target", name: "Select Constraint Target", description: "Select bones used as targets by the currently selected bones", flags: REG_UNDO, properties: &[] },
    OperatorDef { idname: "POSE_OT_select_scaled", name: "Select Scaled Bones", description: "Select bones that have non-uniform or non-unit scale", flags: REG_UNDO, properties: &["scale:enum(NON_UNIFORM,NON_UNIT)"] },
    OperatorDef { idname: "POSE_OT_select_deform", name: "Select Deform Bones", description: "Select bones the have the deform option enabled (or disabled)", flags: REG_UNDO, properties: &["mode:enum(DEFORM,NO_DEFORM)"] },
    OperatorDef { idname: "POSE_OT_select_hierarchy", name: "Select Hierarchy", description: "Select immediate parent/children of selected bones", flags: REG_UNDO, properties: &["direction:enum(PARENT,CHILD)", "extend:bool"] },
    OperatorDef { idname: "POSE_OT_select_grouped", name: "Select Grouped", description: "Select all visible bones grouped by similar properties", flags: REG_UNDO, properties: &["type:enum(SAME_COLLECTION,SAME_COLOR,SAME_KEYINGSET,CHILDREN,IMMEDIATE_CHILDREN,PARENT,SIBLINGS)", "extend:bool"] },
    OperatorDef { idname: "POSE_OT_select_mirror", name: "Select Mirror", description: "Mirror the bone selection", flags: REG_UNDO, properties: &["extend:bool"] },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> PoseObject {
        let mut object = PoseObject::new("Rig");
        let mut spine = PoseBone::new("spine", None);
        spine.collections.insert("Body".into());
        let mut arm_l = PoseBone::new("arm.L", Some(0));
        arm_l.connected = true;
        arm_l.collections.insert("Arms".into());
        arm_l.color = Some((255, 0, 0));
        let mut hand_l = PoseBone::new("hand.L", Some(1));
        hand_l.connected = true;
        hand_l.collections.insert("Arms".into());
        hand_l.color = Some((255, 0, 0));
        let arm_r = PoseBone::new("arm.R", Some(0));
        object.bones = vec![spine, arm_l, hand_l, arm_r];
        object
    }

    #[test]
    fn linked_and_hierarchy() {
        let mut object = fixture();
        object.bones[1].selected = true;
        assert!(select_linked(&mut object, false));
        assert_eq!(object.selected(), vec![0, 1, 2]);
        object.bones.iter_mut().for_each(|b| b.selected = false);
        object.bones[2].selected = true;
        object.active_bone = Some(2);
        let mut actions = Vec::new();
        assert_eq!(select_hierarchy_exec(&mut object, HierarchyDirection::Parent, false, &mut actions),
                   OpStatus::Finished);
        assert_eq!(object.selected(), vec![1]);
        assert_eq!(object.active_bone, Some(1));
    }

    #[test]
    fn grouped_collection_color_mirror() {
        let mut object = fixture();
        object.bones[1].selected = true;
        object.active_bone = Some(1);
        let mut actions = Vec::new();
        select_grouped_exec(&mut object, SelectRelatedMode::SameCollection, false, &[], &mut actions);
        assert_eq!(object.selected(), vec![1, 2]);
        select_mirror_exec(&mut object, false, &mut actions);
        assert_eq!(object.selected(), vec![3]);
    }

    #[test]
    fn scaled_deform_and_all() {
        let mut object = fixture();
        object.bones[0].scale = [2.0, 1.0, 1.0];
        object.bones[3].deform = false;
        let mut actions = Vec::new();
        select_scaled_exec(&mut object, BoneScale::NonUniform, &mut actions);
        assert_eq!(object.selected(), vec![0]);
        let mut objects = vec![object];
        select_deform_exec(&mut objects, BoneDeform::NoDeform, &mut actions);
        assert_eq!(objects[0].selected(), vec![3]);
        select_all_exec(&mut objects, "INVERT", &mut actions);
        assert_eq!(objects[0].selected(), vec![0, 1, 2]);
    }

    #[test]
    fn constraint_relations() {
        let mut object = fixture();
        object.bones[3].constraints.push(Constraint {
            target_object: "Rig".into(), target_bone: Some("arm.L".into()) });
        object.bones[1].selected = true;
        let mut objects = vec![object];
        let mut actions = Vec::new();
        select_constrained_by_selection(&mut objects, &mut actions);
        assert_eq!(objects[0].selected(), vec![3]);
        select_constraint_target(&mut objects, &mut actions);
        assert_eq!(objects[0].selected(), vec![1]);
    }
}
