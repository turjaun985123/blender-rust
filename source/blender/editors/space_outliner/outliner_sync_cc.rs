//! Rust equivalent of outliner selection synchronisation.
//!
//! Two directions: outliner -> scene (objects, edit bones, pose bones,
//! sequencer strips) when the user selects in the outliner, and scene ->
//! outliner when selection changes elsewhere, gated by dirty flags so
//! stale kinds are not lost when the display mode cannot show them.
//! Stand-in types carry exactly the selection/active state synced.

use std::collections::HashSet;

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/outliner_sync.cc";
pub const ORIGINAL_LINES: u32 = 588;
pub const STATUS: &str = "written-partial: depsgraph/notifier tagging recorded as event flags, not dispatched; view-layer base lookup and sequencer active-strip storage are stand-ins";

/// Dirty flags (eWM_OutlinerSyncSelectDirty, DNA windowmanager types).
pub mod sync_dirty {
    pub const FROM_OBJECT: u8 = 1 << 0;
    pub const FROM_EDIT_BONE: u8 = 1 << 1;
    pub const FROM_POSE_BONE: u8 = 1 << 2;
    pub const FROM_SEQUENCE: u8 = 1 << 3;
    pub const FROM_ALL: u8 = FROM_OBJECT | FROM_EDIT_BONE | FROM_POSE_BONE | FROM_SEQUENCE;
}

/// Tree-store flags used here (DNA outliner types).
pub const TSE_SELECTED: i16 = 1 << 1;
pub const TSE_ACTIVE: i16 = 1 << 9;

/// Tree-store kinds synced (DNA discriminants).
pub const TSE_SOME_ID: i16 = 0;
pub const TSE_EBONE: i16 = 6;
pub const TSE_POSE_CHANNEL: i16 = 14;
pub const TSE_STRIP: i16 = 26;

/// Object ID code (`ID_OB` = 'O','B').
pub const ID_OB: u16 = ((b'B' as u16) << 8) | b'O' as u16;
/// `SO_SYNC_SELECT` space flag.
pub const SO_SYNC_SELECT: i16 = 1 << 5;

/// Display modes relevant to sync gating (DNA values).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i16)]
pub enum DisplayMode {
    Scenes = 0,
    Libraries = 7,
    Sequence = 10,
    DataApi = 11,
    IdOrphans = 14,
    ViewLayer = 15,
    OverridesLibrary = 16,
}

/// Window-manager stand-in holding the global dirty word.
#[derive(Clone, Debug, Default)]
pub struct WindowManager {
    pub outliner_sync_select_dirty: u8,
}

pub fn ed_outliner_select_sync_from_object_tag(wm: &mut WindowManager) {
    wm.outliner_sync_select_dirty |= sync_dirty::FROM_OBJECT;
}
pub fn ed_outliner_select_sync_from_edit_bone_tag(wm: &mut WindowManager) {
    wm.outliner_sync_select_dirty |= sync_dirty::FROM_EDIT_BONE;
}
pub fn ed_outliner_select_sync_from_pose_bone_tag(wm: &mut WindowManager) {
    wm.outliner_sync_select_dirty |= sync_dirty::FROM_POSE_BONE;
}
pub fn ed_outliner_select_sync_from_sequence_tag(wm: &mut WindowManager) {
    wm.outliner_sync_select_dirty |= sync_dirty::FROM_SEQUENCE;
}
pub fn ed_outliner_select_sync_from_all_tag(wm: &mut WindowManager) {
    wm.outliner_sync_select_dirty |= sync_dirty::FROM_ALL;
}
pub fn ed_outliner_select_sync_is_dirty(wm: &WindowManager) -> bool {
    (wm.outliner_sync_select_dirty & sync_dirty::FROM_ALL) != 0
}

/// One space in a screen area; only outliners receive dirty flags.
#[derive(Clone, Debug)]
pub struct Space {
    pub is_outliner: bool,
    pub sync_select_dirty: u8,
}

/// Fan the global dirty word out to every outliner space, then clear it.
pub fn ed_outliner_select_sync_flag_outliners(wm: &mut WindowManager, spaces: &mut [Space]) {
    for space in spaces.iter_mut() {
        if space.is_outliner {
            space.sync_select_dirty |= wm.outliner_sync_select_dirty;
        }
    }
    wm.outliner_sync_select_dirty = 0;
}

/// Which kinds a sync pass touches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SyncSelectTypes {
    pub object: bool,
    pub edit_bone: bool,
    pub pose_bone: bool,
    pub seq_strip: bool,
}

impl SyncSelectTypes {
    pub fn any(self) -> bool {
        self.object || self.edit_bone || self.pose_bone || self.seq_strip
    }
}

/// Context facts deciding sync kinds: edit object is an armature,
/// pose object is in pose mode.
#[derive(Clone, Copy, Debug, Default)]
pub struct SyncContext {
    pub edit_object_is_armature: bool,
    pub pose_object_in_pose_mode: bool,
}

/// Kinds synced out of the outliner, from mode + interaction state.
pub fn sync_types_from_outliner(mode: DisplayMode, ctx: &SyncContext) -> SyncSelectTypes {
    let sequence_view = mode == DisplayMode::Sequence;
    SyncSelectTypes {
        object: !sequence_view,
        edit_bone: !sequence_view && ctx.edit_object_is_armature,
        pose_bone: !sequence_view && ctx.pose_object_in_pose_mode,
        seq_strip: sequence_view,
    }
}

/// Kinds synced into the outliner: dirty flags intersected with what
/// the current mode/state can represent, so unrepresentable dirty bits
/// survive for a later pass instead of being dropped.
pub fn sync_types_to_outliner(
    mode: DisplayMode,
    ctx: &SyncContext,
    dirty: u8,
) -> SyncSelectTypes {
    let sequence_view = mode == DisplayMode::Sequence;
    SyncSelectTypes {
        object: !sequence_view && (dirty & sync_dirty::FROM_OBJECT) != 0,
        edit_bone: !sequence_view
            && ctx.edit_object_is_armature
            && (dirty & sync_dirty::FROM_EDIT_BONE) != 0,
        pose_bone: !sequence_view
            && ctx.pose_object_in_pose_mode
            && (dirty & sync_dirty::FROM_POSE_BONE) != 0,
        seq_strip: sequence_view && (dirty & sync_dirty::FROM_SEQUENCE) != 0,
    }
}

/// A view-layer base: selectable/selected state for one object instance.
/// The same object may appear through several bases (linked collections).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Base {
    pub object_uid: u32,
    pub selectable: bool,
    pub selected: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditBone {
    pub uid: u32,
    pub selectable: bool,
    pub selected: bool,
    pub tip_selected: bool,
    pub root_selected: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PoseBone {
    pub uid: u32,
    pub selectable: bool,
    pub selected: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Strip {
    pub uid: u32,
    pub selected: bool,
}

/// Scene-side selection state the outliner syncs with.
#[derive(Clone, Debug, Default)]
pub struct SceneSelection {
    pub bases: Vec<Base>,
    pub active_object_uid: Option<u32>,
    pub edit_bones: Vec<EditBone>,
    pub active_edit_bone_uid: Option<u32>,
    pub pose_bones: Vec<PoseBone>,
    pub active_pose_bone_uid: Option<u32>,
    pub strips: Vec<Strip>,
    pub active_strip_uid: Option<u32>,
    pub has_sequencer_scene: bool,
    /// Recorded side effects (depsgraph tags / notifiers upstream).
    pub object_select_notified: bool,
    pub bone_select_notified: bool,
    pub sequencer_select_notified: bool,
}

/// One tree row relevant to sync.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeElement {
    pub store_type: i16,
    pub idcode: u16,
    pub flag: i16,
    /// Object/bone/strip uid this row refers to.
    pub data_uid: Option<u32>,
    /// Index into `SceneSelection::bases` when the row knows its base.
    pub base_index: Option<usize>,
    pub subtree: Vec<TreeElement>,
}

impl TreeElement {
    pub fn object(object_uid: u32, base_index: Option<usize>) -> Self {
        Self {
            store_type: TSE_SOME_ID,
            idcode: ID_OB,
            data_uid: Some(object_uid),
            base_index,
            ..Self::default()
        }
    }
    pub fn typed(store_type: i16, uid: u32) -> Self {
        Self { store_type, data_uid: Some(uid), ..Self::default() }
    }
    pub fn is_selected(&self) -> bool {
        (self.flag & TSE_SELECTED) != 0
    }
    pub fn is_active(&self) -> bool {
        (self.flag & TSE_ACTIVE) != 0
    }
}

/// Outliner space stand-in.
#[derive(Clone, Debug)]
pub struct SpaceOutliner {
    pub flag: i16,
    pub outlinevis: DisplayMode,
    pub sync_select_dirty: u8,
    pub tree: Vec<TreeElement>,
}

impl Default for SpaceOutliner {
    fn default() -> Self {
        Self {
            flag: SO_SYNC_SELECT,
            outlinevis: DisplayMode::ViewLayer,
            sync_select_dirty: 0,
            tree: Vec::new(),
        }
    }
}

/// Items already selected during a from-outliner pass; prevents a later
/// duplicate row (same object in another collection) deselecting it.
#[derive(Default)]
struct SelectedItems {
    objects: HashSet<usize>,
    edit_bones: HashSet<u32>,
    pose_bones: HashSet<u32>,
}

fn base_index_for(scene: &SceneSelection, te: &TreeElement) -> Option<usize> {
    if let Some(i) = te.base_index {
        if i < scene.bases.len() {
            return Some(i);
        }
    }
    let uid = te.data_uid?;
    scene.bases.iter().position(|b| b.object_uid == uid)
}

fn sync_to_object(scene: &mut SceneSelection, te: &TreeElement, selected: &mut HashSet<usize>) {
    let Some(i) = base_index_for(scene, te) else { return };
    if !scene.bases[i].selectable {
        return;
    }
    if te.is_selected() {
        scene.bases[i].selected = true;
        selected.insert(i);
    } else if !selected.contains(&i) {
        scene.bases[i].selected = false;
    }
}

fn sync_to_edit_bone(
    scene: &mut SceneSelection,
    te: &TreeElement,
    selected: &mut HashSet<u32>,
) {
    let Some(uid) = te.data_uid else { return };
    let Some(bone) = scene.edit_bones.iter_mut().find(|b| b.uid == uid) else { return };
    if !bone.selectable {
        return;
    }
    let before = (bone.selected, bone.tip_selected, bone.root_selected);
    if te.is_selected() {
        bone.selected = true;
        bone.tip_selected = true;
        bone.root_selected = true;
        selected.insert(uid);
    } else if !selected.contains(&uid) {
        // Whole-tree iteration: clear directly, no tip flushing, or a
        // deselected parent would clear an already-synced child tip.
        bone.selected = false;
        bone.tip_selected = false;
        bone.root_selected = false;
    }
    if before != (bone.selected, bone.tip_selected, bone.root_selected) {
        scene.bone_select_notified = true;
    }
}

fn sync_to_pose_bone(
    scene: &mut SceneSelection,
    te: &TreeElement,
    selected: &mut HashSet<u32>,
) {
    let Some(uid) = te.data_uid else { return };
    let Some(bone) = scene.pose_bones.iter_mut().find(|b| b.uid == uid) else { return };
    if !bone.selectable {
        return;
    }
    let before = bone.selected;
    if te.is_selected() {
        bone.selected = true;
        selected.insert(uid);
    } else if !selected.contains(&uid) {
        bone.selected = false;
    }
    if before != bone.selected {
        scene.bone_select_notified = true;
    }
}

fn sync_to_strip(scene: &mut SceneSelection, te: &TreeElement) {
    if !scene.has_sequencer_scene {
        return;
    }
    let Some(uid) = te.data_uid else { return };
    if te.is_active() {
        scene.active_strip_uid = Some(uid);
    }
    if let Some(strip) = scene.strips.iter_mut().find(|s| s.uid == uid) {
        strip.selected = te.is_selected();
    }
}

fn sync_from_outliner_recursive(
    scene: &mut SceneSelection,
    tree: &[TreeElement],
    types: &SyncSelectTypes,
    selected: &mut SelectedItems,
) {
    for te in tree {
        if te.store_type == TSE_SOME_ID && te.idcode == ID_OB {
            if types.object {
                sync_to_object(scene, te, &mut selected.objects);
            }
        } else if te.store_type == TSE_EBONE {
            if types.edit_bone {
                sync_to_edit_bone(scene, te, &mut selected.edit_bones);
            }
        } else if te.store_type == TSE_POSE_CHANNEL {
            if types.pose_bone {
                sync_to_pose_bone(scene, te, &mut selected.pose_bones);
            }
        } else if te.store_type == TSE_STRIP && types.seq_strip {
            sync_to_strip(scene, te);
        }
        sync_from_outliner_recursive(scene, &te.subtree, types, selected);
    }
}

/// Push outliner selection into the scene. No-op when sync is disabled
/// or the display mode has no scene selection to sync with. Clears the
/// dirty bits it consumed so draw does not sync straight back.
pub fn ed_outliner_select_sync_from_outliner(
    space: &mut SpaceOutliner,
    scene: &mut SceneSelection,
    ctx: &SyncContext,
) {
    if (space.flag & SO_SYNC_SELECT) == 0
        || matches!(
            space.outlinevis,
            DisplayMode::Libraries
                | DisplayMode::OverridesLibrary
                | DisplayMode::DataApi
                | DisplayMode::IdOrphans
        )
    {
        return;
    }
    let types = sync_types_from_outliner(space.outlinevis, ctx);
    let mut selected = SelectedItems::default();
    sync_from_outliner_recursive(scene, &space.tree, &types, &mut selected);

    if types.object {
        space.sync_select_dirty &= !sync_dirty::FROM_OBJECT;
        scene.object_select_notified = true;
    } else if types.edit_bone {
        space.sync_select_dirty &= !sync_dirty::FROM_EDIT_BONE;
    } else if types.pose_bone {
        space.sync_select_dirty &= !sync_dirty::FROM_POSE_BONE;
    }
    if types.seq_strip {
        space.sync_select_dirty &= !sync_dirty::FROM_SEQUENCE;
        scene.sequencer_select_notified = true;
    }
}

/// Active data snapshot for a to-outliner pass.
#[derive(Clone, Copy, Debug, Default)]
pub struct SyncSelectActiveData {
    pub object_uid: Option<u32>,
    pub edit_bone_uid: Option<u32>,
    pub pose_bone_uid: Option<u32>,
    pub strip_uid: Option<u32>,
}

pub fn get_sync_select_active_data(scene: &SceneSelection) -> SyncSelectActiveData {
    SyncSelectActiveData {
        object_uid: scene.active_object_uid,
        edit_bone_uid: scene.active_edit_bone_uid,
        pose_bone_uid: scene.active_pose_bone_uid,
        strip_uid: if scene.has_sequencer_scene { scene.active_strip_uid } else { None },
    }
}

fn set_flag(flag: &mut i16, bit: i16, on: bool) {
    if on {
        *flag |= bit;
    } else {
        *flag &= !bit;
    }
}

fn sync_to_outliner_recursive(
    scene: &SceneSelection,
    tree: &mut [TreeElement],
    active: &SyncSelectActiveData,
    types: &SyncSelectTypes,
    any_new_active: &mut bool,
    idcode: &mut u16,
) {
    for te in tree.iter_mut() {
        let was_active = te.is_active() && te.is_selected();
        if te.store_type == TSE_SOME_ID && te.idcode == ID_OB {
            if types.object {
                let base = base_index_for(scene, te).map(|i| &scene.bases[i]);
                let is_selected = base.is_some_and(|b| b.selected);
                let is_active = base.is_some() && te.data_uid == active.object_uid;
                set_flag(&mut te.flag, TSE_ACTIVE, is_active);
                set_flag(&mut te.flag, TSE_SELECTED, is_selected);
            }
        } else if te.store_type == TSE_EBONE {
            if types.edit_bone {
                let selected = scene
                    .edit_bones
                    .iter()
                    .find(|b| Some(b.uid) == te.data_uid)
                    .is_some_and(|b| b.selected);
                set_flag(&mut te.flag, TSE_ACTIVE, te.data_uid == active.edit_bone_uid);
                set_flag(&mut te.flag, TSE_SELECTED, selected);
            }
        } else if te.store_type == TSE_POSE_CHANNEL {
            if types.pose_bone {
                let selected = scene
                    .pose_bones
                    .iter()
                    .find(|b| Some(b.uid) == te.data_uid)
                    .is_some_and(|b| b.selected);
                set_flag(&mut te.flag, TSE_ACTIVE, te.data_uid == active.pose_bone_uid);
                set_flag(&mut te.flag, TSE_SELECTED, selected);
            }
        } else if te.store_type == TSE_STRIP {
            if types.seq_strip {
                let selected = scene
                    .strips
                    .iter()
                    .find(|s| Some(s.uid) == te.data_uid)
                    .is_some_and(|s| s.selected);
                set_flag(&mut te.flag, TSE_ACTIVE, te.data_uid == active.strip_uid);
                set_flag(&mut te.flag, TSE_SELECTED, selected);
            }
        } else {
            te.flag &= !(TSE_SELECTED | TSE_ACTIVE);
        }
        let is_active = te.is_active() && te.is_selected();
        if is_active && !was_active {
            *any_new_active = true;
            *idcode = te.idcode;
        }
        sync_to_outliner_recursive(scene, &mut te.subtree, active, types, any_new_active, idcode);
    }
}

/// Pull scene selection into the outliner when dirty. Returns whether a
/// newly active (and selected) element appeared; `idcode` receives its
/// ID type so the caller can scroll to it. Consumed dirty bits clear;
/// bits the current mode cannot represent stay set.
pub fn outliner_sync_selection(
    space: &mut SpaceOutliner,
    scene: &SceneSelection,
    ctx: &SyncContext,
    idcode: &mut u16,
) -> bool {
    let types = sync_types_to_outliner(space.outlinevis, ctx, space.sync_select_dirty);
    let mut any_new_active = false;
    if types.any() {
        let active = get_sync_select_active_data(scene);
        sync_to_outliner_recursive(
            scene,
            &mut space.tree,
            &active,
            &types,
            &mut any_new_active,
            idcode,
        );
        if types.object {
            space.sync_select_dirty &= !sync_dirty::FROM_OBJECT;
        }
        if types.edit_bone {
            space.sync_select_dirty &= !sync_dirty::FROM_EDIT_BONE;
        }
        if types.pose_bone {
            space.sync_select_dirty &= !sync_dirty::FROM_POSE_BONE;
        }
        if types.seq_strip {
            space.sync_select_dirty &= !sync_dirty::FROM_SEQUENCE;
        }
    }
    any_new_active
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene_with_bases() -> SceneSelection {
        SceneSelection {
            bases: vec![
                Base { object_uid: 1, selectable: true, selected: false },
                Base { object_uid: 2, selectable: true, selected: true },
                Base { object_uid: 3, selectable: false, selected: false },
            ],
            active_object_uid: Some(2),
            ..SceneSelection::default()
        }
    }

    #[test]
    fn dirty_flags_fan_out_and_clear() {
        let mut wm = WindowManager::default();
        ed_outliner_select_sync_from_all_tag(&mut wm);
        assert!(ed_outliner_select_sync_is_dirty(&wm));
        let mut spaces = vec![
            Space { is_outliner: true, sync_select_dirty: 0 },
            Space { is_outliner: false, sync_select_dirty: 0 },
        ];
        ed_outliner_select_sync_flag_outliners(&mut wm, &mut spaces);
        assert_eq!(spaces[0].sync_select_dirty, sync_dirty::FROM_ALL);
        assert_eq!(spaces[1].sync_select_dirty, 0);
        assert!(!ed_outliner_select_sync_is_dirty(&wm));
    }

    #[test]
    fn from_outliner_selects_and_protects_duplicates() {
        let mut scene = scene_with_bases();
        let mut sel = TreeElement::object(1, Some(0));
        sel.flag = TSE_SELECTED;
        let dup = TreeElement::object(1, Some(0)); // unselected duplicate row
        let mut locked = TreeElement::object(3, Some(2));
        locked.flag = TSE_SELECTED;
        let mut space = SpaceOutliner { tree: vec![sel, dup, locked], ..Default::default() };
        space.sync_select_dirty = sync_dirty::FROM_OBJECT;
        ed_outliner_select_sync_from_outliner(&mut space, &mut scene, &SyncContext::default());
        assert!(scene.bases[0].selected, "duplicate row must not deselect");
        assert!(scene.bases[1].selected, "base without a row is untouched");
        assert!(!scene.bases[2].selected, "unselectable base untouched");
        assert_eq!(space.sync_select_dirty & sync_dirty::FROM_OBJECT, 0);
        assert!(scene.object_select_notified);
    }

    #[test]
    fn from_outliner_gated_by_flag_and_mode() {
        let mut scene = scene_with_bases();
        let mut sel = TreeElement::object(1, Some(0));
        sel.flag = TSE_SELECTED;
        let mut space = SpaceOutliner {
            flag: 0,
            tree: vec![sel.clone()],
            ..Default::default()
        };
        ed_outliner_select_sync_from_outliner(&mut space, &mut scene, &SyncContext::default());
        assert!(!scene.bases[0].selected);
        space.flag = SO_SYNC_SELECT;
        space.outlinevis = DisplayMode::DataApi;
        ed_outliner_select_sync_from_outliner(&mut space, &mut scene, &SyncContext::default());
        assert!(!scene.bases[0].selected);
    }

    #[test]
    fn to_outliner_marks_active_and_reports_new() {
        let scene = scene_with_bases();
        let mut space = SpaceOutliner {
            tree: vec![TreeElement::object(1, Some(0)), TreeElement::object(2, Some(1))],
            sync_select_dirty: sync_dirty::FROM_OBJECT | sync_dirty::FROM_SEQUENCE,
            ..Default::default()
        };
        let mut idcode = 0;
        let new_active =
            outliner_sync_selection(&mut space, &scene, &SyncContext::default(), &mut idcode);
        assert!(new_active);
        assert_eq!(idcode, ID_OB);
        assert!(!space.tree[0].is_selected());
        assert!(space.tree[1].is_selected() && space.tree[1].is_active());
        // Sequence bit survives: not representable in view-layer mode.
        assert_eq!(space.sync_select_dirty, sync_dirty::FROM_SEQUENCE);
    }

    #[test]
    fn sequence_mode_syncs_strips_only() {
        let mut scene = SceneSelection {
            strips: vec![Strip { uid: 9, selected: false }],
            has_sequencer_scene: true,
            ..SceneSelection::default()
        };
        let mut row = TreeElement::typed(TSE_STRIP, 9);
        row.flag = TSE_SELECTED | TSE_ACTIVE;
        let mut space = SpaceOutliner {
            outlinevis: DisplayMode::Sequence,
            tree: vec![row],
            ..Default::default()
        };
        ed_outliner_select_sync_from_outliner(&mut space, &mut scene, &SyncContext::default());
        assert!(scene.strips[0].selected);
        assert_eq!(scene.active_strip_uid, Some(9));
        assert!(scene.sequencer_select_notified);
    }

    #[test]
    fn bone_sync_respects_selectable() {
        let mut scene = SceneSelection {
            edit_bones: vec![
                EditBone { uid: 1, selectable: true, selected: true, tip_selected: true, root_selected: true },
                EditBone { uid: 2, selectable: false, selected: true, tip_selected: true, root_selected: true },
            ],
            ..SceneSelection::default()
        };
        let ctx = SyncContext { edit_object_is_armature: true, pose_object_in_pose_mode: false };
        let mut space = SpaceOutliner {
            tree: vec![TreeElement::typed(TSE_EBONE, 1), TreeElement::typed(TSE_EBONE, 2)],
            ..Default::default()
        };
        ed_outliner_select_sync_from_outliner(&mut space, &mut scene, &ctx);
        assert!(!scene.edit_bones[0].selected);
        assert!(scene.edit_bones[1].selected, "unselectable bone untouched");
        assert!(scene.bone_select_notified);
    }
}
