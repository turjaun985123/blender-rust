// Rust port of upstream Blender file
// `source/blender/blenkernel/intern/anim_data.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
// The `AnimData` API: ensure/free/copy/merge, action assignment with the
// NLA-tweak editability guard, copying F-Curves/drivers by RNA base path,
// RNA-path rename fixing across actions, NLA strips and driver targets,
// path-prefix removal, F-Curve iteration callbacks, and .blend snapshot
// write/read.
// Omissions: DNA `ID`/`Main` are local values; actions are
// `Rc<RefCell<Action>>` so copy-vs-reference semantics stay observable;
// RNA path validity is a caller-supplied predicate (upstream resolves
// against the real RNA); depsgraph tagging and ID user-counting are
// recorded as counters/flags instead of performed; the slot-user cache is
// an invalidation counter. One upstream bug is preserved and marked: in
// `BKE_animdata_fix_paths_remove` the tmp-action branch removes from
// `adt->action` with the tmp slot handle.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/anim_data.cc";
pub const ORIGINAL_LINES: u32 = 1382;
pub const STATUS: &str = "written-partial";

// eAnimData_Flag bits used here.
pub const ADT_NLA_SOLO_TRACK: i32 = 1 << 0;
pub const ADT_NLA_EVAL_OFF: i32 = 1 << 1;
pub const ADT_NLA_EDIT_ON: i32 = 1 << 2;
pub const ADT_NLA_EDIT_NOMAP: i32 = 1 << 3;
pub const ADT_NLA_EVAL_UPPER_TRACKS: i32 = 1 << 5;

pub const NLATRACK_MUTED: i32 = 1 << 2;
pub const NLATRACK_SOLO: i32 = 1 << 3;
pub const NLATRACK_DISABLED: i32 = 1 << 10;

// LIB_ID_COPY_* flags consulted by the copy functions.
pub const LIB_ID_COPY_ACTIONS: i32 = 1 << 9;
pub const LIB_ID_CREATE_NO_MAIN: i32 = 1 << 10;
pub const LIB_ID_CREATE_NO_USER_REFCOUNT: i32 = 1 << 12;
pub const USER_DUP_ACT: u32 = 1 << 12;
pub const USER_DUP_LINKED_ID: u32 = 1 << 13;

pub const SLOT_UNASSIGNED: i32 = 0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DriverTarget {
    pub id_name: Option<String>,
    pub rna_path: Option<String>,
    pub pchan_name: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DriverVar {
    pub name: String,
    pub targets: Vec<DriverTarget>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChannelDriver {
    pub variables: Vec<DriverVar>,
    pub invalid: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub group: Option<String>,
    pub driver: Option<ChannelDriver>,
}

impl FCurve {
    pub fn new(rna_path: impl Into<String>, array_index: i32) -> Self {
        Self { rna_path: rna_path.into(), array_index, group: None, driver: None }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Slot {
    pub handle: i32,
    pub identifier: String,
    pub fcurves: Vec<FCurve>,
}

/// Layered action reduced to what this file touches: slots of F-Curves.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Action {
    pub name: String,
    pub slots: Vec<Slot>,
    /// Legacy (pre-layered) curves, for the versioning path in rename fix.
    pub legacy_curves: Vec<FCurve>,
    pub linked: bool,
    pub user_count: i32,
}

impl Action {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), ..Default::default() }
    }

    pub fn slot_fcurves(&self, handle: i32) -> &[FCurve] {
        self.slots
            .iter()
            .find(|slot| slot.handle == handle)
            .map_or(&[], |slot| &slot.fcurves)
    }

    pub fn slot_fcurves_mut(&mut self, handle: i32) -> &mut [FCurve] {
        match self.slots.iter_mut().find(|slot| slot.handle == handle) {
            Some(slot) => &mut slot.fcurves,
            None => &mut [],
        }
    }

    pub fn is_slot_animated(&self, handle: i32) -> bool {
        !self.slot_fcurves(handle).is_empty()
    }

    pub fn is_layered(&self) -> bool {
        !self.slots.is_empty()
    }
}

pub type ActionRef = Rc<RefCell<Action>>;

pub fn action_ref(action: Action) -> ActionRef {
    Rc::new(RefCell::new(action))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NlaStrip {
    pub name: String,
    pub action: Option<ActionRef>,
    pub action_slot_handle: i32,
    /// Sub-strips of a meta strip.
    pub strips: Vec<NlaStrip>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NlaTrack {
    pub name: String,
    pub flag: i32,
    pub index: i32,
    pub strips: Vec<NlaStrip>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimOverride {
    pub rna_path: String,
    pub array_index: i32,
    pub value: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AnimData {
    pub action: Option<ActionRef>,
    pub tmpact: Option<ActionRef>,
    pub slot_handle: i32,
    pub tmp_slot_handle: i32,
    pub last_slot_identifier: String,
    pub tmp_last_slot_identifier: String,
    pub drivers: Vec<FCurve>,
    /// Cached driver pointers upstream; here just whether the cache exists.
    pub driver_array_built: bool,
    pub nla_tracks: Vec<NlaTrack>,
    pub overrides: Vec<AnimOverride>,
    pub flag: i32,
    pub act_influence: f32,
    pub act_blendmode: i32,
    pub act_extendmode: i32,
    /// Active (tweaked) strip present.
    pub has_actstrip: bool,
}

impl Default for AnimData {
    fn default() -> Self {
        Self {
            action: None,
            tmpact: None,
            slot_handle: SLOT_UNASSIGNED,
            tmp_slot_handle: SLOT_UNASSIGNED,
            last_slot_identifier: String::new(),
            tmp_last_slot_identifier: String::new(),
            drivers: Vec::new(),
            driver_array_built: false,
            nla_tracks: Vec::new(),
            overrides: Vec::new(),
            flag: 0,
            act_influence: 0.0,
            act_blendmode: 0,
            act_extendmode: 0,
            has_actstrip: false,
        }
    }
}

/// ID types and whether they may carry animation data
/// (`IDTYPE_FLAGS_NO_ANIMDATA` upstream). Only the distinction matters here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdType {
    Object,
    Mesh,
    Curve,
    Armature,
    Material,
    Scene,
    NodeTree,
    /// e.g. actions themselves, images, libraries: no AnimData.
    NoAnimData,
}

impl IdType {
    pub fn can_have_animdata(self) -> bool {
        self != IdType::NoAnimData
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Id {
    pub name: String,
    pub id_type: IdType,
    pub adt: Option<Box<AnimData>>,
    /// Embedded node tree (scene/material/...), recursed into by copy.
    pub nodetree: Option<Box<Id>>,
    pub linked: bool,
    pub liboverride: bool,
    /// Read-file placeholder IDs never have animation data.
    pub is_link_placeholder: bool,
    /// Depsgraph tags recorded instead of performed.
    pub recalc_animation_tags: u32,
}

impl Id {
    pub fn new(name: impl Into<String>, id_type: IdType) -> Self {
        Self {
            name: name.into(),
            id_type,
            adt: None,
            nodetree: None,
            linked: false,
            liboverride: false,
            is_link_placeholder: false,
            recalc_animation_tags: 0,
        }
    }
}

/// `id_type_can_have_animdata` / `id_can_have_animdata`.
pub fn id_can_have_animdata(id: &Id) -> bool {
    !id.is_link_placeholder && id.id_type.can_have_animdata()
}

/// `BKE_animdata_from_id`.
pub fn animdata_from_id(id: &Id) -> Option<&AnimData> {
    if id_can_have_animdata(id) {
        id.adt.as_deref()
    } else {
        None
    }
}

/// `BKE_animdata_ensure_id`: create with `act_influence = 1` if missing.
pub fn animdata_ensure_id(id: &mut Id) -> Option<&mut AnimData> {
    if !id_can_have_animdata(id) {
        return None;
    }
    if id.adt.is_none() {
        let mut adt = AnimData::default();
        adt.act_influence = 1.0;
        id.adt = Some(Box::new(adt));
    }
    id.adt.as_deref_mut()
}

/// `BKE_animdata_action_editable`: not while tweaking an NLA strip.
pub fn animdata_action_editable(adt: &AnimData) -> bool {
    let is_tweaking = adt.flag & ADT_NLA_EDIT_ON != 0 || adt.has_actstrip || adt.tmpact.is_some();
    !is_tweaking
}

/// `BKE_animdata_set_action`. Unassigning (`None`) on an ID without
/// AnimData is a no-op success; reports collect the upstream warnings.
pub fn animdata_set_action(
    reports: &mut Vec<String>,
    id: &mut Id,
    act: Option<ActionRef>,
    slot_handle: i32,
) -> bool {
    if act.is_none() && animdata_from_id(id).is_none() {
        return true;
    }
    let Some(adt) = animdata_ensure_id(id) else {
        reports.push("Attempt to set action on non-animatable ID".to_owned());
        return false;
    };
    if !animdata_action_editable(adt) {
        reports.push("Cannot change action, as it is still being edited in NLA".to_owned());
        return false;
    }
    adt.action = act;
    adt.slot_handle = if adt.action.is_some() { slot_handle } else { SLOT_UNASSIGNED };
    id.recalc_animation_tags += 1;
    true
}

/// `BKE_animdata_free`: exits tweak mode first when user counts matter,
/// then drops tracks, drivers and the AnimData itself.
pub fn animdata_free(id: &mut Id, do_id_user: bool) {
    if !id_can_have_animdata(id) {
        return;
    }
    let Some(adt) = id.adt.as_mut() else { return };
    if do_id_user {
        // Tweak-mode exit restores the displaced action; modelled by
        // clearing the tweak state before unassigning.
        adt.flag &= !ADT_NLA_EDIT_ON;
        adt.has_actstrip = false;
        adt.tmpact = None;
        adt.action = None;
    }
    id.adt = None;
}

/// `BKE_animdata_id_is_animated`.
pub fn animdata_id_is_animated(id: &Id) -> bool {
    let Some(adt) = animdata_from_id(id) else { return false };
    if let Some(action) = &adt.action {
        if action.borrow().is_slot_animated(adt.slot_handle) {
            return true;
        }
    }
    !adt.drivers.is_empty() || !adt.nla_tracks.is_empty() || !adt.overrides.is_empty()
}

/// Names of IDs referenced from AnimData (`BKE_animdata_foreach_id`):
/// driver targets, action, tmp action, and NLA strip actions recursively.
pub fn animdata_foreach_id_names(adt: &AnimData) -> Vec<String> {
    let mut names = Vec::new();
    for driver in &adt.drivers {
        if let Some(channel) = &driver.driver {
            for var in &channel.variables {
                for target in &var.targets {
                    if let Some(id_name) = &target.id_name {
                        names.push(id_name.clone());
                    }
                }
            }
        }
    }
    if let Some(action) = &adt.action {
        names.push(action.borrow().name.clone());
    }
    if let Some(tmpact) = &adt.tmpact {
        names.push(tmpact.borrow().name.clone());
    }
    fn strip_actions(strips: &[NlaStrip], names: &mut Vec<String>) {
        for strip in strips {
            if let Some(action) = &strip.action {
                names.push(action.borrow().name.clone());
            }
            strip_actions(&strip.strips, names);
        }
    }
    for track in &adt.nla_tracks {
        strip_actions(&track.strips, &mut names);
    }
    names
}

fn copy_action_ref(action: &Option<ActionRef>, deep: bool, do_id_user: bool) -> Option<ActionRef> {
    action.as_ref().map(|action| {
        if deep {
            let mut cloned = action.borrow().clone();
            cloned.user_count = 0;
            action_ref(cloned)
        } else {
            if do_id_user {
                action.borrow_mut().user_count += 1;
            }
            Rc::clone(action)
        }
    })
}

/// `BKE_animdata_copy_in_lib` / `BKE_animdata_copy`. Overrides are not
/// copied; the driver-array cache is dropped. Returns the copy plus whether
/// the slot-user cache must be invalidated (main-database copies).
pub fn animdata_copy(adt: &AnimData, flag: i32) -> (AnimData, bool) {
    let do_action = flag & LIB_ID_COPY_ACTIONS != 0 && flag & LIB_ID_CREATE_NO_MAIN == 0;
    let do_id_user = flag & LIB_ID_CREATE_NO_USER_REFCOUNT == 0;
    let mut copy = adt.clone();
    copy.action = copy_action_ref(&adt.action, do_action, do_id_user && !do_action);
    copy.tmpact = copy_action_ref(&adt.tmpact, do_action, do_id_user && !do_action);
    copy.driver_array_built = false;
    copy.overrides.clear();
    let invalidate_slot_users = flag & LIB_ID_CREATE_NO_MAIN == 0;
    (copy, invalidate_slot_users)
}

/// `BKE_animdata_copy_id`: types must match; destination AnimData is freed
/// first, then replaced by a copy of the source's (if any).
pub fn animdata_copy_id(id_to: &mut Id, id_from: &Id, flag: i32) -> bool {
    if id_to.id_type != id_from.id_type {
        return false;
    }
    animdata_free(id_to, flag & LIB_ID_CREATE_NO_USER_REFCOUNT == 0);
    if let Some(adt) = animdata_from_id(id_from) {
        let (copy, _) = animdata_copy(adt, flag);
        id_to.adt = Some(Box::new(copy));
    }
    true
}

fn animdata_copy_id_action_inner(id: &mut Id, do_linked_id: bool) {
    if let Some(adt) = id.adt.as_mut() {
        for (action_slot, identifier) in [
            (&mut adt.action, &mut adt.last_slot_identifier),
            (&mut adt.tmpact, &mut adt.tmp_last_slot_identifier),
        ] {
            match action_slot {
                Some(action) if do_linked_id || !action.borrow().linked => {
                    let mut cloned = action.borrow().clone();
                    cloned.user_count = 0;
                    *action_slot = Some(action_ref(cloned));
                }
                Some(_) => {}
                None => identifier.clear(),
            }
        }
    }
    if let Some(nodetree) = &mut id.nodetree {
        animdata_copy_id_action_inner(nodetree, do_linked_id);
    }
}

/// `BKE_animdata_copy_id_action`: clone the assigned actions (unless this is
/// a library override, where linked actions stay shared).
pub fn animdata_copy_id_action(id: &mut Id) {
    let do_linked_id = !id.liboverride;
    animdata_copy_id_action_inner(id, do_linked_id);
}

/// `BKE_animdata_duplicate_id_action`.
pub fn animdata_duplicate_id_action(id: &mut Id, duplicate_flags: u32) {
    if duplicate_flags & USER_DUP_ACT != 0 {
        animdata_copy_id_action_inner(id, duplicate_flags & USER_DUP_LINKED_ID != 0);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MergeCopyMode {
    SrcCopy,
    SrcRef,
}

/// `BKE_animdata_merge_copy`: merge source animation into destination.
/// Refuses (with an error report) while either side is NLA-tweaking.
pub fn animdata_merge_copy(
    dst_id: &mut Id,
    src_id: &Id,
    action_mode: MergeCopyMode,
    fix_drivers: bool,
    reports: &mut Vec<String>,
) {
    let Some(src) = animdata_from_id(src_id).cloned() else { return };
    let dst_name = dst_id.name.clone();
    let Some(dst) = dst_id.adt.as_mut() else { return };
    if src.flag & ADT_NLA_EDIT_ON != 0 || dst.flag & ADT_NLA_EDIT_ON != 0 {
        reports.push(
            "Merging AnimData blocks while editing NLA is dangerous as it may cause data corruption"
                .to_owned(),
        );
        return;
    }
    let deep = action_mode == MergeCopyMode::SrcCopy;
    dst.action = copy_action_ref(&src.action, deep, !deep);
    dst.tmpact = copy_action_ref(&src.tmpact, deep, !deep);
    dst.slot_handle = src.slot_handle;
    dst.tmp_slot_handle = src.tmp_slot_handle;
    dst.last_slot_identifier.clone_from(&src.last_slot_identifier);
    dst.tmp_last_slot_identifier.clone_from(&src.tmp_last_slot_identifier);
    dst.nla_tracks.extend(src.nla_tracks.iter().cloned());
    let mut drivers = src.drivers.clone();
    if fix_drivers {
        for driver in &mut drivers {
            if let Some(channel) = &mut driver.driver {
                for var in &mut channel.variables {
                    for target in &mut var.targets {
                        if target.id_name.as_deref() == Some(src_id.name.as_str()) {
                            target.id_name = Some(dst_name.clone());
                        }
                    }
                }
            }
        }
    }
    dst.drivers.extend(drivers);
}

/// One base-path rewrite for [`animdata_copy_by_basepath`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnimationBasePathChange {
    pub src_basepath: String,
    pub dst_basepath: String,
}

fn animpath_matches_basepath(path: &str, basepath: &str) -> bool {
    path.starts_with(basepath)
}

fn animpath_update_basepath(fcu: &mut FCurve, old_basepath: &str, new_basepath: &str) {
    debug_assert!(animpath_matches_basepath(&fcu.rna_path, old_basepath));
    if old_basepath == new_basepath {
        return;
    }
    fcu.rna_path = format!("{new_basepath}{}", &fcu.rna_path[old_basepath.len()..]);
}

/// `BKE_animdata_copy_by_basepath`: copy action F-Curves and drivers whose
/// RNA path starts with a source base path, rewriting the prefix. Creates
/// destination AnimData (and an empty action, named after the source) when
/// needed. Returns whether anything was copied.
pub fn animdata_copy_by_basepath(
    src_id: &Id,
    dst_id: &mut Id,
    basepaths: &[AnimationBasePathChange],
) -> bool {
    if basepaths.is_empty() {
        return false;
    }
    let Some(src_adt) = animdata_from_id(src_id).cloned() else { return false };
    let Some(dst_adt) = animdata_ensure_id(dst_id) else { return false };
    if src_adt.action.is_some() && dst_adt.action.is_none() {
        let src_name = src_adt.action.as_ref().map(|a| a.borrow().name.clone()).unwrap_or_default();
        let mut action = Action::new(src_name);
        action.slots.push(Slot { handle: 1, identifier: String::new(), fcurves: Vec::new() });
        dst_adt.action = Some(action_ref(action));
        dst_adt.slot_handle = 1;
    }

    let mut copied = false;
    if let (Some(src_action), Some(dst_action)) = (&src_adt.action, &dst_adt.action) {
        // Same action+slot with identical base paths copies nothing.
        for change in basepaths {
            let same = Rc::ptr_eq(src_action, dst_action)
                && src_adt.slot_handle == dst_adt.slot_handle
                && change.src_basepath == change.dst_basepath;
            if same {
                continue;
            }
            let to_copy: Vec<FCurve> = src_action
                .borrow()
                .slot_fcurves(src_adt.slot_handle)
                .iter()
                .filter(|fcu| animpath_matches_basepath(&fcu.rna_path, &change.src_basepath))
                .cloned()
                .collect();
            if !to_copy.is_empty() {
                copied = true;
                let mut dst = dst_action.borrow_mut();
                let handle = dst_adt.slot_handle;
                if let Some(slot) = dst.slots.iter_mut().find(|s| s.handle == handle) {
                    for mut fcu in to_copy {
                        animpath_update_basepath(&mut fcu, &change.src_basepath, &change.dst_basepath);
                        slot.fcurves.push(fcu);
                    }
                }
            }
        }
    }
    for change in basepaths {
        let to_copy: Vec<FCurve> = src_adt
            .drivers
            .iter()
            .filter(|fcu| animpath_matches_basepath(&fcu.rna_path, &change.src_basepath))
            .cloned()
            .collect();
        if !to_copy.is_empty() {
            copied = true;
            for mut fcu in to_copy {
                animpath_update_basepath(&mut fcu, &change.src_basepath, &change.dst_basepath);
                dst_adt.drivers.push(fcu);
            }
        }
    }
    if copied {
        dst_id.recalc_animation_tags += 1;
    }
    copied
}

/// Replace `old_infix` with `new_infix` where it occurs immediately after
/// `prefix` (`rna_path_rename_fix`). With `verify_paths`, only paths that
/// are invalid before and valid after (per `is_valid`) are rewritten.
pub fn rna_path_rename_fix(
    prefix: &str,
    old_infix: &str,
    new_infix: &str,
    old_path: &str,
    verify_paths: bool,
    is_valid: &dyn Fn(&str) -> bool,
) -> Option<String> {
    let prefix_offset = old_path.find(prefix)?;
    let old_infix_offset = old_path.find(old_infix)?;
    if prefix_offset + prefix.len() != old_infix_offset {
        return None;
    }
    if verify_paths && is_valid(old_path) {
        return None;
    }
    let modified = format!(
        "{}{}{}{}",
        &old_path[..prefix_offset],
        prefix,
        new_infix,
        &old_path[old_infix_offset + old_infix.len()..]
    );
    if verify_paths && !is_valid(&modified) {
        return None;
    }
    Some(modified)
}

/// Inverse of the `["name"]` infix: unescape the quoted name.
pub fn infix_to_name(infix: &str) -> String {
    debug_assert!(infix.len() >= 4);
    let inner = &infix[2..infix.len().saturating_sub(2).max(2)];
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(next) = chars.next() {
                out.push(next);
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn escape_for_infix(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    out.push_str("[\"");
    for c in name.chars() {
        if c == '"' || c == '\\' {
            out.push('\\');
        }
        out.push(c);
    }
    out.push_str("\"]");
    out
}

fn fcurves_path_rename_fix(
    curves: &mut [FCurve],
    prefix: &str,
    old_infix: &str,
    new_infix: &str,
    verify_paths: bool,
    is_valid: &dyn Fn(&str) -> bool,
) -> bool {
    let mut is_changed = false;
    for fcu in curves {
        if fcu.rna_path.is_empty() {
            continue;
        }
        let Some(new_path) =
            rna_path_rename_fix(prefix, old_infix, new_infix, &fcu.rna_path, verify_paths, is_valid)
        else {
            continue;
        };
        fcu.rna_path = new_path;
        is_changed = true;
        // A group named after the renamed bone follows the rename; a
        // user-renamed group does not.
        if let Some(group) = &mut fcu.group {
            if *group == infix_to_name(old_infix) {
                *group = infix_to_name(new_infix);
            }
        }
    }
    is_changed
}

fn rename_paths_action(
    action: &ActionRef,
    slot_handle: i32,
    prefix: &str,
    old_infix: &str,
    new_infix: &str,
    verify_paths: bool,
    is_valid: &dyn Fn(&str) -> bool,
) -> bool {
    let mut action = action.borrow_mut();
    if action.is_layered() {
        fcurves_path_rename_fix(
            action.slot_fcurves_mut(slot_handle),
            prefix,
            old_infix,
            new_infix,
            verify_paths,
            is_valid,
        )
    } else {
        fcurves_path_rename_fix(
            &mut action.legacy_curves,
            prefix,
            old_infix,
            new_infix,
            verify_paths,
            is_valid,
        )
    }
}

fn nlastrips_path_rename_fix(
    strips: &[NlaStrip],
    prefix: &str,
    old_infix: &str,
    new_infix: &str,
    verify_paths: bool,
    is_valid: &dyn Fn(&str) -> bool,
) -> bool {
    let mut is_changed = false;
    for strip in strips {
        if let Some(action) = &strip.action {
            is_changed |= rename_paths_action(
                action,
                strip.action_slot_handle,
                prefix,
                old_infix,
                new_infix,
                verify_paths,
                is_valid,
            );
        }
        is_changed |= nlastrips_path_rename_fix(
            &strip.strips,
            prefix,
            old_infix,
            new_infix,
            verify_paths,
            is_valid,
        );
    }
    is_changed
}

/// `BKE_animsys_fix_rna_path_rename`: fix one path for a renamed sub-ID
/// entity (bone, vertex group, ...). No validity verification.
pub fn animsys_fix_rna_path_rename(
    old_path: &str,
    prefix: &str,
    old_name: &str,
    new_name: &str,
) -> Option<String> {
    rna_path_rename_fix(
        prefix,
        &escape_for_infix(old_name),
        &escape_for_infix(new_name),
        old_path,
        false,
        &|_| true,
    )
}

/// `BKE_action_fix_paths_rename`.
pub fn action_fix_paths_rename(
    action: &ActionRef,
    slot_handle: i32,
    prefix: &str,
    old_name: &str,
    new_name: &str,
    verify_paths: bool,
    is_valid: &dyn Fn(&str) -> bool,
) -> bool {
    let old_infix = escape_for_infix(old_name);
    let new_infix = escape_for_infix(new_name);
    let mut action = action.borrow_mut();
    fcurves_path_rename_fix(
        action.slot_fcurves_mut(slot_handle),
        prefix,
        &old_infix,
        &new_infix,
        verify_paths,
        is_valid,
    )
}

/// Location of one driver target inside a slice of IDs, as built by
/// [`build_driver_target_map`] (upstream stores raw `DriverTarget*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DriverTargetLoc {
    pub id_index: usize,
    pub driver_index: usize,
    pub var_index: usize,
    pub target_index: usize,
}

/// `DriverMap`: target ID name -> every driver target pointing at it.
pub type DriverMap = HashMap<String, Vec<DriverTargetLoc>>;

/// `BKE_animdata_build_driver_target_map` over a flat ID slice (upstream
/// walks all of Main via `BKE_animdata_main_cb`).
pub fn build_driver_target_map(ids: &[Id]) -> DriverMap {
    let mut map = DriverMap::new();
    for (id_index, id) in ids.iter().enumerate() {
        let Some(adt) = animdata_from_id(id) else { continue };
        for (driver_index, driver) in adt.drivers.iter().enumerate() {
            let Some(channel) = &driver.driver else { continue };
            for (var_index, var) in channel.variables.iter().enumerate() {
                for (target_index, target) in var.targets.iter().enumerate() {
                    if let Some(target_id) = &target.id_name {
                        map.entry(target_id.clone()).or_default().push(DriverTargetLoc {
                            id_index,
                            driver_index,
                            var_index,
                            target_index,
                        });
                    }
                }
            }
        }
    }
    map
}

fn driver_target_path_fix(
    owner_name: &str,
    owner_is_object: bool,
    prefix: &str,
    old_infix: &str,
    new_infix: &str,
    ids: &mut [Id],
    driver_map: &DriverMap,
) -> bool {
    let Some(locations) = driver_map.get(owner_name) else { return false };
    let mut is_changed = false;
    for loc in locations {
        let Some(adt) = ids[loc.id_index].adt.as_mut() else { continue };
        let Some(driver) = adt.drivers.get_mut(loc.driver_index) else { continue };
        let Some(channel) = &mut driver.driver else { continue };
        let Some(var) = channel.variables.get_mut(loc.var_index) else { continue };
        let Some(target) = var.targets.get_mut(loc.target_index) else { continue };
        debug_assert_eq!(target.id_name.as_deref(), Some(owner_name));
        if let Some(path) = &target.rna_path {
            // Driver paths are not always valid RNA paths; never verify.
            if let Some(fixed) =
                rna_path_rename_fix(prefix, old_infix, new_infix, path, false, &|_| true)
            {
                target.rna_path = Some(fixed);
                is_changed = true;
            }
        }
        if owner_is_object && !target.pchan_name.is_empty() && prefix.contains("bones") {
            if target.pchan_name == infix_to_name(old_infix) {
                target.pchan_name = infix_to_name(new_infix);
                is_changed = true;
            }
        }
    }
    is_changed
}

/// `BKE_animdata_fix_paths`: fix driver targets pointing at the owner ID,
/// then the owner's own action/tmp-action/NLA/driver paths. The owner is
/// `ids[owner_index]`; the driver map may reference any ID in the slice.
pub fn animdata_fix_paths(
    ids: &mut [Id],
    owner_index: usize,
    prefix: &str,
    old_infix: &str,
    new_infix: &str,
    verify_paths: bool,
    is_valid: &dyn Fn(&str) -> bool,
    driver_map: &DriverMap,
) -> bool {
    let owner_name = ids[owner_index].name.clone();
    let owner_is_object = ids[owner_index].id_type == IdType::Object;
    let mut is_changed = driver_target_path_fix(
        &owner_name,
        owner_is_object,
        prefix,
        old_infix,
        new_infix,
        ids,
        driver_map,
    );

    let id = &mut ids[owner_index];
    let Some(adt) = id.adt.as_mut() else { return is_changed };
    if let Some(action) = &adt.action {
        if adt.slot_handle != SLOT_UNASSIGNED {
            is_changed |= rename_paths_action(
                action,
                adt.slot_handle,
                prefix,
                old_infix,
                new_infix,
                verify_paths,
                is_valid,
            );
        }
    }
    if let Some(tmpact) = &adt.tmpact {
        if adt.tmp_slot_handle != SLOT_UNASSIGNED {
            is_changed |= rename_paths_action(
                tmpact,
                adt.tmp_slot_handle,
                prefix,
                old_infix,
                new_infix,
                verify_paths,
                is_valid,
            );
        }
    }
    for track in &adt.nla_tracks {
        is_changed |= nlastrips_path_rename_fix(
            &track.strips,
            prefix,
            old_infix,
            new_infix,
            verify_paths,
            is_valid,
        );
    }
    for fcu in &mut adt.drivers {
        if let Some(fixed) =
            rna_path_rename_fix(prefix, old_infix, new_infix, &fcu.rna_path, verify_paths, is_valid)
        {
            fcu.rna_path = fixed;
            is_changed = true;
        }
    }
    if is_changed {
        id.recalc_animation_tags += 1;
    }
    is_changed
}

fn fcurves_path_remove(curves: &mut Vec<FCurve>, prefix: &str) -> bool {
    let before = curves.len();
    curves.retain(|fcu| !fcu.rna_path.starts_with(prefix));
    curves.len() != before
}

fn action_fcurves_remove(action: &ActionRef, slot_handle: i32, prefix: &str) -> bool {
    let mut action = action.borrow_mut();
    let mut removed = false;
    if let Some(slot) = action.slots.iter_mut().find(|s| s.handle == slot_handle) {
        removed |= fcurves_path_remove(&mut slot.fcurves, prefix);
    }
    removed |= fcurves_path_remove(&mut action.legacy_curves, prefix);
    removed
}

fn nlastrips_path_remove(strips: &[NlaStrip], prefix: &str) -> bool {
    let mut removed = false;
    for strip in strips {
        if let Some(action) = &strip.action {
            removed |= action_fcurves_remove(action, strip.action_slot_handle, prefix);
        }
        removed |= nlastrips_path_remove(&strip.strips, prefix);
    }
    removed
}

/// `BKE_animdata_fix_paths_remove`. NOTE: upstream's tmp-action branch
/// passes `adt->action` with the tmp slot handle (not `adt->tmpact`); that
/// behaviour is preserved here.
pub fn animdata_fix_paths_remove(id: &mut Id, prefix: &str) -> bool {
    let Some(adt) = id.adt.as_mut() else { return false };
    let mut any_removed = false;
    if let Some(action) = &adt.action {
        any_removed |= action_fcurves_remove(action, adt.slot_handle, prefix);
    }
    if adt.tmpact.is_some() {
        if let Some(action) = &adt.action {
            any_removed |= action_fcurves_remove(action, adt.tmp_slot_handle, prefix);
        }
    }
    any_removed |= fcurves_path_remove(&mut adt.drivers, prefix);
    for track in &adt.nla_tracks {
        any_removed |= nlastrips_path_remove(&track.strips, prefix);
    }
    any_removed
}

/// `BKE_animdata_driver_path_remove`.
pub fn animdata_driver_path_remove(id: &mut Id, prefix: &str) -> bool {
    match id.adt.as_mut() {
        Some(adt) => fcurves_path_remove(&mut adt.drivers, prefix),
        None => false,
    }
}

/// `BKE_animdata_drivers_remove_for_rna_struct`, with the struct's base path
/// supplied by the caller (upstream resolves it through RNA).
pub fn animdata_drivers_remove_for_base_path(id: &mut Id, base_path: &str) -> bool {
    animdata_driver_path_remove(id, base_path)
}

/// Whether an NLA track contributes: solo track wins, muted tracks are out
/// (`BKE_nlatrack_is_enabled`).
pub fn nlatrack_is_enabled(adt: &AnimData, track: &NlaTrack) -> bool {
    if adt.flag & ADT_NLA_SOLO_TRACK != 0 {
        return track.flag & NLATRACK_SOLO != 0;
    }
    track.flag & NLATRACK_MUTED == 0
}

/// Apply `func` to every F-Curve of an AnimData: action slot, tmp slot,
/// drivers, then enabled NLA tracks' strip actions recursively. Returning
/// `false` from `func` stops the walk; the result says whether it finished.
pub fn adt_apply_all_fcurves<F: FnMut(&FCurve) -> bool>(adt: &AnimData, func: &mut F) -> bool {
    fn apply_slice<F: FnMut(&FCurve) -> bool>(curves: &[FCurve], func: &mut F) -> bool {
        curves.iter().all(|fcu| func(fcu))
    }
    fn apply_strips<F: FnMut(&FCurve) -> bool>(strips: &[NlaStrip], func: &mut F) -> bool {
        for strip in strips {
            if let Some(action) = &strip.action {
                let action = action.borrow();
                if !apply_slice(action.slot_fcurves(strip.action_slot_handle), func) {
                    return false;
                }
            }
            if !apply_strips(&strip.strips, func) {
                return false;
            }
        }
        true
    }
    if let Some(action) = &adt.action {
        let action = action.borrow();
        if !apply_slice(action.slot_fcurves(adt.slot_handle), func) {
            return false;
        }
    }
    if let Some(tmpact) = &adt.tmpact {
        let tmpact = tmpact.borrow();
        if !apply_slice(tmpact.slot_fcurves(adt.tmp_slot_handle), func) {
            return false;
        }
    }
    if !apply_slice(&adt.drivers, func) {
        return false;
    }
    for track in &adt.nla_tracks {
        if !nlatrack_is_enabled(adt, track) {
            continue;
        }
        if !apply_strips(&track.strips, func) {
            return false;
        }
    }
    true
}

/// `BKE_fcurves_id_cb`.
pub fn fcurves_id_cb<F: FnMut(&str, &FCurve)>(id: &Id, mut func: F) {
    if let Some(adt) = animdata_from_id(id) {
        adt_apply_all_fcurves(adt, &mut |fcu| {
            func(&id.name, fcu);
            true
        });
    }
}

/// `BKE_fcurves_main_cb` over a flat ID slice.
pub fn fcurves_main_cb<F: FnMut(&str, &FCurve)>(ids: &[Id], mut func: F) {
    for id in ids {
        fcurves_id_cb(id, &mut func);
    }
}

/// `bke::animdata::prop_is_animated`.
pub fn prop_is_animated(adt: Option<&AnimData>, rna_path: &str, array_index: i32) -> bool {
    let Some(adt) = adt else { return false };
    let looped_until_end = adt_apply_all_fcurves(adt, &mut |fcu| {
        !(array_index == fcu.array_index && rna_path == fcu.rna_path)
    });
    !looped_until_end
}

/// Snapshot of what `BKE_animdata_blend_write` persists.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimDataBlendData {
    pub action_name: Option<String>,
    pub slot_handle: i32,
    pub drivers: Vec<FCurve>,
    pub overrides: Vec<AnimOverride>,
    pub nla_track_names: Vec<String>,
    pub flag: i32,
    pub act_influence: f32,
}

pub fn animdata_blend_write(id: &Id) -> Option<AnimDataBlendData> {
    let adt = animdata_from_id(id)?;
    Some(AnimDataBlendData {
        action_name: adt.action.as_ref().map(|a| a.borrow().name.clone()),
        slot_handle: adt.slot_handle,
        drivers: adt.drivers.clone(),
        overrides: adt.overrides.clone(),
        nla_track_names: adt.nla_tracks.iter().map(|t| t.name.clone()).collect(),
        flag: adt.flag,
        act_influence: adt.act_influence,
    })
}

/// `BKE_animdata_blend_read_data`: relink drivers/overrides/tracks, drop the
/// driver-array cache, and never leave linked data in tweak mode. The action
/// itself is relinked by the caller (library linking upstream).
pub fn animdata_blend_read_data(id: &mut Id, data: AnimDataBlendData, action: Option<ActionRef>) {
    if !id_can_have_animdata(id) {
        return;
    }
    let mut adt = AnimData {
        action,
        slot_handle: data.slot_handle,
        drivers: data.drivers,
        overrides: data.overrides,
        nla_tracks: data
            .nla_track_names
            .into_iter()
            .enumerate()
            .map(|(index, name)| NlaTrack { name, flag: 0, index: index as i32, strips: Vec::new() })
            .collect(),
        flag: data.flag,
        act_influence: data.act_influence,
        driver_array_built: false,
        ..AnimData::default()
    };
    if id.linked {
        adt.flag &= !ADT_NLA_EDIT_ON;
        adt.has_actstrip = false;
    }
    id.adt = Some(Box::new(adt));
}

/// Slot-user cache invalidation counter (`action_slots_user_cache_invalidate`
/// upstream clears Main's map; here the caller owns the counter).
pub fn action_slots_user_cache_invalidate(counter: &mut u64) {
    *counter += 1;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn action_with_curves(name: &str, handle: i32, curves: Vec<FCurve>) -> ActionRef {
        let mut action = Action::new(name);
        action.slots.push(Slot { handle, identifier: String::new(), fcurves: curves });
        action_ref(action)
    }

    #[test]
    fn ensure_set_and_editable_guard() {
        let mut id = Id::new("OBCube", IdType::Object);
        assert!(!animdata_id_is_animated(&id));
        let mut reports = Vec::new();
        assert!(animdata_set_action(&mut reports, &mut id, None, 0)); // No-op.
        assert!(id.adt.is_none());
        let action = action_with_curves("ACWalk", 1, vec![FCurve::new("location", 0)]);
        assert!(animdata_set_action(&mut reports, &mut id, Some(action), 1));
        assert_eq!(id.adt.as_ref().map(|a| a.act_influence), Some(1.0));
        assert!(animdata_id_is_animated(&id));
        id.adt.as_mut().expect("adt").flag |= ADT_NLA_EDIT_ON;
        assert!(!animdata_set_action(&mut reports, &mut id, None, 0));
        assert_eq!(reports.len(), 1);
    }

    #[test]
    fn rename_fix_paths_and_groups() {
        let mut curve = FCurve::new("pose.bones[\"Arm.L\"].location", 0);
        curve.group = Some("Arm.L".to_owned());
        let action = action_with_curves("AC", 1, vec![curve]);
        assert!(action_fix_paths_rename(
            &action,
            1,
            "pose.bones",
            "Arm.L",
            "Arm.Left",
            false,
            &|_| true
        ));
        let action = action.borrow();
        assert_eq!(action.slots[0].fcurves[0].rna_path, "pose.bones[\"Arm.Left\"].location");
        assert_eq!(action.slots[0].fcurves[0].group.as_deref(), Some("Arm.Left"));
        assert_eq!(
            animsys_fix_rna_path_rename(
                "pose.bones[\"Arm.L\"].location",
                "pose.bones",
                "Arm.L",
                "Arm.Left"
            )
            .as_deref(),
            Some("pose.bones[\"Arm.Left\"].location")
        );
        // Upstream `rna_path_rename_fix` is a substring search: the
        // prefix only has to sit immediately before the infix, so
        // "bones" (right before `["Arm.L"]`) matches, while "pose"
        // (not adjacent to the infix) does not.
        assert_eq!(
            animsys_fix_rna_path_rename(
                "pose.bones[\"Arm.L\"].location",
                "bones",
                "Arm.L",
                "Arm.Left"
            )
            .as_deref(),
            Some("pose.bones[\"Arm.Left\"].location")
        );
        assert!(animsys_fix_rna_path_rename(
            "pose.bones[\"Arm.L\"].location",
            "pose",
            "Arm.L",
            "Arm.Left"
        )
        .is_none());
    }

    #[test]
    fn copy_by_basepath_and_prop_is_animated() {
        let mut src = Id::new("OBSrc", IdType::Object);
        let action = action_with_curves(
            "ACSrc",
            1,
            vec![
                FCurve::new("pose.bones[\"Arm.L\"].location", 0),
                FCurve::new("location", 1),
            ],
        );
        let mut reports = Vec::new();
        assert!(animdata_set_action(&mut reports, &mut src, Some(action), 1));
        let mut dst = Id::new("OBDst", IdType::Object);
        let copied = animdata_copy_by_basepath(
            &src,
            &mut dst,
            &[AnimationBasePathChange {
                src_basepath: "pose.bones[\"Arm.L\"]".to_owned(),
                dst_basepath: "pose.bones[\"Arm.R\"]".to_owned(),
            }],
        );
        assert!(copied);
        let dst_adt = dst.adt.as_ref().expect("dst adt");
        assert!(prop_is_animated(
            Some(dst_adt),
            "pose.bones[\"Arm.R\"].location",
            0
        ));
        assert!(!prop_is_animated(Some(dst_adt), "location", 1));
    }

    #[test]
    fn merge_copy_refuses_tweak_and_fix_drivers() {
        let mut src = Id::new("OBSrc", IdType::Object);
        let mut driver = FCurve::new("location", 0);
        driver.driver = Some(ChannelDriver {
            variables: vec![DriverVar {
                name: "var".to_owned(),
                targets: vec![DriverTarget {
                    id_name: Some("OBSrc".to_owned()),
                    rna_path: Some("location".to_owned()),
                    pchan_name: String::new(),
                }],
            }],
            invalid: false,
        });
        animdata_ensure_id(&mut src).expect("adt").drivers.push(driver);
        let mut dst = Id::new("OBDst", IdType::Object);
        animdata_ensure_id(&mut dst);
        let mut reports = Vec::new();
        animdata_merge_copy(&mut dst, &src, MergeCopyMode::SrcRef, true, &mut reports);
        assert!(reports.is_empty());
        let target = &dst.adt.as_ref().expect("adt").drivers[0]
            .driver
            .as_ref()
            .expect("driver")
            .variables[0]
            .targets[0];
        assert_eq!(target.id_name.as_deref(), Some("OBDst"));
    }
}
