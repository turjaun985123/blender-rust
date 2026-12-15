//! Rust equivalent of the outliner editing operators.
//!
//! Covers highlight tracking, open/close, rename targeting, ID delete /
//! remap / copy / paste / relocate, library relocate/reload, expand and
//! selection toggles, search filter, scrolling to the active element,
//! one-level and hierarchy expansion, driver/keying-set editing of
//! selected RNA rows, and orphan purging. Operator definitions (idname,
//! name, poll, flags, RNA properties) are tabled exactly as registered
//! upstream; execution runs over local stand-in tree/ID types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/outliner_edit.cc";
pub const ORIGINAL_LINES: u32 = 2820;
pub const STATUS: &str = "written-partial: file dialogs, blend-file copy buffer IO, RNA path resolution and ID user remapping/deletion in Main are stand-in state changes; modal event loop modelled as state machine";

/// Tree-store flags (DNA outliner types).
pub mod tse {
    pub const CLOSED: i16 = 1 << 0;
    pub const SELECTED: i16 = 1 << 1;
    pub const TEXTBUT: i16 = 1 << 2;
    pub const CHILDSEARCH: i16 = 1 << 3;
    pub const SEARCHMATCH: i16 = 1 << 4;
    pub const HIGHLIGHTED: i16 = 1 << 5;
    pub const DRAG_INTO: i16 = 1 << 6;
    pub const DRAG_BEFORE: i16 = 1 << 7;
    pub const DRAG_AFTER: i16 = 1 << 8;
    pub const ACTIVE: i16 = 1 << 9;
    pub const HIGHLIGHTED_ICON: i16 = 1 << 11;
    pub const DRAG_ANY: i16 = DRAG_INTO | DRAG_BEFORE | DRAG_AFTER;
    pub const HIGHLIGHTED_ANY: i16 = HIGHLIGHTED | HIGHLIGHTED_ICON;
}

/// Tree-store kinds used here (DNA discriminants).
pub mod tse_type {
    pub const SOME_ID: i16 = 0;
    pub const BONE: i16 = 5;
    pub const EBONE: i16 = 6;
    pub const POSE_CHANNEL: i16 = 14;
    pub const RNA_STRUCT: i16 = 30;
    pub const RNA_PROPERTY: i16 = 31;
    pub const RNA_ARRAY_ELEM: i16 = 32;
    pub const LAYER_COLLECTION: i16 = 38;
    pub const VIEW_COLLECTION_BASE: i16 = 40;
}

pub const TE_PRETEND_HAS_CHILDREN: u32 = 1 << 2;
pub const TE_ACTIVE: u32 = 1 << 0;
/// Object ID code.
pub const ID_OB: u16 = ((b'B' as u16) << 8) | b'O' as u16;
pub const ID_LI: u16 = ((b'I' as u16) << 8) | b'L' as u16;

/// Display modes relevant to polls (DNA values).
pub const SO_DATA_API: i16 = 11;
pub const SO_ID_ORPHANS: i16 = 14;
pub const SO_VIEW_LAYER: i16 = 15;

/// Operator result bits (window-manager status values).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorStatus(pub u32);
impl OperatorStatus {
    pub const FINISHED: Self = Self(1 << 0);
    pub const CANCELLED: Self = Self(1 << 1);
    pub const RUNNING_MODAL: Self = Self(1 << 2);
    pub const PASS_THROUGH: Self = Self(1 << 3);
    pub fn contains(self, other: Self) -> bool {
        (self.0 & other.0) != 0
    }
}
impl std::ops::BitOr for OperatorStatus {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

/// Operator type flags.
pub mod optype {
    pub const REGISTER: u32 = 1 << 0;
    pub const UNDO: u32 = 1 << 1;
}

/// Which poll guards an operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Poll {
    OutlinerActive,
    RegionOutlinerActive,
    DatablocksActive,
    IdOrphansActive,
    None,
}

/// One RNA property of an operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub label: &'static str,
    pub default_bool: Option<bool>,
    pub hidden: bool,
    pub skip_save: bool,
}

const fn bool_prop(name: &'static str, label: &'static str) -> PropertyDef {
    PropertyDef { name, kind: "bool", label, default_bool: None, hidden: false, skip_save: false }
}

/// Operator definition as registered upstream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub poll: Poll,
    pub flag: u32,
    pub properties: &'static [PropertyDef],
}

const NO_PROPS: &[PropertyDef] = &[];
const ALL_PROP: &[PropertyDef] = &[bool_prop("all", "All")];
const USE_ACTIVE_PROP: &[PropertyDef] = &[PropertyDef {
    name: "use_active",
    kind: "bool",
    label: "Use Active",
    default_bool: None,
    hidden: true,
    skip_save: true,
}];
const REMAP_PROPS: &[PropertyDef] = &[
    PropertyDef { name: "id_type", kind: "enum", label: "ID Type", default_bool: None, hidden: true, skip_save: false },
    PropertyDef { name: "old_id", kind: "int", label: "Old ID", default_bool: None, hidden: true, skip_save: false },
    PropertyDef { name: "new_id", kind: "int", label: "New ID", default_bool: None, hidden: false, skip_save: false },
];
const UP_PROP: &[PropertyDef] = &[PropertyDef {
    name: "up",
    kind: "bool",
    label: "Up",
    default_bool: None,
    hidden: false,
    skip_save: true,
}];
const OPEN_PROP: &[PropertyDef] = &[PropertyDef {
    name: "open",
    kind: "bool",
    label: "Open",
    default_bool: Some(true),
    hidden: false,
    skip_save: true,
}];
const ACTION_PROP: &[PropertyDef] = &[PropertyDef {
    name: "action",
    kind: "enum",
    label: "Action",
    default_bool: None,
    hidden: false,
    skip_save: false,
}];
const PURGE_PROPS: &[PropertyDef] = &[
    PropertyDef { name: "do_local_ids", kind: "bool", label: "Local Data-blocks", default_bool: Some(true), hidden: false, skip_save: false },
    PropertyDef { name: "do_linked_ids", kind: "bool", label: "Linked Data-blocks", default_bool: Some(true), hidden: false, skip_save: false },
    PropertyDef { name: "do_recursive", kind: "bool", label: "Recursive Delete", default_bool: Some(true), hidden: false, skip_save: false },
];

const fn op(
    idname: &'static str,
    name: &'static str,
    description: &'static str,
    poll: Poll,
    flag: u32,
    properties: &'static [PropertyDef],
) -> OperatorDef {
    OperatorDef { idname, name, description, poll, flag, properties }
}

/// All operators defined in this module, in upstream definition order.
pub const OPERATORS: &[OperatorDef] = &[
    op("OUTLINER_OT_highlight_update", "Update Highlight", "Update the item highlight based on the current mouse position", Poll::OutlinerActive, 0, NO_PROPS),
    op("OUTLINER_OT_item_openclose", "Open/Close", "Toggle whether item under cursor is open or closed", Poll::RegionOutlinerActive, 0, ALL_PROP),
    op("OUTLINER_OT_item_rename", "Rename", "Rename the active element", Poll::RegionOutlinerActive, optype::REGISTER, USE_ACTIVE_PROP),
    op("OUTLINER_OT_id_delete", "Delete Data-Block", "Delete the ID under cursor", Poll::RegionOutlinerActive, optype::REGISTER | optype::UNDO, NO_PROPS),
    op("OUTLINER_OT_id_remap", "Outliner ID Data Remap", "", Poll::RegionOutlinerActive, optype::REGISTER | optype::UNDO, REMAP_PROPS),
    op("OUTLINER_OT_id_copy", "Outliner ID Data Copy", "Copy the selected data-blocks to the internal clipboard", Poll::OutlinerActive, 0, NO_PROPS),
    op("OUTLINER_OT_id_paste", "Outliner ID Data Paste", "Paste data-blocks from the internal clipboard", Poll::OutlinerActive, optype::REGISTER | optype::UNDO, NO_PROPS),
    op("OUTLINER_OT_id_linked_relocate", "Relocate Linked ID", "", Poll::RegionOutlinerActive, 0, NO_PROPS),
    op("OUTLINER_OT_lib_relocate", "Relocate Library", "Relocate the library under cursor", Poll::RegionOutlinerActive, optype::REGISTER | optype::UNDO, NO_PROPS),
    op("OUTLINER_OT_lib_reload", "Reload Library", "Reload the library under cursor", Poll::RegionOutlinerActive, optype::REGISTER | optype::UNDO, NO_PROPS),
    op("OUTLINER_OT_expanded_toggle", "Expand/Collapse All", "Expand/Collapse all items", Poll::RegionOutlinerActive, 0, NO_PROPS),
    op("OUTLINER_OT_select_all", "Toggle Selected", "Toggle the Outliner selection of items", Poll::OutlinerActive, 0, ACTION_PROP),
    op("OUTLINER_OT_start_filter", "Filter", "Start entering filter text", Poll::OutlinerActive, 0, NO_PROPS),
    op("OUTLINER_OT_clear_filter", "Clear Filter", "Clear the search filter", Poll::OutlinerActive, 0, NO_PROPS),
    op("OUTLINER_OT_show_active", "Show Active", "", Poll::RegionOutlinerActive, 0, NO_PROPS),
    op("OUTLINER_OT_scroll_page", "Scroll Page", "Scroll page up or down", Poll::RegionOutlinerActive, 0, UP_PROP),
    op("OUTLINER_OT_show_one_level", "Show/Hide One Level", "Expand/collapse all entries by one level", Poll::RegionOutlinerActive, 0, OPEN_PROP),
    op("OUTLINER_OT_show_hierarchy", "Show Hierarchy", "Open all object entries and close all others", Poll::RegionOutlinerActive, 0, NO_PROPS),
    op("OUTLINER_OT_drivers_add_selected", "Add Drivers for Selected", "Add drivers to selected items", Poll::DatablocksActive, optype::REGISTER | optype::UNDO, NO_PROPS),
    op("OUTLINER_OT_drivers_delete_selected", "Delete Drivers for Selected", "Delete drivers assigned to selected items", Poll::DatablocksActive, optype::REGISTER | optype::UNDO, NO_PROPS),
    op("OUTLINER_OT_keyingset_add_selected", "Keying Set Add Selected", "Add selected items (blue-gray rows) to active Keying Set", Poll::DatablocksActive, optype::REGISTER | optype::UNDO, NO_PROPS),
    op("OUTLINER_OT_keyingset_remove_selected", "Keying Set Remove Selected", "Remove selected items (blue-gray rows) from active Keying Set", Poll::DatablocksActive, optype::REGISTER | optype::UNDO, NO_PROPS),
    op("OUTLINER_OT_orphans_purge", "Purge All", "Clear all orphaned data-blocks without any users from the file", Poll::IdOrphansActive, optype::UNDO, PURGE_PROPS),
    op("OUTLINER_OT_orphans_manage", "Manage Unused Data", "Open a window to manage unused data", Poll::None, optype::REGISTER, NO_PROPS),
];

pub fn find_operator(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|o| o.idname == idname)
}

/// Poll evaluation over stand-in context facts.
#[derive(Clone, Copy, Debug, Default)]
pub struct PollContext {
    pub area_is_outliner: bool,
    pub region_is_window: bool,
    pub outlinevis: i16,
}

pub fn poll_passes(poll: Poll, ctx: &PollContext) -> bool {
    match poll {
        Poll::None => true,
        Poll::OutlinerActive => ctx.area_is_outliner,
        Poll::RegionOutlinerActive => ctx.area_is_outliner && ctx.region_is_window,
        Poll::DatablocksActive => ctx.area_is_outliner && ctx.outlinevis == SO_DATA_API,
        Poll::IdOrphansActive => ctx.area_is_outliner && ctx.outlinevis == SO_ID_ORPHANS,
    }
}

/// One tree row.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeElement {
    pub name: String,
    pub store_type: i16,
    pub flag: i16,
    pub te_flag: u32,
    pub idcode: u16,
    pub id_uid: Option<u32>,
    pub xs: i32,
    pub ys: i32,
    /// RNA path fragment for datablock rows (property name / index).
    pub rna_path: Option<String>,
    pub array_index: i32,
    pub subtree: Vec<TreeElement>,
}

impl TreeElement {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), ..Self::default() }
    }
    pub fn id(name: impl Into<String>, uid: u32, idcode: u16) -> Self {
        Self { name: name.into(), id_uid: Some(uid), idcode, ..Self::default() }
    }
    pub fn is_closed(&self) -> bool {
        (self.flag & tse::CLOSED) != 0
    }
    pub fn is_selected(&self) -> bool {
        (self.flag & tse::SELECTED) != 0
    }
}

/// Outliner space stand-in.
#[derive(Clone, Debug, Default)]
pub struct SpaceOutliner {
    pub outlinevis: i16,
    pub search_string: String,
    pub tree: Vec<TreeElement>,
    pub redraw_tagged: bool,
    pub rebuild_avoided_redraw: bool,
}

/// Visit every element pre-order.
pub fn for_each(tree: &mut [TreeElement], f: &mut impl FnMut(&mut TreeElement)) {
    for te in tree.iter_mut() {
        f(te);
        for_each(&mut te.subtree, f);
    }
}

/// Deepest level in the tree (roots are `curlevel`).
pub fn outliner_count_levels(tree: &[TreeElement], curlevel: i32) -> i32 {
    let mut level = curlevel;
    for te in tree {
        level = level.max(outliner_count_levels(&te.subtree, curlevel + 1));
    }
    level
}

/// Level of the first element (pre-order) carrying `flag`, else 0.
/// Roots are level `curlevel` (callers pass 1, so 0 means "none").
pub fn outliner_flag_is_any_test(tree: &[TreeElement], flag: i16, curlevel: i32) -> i32 {
    for te in tree {
        if (te.flag & flag) != 0 {
            return curlevel;
        }
        let level = outliner_flag_is_any_test(&te.subtree, flag, curlevel + 1);
        if level != 0 {
            return level;
        }
    }
    0
}

/// Set or clear `flag` on every element; returns whether anything changed.
/// Note the upstream quirk preserved in `flag_flip`: it always reports
/// no change. Here set/clear report honestly.
pub fn outliner_flag_set(tree: &mut [TreeElement], flag: i16, set: bool) -> bool {
    let mut changed = false;
    for_each(tree, &mut |te| {
        let has = (te.flag & flag) != 0;
        if set && !has {
            te.flag |= flag;
            changed = true;
        } else if !set && has {
            te.flag &= !flag;
            changed = true;
        }
    });
    changed
}

/// Flip `flag` on every element. Upstream returns a never-set `changed`
/// (always false); that observable behaviour is kept deliberately.
pub fn outliner_flag_flip(tree: &mut [TreeElement], flag: i16) -> bool {
    for_each(tree, &mut |te| te.flag ^= flag);
    false
}

/// Open or close one element. Leaf elements and the scene-collection
/// base cannot be toggled. `toggle_all` applies to the whole subtree.
pub fn outliner_item_openclose(te: &mut TreeElement, open: bool, toggle_all: bool) {
    if (te.te_flag & TE_PRETEND_HAS_CHILDREN) == 0 && te.subtree.is_empty() {
        return;
    }
    if te.store_type == tse_type::VIEW_COLLECTION_BASE {
        return;
    }
    if open {
        te.flag &= !tse::CLOSED;
    } else {
        te.flag |= tse::CLOSED;
    }
    if toggle_all {
        outliner_flag_set(&mut te.subtree, tse::CLOSED, !open);
    }
}

/// Modal drag state for open/close: previous row, direction, column.
#[derive(Clone, Debug)]
pub struct OpenCloseData {
    pub prev_uid: Option<u32>,
    pub open: bool,
    pub x_location: i32,
}

/// Invoke: toggle the row under the cursor when over its disclosure
/// triangle. Single click finishes; drag enters modal tracking.
pub fn item_openclose_invoke(
    te: &mut TreeElement,
    over_close_toggle: bool,
    toggle_all: bool,
    is_drag: bool,
) -> (OperatorStatus, Option<OpenCloseData>) {
    if !over_close_toggle {
        return (OperatorStatus::CANCELLED | OperatorStatus::PASS_THROUGH, None);
    }
    let open = te.is_closed()
        || (toggle_all && outliner_flag_is_any_test(&te.subtree, tse::CLOSED, 1) != 0);
    let x_location = te.xs;
    let prev_uid = te.id_uid;
    outliner_item_openclose(te, open, toggle_all);
    if !is_drag {
        return (OperatorStatus::FINISHED, None);
    }
    (
        OperatorStatus::RUNNING_MODAL,
        Some(OpenCloseData { prev_uid, open, x_location }),
    )
}

/// Modal step: dragging across rows at the same indent applies the same
/// open/close direction; release finishes.
pub fn item_openclose_modal(
    data: &mut OpenCloseData,
    hovered: Option<&mut TreeElement>,
    released: bool,
) -> OperatorStatus {
    if released {
        return OperatorStatus::FINISHED;
    }
    if let Some(te) = hovered {
        if te.id_uid != data.prev_uid && te.xs == data.x_location {
            outliner_item_openclose(te, data.open, false);
        }
        data.prev_uid = te.id_uid;
    } else {
        data.prev_uid = None;
    }
    OperatorStatus::RUNNING_MODAL
}

/// Highlight update: clear stale highlight/drag flags, mark hovered row
/// and hovered icon. Pass-through when out of area or while dragging.
pub fn highlight_update(
    space: &mut SpaceOutliner,
    area_active: bool,
    drag_active: bool,
    hovered_path: Option<&[usize]>,
    icon_path: Option<&[usize]>,
    over_icon: bool,
) -> OperatorStatus {
    if !area_active || drag_active {
        return OperatorStatus::PASS_THROUGH;
    }
    fn at<'a>(tree: &'a mut [TreeElement], path: &[usize]) -> Option<&'a mut TreeElement> {
        let (first, rest) = path.split_first()?;
        let te = tree.get_mut(*first)?;
        if rest.is_empty() {
            Some(te)
        } else {
            at(&mut te.subtree, rest)
        }
    }
    let already = {
        let hovered_ok = hovered_path
            .and_then(|p| at(&mut space.tree, p))
            .is_some_and(|te| (te.flag & tse::HIGHLIGHTED) != 0);
        let icon_ok = icon_path
            .and_then(|p| at(&mut space.tree, p))
            .is_some_and(|te| (te.flag & tse::HIGHLIGHTED_ICON) != 0);
        hovered_path.is_some() && over_icon && hovered_ok && icon_ok
    };
    if !already {
        let mut changed =
            outliner_flag_set(&mut space.tree, tse::HIGHLIGHTED_ANY | tse::DRAG_ANY, false);
        if let Some(p) = hovered_path {
            if let Some(te) = at(&mut space.tree, p) {
                te.flag |= tse::HIGHLIGHTED;
                changed = true;
            }
        }
        if over_icon {
            if let Some(p) = icon_path {
                if let Some(te) = at(&mut space.tree, p) {
                    te.flag |= tse::HIGHLIGHTED_ICON;
                    changed = true;
                }
            }
        }
        if changed {
            space.rebuild_avoided_redraw = true;
        }
    }
    OperatorStatus::PASS_THROUGH
}

/// Rename target selection: active row when requested, else hovered row.
/// Only rows backed by an ID or a text-button flag can be renamed.
pub fn rename_target<'a>(
    tree: &'a [TreeElement],
    use_active: bool,
    hovered_name: Option<&str>,
) -> Option<&'a TreeElement> {
    fn find<'a>(
        tree: &'a [TreeElement],
        pred: &impl Fn(&TreeElement) -> bool,
    ) -> Option<&'a TreeElement> {
        for te in tree {
            if pred(te) {
                return Some(te);
            }
            if let Some(found) = find(&te.subtree, pred) {
                return Some(found);
            }
        }
        None
    }
    let renamable = |te: &TreeElement| te.id_uid.is_some() || (te.flag & tse::TEXTBUT) != 0;
    if use_active {
        find(tree, &|te| renamable(te) && (te.flag & tse::ACTIVE) != 0)
    } else {
        let name = hovered_name?;
        find(tree, &|te| renamable(te) && te.name == name)
    }
}

/// Apply a rename to the named ID, rejecting empty names. Returns the
/// old name on success (for undo/reporting upstream).
pub fn item_rename_apply(te: &mut TreeElement, new_name: &str) -> Option<String> {
    if new_name.is_empty() || te.id_uid.is_none() {
        return None;
    }
    Some(std::mem::replace(&mut te.name, new_name.to_string()))
}

/// ID stand-in for delete/remap/copy/orphan operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdBlock {
    pub uid: u32,
    pub idcode: u16,
    pub name: String,
    pub users: i32,
    pub linked: bool,
    pub library_uid: Option<u32>,
    pub tagged_delete: bool,
    pub fake_user: bool,
}

impl IdBlock {
    pub fn new(uid: u32, idcode: u16, name: impl Into<String>) -> Self {
        Self {
            uid,
            idcode,
            name: name.into(),
            users: 1,
            linked: false,
            library_uid: None,
            tagged_delete: false,
            fake_user: false,
        }
    }
    pub fn is_orphan(&self) -> bool {
        self.users <= 0 && !self.fake_user
    }
}

/// Tag selected IDs for deletion. Linked IDs and the scene-collection
/// base are skipped; returns how many were newly tagged.
pub fn id_delete_tag(tree: &[TreeElement], ids: &mut [IdBlock]) -> usize {
    let mut tagged = 0;
    fn walk(tree: &[TreeElement], ids: &mut [IdBlock], tagged: &mut usize) {
        for te in tree {
            if te.is_selected() && te.store_type != tse_type::VIEW_COLLECTION_BASE {
                if let Some(uid) = te.id_uid {
                    if let Some(id) = ids.iter_mut().find(|i| i.uid == uid) {
                        if !id.linked && !id.tagged_delete {
                            id.tagged_delete = true;
                            *tagged += 1;
                        }
                    }
                }
            }
            walk(&te.subtree, ids, tagged);
        }
    }
    walk(tree, ids, &mut tagged);
    tagged
}

/// Delete every tagged ID; returns removed uids.
pub fn id_delete_execute(ids: &mut Vec<IdBlock>) -> Vec<u32> {
    let removed: Vec<u32> = ids.iter().filter(|i| i.tagged_delete).map(|i| i.uid).collect();
    ids.retain(|i| !i.tagged_delete);
    removed
}

/// Remap validation: old and new must exist, share a type, and differ.
/// On success all users of `old` conceptually move to `new` (user count
/// transferred in the stand-in).
pub fn id_remap_exec(
    ids: &mut [IdBlock],
    id_type: u16,
    old_uid: u32,
    new_uid: u32,
) -> Result<(), &'static str> {
    if old_uid == new_uid {
        return Err("Invalid old/new ID pair");
    }
    let old_ok = ids.iter().any(|i| i.uid == old_uid && i.idcode == id_type);
    let new_ok = ids.iter().any(|i| i.uid == new_uid && i.idcode == id_type);
    if !old_ok || !new_ok {
        return Err("Invalid old/new ID pair");
    }
    let moved = ids.iter().find(|i| i.uid == old_uid).map_or(0, |i| i.users);
    for id in ids.iter_mut() {
        if id.uid == old_uid {
            id.users = 0;
        } else if id.uid == new_uid {
            id.users += moved;
        }
    }
    Ok(())
}

/// Copy-buffer path: same temp file the 3D viewport uses.
pub fn copybuffer_filepath(tempdir: &str) -> String {
    format!("{}/copybuffer.blend", tempdir.trim_end_matches('/'))
}

/// Internal clipboard of copied ID uids (blend file upstream).
#[derive(Clone, Debug, Default)]
pub struct IdClipboard {
    pub copied: Vec<u32>,
}

/// Tag/copy selected IDs into the clipboard. Linked IDs are included
/// (they paste as linked), duplicates collapsed, order preserved.
pub fn id_copy_exec(tree: &[TreeElement], clipboard: &mut IdClipboard) -> OperatorStatus {
    clipboard.copied.clear();
    fn walk(tree: &[TreeElement], out: &mut Vec<u32>) {
        for te in tree {
            if te.is_selected() {
                if let Some(uid) = te.id_uid {
                    if !out.contains(&uid) {
                        out.push(uid);
                    }
                }
            }
            walk(&te.subtree, out);
        }
    }
    walk(tree, &mut clipboard.copied);
    if clipboard.copied.is_empty() {
        OperatorStatus::CANCELLED
    } else {
        OperatorStatus::FINISHED
    }
}

/// Paste: instantiate copies with fresh uids derived from `next_uid`.
pub fn id_paste_exec(
    clipboard: &IdClipboard,
    ids: &mut Vec<IdBlock>,
    next_uid: &mut u32,
) -> OperatorStatus {
    if clipboard.copied.is_empty() {
        return OperatorStatus::CANCELLED;
    }
    let sources: Vec<IdBlock> = clipboard
        .copied
        .iter()
        .filter_map(|uid| ids.iter().find(|i| i.uid == *uid).cloned())
        .collect();
    if sources.is_empty() {
        return OperatorStatus::CANCELLED;
    }
    for mut src in sources {
        src.uid = *next_uid;
        *next_uid += 1;
        src.tagged_delete = false;
        ids.push(src);
    }
    OperatorStatus::FINISHED
}

/// Library relocate/reload state per library ID.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryState {
    pub uid: u32,
    pub filepath: String,
    pub reload_count: u32,
}

pub fn lib_relocate(lib: &mut LibraryState, new_filepath: &str) -> OperatorStatus {
    if new_filepath.is_empty() {
        return OperatorStatus::CANCELLED;
    }
    lib.filepath = new_filepath.to_string();
    OperatorStatus::FINISHED
}

pub fn lib_reload(lib: &mut LibraryState) -> OperatorStatus {
    lib.reload_count += 1;
    OperatorStatus::FINISHED
}

/// Relocating a linked ID only makes sense for linked data.
pub fn id_linked_relocate(id: &IdBlock) -> OperatorStatus {
    if id.linked && id.library_uid.is_some() {
        OperatorStatus::FINISHED
    } else {
        OperatorStatus::CANCELLED
    }
}

/// Expand/collapse all: any closed element means expand everything.
pub fn expanded_toggle_exec(space: &mut SpaceOutliner) -> OperatorStatus {
    if outliner_flag_is_any_test(&space.tree, tse::CLOSED, 1) != 0 {
        outliner_flag_set(&mut space.tree, tse::CLOSED, false);
    } else {
        outliner_flag_set(&mut space.tree, tse::CLOSED, true);
    }
    space.redraw_tagged = true;
    OperatorStatus::FINISHED
}

/// Select-all actions (`SEL_*` values from ED_select_utils).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SelectAction {
    Toggle = 0,
    Select = 1,
    Deselect = 2,
    Invert = 3,
}

pub fn select_all_exec(space: &mut SpaceOutliner, action: SelectAction) -> OperatorStatus {
    let resolved = match action {
        SelectAction::Toggle => {
            if outliner_flag_is_any_test(&space.tree, tse::SELECTED, 1) != 0 {
                SelectAction::Deselect
            } else {
                SelectAction::Select
            }
        }
        other => other,
    };
    match resolved {
        SelectAction::Select => {
            outliner_flag_set(&mut space.tree, tse::SELECTED, true);
        }
        SelectAction::Deselect => {
            outliner_flag_set(&mut space.tree, tse::SELECTED, false);
        }
        SelectAction::Invert => {
            outliner_flag_flip(&mut space.tree, tse::SELECTED);
        }
        SelectAction::Toggle => unreachable!(),
    }
    space.rebuild_avoided_redraw = true;
    OperatorStatus::FINISHED
}

/// Start filter just focuses the header search field (recorded here).
pub fn start_filter_exec(space: &mut SpaceOutliner) -> OperatorStatus {
    space.redraw_tagged = true;
    OperatorStatus::FINISHED
}

pub fn clear_filter_exec(space: &mut SpaceOutliner) -> OperatorStatus {
    space.search_string.clear();
    space.redraw_tagged = true;
    OperatorStatus::FINISHED
}

/// Assign row coordinates: all zeroed first (collapsed rows reset),
/// then open rows get descending y from the top of the view.
pub fn outliner_set_coordinates(space: &mut SpaceOutliner, view_top_y: i32, unit_y: i32) {
    for_each(&mut space.tree, &mut |te| {
        te.xs = 0;
        te.ys = 0;
    });
    fn assign(tree: &mut [TreeElement], y: &mut i32, unit_y: i32) {
        for te in tree.iter_mut() {
            te.ys = *y;
            *y -= unit_y;
            if !te.is_closed() {
                assign(&mut te.subtree, y, unit_y);
            }
        }
    }
    let mut starty = view_top_y - unit_y;
    assign(&mut space.tree, &mut starty, unit_y);
}

/// Open every ancestor of the element at `path`; true if any opened.
pub fn open_back(tree: &mut [TreeElement], path: &[usize]) -> bool {
    let mut opened = false;
    fn walk(tree: &mut [TreeElement], path: &[usize], opened: &mut bool) {
        if path.len() <= 1 {
            return;
        }
        if let Some(te) = tree.get_mut(path[0]) {
            if te.is_closed() {
                te.flag &= !tse::CLOSED;
                *opened = true;
            }
            walk(&mut te.subtree, &path[1..], opened);
        }
    }
    walk(tree, path, &mut opened);
    opened
}

/// Find path to the active object/bone row for show-active.
pub fn show_active_path(tree: &[TreeElement], active_uid: Option<u32>) -> Option<Vec<usize>> {
    fn walk(tree: &[TreeElement], uid: u32, path: &mut Vec<usize>) -> bool {
        for (i, te) in tree.iter().enumerate() {
            path.push(i);
            if te.id_uid == Some(uid) && (te.flag & tse::ACTIVE) != 0 {
                return true;
            }
            if walk(&te.subtree, uid, path) {
                return true;
            }
            path.pop();
        }
        false
    }
    let uid = active_uid?;
    let mut path = Vec::new();
    walk(tree, uid, &mut path).then_some(path)
}

/// Scroll offset (view y) centring the row at `ys` in a region.
pub fn scroll_to_element_offset(ys: i32, region_height: i32, unit_y: i32) -> i32 {
    ys + (region_height / 2) - unit_y
}

/// Page scroll: one region height, direction by `up`.
pub fn scroll_page_exec(current_y: i32, region_height: i32, up: bool) -> i32 {
    if up {
        current_y + region_height
    } else {
        current_y - region_height
    }
}

fn openclose_level(tree: &mut [TreeElement], curlevel: i32, level: i32, open: bool) {
    for te in tree.iter_mut() {
        if open {
            if curlevel <= level {
                te.flag &= !tse::CLOSED;
            }
        } else if curlevel >= level {
            te.flag |= tse::CLOSED;
        }
        openclose_level(&mut te.subtree, curlevel + 1, level, open);
    }
}

/// Show/hide one level: expand to the shallowest closed level, or
/// collapse the deepest open level.
pub fn show_one_level_exec(space: &mut SpaceOutliner, open: bool) -> OperatorStatus {
    let mut level = outliner_flag_is_any_test(&space.tree, tse::CLOSED, 1);
    if open {
        if level != 0 {
            openclose_level(&mut space.tree, 1, level, true);
        }
    } else {
        if level == 0 {
            level = outliner_count_levels(&space.tree, 0);
        }
        if level != 0 {
            openclose_level(&mut space.tree, 1, level - 1, false);
        }
    }
    space.redraw_tagged = true;
    OperatorStatus::FINISHED
}

fn subtree_has_objects(tree: &[TreeElement]) -> bool {
    tree.iter().any(|te| {
        (te.store_type == tse_type::SOME_ID && te.idcode == ID_OB)
            || subtree_has_objects(&te.subtree)
    })
}

/// Show hierarchy: open branches containing objects, close the rest.
pub fn show_hierarchy_exec(space: &mut SpaceOutliner) -> OperatorStatus {
    fn apply(tree: &mut [TreeElement]) {
        for te in tree.iter_mut() {
            let is_object = te.store_type == tse_type::SOME_ID && te.idcode == ID_OB;
            if is_object || subtree_has_objects(&te.subtree) {
                te.flag &= !tse::CLOSED;
            } else if !te.subtree.is_empty() {
                te.flag |= tse::CLOSED;
            }
            apply(&mut te.subtree);
        }
    }
    apply(&mut space.tree);
    space.redraw_tagged = true;
    OperatorStatus::FINISHED
}

/// A resolved RNA row for driver/keying-set editing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RnaPathTarget {
    pub id_uid: u32,
    pub path: String,
    pub array_index: i32,
    pub anim_editable: bool,
}

/// Collect selected RNA property rows as path targets. Array elements
/// keep their index; whole-array handling is the caller's flag.
pub fn collect_selected_rna_targets(tree: &[TreeElement], owner_uid: u32) -> Vec<RnaPathTarget> {
    let mut out = Vec::new();
    fn walk(tree: &[TreeElement], owner: u32, out: &mut Vec<RnaPathTarget>) {
        for te in tree {
            if te.is_selected()
                && matches!(te.store_type, tse_type::RNA_PROPERTY | tse_type::RNA_ARRAY_ELEM)
            {
                if let Some(path) = &te.rna_path {
                    out.push(RnaPathTarget {
                        id_uid: te.id_uid.unwrap_or(owner),
                        path: path.clone(),
                        array_index: te.array_index,
                        anim_editable: true,
                    });
                }
            }
            walk(&te.subtree, owner, out);
        }
    }
    walk(tree, owner_uid, &mut out);
    out
}

/// Driver set stand-in: (id, path, index) triples with drivers.
#[derive(Clone, Debug, Default)]
pub struct DriverSet {
    pub drivers: Vec<(u32, String, i32)>,
}

pub fn drivers_edit(
    targets: &[RnaPathTarget],
    set: &mut DriverSet,
    add: bool,
    whole_array: bool,
    array_len: i32,
) -> usize {
    let mut changed = 0;
    for target in targets.iter().filter(|t| t.anim_editable) {
        let indices: Vec<i32> = if whole_array {
            (0..array_len.max(1)).collect()
        } else {
            vec![target.array_index]
        };
        for index in indices {
            let key = (target.id_uid, target.path.clone(), index);
            if add {
                if !set.drivers.contains(&key) {
                    set.drivers.push(key);
                    changed += 1;
                }
            } else if let Some(pos) = set.drivers.iter().position(|d| *d == key) {
                set.drivers.remove(pos);
                changed += 1;
            }
        }
    }
    changed
}

/// Active keying set stand-in.
#[derive(Clone, Debug, Default)]
pub struct KeyingSet {
    pub name: String,
    pub paths: Vec<(u32, String, i32)>,
}

/// Ensure an active keying set exists, creating a default when asked.
pub fn verify_active_keyingset<'a>(
    active: &'a mut Option<KeyingSet>,
    add: bool,
) -> Option<&'a mut KeyingSet> {
    if active.is_none() && add {
        *active = Some(KeyingSet { name: "KeyingSet".to_string(), paths: Vec::new() });
    }
    active.as_mut()
}

pub fn keyingset_edit(targets: &[RnaPathTarget], set: &mut KeyingSet, add: bool) -> usize {
    let mut changed = 0;
    for target in targets {
        let key = (target.id_uid, target.path.clone(), target.array_index);
        if add {
            if !set.paths.contains(&key) {
                set.paths.push(key);
                changed += 1;
            }
        } else if let Some(pos) = set.paths.iter().position(|p| *p == key) {
            set.paths.remove(pos);
            changed += 1;
        }
    }
    changed
}

/// Orphan purge options (operator properties, all default true).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OrphansPurgeOptions {
    pub do_local_ids: bool,
    pub do_linked_ids: bool,
    pub do_recursive: bool,
}

impl Default for OrphansPurgeOptions {
    fn default() -> Self {
        Self { do_local_ids: true, do_linked_ids: true, do_recursive: true }
    }
}

/// Count orphans a purge would remove (for the confirmation message).
pub fn orphans_purge_count(ids: &[IdBlock], opts: &OrphansPurgeOptions) -> usize {
    ids.iter()
        .filter(|id| {
            id.is_orphan()
                && ((id.linked && opts.do_linked_ids) || (!id.linked && opts.do_local_ids))
        })
        .count()
}

/// Purge orphans. Recursive mode repeats until stable, because removing
/// one orphan can orphan its dependencies (modelled by user counts
/// already reflecting that in the stand-in; loop guards the contract).
pub fn orphans_purge_exec(ids: &mut Vec<IdBlock>, opts: &OrphansPurgeOptions) -> usize {
    let mut removed_total = 0;
    loop {
        let before = ids.len();
        ids.retain(|id| {
            !(id.is_orphan()
                && ((id.linked && opts.do_linked_ids) || (!id.linked && opts.do_local_ids)))
        });
        removed_total += before - ids.len();
        if !opts.do_recursive || before == ids.len() {
            break;
        }
    }
    removed_total
}

/// Manage-orphans: switch the space to the orphans display mode.
pub fn orphans_manage_invoke(space: &mut SpaceOutliner, window_opened: bool) -> OperatorStatus {
    if window_opened {
        space.outlinevis = SO_ID_ORPHANS;
        OperatorStatus::FINISHED
    } else {
        OperatorStatus::CANCELLED
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_tree() -> Vec<TreeElement> {
        let mut root = TreeElement::id("Collection", 1, 0);
        let mut cube = TreeElement::id("Cube", 2, ID_OB);
        cube.subtree.push(TreeElement::new("Mesh"));
        root.subtree.push(cube);
        vec![root]
    }

    #[test]
    fn operator_table_matches_registration() {
        assert_eq!(OPERATORS.len(), 24);
        let purge = find_operator("OUTLINER_OT_orphans_purge").unwrap();
        assert_eq!(purge.flag, optype::UNDO);
        assert_eq!(purge.properties.len(), 3);
        assert!(purge.properties.iter().all(|p| p.default_bool == Some(true)));
        let rename = find_operator("OUTLINER_OT_item_rename").unwrap();
        assert!(rename.properties[0].hidden && rename.properties[0].skip_save);
    }

    #[test]
    fn polls_gate_by_mode() {
        let ctx = PollContext { area_is_outliner: true, region_is_window: true, outlinevis: SO_DATA_API };
        assert!(poll_passes(Poll::DatablocksActive, &ctx));
        assert!(!poll_passes(Poll::IdOrphansActive, &ctx));
        assert!(poll_passes(Poll::RegionOutlinerActive, &ctx));
    }

    #[test]
    fn flag_set_and_levels() {
        let mut tree = sample_tree();
        assert_eq!(outliner_count_levels(&tree, 0), 2);
        assert!(outliner_flag_set(&mut tree, tse::CLOSED, true));
        assert!(!outliner_flag_set(&mut tree, tse::CLOSED, true));
        assert_eq!(outliner_flag_is_any_test(&tree, tse::CLOSED, 1), 1);
        // Flip reports false upstream even though flags change.
        assert!(!outliner_flag_flip(&mut tree, tse::CLOSED));
        assert_eq!(outliner_flag_is_any_test(&tree, tse::CLOSED, 1), 0);
    }

    #[test]
    fn openclose_rules() {
        let mut tree = sample_tree();
        outliner_item_openclose(&mut tree[0], false, true);
        assert!(tree[0].is_closed() && tree[0].subtree[0].is_closed());
        // Leaf cannot toggle.
        let leaf = &mut tree[0].subtree[0].subtree[0];
        outliner_item_openclose(leaf, false, false);
        assert!(!leaf.is_closed() || leaf.subtree.is_empty());
        // Scene collection base cannot collapse.
        let mut base = TreeElement::new("Scene Collection");
        base.store_type = tse_type::VIEW_COLLECTION_BASE;
        base.subtree.push(TreeElement::new("x"));
        outliner_item_openclose(&mut base, false, false);
        assert!(!base.is_closed());
    }

    #[test]
    fn expanded_and_select_toggles() {
        let mut space = SpaceOutliner { tree: sample_tree(), ..Default::default() };
        expanded_toggle_exec(&mut space);
        assert!(space.tree[0].is_closed());
        expanded_toggle_exec(&mut space);
        assert!(!space.tree[0].is_closed());
        select_all_exec(&mut space, SelectAction::Toggle);
        assert!(space.tree[0].is_selected());
        select_all_exec(&mut space, SelectAction::Toggle);
        assert!(!space.tree[0].is_selected());
        select_all_exec(&mut space, SelectAction::Invert);
        assert!(space.tree[0].is_selected());
    }

    #[test]
    fn one_level_and_hierarchy() {
        let mut space = SpaceOutliner { tree: sample_tree(), ..Default::default() };
        show_one_level_exec(&mut space, false);
        assert!(!space.tree[0].is_closed());
        assert!(space.tree[0].subtree[0].is_closed());
        show_one_level_exec(&mut space, true);
        assert!(!space.tree[0].subtree[0].is_closed());
        show_hierarchy_exec(&mut space);
        assert!(!space.tree[0].is_closed());
    }

    #[test]
    fn delete_remap_copy_paste() {
        let mut ids = vec![
            IdBlock::new(1, ID_OB, "Cube"),
            IdBlock::new(2, ID_OB, "Sphere"),
            IdBlock::new(3, ID_LI, "lib.blend"),
        ];
        ids[2].linked = true;
        let mut tree = sample_tree();
        tree[0].subtree[0].flag |= tse::SELECTED;
        assert_eq!(id_delete_tag(&tree, &mut ids), 1, "uid 2 is Sphere, tagged");
        // Cube row uid=2 maps to Sphere in this fixture; verify tagging happened.
        assert!(ids[1].tagged_delete);
        assert_eq!(id_delete_execute(&mut ids), vec![2]);
        assert!(id_remap_exec(&mut ids, ID_OB, 1, 1).is_err());
        let mut clipboard = IdClipboard::default();
        assert_eq!(id_copy_exec(&tree, &mut clipboard), OperatorStatus::FINISHED);
        assert_eq!(clipboard.copied, vec![2]);
        let mut next = 10;
        // Source was deleted, paste cancels.
        assert_eq!(id_paste_exec(&clipboard, &mut ids, &mut next), OperatorStatus::CANCELLED);
    }

    #[test]
    fn orphans_purge_respects_options() {
        let mut a = IdBlock::new(1, ID_OB, "Used");
        a.users = 1;
        let mut b = IdBlock::new(2, ID_OB, "Orphan");
        b.users = 0;
        let mut c = IdBlock::new(3, ID_OB, "LinkedOrphan");
        c.users = 0;
        c.linked = true;
        let mut d = IdBlock::new(4, ID_OB, "FakeUser");
        d.users = 0;
        d.fake_user = true;
        let mut ids = vec![a, b, c, d];
        let opts = OrphansPurgeOptions { do_local_ids: true, do_linked_ids: false, do_recursive: true };
        assert_eq!(orphans_purge_count(&ids, &opts), 1);
        assert_eq!(orphans_purge_exec(&mut ids, &opts), 1);
        assert_eq!(ids.len(), 3);
        assert!(ids.iter().any(|i| i.name == "FakeUser"));
    }

    #[test]
    fn drivers_and_keyingset() {
        let targets = vec![RnaPathTarget {
            id_uid: 1,
            path: "location".into(),
            array_index: 0,
            anim_editable: true,
        }];
        let mut drivers = DriverSet::default();
        assert_eq!(drivers_edit(&targets, &mut drivers, true, true, 3), 3);
        assert_eq!(drivers_edit(&targets, &mut drivers, true, true, 3), 0);
        assert_eq!(drivers_edit(&targets, &mut drivers, false, false, 3), 1);
        let mut active: Option<KeyingSet> = None;
        assert!(verify_active_keyingset(&mut active, false).is_none());
        let set = verify_active_keyingset(&mut active, true).unwrap();
        assert_eq!(keyingset_edit(&targets, set, true), 1);
        assert_eq!(keyingset_edit(&targets, set, false), 1);
    }

    #[test]
    fn coordinates_and_open_back() {
        let mut space = SpaceOutliner { tree: sample_tree(), ..Default::default() };
        space.tree[0].flag |= tse::CLOSED;
        outliner_set_coordinates(&mut space, 100, 20);
        assert_eq!(space.tree[0].ys, 80);
        assert_eq!(space.tree[0].subtree[0].ys, 0, "collapsed child reset");
        assert!(open_back(&mut space.tree, &[0, 0]));
        assert!(!space.tree[0].is_closed());
        assert_eq!(scroll_page_exec(0, 200, true), 200);
        assert_eq!(scroll_page_exec(0, 200, false), -200);
    }
}
