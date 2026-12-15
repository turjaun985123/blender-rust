//! Bone-collection operators: add/remove/move collections, assign and
//! unassign selected bones, select/deselect by collection, and the
//! move/assign-to-collection menu operators.
//!
//! Collections form a tree stored as a flat array: roots come first in
//! `root_count`, every entry knows its parent index and its child number
//! among siblings. Membership is a set of collection indices per bone.
//! UI menus, RNA and depsgraph tagging are recorded as [`Action`]s.

use std::collections::BTreeSet;

pub const ORIGINAL_PATH: &str = "source/blender/editors/armature/bone_collections.cc";
pub const ORIGINAL_LINES: u32 = 1309;
pub const STATUS: &str = "written-partial: UI menu construction, RNA property registration and depsgraph/notifier execution recorded as actions; library-override checks are stand-in flags";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Pose,
    EditArmature,
    Object,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    NotifyBoneCollection,
    TagSelectRecalc,
    TagSyncToEval,
    ReportError(String),
    ReportWarning(String),
    ShowMoveMenu { assign: bool },
    ExpandAncestors(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus {
    Finished,
    Cancelled,
    Interface,
}

#[derive(Clone, Debug)]
pub struct BoneCollection {
    pub name: String,
    pub parent: Option<usize>,
    pub child_number: i32,
    pub is_visible: bool,
    pub is_solo: bool,
    pub expanded: bool,
    /// False for collections coming from a linked library.
    pub editable: bool,
}

impl BoneCollection {
    pub fn new(name: impl Into<String>, parent: Option<usize>) -> Self {
        Self {
            name: name.into(),
            parent,
            child_number: 0,
            is_visible: true,
            is_solo: false,
            expanded: true,
            editable: true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Bone {
    pub name: String,
    pub selected: bool,
    pub selectable: bool,
    pub editable: bool,
    pub hidden: bool,
    pub collections: BTreeSet<usize>,
}

impl Bone {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            selected: false,
            selectable: true,
            editable: true,
            hidden: false,
            collections: BTreeSet::new(),
        }
    }
    pub fn is_member(&self, collection: usize) -> bool {
        self.collections.contains(&collection)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Armature {
    pub collections: Vec<BoneCollection>,
    pub root_count: usize,
    pub active_collection: Option<usize>,
    pub bones: Vec<Bone>,
    pub active_bone: Option<usize>,
    /// ID editable (local or local override).
    pub id_editable: bool,
    /// System-defined library override present.
    pub system_override: bool,
}

impl Armature {
    pub fn collection_by_name(&self, name: &str) -> Option<usize> {
        self.collections.iter().position(|c| c.name == name)
    }
    pub fn parent_index(&self, index: Option<usize>) -> Option<usize> {
        index.and_then(|i| self.collections.get(i)).and_then(|c| c.parent)
    }
    pub fn children_of(&self, parent: Option<usize>) -> Vec<usize> {
        let mut kids: Vec<usize> = self
            .collections
            .iter()
            .enumerate()
            .filter(|(_, c)| c.parent == parent)
            .map(|(i, _)| i)
            .collect();
        kids.sort_by_key(|&i| self.collections[i].child_number);
        kids
    }
    fn unique_name(&self, base: &str) -> String {
        if self.collection_by_name(base).is_none() {
            return base.to_string();
        }
        for n in 1..10_000 {
            let candidate = format!("{base}.{n:03}");
            if self.collection_by_name(&candidate).is_none() {
                return candidate;
            }
        }
        format!("{base}.9999")
    }
    /// Create a collection under `parent`, inserted after the active
    /// sibling when there is one (mirrors add-as-sibling behaviour).
    pub fn add_collection(
        &mut self,
        name: Option<&str>,
        parent: Option<usize>,
    ) -> usize {
        let name = self.unique_name(name.unwrap_or("Bone Collection"));
        let siblings = self.children_of(parent);
        let mut child_number = siblings
            .iter()
            .map(|&i| self.collections[i].child_number)
            .max()
            .map_or(0, |m| m + 1);
        if let Some(active) = self.active_collection {
            if self.collections.get(active).map(|c| c.parent) == Some(parent) {
                child_number = self.collections[active].child_number + 1;
                for &sib in &siblings {
                    if self.collections[sib].child_number >= child_number {
                        self.collections[sib].child_number += 1;
                    }
                }
            }
        }
        let mut coll = BoneCollection::new(name, parent);
        coll.child_number = child_number;
        self.collections.push(coll);
        if parent.is_none() {
            self.root_count += 1;
        }
        self.collections.len() - 1
    }
    /// Remove a collection and its descendants; memberships are dropped
    /// and indices above the removed range are remapped.
    pub fn remove_collection(&mut self, index: usize) -> bool {
        if index >= self.collections.len() {
            return false;
        }
        let mut doomed = BTreeSet::from([index]);
        loop {
            let before = doomed.len();
            for (i, c) in self.collections.iter().enumerate() {
                if c.parent.is_some_and(|p| doomed.contains(&p)) {
                    doomed.insert(i);
                }
            }
            if doomed.len() == before {
                break;
            }
        }
        let remap = |old: usize| -> Option<usize> {
            if doomed.contains(&old) {
                None
            } else {
                Some(old - doomed.iter().filter(|&&d| d < old).count())
            }
        };
        let mut kept = Vec::new();
        for (i, mut c) in self.collections.drain(..).enumerate() {
            if doomed.contains(&i) {
                continue;
            }
            c.parent = c.parent.and_then(remap);
            kept.push(c);
        }
        self.collections = kept;
        self.root_count = self.collections.iter().filter(|c| c.parent.is_none()).count();
        for bone in &mut self.bones {
            bone.collections = bone.collections.iter().filter_map(|&c| remap(c)).collect();
        }
        self.active_collection = self
            .active_collection
            .and_then(remap)
            .or_else(|| (!self.collections.is_empty()).then_some(0));
        true
    }
    /// Swap child numbers with the neighbouring sibling in `direction`
    /// (-1 up, +1 down). False when already at the edge.
    pub fn move_collection(&mut self, index: usize, direction: i32) -> bool {
        let Some(coll) = self.collections.get(index) else { return false };
        let siblings = self.children_of(coll.parent);
        let Some(pos) = siblings.iter().position(|&i| i == index) else { return false };
        let target = pos as i32 + direction.signum();
        if direction == 0 || target < 0 || target as usize >= siblings.len() {
            return false;
        }
        let other = siblings[target as usize];
        let a = self.collections[index].child_number;
        let b = self.collections[other].child_number;
        self.collections[index].child_number = b;
        self.collections[other].child_number = a;
        true
    }
    pub fn ancestors(&self, mut index: usize) -> Vec<usize> {
        let mut out = Vec::new();
        while let Some(parent) = self.collections.get(index).and_then(|c| c.parent) {
            out.push(parent);
            index = parent;
        }
        out
    }
    /// A bone is effectively visible when every collection it belongs to
    /// (or any solo collection it belongs to) allows it.
    pub fn bone_visible(&self, bone: &Bone) -> bool {
        if bone.hidden {
            return false;
        }
        let any_solo = self.collections.iter().any(|c| c.is_solo);
        if any_solo {
            return bone
                .collections
                .iter()
                .any(|&i| self.collections.get(i).is_some_and(|c| c.is_solo && c.is_visible));
        }
        bone.collections.is_empty()
            || bone
                .collections
                .iter()
                .any(|&i| self.collections.get(i).is_some_and(|c| c.is_visible))
    }
}

#[derive(Clone, Debug)]
pub struct Context {
    pub mode: Mode,
    pub has_armature: bool,
    pub poll_message: Option<String>,
    pub actions: Vec<Action>,
}

impl Context {
    pub fn new(mode: Mode) -> Self {
        Self { mode, has_armature: true, poll_message: None, actions: Vec::new() }
    }
    fn fail(&mut self, msg: &str) -> bool {
        self.poll_message = Some(msg.to_string());
        false
    }
}

pub fn bone_collection_add_poll(ctx: &mut Context, arm: Option<&Armature>) -> bool {
    let Some(arm) = arm.filter(|_| ctx.has_armature) else { return false };
    if !arm.id_editable {
        return ctx.fail(
            "Cannot add bone collections to a linked Armature without an override on the Armature Data",
        );
    }
    if arm.system_override {
        return ctx.fail(
            "Cannot add bone collections to a linked Armature with a system override; explicitly create an override on the Armature Data",
        );
    }
    true
}

pub fn active_bone_collection_poll(ctx: &mut Context, arm: Option<&Armature>) -> bool {
    let Some(arm) = arm.filter(|_| ctx.has_armature) else { return false };
    if arm.system_override {
        return ctx.fail(
            "Cannot update a linked Armature with a system override; explicitly create an override on the Armature Data",
        );
    }
    let Some(active) = arm.active_collection.and_then(|i| arm.collections.get(i)) else {
        return ctx.fail("Armature has no active bone collection, select one first");
    };
    if !active.editable {
        return ctx.fail("Cannot edit bone collections that are linked from another blend file");
    }
    true
}

pub fn collection_add_exec(ctx: &mut Context, arm: &mut Armature) -> OpStatus {
    let parent = arm.parent_index(arm.active_collection);
    let index = arm.add_collection(None, parent);
    arm.active_collection = Some(index);
    ctx.actions.push(Action::ExpandAncestors(index));
    ctx.actions.push(Action::NotifyBoneCollection);
    OpStatus::Finished
}

pub fn collection_remove_exec(ctx: &mut Context, arm: &mut Armature) -> OpStatus {
    let Some(active) = arm.active_collection else { return OpStatus::Cancelled };
    if !arm.remove_collection(active) {
        return OpStatus::Cancelled;
    }
    ctx.actions.push(Action::NotifyBoneCollection);
    ctx.actions.push(Action::TagSelectRecalc);
    OpStatus::Finished
}

pub fn collection_move_exec(ctx: &mut Context, arm: &mut Armature, direction: i32) -> OpStatus {
    let Some(active) = arm.active_collection else { return OpStatus::Cancelled };
    if !arm.move_collection(active, direction) {
        return OpStatus::Cancelled;
    }
    ctx.actions.push(Action::NotifyBoneCollection);
    OpStatus::Finished
}

fn named_or_active(
    ctx: &mut Context,
    arm: &Armature,
    name: &str,
) -> Option<usize> {
    if name.is_empty() {
        return arm.active_collection;
    }
    match arm.collection_by_name(name) {
        Some(i) => Some(i),
        None => {
            ctx.actions
                .push(Action::ReportError(format!("No bone collection named '{name}'")));
            None
        }
    }
}

/// Assign (`assign=true`) or unassign every selected bone. Returns
/// (made_changes, had_selected_bones). Edit-mode bones must be editable,
/// pose bones must be selectable.
pub fn assign_selected(
    arm: &mut Armature,
    collection: usize,
    assign: bool,
    mode: Mode,
) -> (bool, bool) {
    let mut changed = false;
    let mut had = false;
    for bone in &mut arm.bones {
        if !bone.selected {
            continue;
        }
        let eligible = match mode {
            Mode::EditArmature => bone.editable,
            Mode::Pose => bone.selectable,
            _ => false,
        };
        if !eligible {
            continue;
        }
        had = true;
        changed |= if assign {
            bone.collections.insert(collection)
        } else {
            bone.collections.remove(&collection)
        };
    }
    (changed, had)
}

pub fn bone_collection_assign_poll(ctx: &mut Context, arm: Option<&Armature>) -> bool {
    if !matches!(ctx.mode, Mode::Pose | Mode::EditArmature) {
        return false;
    }
    let Some(arm) = arm else { return false };
    if arm.system_override {
        return ctx.fail("Cannot update a linked Armature with a system override");
    }
    arm.bones.iter().any(|b| b.selected)
}

fn assign_exec(
    ctx: &mut Context,
    arm: &mut Armature,
    name: &str,
    assign: bool,
) -> OpStatus {
    let Some(collection) = named_or_active(ctx, arm, name) else {
        return OpStatus::Cancelled;
    };
    let (changed, had) = assign_selected(arm, collection, assign, ctx.mode);
    if !had {
        ctx.actions.push(Action::ReportWarning("No bones selected".into()));
        return OpStatus::Cancelled;
    }
    if changed {
        ctx.actions.push(Action::NotifyBoneCollection);
        ctx.actions.push(Action::TagSyncToEval);
    }
    OpStatus::Finished
}

pub fn collection_assign_exec(ctx: &mut Context, arm: &mut Armature, name: &str) -> OpStatus {
    assign_exec(ctx, arm, name, true)
}
pub fn collection_unassign_exec(ctx: &mut Context, arm: &mut Armature, name: &str) -> OpStatus {
    assign_exec(ctx, arm, name, false)
}

pub fn collection_create_and_assign_exec(
    ctx: &mut Context,
    arm: &mut Armature,
    name: &str,
) -> OpStatus {
    let parent = arm.parent_index(arm.active_collection);
    let index = arm.add_collection((!name.is_empty()).then_some(name), parent);
    arm.active_collection = Some(index);
    let (_, had) = assign_selected(arm, index, true, ctx.mode);
    if !had {
        ctx.actions.push(Action::ReportWarning("No bones selected".into()));
    }
    ctx.actions.push(Action::NotifyBoneCollection);
    ctx.actions.push(Action::TagSyncToEval);
    OpStatus::Finished
}

pub fn collection_unassign_named_exec(
    ctx: &mut Context,
    arm: &mut Armature,
    collection_name: &str,
    bone_name: &str,
) -> OpStatus {
    let Some(collection) = named_or_active(ctx, arm, collection_name) else {
        return OpStatus::Cancelled;
    };
    let bone_index = if bone_name.is_empty() {
        arm.active_bone
    } else {
        arm.bones.iter().position(|b| b.name == bone_name)
    };
    let Some(bone) = bone_index.and_then(|i| arm.bones.get_mut(i)) else {
        ctx.actions.push(Action::ReportError(format!("No bone named '{bone_name}'")));
        return OpStatus::Cancelled;
    };
    if bone.collections.remove(&collection) {
        ctx.actions.push(Action::NotifyBoneCollection);
        ctx.actions.push(Action::TagSyncToEval);
    }
    OpStatus::Finished
}

pub fn armature_bone_select_poll(ctx: &mut Context, arm: Option<&Armature>) -> bool {
    if !matches!(ctx.mode, Mode::Pose | Mode::EditArmature) {
        return false;
    }
    arm.is_some_and(|a| a.active_collection.is_some())
        || ctx.fail("Armature has no active bone collection, select one first")
}

/// Select or deselect all (selectable/editable) members of a collection.
pub fn bone_collection_select(
    arm: &mut Armature,
    collection: usize,
    select: bool,
    mode: Mode,
) -> usize {
    let mut count = 0;
    for bone in &mut arm.bones {
        if !bone.is_member(collection) {
            continue;
        }
        let eligible = match mode {
            Mode::EditArmature => bone.editable,
            Mode::Pose => bone.selectable && !bone.hidden,
            _ => false,
        };
        if eligible && bone.selected != select {
            bone.selected = select;
            count += 1;
        }
    }
    count
}

fn select_exec(ctx: &mut Context, arm: &mut Armature, select: bool) -> OpStatus {
    let Some(active) = arm.active_collection else { return OpStatus::Cancelled };
    bone_collection_select(arm, active, select, ctx.mode);
    ctx.actions.push(Action::NotifyBoneCollection);
    ctx.actions.push(Action::TagSelectRecalc);
    OpStatus::Finished
}
pub fn collection_select_exec(ctx: &mut Context, arm: &mut Armature) -> OpStatus {
    select_exec(ctx, arm, true)
}
pub fn collection_deselect_exec(ctx: &mut Context, arm: &mut Armature) -> OpStatus {
    select_exec(ctx, arm, false)
}

/// Shared core of move/assign-to-collection: resolve target (existing
/// index, or create from `new_name` under parent `collection_index`),
/// then move (replace memberships) or toggle-assign selected bones.
pub fn add_or_move_to_collection(
    ctx: &mut Context,
    arm: &mut Armature,
    collection_index: i32,
    new_name: Option<&str>,
    move_bones: bool,
) -> OpStatus {
    let target = if let Some(name) = new_name.filter(|n| !n.is_empty()) {
        let parent = usize::try_from(collection_index)
            .ok()
            .filter(|&i| i < arm.collections.len());
        let index = arm.add_collection(Some(name), parent);
        arm.active_collection = Some(index);
        index
    } else if collection_index >= 0 && (collection_index as usize) < arm.collections.len() {
        collection_index as usize
    } else {
        ctx.actions.push(Action::ReportError("Invalid bone collection index".into()));
        return OpStatus::Cancelled;
    };
    if move_bones {
        for bone in &mut arm.bones {
            if bone.selected {
                bone.collections.clear();
                bone.collections.insert(target);
            }
        }
    } else {
        // Toggle: if the active bone is already a member, unassign all
        // selected; otherwise assign all selected.
        let active_is_member = arm
            .active_bone
            .and_then(|i| arm.bones.get(i))
            .is_some_and(|b| b.is_member(target));
        assign_selected(arm, target, !active_is_member, ctx.mode);
    }
    ctx.actions.push(Action::NotifyBoneCollection);
    ctx.actions.push(Action::TagSyncToEval);
    OpStatus::Finished
}

pub fn move_to_collection_poll(ctx: &mut Context, arm: Option<&Armature>) -> bool {
    matches!(ctx.mode, Mode::Pose | Mode::EditArmature)
        && arm.is_some_and(|a| a.bones.iter().any(|b| b.selected))
}

/// Menu rows for move/assign: one per collection (depth-indented, icon
/// reflects membership of the active bone) plus a "New Collection" row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuItem {
    pub label: String,
    pub collection_index: i32,
    pub depth: usize,
    pub icon: &'static str,
}

pub fn move_to_collection_menu(arm: &Armature, assign: bool) -> Vec<MenuItem> {
    fn walk(arm: &Armature, parent: Option<usize>, depth: usize, out: &mut Vec<MenuItem>) {
        for index in arm.children_of(parent) {
            let member = arm
                .active_bone
                .and_then(|i| arm.bones.get(i))
                .is_some_and(|b| b.is_member(index));
            out.push(MenuItem {
                label: arm.collections[index].name.clone(),
                collection_index: index as i32,
                depth,
                icon: if member { "REMOVE" } else { "ADD" },
            });
            walk(arm, Some(index), depth + 1, out);
        }
    }
    let mut items = Vec::new();
    walk(arm, None, 0, &mut items);
    let _ = assign;
    items.push(MenuItem {
        label: "New Collection".into(),
        collection_index: -1,
        depth: 0,
        icon: "ADD",
    });
    items
}

pub fn move_to_collection_invoke(ctx: &mut Context, assign: bool) -> OpStatus {
    ctx.actions.push(Action::ShowMoveMenu { assign });
    OpStatus::Interface
}

#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub poll: &'static str,
    pub flags: &'static [&'static str],
    pub properties: &'static [&'static str],
}

const REG_UNDO: &[&str] = &["REGISTER", "UNDO"];

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "ARMATURE_OT_collection_add", name: "Add Bone Collection", description: "Add a new bone collection", poll: "bone_collection_add_poll", flags: REG_UNDO, properties: &[] },
    OperatorDef { idname: "ARMATURE_OT_collection_remove", name: "Remove Bone Collection", description: "Remove the active bone collection", poll: "active_bone_collection_poll", flags: REG_UNDO, properties: &[] },
    OperatorDef { idname: "ARMATURE_OT_collection_move", name: "Move Bone Collection", description: "Change position of active Bone Collection in list of Bone collections", poll: "active_bone_collection_poll", flags: REG_UNDO, properties: &["direction:enum(UP=-1,DOWN=1)"] },
    OperatorDef { idname: "ARMATURE_OT_collection_assign", name: "Add Selected Bones to Collection", description: "Add selected bones to the chosen bone collection", poll: "bone_collection_assign_poll", flags: REG_UNDO, properties: &["name:string(max=64)"] },
    OperatorDef { idname: "ARMATURE_OT_collection_create_and_assign", name: "Add Selected Bones to New Collection", description: "Create a new bone collection and assign all selected bones", poll: "bone_collection_create_and_assign_poll", flags: REG_UNDO, properties: &["name:string(max=64)"] },
    OperatorDef { idname: "ARMATURE_OT_collection_unassign", name: "Remove Selected from Bone collections", description: "Remove selected bones from the active bone collection", poll: "bone_collection_assign_poll", flags: REG_UNDO, properties: &["name:string(max=64)"] },
    OperatorDef { idname: "ARMATURE_OT_collection_unassign_named", name: "Remove Bone from Bone Collection", description: "Unassign the named bone from this bone collection", poll: "active_bone_collection_poll", flags: REG_UNDO, properties: &["name:string(max=64)", "bone_name:string(max=64)"] },
    OperatorDef { idname: "ARMATURE_OT_collection_select", name: "Select Bones of Bone Collection", description: "Select bones in active Bone Collection", poll: "armature_bone_select_poll", flags: REG_UNDO, properties: &[] },
    OperatorDef { idname: "ARMATURE_OT_collection_deselect", name: "Deselect Bone Collection", description: "Deselect bones of active Bone Collection", poll: "armature_bone_select_poll", flags: REG_UNDO, properties: &[] },
    OperatorDef { idname: "ARMATURE_OT_move_to_collection", name: "Move to Collection", description: "Move bones to a collection", poll: "move_to_collection_poll", flags: REG_UNDO, properties: &["collection_index:int(default=-1)", "new_collection_name:string"] },
    OperatorDef { idname: "ARMATURE_OT_assign_to_collection", name: "Assign to Collection", description: "Assign all selected bones to a collection, or unassign them, depending on whether the active bone is already assigned or not", poll: "move_to_collection_poll", flags: REG_UNDO, properties: &["collection_index:int(default=-1)", "new_collection_name:string"] },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Armature {
        let mut arm = Armature { id_editable: true, ..Default::default() };
        let root = arm.add_collection(Some("Root"), None);
        let child = arm.add_collection(Some("Child"), Some(root));
        arm.active_collection = Some(child);
        let mut bone = Bone::new("spine");
        bone.selected = true;
        bone.collections.insert(child);
        arm.bones.push(bone);
        arm.active_bone = Some(0);
        arm
    }

    #[test]
    fn add_as_sibling_and_unique_names() {
        let mut arm = fixture();
        let mut ctx = Context::new(Mode::Pose);
        assert!(bone_collection_add_poll(&mut ctx, Some(&arm)));
        assert_eq!(collection_add_exec(&mut ctx, &mut arm), OpStatus::Finished);
        let new = arm.active_collection.unwrap();
        assert_eq!(arm.collections[new].parent, Some(0));
        assert_eq!(arm.add_collection(Some("Root"), None), 3);
        assert_eq!(arm.collections[3].name, "Root.001");
    }

    #[test]
    fn remove_remaps_membership() {
        let mut arm = fixture();
        assert!(arm.remove_collection(0));
        assert!(arm.collections.is_empty());
        assert!(arm.bones[0].collections.is_empty());
    }

    #[test]
    fn move_and_select() {
        let mut arm = fixture();
        let other = arm.add_collection(Some("Other"), None);
        arm.active_collection = Some(other);
        let mut ctx = Context::new(Mode::Pose);
        assert_eq!(collection_move_exec(&mut ctx, &mut arm, -1), OpStatus::Finished);
        assert_eq!(collection_move_exec(&mut ctx, &mut arm, -1), OpStatus::Cancelled);
        arm.active_collection = Some(1);
        arm.bones[0].selected = false;
        assert_eq!(collection_select_exec(&mut ctx, &mut arm), OpStatus::Finished);
        assert!(arm.bones[0].selected);
    }

    #[test]
    fn assign_toggle_and_menu() {
        let mut arm = fixture();
        let mut ctx = Context::new(Mode::Pose);
        // Active bone is a member of Child (1): assign toggles it off.
        assert_eq!(
            add_or_move_to_collection(&mut ctx, &mut arm, 1, None, false),
            OpStatus::Finished
        );
        assert!(!arm.bones[0].is_member(1));
        let menu = move_to_collection_menu(&arm, true);
        assert_eq!(menu.last().unwrap().label, "New Collection");
        assert_eq!(menu[1].depth, 1);
    }
}
