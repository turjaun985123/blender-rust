//! Rust equivalent of outliner selection and activation.
//!
//! Covers interaction-mode toggling from the mode column, per-kind
//! element activation (objects, materials, camera, world, bones, pose
//! channels, modifiers, constraints, strips, collections, ...), active
//! draw-state queries, properties-editor tab sync, item selection with
//! extend/range/recursive variants, and the item-activate, box-select
//! and walk-select operators. Tree navigation uses index paths into the
//! owned tree, which preserves the visible-row ordering upstream gets
//! from intrusive sibling/parent links.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/outliner_select.cc";
pub const ORIGINAL_LINES: u32 = 2380;
pub const STATUS: &str = "written-partial: mode enter/exit, undo pushes, notifiers and properties-editor sync recorded as effects; object/bone/strip activation over stand-in scene state";

pub mod tse {
    pub const CLOSED: i16 = 1 << 0;
    pub const SELECTED: i16 = 1 << 1;
    pub const ACTIVE: i16 = 1 << 9;
}

/// Tree-store kinds (DNA discriminants).
pub mod tse_type {
    pub const SOME_ID: i16 = 0;
    pub const DEFGROUP_BASE: i16 = 3;
    pub const DEFGROUP: i16 = 4;
    pub const BONE: i16 = 5;
    pub const EBONE: i16 = 6;
    pub const CONSTRAINT_BASE: i16 = 7;
    pub const CONSTRAINT: i16 = 8;
    pub const MODIFIER_BASE: i16 = 9;
    pub const MODIFIER: i16 = 10;
    pub const POSE_BASE: i16 = 13;
    pub const POSE_CHANNEL: i16 = 14;
    pub const R_LAYER: i16 = 20;
    pub const BONE_COLLECTION_BASE: i16 = 24;
    pub const BONE_COLLECTION: i16 = 25;
    pub const STRIP: i16 = 26;
    pub const STRIP_DUP: i16 = 28;
    pub const LINKED_PSYS: i16 = 29;
    pub const GP_LAYER: i16 = 37;
    pub const LAYER_COLLECTION: i16 = 38;
    pub const VIEW_COLLECTION_BASE: i16 = 40;
    pub const GPENCIL_EFFECT_BASE: i16 = 42;
    pub const GPENCIL_EFFECT: i16 = 43;
    pub const GREASE_PENCIL_NODE: i16 = 48;
    pub const LINKED_NODE_TREE: i16 = 49;
    pub const SHAPE_KEY_BLOCK: i16 = 51;
    pub const SHAPE_KEY_BASE: i16 = 52;
}

const fn id2(a: u8, b: u8) -> u16 {
    ((b as u16) << 8) | a as u16
}
pub mod id_type {
    use super::id2;
    pub const ID_SCE: u16 = id2(b'S', b'C');
    pub const ID_OB: u16 = id2(b'O', b'B');
    pub const ID_ME: u16 = id2(b'M', b'E');
    pub const ID_CU_LEGACY: u16 = id2(b'C', b'U');
    pub const ID_MB: u16 = id2(b'M', b'B');
    pub const ID_IM: u16 = id2(b'I', b'M');
    pub const ID_LT: u16 = id2(b'L', b'T');
    pub const ID_LA: u16 = id2(b'L', b'A');
    pub const ID_CA: u16 = id2(b'C', b'A');
    pub const ID_SPK: u16 = id2(b'S', b'K');
    pub const ID_AR: u16 = id2(b'A', b'R');
    pub const ID_GD_LEGACY: u16 = id2(b'G', b'D');
    pub const ID_GP: u16 = id2(b'G', b'P');
    pub const ID_LP: u16 = id2(b'L', b'P');
    pub const ID_CV: u16 = id2(b'C', b'V');
    pub const ID_PT: u16 = id2(b'P', b'T');
    pub const ID_VO: u16 = id2(b'V', b'O');
    pub const ID_MA: u16 = id2(b'M', b'A');
    pub const ID_WO: u16 = id2(b'W', b'O');
    pub const ID_GR: u16 = id2(b'G', b'R');
    pub const ID_TXT: u16 = id2(b'T', b'X');
}

pub const SO_SYNC_SELECT: i16 = 1 << 5;
pub const SO_VIEW_LAYER: i16 = 15;

/// Draw state for activeness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DrawState {
    None = 0,
    Normal = 1,
    Active = 2,
}

/// Selection change requested on activation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetState {
    None,
    Normal,
    Extend,
}

/// Item-select action bits.
pub mod item_select {
    pub const DESELECT: u32 = 0;
    pub const SELECT: u32 = 1 << 0;
    pub const SELECT_DATA: u32 = 1 << 1;
    pub const ACTIVATE: u32 = 1 << 2;
    pub const EXTEND: u32 = 1 << 3;
    pub const RECURSIVE: u32 = 1 << 4;
}

/// Select-operation enum for box select (eSelectOp).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum SelectOp {
    Add = 1,
    Sub = 2,
    Set = 3,
    And = 4,
    Xor = 5,
}

impl SelectOp {
    pub fn use_pre_deselect(self) -> bool {
        self == Self::Set
    }
}

/// Walk directions (UI_SELECT_WALK_*).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WalkDirection {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorStatus(pub u32);
impl OperatorStatus {
    pub const FINISHED: Self = Self(1);
    pub const CANCELLED: Self = Self(2);
    pub const PASS_THROUGH: Self = Self(8);
}
impl std::ops::BitOr for OperatorStatus {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

/// Operator definitions in this module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub poll: &'static str,
    pub flag: u32,
    pub properties: &'static [&'static str],
}

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef {
        idname: "OUTLINER_OT_item_activate",
        name: "Select",
        description: "Handle mouse clicks to select and activate items",
        poll: "ED_operator_region_outliner_active",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO,
        properties: &["extend", "extend_range", "deselect_all", "recurse"],
    },
    OperatorDef {
        idname: "OUTLINER_OT_select_box",
        name: "Box Select",
        description: "Use box selection to select tree elements",
        poll: "ED_operator_region_outliner_active",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO,
        properties: &["tweak", "xmin", "xmax", "ymin", "ymax", "mode"],
    },
    OperatorDef {
        idname: "OUTLINER_OT_select_walk",
        name: "Walk Select",
        description: "Use walk navigation to select tree elements",
        poll: "ED_operator_outliner_active",
        flag: OPTYPE_REGISTER | OPTYPE_UNDO,
        properties: &["direction", "extend", "toggle_all"],
    },
];

/// One tree row.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeElement {
    pub name: String,
    pub store_type: i16,
    pub flag: i16,
    pub idcode: u16,
    pub id_uid: Option<u32>,
    /// Direct-data uid (bone, strip, view layer, modifier, ...).
    pub data_uid: Option<u32>,
    pub index: i16,
    pub xs: i32,
    pub ys: i32,
    pub xend: i16,
    pub subtree: Vec<TreeElement>,
}

impl TreeElement {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), ..Self::default() }
    }
    pub fn object(name: impl Into<String>, uid: u32) -> Self {
        Self {
            name: name.into(),
            store_type: tse_type::SOME_ID,
            idcode: id_type::ID_OB,
            id_uid: Some(uid),
            ..Self::default()
        }
    }
    pub fn is_closed(&self) -> bool {
        (self.flag & tse::CLOSED) != 0
    }
    pub fn is_selected(&self) -> bool {
        (self.flag & tse::SELECTED) != 0
    }
    pub fn is_active(&self) -> bool {
        (self.flag & tse::ACTIVE) != 0
    }
}

pub type Path = Vec<usize>;

pub fn at<'a>(tree: &'a [TreeElement], path: &[usize]) -> Option<&'a TreeElement> {
    let (first, rest) = path.split_first()?;
    let te = tree.get(*first)?;
    if rest.is_empty() {
        Some(te)
    } else {
        at(&te.subtree, rest)
    }
}

pub fn at_mut<'a>(tree: &'a mut [TreeElement], path: &[usize]) -> Option<&'a mut TreeElement> {
    let (first, rest) = path.split_first()?;
    let te = tree.get_mut(*first)?;
    if rest.is_empty() {
        Some(te)
    } else {
        at_mut(&mut te.subtree, rest)
    }
}

/// Paths of all rows in pre-order, descending only into open rows when
/// `visible_only` (the rows a user can see/click).
pub fn flatten_paths(tree: &[TreeElement], visible_only: bool) -> Vec<Path> {
    fn walk(tree: &[TreeElement], visible_only: bool, prefix: &mut Path, out: &mut Vec<Path>) {
        for (i, te) in tree.iter().enumerate() {
            prefix.push(i);
            out.push(prefix.clone());
            if !visible_only || !te.is_closed() {
                walk(&te.subtree, visible_only, prefix, out);
            }
            prefix.pop();
        }
    }
    let mut out = Vec::new();
    walk(tree, visible_only, &mut Vec::new(), &mut out);
    out
}

/// A row is visible when every ancestor is open.
pub fn is_element_visible(tree: &[TreeElement], path: &[usize]) -> bool {
    for depth in 1..path.len() {
        if let Some(ancestor) = at(tree, &path[..depth]) {
            if ancestor.is_closed() {
                return false;
            }
        }
    }
    at(tree, path).is_some()
}

/// Object stand-in for mode/selection logic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectState {
    pub uid: u32,
    pub object_type: ObjectType,
    pub mode: ObjectMode,
    pub editable: bool,
    pub enabled_maybe_visible: bool,
    pub selected: bool,
    pub parent_uid: Option<u32>,
    pub active_material_index: i32,
    pub material_on_object: Vec<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType {
    Mesh,
    Armature,
    GreasePencil,
    Camera,
    Light,
    Empty,
    Other,
}

impl ObjectType {
    pub fn supports_editmode(self) -> bool {
        matches!(self, Self::Mesh | Self::Armature | Self::GreasePencil | Self::Other)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectMode {
    Object,
    Edit,
    Pose,
    Sculpt,
    Other,
}

/// Scene-side state activation writes to.
#[derive(Clone, Debug, Default)]
pub struct SceneState {
    pub objects: Vec<ObjectState>,
    pub active_object_uid: Option<u32>,
    pub active_scene_uid: Option<u32>,
    pub active_view_layer_uid: Option<u32>,
    pub active_camera_uid: Option<u32>,
    pub active_world_uid: Option<u32>,
    pub active_material_uid: Option<u32>,
    pub active_defgroup_uid: Option<u32>,
    pub active_gp_layer_uid: Option<u32>,
    pub active_bone_collection_uid: Option<u32>,
    pub active_pose_bone_uid: Option<u32>,
    pub active_bone_uid: Option<u32>,
    pub active_edit_bone_uid: Option<u32>,
    pub active_modifier_uid: Option<u32>,
    pub active_particle_system_uid: Option<u32>,
    pub active_constraint_uid: Option<u32>,
    pub active_strip_uid: Option<u32>,
    pub active_text_uid: Option<u32>,
    pub active_shape_key_index: i32,
    pub layer_collection_active_uid: Option<u32>,
    pub mode_lock: bool,
    /// Recorded side effects.
    pub undo_pushes: Vec<&'static str>,
    pub warnings: Vec<&'static str>,
    pub sync_from_object_tagged: bool,
}

impl SceneState {
    pub fn object(&self, uid: u32) -> Option<&ObjectState> {
        self.objects.iter().find(|o| o.uid == uid)
    }
    pub fn object_mut(&mut self, uid: u32) -> Option<&mut ObjectState> {
        self.objects.iter_mut().find(|o| o.uid == uid)
    }
    pub fn active_object(&self) -> Option<&ObjectState> {
        self.active_object_uid.and_then(|uid| self.object(uid))
    }
    fn deselect_all(&mut self) {
        for ob in &mut self.objects {
            ob.selected = false;
        }
    }
}

/// Edit-mode toggle for one object (extend-click in mode column).
/// Exiting deselects, entering selects; both push undo when changed.
pub fn do_item_editmode_toggle(scene: &mut SceneState, object_uid: u32) -> bool {
    let Some(ob) = scene.object_mut(object_uid) else { return false };
    if ob.mode == ObjectMode::Edit {
        ob.mode = ObjectMode::Object;
        ob.selected = false;
    } else {
        if !ob.object_type.supports_editmode() {
            return false;
        }
        ob.mode = ObjectMode::Edit;
        ob.selected = true;
    }
    scene.sync_from_object_tagged = true;
    scene.undo_pushes.push("Outliner Edit Mode Toggle");
    true
}

/// Pose-mode toggle; non-editable data warns and does nothing.
pub fn do_item_posemode_toggle(scene: &mut SceneState, object_uid: u32) -> bool {
    let Some(ob) = scene.object(object_uid) else { return false };
    if !ob.editable {
        scene.warnings.push("Cannot pose non-editable data");
        return false;
    }
    let ob = scene.object_mut(object_uid).unwrap();
    if ob.mode == ObjectMode::Pose {
        ob.mode = ObjectMode::Object;
        ob.selected = false;
    } else {
        ob.mode = ObjectMode::Pose;
        ob.selected = true;
    }
    scene.sync_from_object_tagged = true;
    scene.undo_pushes.push("Outliner Pose Mode Toggle");
    true
}

/// Swap the mode-carrying active object: leave mode, reselect, re-enter.
pub fn do_item_mode_toggle_generic(scene: &mut SceneState, object_uid: u32) -> bool {
    let Some(active) = scene.active_object() else { return false };
    let active_mode = active.mode;
    let active_uid = active.uid;
    if active_uid == object_uid {
        return false;
    }
    if let Some(ob) = scene.object_mut(active_uid) {
        ob.mode = ObjectMode::Object;
    }
    scene.deselect_all();
    if let Some(ob) = scene.object_mut(object_uid) {
        ob.selected = true;
        ob.mode = active_mode;
    }
    scene.active_object_uid = Some(object_uid);
    scene.undo_pushes.push("Change Active");
    scene.sync_from_object_tagged = true;
    true
}

/// Mode-column click dispatch. Hidden objects outside the current mode
/// are ignored; extend toggles edit/pose membership instead of swapping.
pub fn outliner_item_mode_toggle(
    scene: &mut SceneState,
    te: &TreeElement,
    do_extend: bool,
    edit_object_uid: Option<u32>,
    pose_object_uid: Option<u32>,
) -> bool {
    if te.store_type != tse_type::SOME_ID || te.idcode != id_type::ID_OB {
        return false;
    }
    let Some(uid) = te.id_uid else { return false };
    let Some(ob) = scene.object(uid) else { return false };
    let active_mode = scene.active_object().map_or(ObjectMode::Object, |o| o.mode);
    if !ob.enabled_maybe_visible && ob.mode != active_mode {
        return false;
    }
    let object_type = ob.object_type;
    if !do_extend {
        do_item_mode_toggle_generic(scene, uid)
    } else if edit_object_uid.is_some() && object_type.supports_editmode() {
        // Grease Pencil has no multi-object editing yet.
        if object_type != ObjectType::GreasePencil {
            do_item_editmode_toggle(scene, uid)
        } else {
            false
        }
    } else if pose_object_uid.is_some() && object_type == ObjectType::Armature {
        do_item_posemode_toggle(scene, uid)
    } else {
        false
    }
}

/// Recursive object (de)selection through the parent hierarchy.
pub fn object_select_recursive(scene: &mut SceneState, parent_uid: u32, select: bool) {
    fn is_child(scene: &SceneState, parent: u32, uid: u32) -> bool {
        let mut cur = scene.object(uid).and_then(|o| o.parent_uid);
        while let Some(p) = cur {
            if p == parent {
                return true;
            }
            cur = scene.object(p).and_then(|o| o.parent_uid);
        }
        false
    }
    let targets: Vec<u32> = scene
        .objects
        .iter()
        .filter(|o| o.enabled_maybe_visible && is_child(scene, parent_uid, o.uid))
        .map(|o| o.uid)
        .collect();
    for uid in targets {
        if let Some(ob) = scene.object_mut(uid) {
            ob.selected = select;
        }
    }
}

/// Bone stand-in for recursive bone selection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoneState {
    pub uid: u32,
    pub parent_uid: Option<u32>,
    pub selectable: bool,
    pub selected: bool,
    pub tip_selected: bool,
    pub root_selected: bool,
}

/// Select/deselect all descendants of a bone. Selecting respects
/// selectability; deselecting clears tip/root flags too.
pub fn bone_select_recursive(bones: &mut [BoneState], parent_uid: u32, select: bool, edit: bool) {
    fn is_descendant(bones: &[BoneState], parent: u32, uid: u32) -> bool {
        let mut cur = bones.iter().find(|b| b.uid == uid).and_then(|b| b.parent_uid);
        while let Some(p) = cur {
            if p == parent {
                return true;
            }
            cur = bones.iter().find(|b| b.uid == p).and_then(|b| b.parent_uid);
        }
        false
    }
    let targets: Vec<u32> = bones
        .iter()
        .filter(|b| is_descendant(bones, parent_uid, b.uid))
        .map(|b| b.uid)
        .collect();
    for uid in targets {
        if let Some(bone) = bones.iter_mut().find(|b| b.uid == uid) {
            if select && bone.selectable {
                bone.selected = true;
                if edit {
                    bone.tip_selected = true;
                    bone.root_selected = true;
                }
            } else if !select {
                bone.selected = false;
                bone.tip_selected = false;
                bone.root_selected = false;
            }
        }
    }
}

/// What an activation changed, for caller bookkeeping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivationEffect {
    None,
    Object,
    Material,
    Camera,
    World,
    Scene,
    ViewLayer,
    LayerCollection,
    DefGroup,
    GreasePencilLayer,
    BoneCollection,
    PoseBone,
    Bone,
    EditBone,
    Modifier,
    ParticleSystem,
    Constraint,
    Strip,
    Text,
    ShapeKey,
}

/// Activate an object row (or a child row, searching back to its object
/// via `object_uid`). Extend toggles selection; normal activation
/// deselects others unless mode-lock keeps mode members selected;
/// recursive applies the resulting state to the object hierarchy.
pub fn tree_element_object_activate(
    scene: &mut SceneState,
    object_uid: u32,
    set: SetState,
    recursive: bool,
) -> ActivationEffect {
    if scene.object(object_uid).is_none() {
        return ActivationEffect::None;
    }
    // Child of the already-active object with no selection change: no-op.
    if set == SetState::None && scene.active_object_uid == Some(object_uid) {
        return ActivationEffect::None;
    }
    match set {
        SetState::Extend => {
            if let Some(ob) = scene.object_mut(object_uid) {
                ob.selected = !ob.selected;
            }
        }
        SetState::Normal | SetState::None => {
            if !recursive {
                let keep_mode_members = scene.mode_lock
                    && scene.object(object_uid).is_some_and(|o| o.mode != ObjectMode::Object);
                if !keep_mode_members {
                    scene.deselect_all();
                }
                if let Some(ob) = scene.object_mut(object_uid) {
                    ob.selected = true;
                }
            }
        }
    }
    if recursive {
        let selected = scene.object(object_uid).is_some_and(|o| o.selected);
        object_select_recursive(scene, object_uid, selected);
    }
    if set != SetState::None && !recursive {
        scene.active_object_uid = Some(object_uid);
    }
    ActivationEffect::Object
}

/// Activate a material slot on the active object. `on_object` records
/// whether the slot lives on the object (vs its data).
pub fn tree_element_material_activate(
    scene: &mut SceneState,
    material_uid: u32,
    slot_index: i16,
    parent_is_object: bool,
) -> ActivationEffect {
    let Some(active_uid) = scene.active_object_uid else {
        return ActivationEffect::None;
    };
    let Some(ob) = scene.object_mut(active_uid) else {
        return ActivationEffect::None;
    };
    if ob.material_on_object.is_empty() {
        return ActivationEffect::None;
    }
    ob.active_material_index = slot_index as i32 + 1;
    if let Some(slot) = ob.material_on_object.get_mut(slot_index as usize) {
        *slot = parent_is_object;
    }
    scene.active_material_uid = Some(material_uid);
    ActivationEffect::Material
}

/// Generic per-kind activation dispatch.
pub fn tree_element_activate(
    scene: &mut SceneState,
    te: &TreeElement,
    set: SetState,
    recursive: bool,
    handle_all_types: bool,
) -> ActivationEffect {
    if te.store_type == tse_type::SOME_ID {
        match te.idcode {
            id_type::ID_OB => {
                return te.id_uid.map_or(ActivationEffect::None, |uid| {
                    tree_element_object_activate(scene, uid, set, recursive)
                });
            }
            id_type::ID_SCE => {
                scene.active_scene_uid = te.id_uid;
                return ActivationEffect::Scene;
            }
            id_type::ID_CA => {
                scene.active_camera_uid = te.id_uid;
                return ActivationEffect::Camera;
            }
            id_type::ID_WO => {
                scene.active_world_uid = te.id_uid;
                return ActivationEffect::World;
            }
            id_type::ID_MA => {
                return te.id_uid.map_or(ActivationEffect::None, |uid| {
                    tree_element_material_activate(scene, uid, te.index, true)
                });
            }
            id_type::ID_TXT => {
                scene.active_text_uid = te.id_uid;
                return ActivationEffect::Text;
            }
            _ => {}
        }
    }
    if !handle_all_types {
        return ActivationEffect::None;
    }
    tree_element_type_active_set(scene, te)
}

/// Activation for non-ID rows.
pub fn tree_element_type_active_set(scene: &mut SceneState, te: &TreeElement) -> ActivationEffect {
    match te.store_type {
        tse_type::R_LAYER => {
            scene.active_view_layer_uid = te.data_uid;
            ActivationEffect::ViewLayer
        }
        tse_type::LAYER_COLLECTION => {
            scene.layer_collection_active_uid = te.data_uid;
            ActivationEffect::LayerCollection
        }
        tse_type::DEFGROUP => {
            scene.active_defgroup_uid = te.data_uid;
            ActivationEffect::DefGroup
        }
        tse_type::GP_LAYER | tse_type::GREASE_PENCIL_NODE => {
            scene.active_gp_layer_uid = te.data_uid;
            ActivationEffect::GreasePencilLayer
        }
        tse_type::BONE_COLLECTION => {
            scene.active_bone_collection_uid = te.data_uid;
            ActivationEffect::BoneCollection
        }
        tse_type::POSE_CHANNEL => {
            scene.active_pose_bone_uid = te.data_uid;
            ActivationEffect::PoseBone
        }
        tse_type::BONE => {
            scene.active_bone_uid = te.data_uid;
            ActivationEffect::Bone
        }
        tse_type::EBONE => {
            scene.active_edit_bone_uid = te.data_uid;
            ActivationEffect::EditBone
        }
        tse_type::MODIFIER => {
            scene.active_modifier_uid = te.data_uid;
            ActivationEffect::Modifier
        }
        tse_type::LINKED_PSYS => {
            scene.active_particle_system_uid = te.data_uid;
            ActivationEffect::ParticleSystem
        }
        tse_type::CONSTRAINT => {
            scene.active_constraint_uid = te.data_uid;
            ActivationEffect::Constraint
        }
        tse_type::STRIP | tse_type::STRIP_DUP => {
            scene.active_strip_uid = te.data_uid;
            ActivationEffect::Strip
        }
        tse_type::SHAPE_KEY_BLOCK => {
            scene.active_shape_key_index = te.index as i32;
            ActivationEffect::ShapeKey
        }
        _ => ActivationEffect::None,
    }
}

/// Active draw-state for a row against scene state.
pub fn tree_element_active_state_get(scene: &SceneState, te: &TreeElement) -> DrawState {
    if te.store_type == tse_type::SOME_ID {
        return match te.idcode {
            id_type::ID_OB => {
                if te.id_uid == scene.active_object_uid {
                    DrawState::Normal
                } else {
                    DrawState::None
                }
            }
            id_type::ID_CA => {
                if te.id_uid == scene.active_camera_uid {
                    DrawState::Active
                } else {
                    DrawState::None
                }
            }
            id_type::ID_WO => {
                if te.id_uid == scene.active_world_uid {
                    DrawState::Active
                } else {
                    DrawState::None
                }
            }
            id_type::ID_SCE => {
                if te.id_uid == scene.active_scene_uid {
                    DrawState::Normal
                } else {
                    DrawState::None
                }
            }
            id_type::ID_MA => {
                if te.id_uid == scene.active_material_uid {
                    DrawState::Active
                } else {
                    DrawState::None
                }
            }
            _ => {
                // Object-data of the active object draws the ring.
                if te.id_uid.is_some()
                    && scene.active_object().is_some_and(|_| te.flag & tse::ACTIVE != 0)
                {
                    DrawState::Active
                } else {
                    DrawState::None
                }
            }
        };
    }
    let active_uid = match te.store_type {
        tse_type::R_LAYER => scene.active_view_layer_uid,
        tse_type::LAYER_COLLECTION => scene.layer_collection_active_uid,
        tse_type::DEFGROUP => scene.active_defgroup_uid,
        tse_type::GP_LAYER | tse_type::GREASE_PENCIL_NODE => scene.active_gp_layer_uid,
        tse_type::BONE_COLLECTION => scene.active_bone_collection_uid,
        tse_type::POSE_CHANNEL => scene.active_pose_bone_uid,
        tse_type::BONE => scene.active_bone_uid,
        tse_type::EBONE => scene.active_edit_bone_uid,
        tse_type::MODIFIER => scene.active_modifier_uid,
        tse_type::LINKED_PSYS => scene.active_particle_system_uid,
        tse_type::CONSTRAINT => scene.active_constraint_uid,
        tse_type::STRIP | tse_type::STRIP_DUP => scene.active_strip_uid,
        _ => None,
    };
    if te.data_uid.is_some() && te.data_uid == active_uid {
        DrawState::Normal
    } else if te.store_type == tse_type::SHAPE_KEY_BLOCK
        && te.index as i32 == scene.active_shape_key_index
    {
        DrawState::Normal
    } else {
        DrawState::None
    }
}

/// Properties-editor tab a row syncs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertiesTab {
    None,
    Scene,
    Object,
    ObjectData,
    Material,
    World,
    Modifier,
    Constraint,
    Bone,
    Data,
    Particle,
    ViewLayer,
    Collection,
}

/// Map a row to its properties tab (modifier sub-types route to
/// physics/particle tabs upstream; represented by `modifier_tab`).
pub fn properties_tab_for(te: &TreeElement, modifier_tab: Option<PropertiesTab>) -> PropertiesTab {
    if te.store_type == tse_type::SOME_ID {
        return match te.idcode {
            id_type::ID_SCE => PropertiesTab::Scene,
            id_type::ID_OB => PropertiesTab::Object,
            id_type::ID_ME
            | id_type::ID_CU_LEGACY
            | id_type::ID_MB
            | id_type::ID_IM
            | id_type::ID_LT
            | id_type::ID_LA
            | id_type::ID_CA
            | id_type::ID_SPK
            | id_type::ID_AR
            | id_type::ID_GD_LEGACY
            | id_type::ID_GP
            | id_type::ID_LP
            | id_type::ID_CV
            | id_type::ID_PT
            | id_type::ID_VO => PropertiesTab::ObjectData,
            id_type::ID_MA => PropertiesTab::Material,
            id_type::ID_WO => PropertiesTab::World,
            _ => PropertiesTab::None,
        };
    }
    match te.store_type {
        tse_type::SHAPE_KEY_BASE | tse_type::SHAPE_KEY_BLOCK => PropertiesTab::ObjectData,
        tse_type::DEFGROUP_BASE | tse_type::DEFGROUP => PropertiesTab::Data,
        tse_type::CONSTRAINT_BASE | tse_type::CONSTRAINT => PropertiesTab::Constraint,
        tse_type::MODIFIER_BASE | tse_type::MODIFIER => {
            modifier_tab.unwrap_or(PropertiesTab::Modifier)
        }
        tse_type::LINKED_NODE_TREE => PropertiesTab::Material,
        tse_type::GPENCIL_EFFECT_BASE | tse_type::GPENCIL_EFFECT => PropertiesTab::Modifier,
        tse_type::BONE | tse_type::EBONE | tse_type::POSE_CHANNEL | tse_type::POSE_BASE => {
            PropertiesTab::Bone
        }
        tse_type::R_LAYER => PropertiesTab::ViewLayer,
        tse_type::LINKED_PSYS => PropertiesTab::Particle,
        tse_type::GP_LAYER | tse_type::GREASE_PENCIL_NODE => PropertiesTab::ObjectData,
        tse_type::BONE_COLLECTION_BASE | tse_type::BONE_COLLECTION => PropertiesTab::Bone,
        tse_type::LAYER_COLLECTION => PropertiesTab::Collection,
        _ => PropertiesTab::None,
    }
}

/// Space stand-in.
#[derive(Clone, Debug, Default)]
pub struct SpaceOutliner {
    pub flag: i16,
    pub outlinevis: i16,
    pub tree: Vec<TreeElement>,
    pub shows_mode_column: bool,
    pub right_columns_width: f32,
    pub redraw_tagged: bool,
}

fn for_each_mut(tree: &mut [TreeElement], f: &mut impl FnMut(&mut TreeElement)) {
    for te in tree.iter_mut() {
        f(te);
        for_each_mut(&mut te.subtree, f);
    }
}

/// Select one item per action bits. Without EXTEND, other rows clear
/// first (unless recursive, which manages its own clearing upstream).
pub fn outliner_item_select(space: &mut SpaceOutliner, path: &[usize], select_flag: u32) {
    let extend = (select_flag & item_select::EXTEND) != 0;
    let recursive = (select_flag & item_select::RECURSIVE) != 0;
    let activate = (select_flag & item_select::ACTIVATE) != 0;
    if !extend && !recursive {
        for_each_mut(&mut space.tree, &mut |te| {
            te.flag &= !(tse::SELECTED | tse::ACTIVE);
        });
    }
    if let Some(te) = at_mut(&mut space.tree, path) {
        if (select_flag & item_select::SELECT) != 0 {
            te.flag |= tse::SELECTED;
        } else {
            te.flag &= !tse::SELECTED;
        }
        if activate {
            te.flag |= tse::ACTIVE;
        }
    }
    if activate && !recursive {
        // Only one active row.
        let target: Path = path.to_vec();
        for p in flatten_paths(&space.tree, false) {
            if p != target {
                if let Some(te) = at_mut(&mut space.tree, &p) {
                    te.flag &= !tse::ACTIVE;
                }
            }
        }
    }
    space.redraw_tagged = true;
}

/// Rows that recursive selection may touch: layer collections and
/// objects (optionally restricted to a collection's membership set).
pub fn can_select_recursive(te: &TreeElement, in_collection: Option<&[u32]>) -> bool {
    if te.store_type == tse_type::LAYER_COLLECTION {
        return true;
    }
    if te.store_type == tse_type::SOME_ID && te.idcode == id_type::ID_OB {
        return match in_collection {
            None => true,
            Some(members) => te.id_uid.is_some_and(|uid| members.contains(&uid)),
        };
    }
    false
}

/// Recursive select/deselect from a row down through open/closed rows.
pub fn select_recursive(
    space: &mut SpaceOutliner,
    path: &[usize],
    select: bool,
    in_collection: Option<&[u32]>,
) {
    fn walk(te: &mut TreeElement, select: bool, members: Option<&[u32]>) {
        if can_select_recursive(te, members) {
            if select {
                te.flag |= tse::SELECTED;
            } else {
                te.flag &= !tse::SELECTED;
            }
        }
        for child in &mut te.subtree {
            walk(child, select, members);
        }
    }
    if let Some(te) = at_mut(&mut space.tree, path) {
        walk(te, select, in_collection);
    }
}

/// Range select between active and cursor rows in visible order.
/// Without extend, selection clears first; closed subtrees are skipped
/// unless recursing. Returns false when there is no usable active row.
pub fn range_select(
    space: &mut SpaceOutliner,
    active: &[usize],
    cursor: &[usize],
    extend: bool,
    recurse: bool,
) -> bool {
    let visible = flatten_paths(&space.tree, !recurse);
    let Some(active_pos) = visible.iter().position(|p| p.as_slice() == active) else {
        return false;
    };
    let Some(cursor_pos) = visible.iter().position(|p| p.as_slice() == cursor) else {
        return false;
    };
    if active == cursor {
        if recurse {
            select_recursive(space, cursor, true, None);
        } else {
            outliner_item_select(
                space,
                cursor,
                item_select::SELECT | item_select::ACTIVATE | item_select::EXTEND,
            );
        }
        return true;
    }
    let active_selected = at(&space.tree, active).is_some_and(|te| te.is_selected());
    if !active_selected || !is_element_visible(&space.tree, active) {
        return false;
    }
    if !extend {
        for_each_mut(&mut space.tree, &mut |te| te.flag &= !tse::SELECTED);
    }
    let (lo, hi) = if active_pos <= cursor_pos {
        (active_pos, cursor_pos)
    } else {
        (cursor_pos, active_pos)
    };
    for p in &visible[lo..=hi] {
        if recurse {
            select_recursive(space, p, true, None);
        } else if let Some(te) = at_mut(&mut space.tree, p) {
            te.flag |= tse::SELECTED;
        }
    }
    true
}

/// Cursor x within the right-hand restrict columns.
pub fn is_co_within_restrict_columns(space: &SpaceOutliner, view_right: f32, x: f32) -> bool {
    x > view_right - space.right_columns_width
}

/// Cursor within the mode column (leftmost unit, when shown).
pub fn is_co_within_mode_column(space: &SpaceOutliner, x: f32, ui_unit_x: f32) -> bool {
    space.shows_mode_column && x < ui_unit_x
}

/// Item-activate invoke logic over an already-resolved hovered row.
/// `None` hovered + deselect_all clears selection; clicks in restrict
/// or active mode columns cancel (those columns handle themselves).
#[derive(Clone, Copy, Debug, Default)]
pub struct ActivateOptions {
    pub extend: bool,
    pub extend_range: bool,
    pub deselect_all: bool,
    pub recurse: bool,
    pub over_icon: bool,
    pub in_restrict_columns: bool,
    pub in_active_mode_column: bool,
}

pub fn item_activate(
    space: &mut SpaceOutliner,
    scene: &mut SceneState,
    hovered: Option<Path>,
    active: Option<Path>,
    opts: &ActivateOptions,
) -> OperatorStatus {
    if opts.in_restrict_columns || opts.in_active_mode_column {
        return OperatorStatus::CANCELLED;
    }
    let Some(path) = hovered else {
        if opts.deselect_all {
            for_each_mut(&mut space.tree, &mut |te| {
                te.flag &= !(tse::SELECTED | tse::ACTIVE);
            });
            scene.deselect_all();
            return OperatorStatus::FINISHED;
        }
        return OperatorStatus::CANCELLED | OperatorStatus::PASS_THROUGH;
    };
    let is_view_collection_base = at(&space.tree, &path)
        .is_some_and(|te| te.store_type == tse_type::VIEW_COLLECTION_BASE);
    if is_view_collection_base && !opts.over_icon {
        return OperatorStatus::CANCELLED | OperatorStatus::PASS_THROUGH;
    }
    // Extend/range clicks on icons are reserved for other gestures.
    if !opts.recurse && (opts.extend || opts.extend_range) && opts.over_icon {
        return OperatorStatus::CANCELLED;
    }
    if opts.extend_range {
        if let Some(active_path) = active {
            if range_select(space, &active_path, &path, opts.extend, opts.recurse) {
                return OperatorStatus::FINISHED;
            }
        }
    }
    if opts.recurse {
        let was_selected = at(&space.tree, &path).is_some_and(|te| te.is_selected());
        let select = !(opts.extend && was_selected);
        if !opts.extend {
            for_each_mut(&mut space.tree, &mut |te| te.flag &= !tse::SELECTED);
        }
        select_recursive(space, &path, select, None);
        outliner_item_select(
            space,
            &path,
            item_select::SELECT | item_select::ACTIVATE | item_select::EXTEND,
        );
        return OperatorStatus::FINISHED;
    }
    let set = if opts.extend { SetState::Extend } else { SetState::Normal };
    if let Some(te) = at(&space.tree, &path).cloned() {
        tree_element_activate(scene, &te, set, false, true);
    }
    let flag = item_select::SELECT
        | item_select::ACTIVATE
        | if opts.extend { item_select::EXTEND } else { 0 };
    outliner_item_select(space, &path, flag);
    OperatorStatus::FINISHED
}

/// Box select: rows whose y-range intersects the box, open rows only.
pub fn box_select(
    space: &mut SpaceOutliner,
    ymin: f32,
    ymax: f32,
    unit_y: f32,
    mode: SelectOp,
) -> OperatorStatus {
    if mode.use_pre_deselect() {
        for_each_mut(&mut space.tree, &mut |te| te.flag &= !tse::SELECTED);
    }
    let select = mode != SelectOp::Sub;
    for path in flatten_paths(&space.tree, true) {
        let hit = at(&space.tree, &path).is_some_and(|te| {
            (te.ys as f32) <= ymax && (te.ys as f32 + unit_y) >= ymin
        });
        if hit {
            let flag = if select { item_select::SELECT } else { item_select::DESELECT }
                | item_select::EXTEND;
            outliner_item_select(space, &path, flag);
        }
    }
    OperatorStatus::FINISHED
}

/// Box-select invoke gate: tweak clicks over name/icons and mode-column
/// clicks pass through to other handlers.
pub fn box_select_invoke_gate(
    tweak: bool,
    over_name_icons: bool,
    in_active_mode_column: bool,
) -> Option<OperatorStatus> {
    if (tweak && over_name_icons) || in_active_mode_column {
        Some(OperatorStatus::CANCELLED | OperatorStatus::PASS_THROUGH)
    } else {
        None
    }
}

/// Rightmost visible descendant path of a row.
pub fn rightmost_visible_child(tree: &[TreeElement], path: &[usize]) -> Path {
    let mut cur = path.to_vec();
    loop {
        let Some(te) = at(tree, &cur) else { break };
        if te.is_closed() || te.subtree.is_empty() {
            break;
        }
        cur.push(te.subtree.len() - 1);
    }
    cur
}

/// Previous visible row path (itself when already first).
pub fn previous_element(tree: &[TreeElement], path: &[usize]) -> Path {
    let visible = flatten_paths(tree, true);
    match visible.iter().position(|p| p.as_slice() == path) {
        Some(0) | None => path.to_vec(),
        Some(i) => visible[i - 1].clone(),
    }
}

/// Next visible row path (itself when already last).
pub fn next_element(tree: &[TreeElement], path: &[usize]) -> Path {
    let visible = flatten_paths(tree, true);
    match visible.iter().position(|p| p.as_slice() == path) {
        Some(i) if i + 1 < visible.len() => visible[i + 1].clone(),
        _ => path.to_vec(),
    }
}

/// Walk one step. Left closes an open row (or moves to parent when
/// already closed and not toggling all); right opens a closed row (or
/// moves to first child). Extend mirrors selection onto the old row:
/// it deselects the old row when the new one was already selected.
pub fn select_walk(
    space: &mut SpaceOutliner,
    path: &[usize],
    direction: WalkDirection,
    extend: bool,
    toggle_all: bool,
) -> Path {
    let new_path = match direction {
        WalkDirection::Up => previous_element(&space.tree, path),
        WalkDirection::Down => next_element(&space.tree, path),
        WalkDirection::Left => {
            let is_open = at(&space.tree, path).is_some_and(|te| !te.is_closed());
            if is_open {
                if let Some(te) = at_mut(&mut space.tree, path) {
                    te.flag |= tse::CLOSED;
                    if toggle_all {
                        for_each_mut(&mut te.subtree, &mut |c| c.flag |= tse::CLOSED);
                    }
                }
                path.to_vec()
            } else if !toggle_all && path.len() > 1 {
                path[..path.len() - 1].to_vec()
            } else {
                path.to_vec()
            }
        }
        WalkDirection::Right => {
            let (is_open, has_children) = at(&space.tree, path)
                .map_or((false, false), |te| (!te.is_closed(), !te.subtree.is_empty()));
            if !toggle_all && is_open && has_children {
                let mut p = path.to_vec();
                p.push(0);
                p
            } else {
                if let Some(te) = at_mut(&mut space.tree, path) {
                    if has_children {
                        te.flag &= !tse::CLOSED;
                        if toggle_all {
                            for_each_mut(&mut te.subtree, &mut |c| c.flag &= !tse::CLOSED);
                        }
                    }
                }
                path.to_vec()
            }
        }
    };
    if extend && new_path != path {
        let new_selected = at(&space.tree, &new_path).is_some_and(|te| te.is_selected());
        if let Some(old) = at_mut(&mut space.tree, path) {
            if new_selected {
                old.flag &= !tse::SELECTED;
            } else {
                old.flag |= tse::SELECTED;
            }
        }
    }
    new_path
}

/// Walk start: active row, else first row; invisible active rows walk
/// up to their first visible ancestor. `changed` means the start had
/// to be (re)set, so this invoke only activates without walking.
pub fn walk_start_element(space: &SpaceOutliner) -> Option<(Path, bool)> {
    if space.tree.is_empty() {
        return None;
    }
    let active = flatten_paths(&space.tree, false)
        .into_iter()
        .find(|p| at(&space.tree, p).is_some_and(|te| te.is_active()));
    match active {
        None => Some((vec![0], true)),
        Some(path) => {
            if is_element_visible(&space.tree, &path) {
                Some((path, false))
            } else {
                let mut p = path;
                while p.len() > 1 && !is_element_visible(&space.tree, &p) {
                    p.pop();
                }
                Some((p, true))
            }
        }
    }
}

/// Scroll delta needed to bring a row into the view band.
pub fn walk_scroll_delta(ys: i32, view_ymin: i32, view_ymax: i32, unit_y: i32) -> i32 {
    let y_max = view_ymax - unit_y;
    if ys > y_max {
        ys - y_max
    } else if ys < view_ymin {
        -(view_ymin - ys)
    } else {
        0
    }
}

/// Walk-select invoke: walk (unless start was just set), then select +
/// activate the landing row, extending when requested.
pub fn walk_select_invoke(
    space: &mut SpaceOutliner,
    direction: WalkDirection,
    extend: bool,
    toggle_all: bool,
) -> OperatorStatus {
    let Some((start, changed)) = walk_start_element(space) else {
        return OperatorStatus::CANCELLED;
    };
    let target = if changed {
        start
    } else {
        select_walk(space, &start, direction, extend, toggle_all)
    };
    let flag = item_select::SELECT
        | item_select::ACTIVATE
        | if extend { item_select::EXTEND } else { 0 };
    outliner_item_select(space, &target, flag);
    OperatorStatus::FINISHED
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obj(uid: u32, ty: ObjectType) -> ObjectState {
        ObjectState {
            uid,
            object_type: ty,
            mode: ObjectMode::Object,
            editable: true,
            enabled_maybe_visible: true,
            selected: false,
            parent_uid: None,
            active_material_index: 0,
            material_on_object: vec![true],
        }
    }

    fn sample_space() -> SpaceOutliner {
        let mut root = TreeElement::new("Collection");
        root.store_type = tse_type::LAYER_COLLECTION;
        let mut cube = TreeElement::object("Cube", 1);
        cube.ys = 80;
        cube.subtree.push(TreeElement::new("Mesh"));
        let mut sphere = TreeElement::object("Sphere", 2);
        sphere.ys = 40;
        root.ys = 100;
        root.subtree = vec![cube, sphere];
        SpaceOutliner { tree: vec![root], ..Default::default() }
    }

    #[test]
    fn operator_table() {
        assert_eq!(OPERATORS.len(), 3);
        assert_eq!(OPERATORS[0].properties.len(), 4);
        assert!(OPERATORS.iter().all(|o| o.flag == OPTYPE_REGISTER | OPTYPE_UNDO));
    }

    #[test]
    fn mode_toggles() {
        let mut scene = SceneState {
            objects: vec![obj(1, ObjectType::Mesh), obj(2, ObjectType::Armature)],
            active_object_uid: Some(1),
            ..Default::default()
        };
        assert!(do_item_editmode_toggle(&mut scene, 1));
        assert_eq!(scene.object(1).unwrap().mode, ObjectMode::Edit);
        assert!(scene.object(1).unwrap().selected);
        assert!(do_item_editmode_toggle(&mut scene, 1));
        assert!(!scene.object(1).unwrap().selected);
        scene.object_mut(2).unwrap().editable = false;
        assert!(!do_item_posemode_toggle(&mut scene, 2));
        assert_eq!(scene.warnings.len(), 1);
    }

    #[test]
    fn object_activation_extend_and_recursive() {
        let mut child = obj(2, ObjectType::Mesh);
        child.parent_uid = Some(1);
        let mut scene = SceneState {
            objects: vec![obj(1, ObjectType::Mesh), child],
            ..Default::default()
        };
        tree_element_object_activate(&mut scene, 1, SetState::Normal, false);
        assert_eq!(scene.active_object_uid, Some(1));
        assert!(scene.object(1).unwrap().selected);
        tree_element_object_activate(&mut scene, 2, SetState::Extend, false);
        assert!(scene.object(2).unwrap().selected);
        tree_element_object_activate(&mut scene, 2, SetState::Extend, false);
        assert!(!scene.object(2).unwrap().selected);
        // Recursive from parent selects child too.
        scene.object_mut(1).unwrap().selected = true;
        tree_element_object_activate(&mut scene, 1, SetState::Normal, true);
        assert!(scene.object(2).unwrap().selected);
    }

    #[test]
    fn draw_state_and_tabs() {
        let scene = SceneState { active_object_uid: Some(1), ..Default::default() };
        let cube = TreeElement::object("Cube", 1);
        assert_eq!(tree_element_active_state_get(&scene, &cube), DrawState::Normal);
        assert_eq!(properties_tab_for(&cube, None), PropertiesTab::Object);
        let mut modifier = TreeElement::new("Subdiv");
        modifier.store_type = tse_type::MODIFIER;
        assert_eq!(properties_tab_for(&modifier, None), PropertiesTab::Modifier);
    }

    #[test]
    fn item_select_single_active() {
        let mut space = sample_space();
        outliner_item_select(&mut space, &[0, 0], item_select::SELECT | item_select::ACTIVATE);
        outliner_item_select(
            &mut space,
            &[0, 1],
            item_select::SELECT | item_select::ACTIVATE | item_select::EXTEND,
        );
        assert!(at(&space.tree, &[0, 0]).unwrap().is_selected());
        assert!(!at(&space.tree, &[0, 0]).unwrap().is_active());
        assert!(at(&space.tree, &[0, 1]).unwrap().is_active());
    }

    #[test]
    fn box_and_range_select() {
        let mut space = sample_space();
        box_select(&mut space, 30.0, 90.0, 20.0, SelectOp::Set);
        assert!(at(&space.tree, &[0, 0]).unwrap().is_selected());
        assert!(at(&space.tree, &[0, 1]).unwrap().is_selected());
        assert!(!at(&space.tree, &[0]).unwrap().is_selected());
        // Range from cube to sphere.
        let mut space = sample_space();
        at_mut(&mut space.tree, &[0, 0]).unwrap().flag |= tse::SELECTED;
        assert!(range_select(&mut space, &[0, 0], &[0, 1], false, false));
        assert!(at(&space.tree, &[0, 1]).unwrap().is_selected());
    }

    #[test]
    fn walk_navigation() {
        let mut space = sample_space();
        // No active row: first invoke only activates the root.
        walk_select_invoke(&mut space, WalkDirection::Down, false, false);
        assert!(at(&space.tree, &[0]).unwrap().is_active());
        walk_select_invoke(&mut space, WalkDirection::Down, false, false);
        assert!(at(&space.tree, &[0, 0]).unwrap().is_active());
        walk_select_invoke(&mut space, WalkDirection::Right, false, false);
        assert!(at(&space.tree, &[0, 0, 0]).unwrap().is_active());
        walk_select_invoke(&mut space, WalkDirection::Left, false, false);
        assert!(at(&space.tree, &[0, 0]).unwrap().is_active());
        walk_select_invoke(&mut space, WalkDirection::Left, false, false);
        assert!(at(&space.tree, &[0, 0]).unwrap().is_closed());
        // Closed subtree is skipped walking down.
        assert_eq!(next_element(&space.tree, &[0, 0]), vec![0, 1]);
        assert_eq!(previous_element(&space.tree, &[0, 1]), vec![0, 0]);
        assert_eq!(rightmost_visible_child(&space.tree, &[0]), vec![0, 1]);
    }

    #[test]
    fn bone_recursive_selection() {
        let mut bones = vec![
            BoneState { uid: 1, parent_uid: None, selectable: true, selected: false, tip_selected: false, root_selected: false },
            BoneState { uid: 2, parent_uid: Some(1), selectable: false, selected: false, tip_selected: false, root_selected: false },
            BoneState { uid: 3, parent_uid: Some(2), selectable: true, selected: false, tip_selected: false, root_selected: false },
        ];
        bone_select_recursive(&mut bones, 1, true, true);
        assert!(!bones[1].selected, "unselectable skipped");
        assert!(bones[2].selected && bones[2].tip_selected);
        bone_select_recursive(&mut bones, 1, false, true);
        assert!(!bones[2].selected && !bones[2].tip_selected);
    }

    #[test]
    fn activate_from_cursor_gates() {
        let mut space = sample_space();
        let mut scene = SceneState { objects: vec![obj(1, ObjectType::Mesh)], ..Default::default() };
        let opts = ActivateOptions { in_restrict_columns: true, ..Default::default() };
        assert_eq!(
            item_activate(&mut space, &mut scene, Some(vec![0, 0]), None, &opts),
            OperatorStatus::CANCELLED
        );
        let opts = ActivateOptions::default();
        assert_eq!(
            item_activate(&mut space, &mut scene, Some(vec![0, 0]), None, &opts),
            OperatorStatus::FINISHED
        );
        assert_eq!(scene.active_object_uid, Some(1));
        let opts = ActivateOptions { deselect_all: true, ..Default::default() };
        assert_eq!(
            item_activate(&mut space, &mut scene, None, None, &opts),
            OperatorStatus::FINISHED
        );
        assert!(!scene.object(1).unwrap().selected);
    }
}
