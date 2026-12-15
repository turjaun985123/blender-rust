//! Rust equivalent of the outliner's internal shared header.
//!
//! Upstream this header declares the tree element types, flag sets,
//! layout constants and every cross-module function/operator of the
//! outliner editor. Here those become owned Rust types (intrusive lists
//! become `Vec` children), verified DNA enum values, and a declaration
//! table naming each cross-module entry point with its defining module.
//! Behaviour the header itself defines (open-state test, filter/search
//! predicates, ID-type classification, traversal) is implemented;
//! functions defined in sibling modules are declared, not duplicated.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/outliner_intern.hh";
pub const ORIGINAL_LINES: u32 = 721;
pub const STATUS: &str = "written-partial: sibling-module function bodies declared as a table, not implemented here; abstract tree element/display class hierarchies reduced to stand-in data";

/// Two-letter ID type code, packed as `second << 8 | first` (DNA MAKE_ID2).
pub const fn make_id2(first: u8, second: u8) -> u16 {
    ((second as u16) << 8) | first as u16
}

/// ID type codes referenced by the outliner (verified in DNA_ID_enums.h).
pub mod id_type {
    use super::make_id2;
    pub const ID_SCE: u16 = make_id2(b'S', b'C');
    pub const ID_LI: u16 = make_id2(b'L', b'I');
    pub const ID_OB: u16 = make_id2(b'O', b'B');
    pub const ID_ME: u16 = make_id2(b'M', b'E');
    pub const ID_CU_LEGACY: u16 = make_id2(b'C', b'U');
    pub const ID_MB: u16 = make_id2(b'M', b'B');
    pub const ID_NT: u16 = make_id2(b'N', b'T');
    pub const ID_MA: u16 = make_id2(b'M', b'A');
    pub const ID_TE: u16 = make_id2(b'T', b'E');
    pub const ID_IM: u16 = make_id2(b'I', b'M');
    pub const ID_LT: u16 = make_id2(b'L', b'T');
    pub const ID_LA: u16 = make_id2(b'L', b'A');
    pub const ID_CA: u16 = make_id2(b'C', b'A');
    pub const ID_KE: u16 = make_id2(b'K', b'E');
    pub const ID_WO: u16 = make_id2(b'W', b'O');
    pub const ID_SPK: u16 = make_id2(b'S', b'K');
    pub const ID_GR: u16 = make_id2(b'G', b'R');
    pub const ID_AR: u16 = make_id2(b'A', b'R');
    pub const ID_AC: u16 = make_id2(b'A', b'C');
    pub const ID_BR: u16 = make_id2(b'B', b'R');
    pub const ID_PA: u16 = make_id2(b'P', b'A');
    pub const ID_GD_LEGACY: u16 = make_id2(b'G', b'D');
    pub const ID_LS: u16 = make_id2(b'L', b'S');
    pub const ID_LP: u16 = make_id2(b'L', b'P');
    pub const ID_CV: u16 = make_id2(b'C', b'V');
    pub const ID_PT: u16 = make_id2(b'P', b'T');
    pub const ID_VO: u16 = make_id2(b'V', b'O');
    pub const ID_GP: u16 = make_id2(b'G', b'P');
    pub const ID_SCR: u16 = make_id2(b'S', b'R');
    pub const ID_WM: u16 = make_id2(b'W', b'M');
    pub const ID_TXT: u16 = make_id2(b'T', b'X');
    pub const ID_VF: u16 = make_id2(b'V', b'F');
    pub const ID_SO: u16 = make_id2(b'S', b'O');
    pub const ID_CF: u16 = make_id2(b'C', b'F');
    pub const ID_PAL: u16 = make_id2(b'P', b'L');
    pub const ID_MC: u16 = make_id2(b'M', b'C');
    pub const ID_WS: u16 = make_id2(b'W', b'S');
    pub const ID_MSK: u16 = make_id2(b'M', b'S');
    pub const ID_PC: u16 = make_id2(b'P', b'C');
    pub const ID_OV: u16 = make_id2(b'O', b'V');
}

/// Whether an ID type gets a tree-store entry as a plain ID element.
pub fn treestore_id_type(idcode: u16) -> bool {
    use id_type::*;
    matches!(
        idcode,
        ID_SCE | ID_LI | ID_OB | ID_ME | ID_CU_LEGACY | ID_MB | ID_NT | ID_MA | ID_TE | ID_IM
            | ID_LT | ID_LA | ID_CA | ID_KE | ID_WO | ID_SPK | ID_GR | ID_AR | ID_AC | ID_BR
            | ID_PA | ID_GD_LEGACY | ID_LS | ID_LP | ID_CV | ID_PT | ID_VO | ID_GP | ID_SCR
            | ID_WM | ID_TXT | ID_VF | ID_SO | ID_CF | ID_PAL | ID_MC | ID_WS | ID_MSK | ID_PC
            | ID_OV
    )
}

/// Tree-store element flags (eTreeStoreElem_Flag, DNA outliner types).
pub mod tse_flag {
    pub const TSE_CLOSED: i16 = 1 << 0;
    pub const TSE_SELECTED: i16 = 1 << 1;
    pub const TSE_TEXTBUT: i16 = 1 << 2;
    pub const TSE_CHILDSEARCH: i16 = 1 << 3;
    pub const TSE_SEARCHMATCH: i16 = 1 << 4;
    pub const TSE_HIGHLIGHTED: i16 = 1 << 5;
    pub const TSE_DRAG_INTO: i16 = 1 << 6;
    pub const TSE_DRAG_BEFORE: i16 = 1 << 7;
    pub const TSE_DRAG_AFTER: i16 = 1 << 8;
    pub const TSE_ACTIVE: i16 = 1 << 9;
    pub const TSE_HIGHLIGHTED_ICON: i16 = 1 << 11;
    pub const TSE_DRAG_ANY: i16 = TSE_DRAG_INTO | TSE_DRAG_BEFORE | TSE_DRAG_AFTER;
    pub const TSE_HIGHLIGHTED_ANY: i16 = TSE_HIGHLIGHTED | TSE_HIGHLIGHTED_ICON;
}

/// Tree-store element kinds (eTreeStoreElemType). Gaps are retired kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum TreeStoreElemType {
    SomeId = 0,
    Nla = 1,
    NlaAction = 2,
    DefGroupBase = 3,
    DefGroup = 4,
    Bone = 5,
    EditBone = 6,
    ConstraintBase = 7,
    Constraint = 8,
    ModifierBase = 9,
    Modifier = 10,
    LinkedObject = 11,
    PoseBase = 13,
    PoseChannel = 14,
    AnimData = 15,
    DriverBase = 16,
    RenderLayerBase = 19,
    RenderLayer = 20,
    BoneCollectionBase = 24,
    BoneCollection = 25,
    Strip = 26,
    StripData = 27,
    StripDup = 28,
    LinkedParticleSystem = 29,
    RnaStruct = 30,
    RnaProperty = 31,
    RnaArrayElem = 32,
    NlaTrack = 33,
    IdBase = 36,
    GreasePencilLayer = 37,
    LayerCollection = 38,
    SceneCollectionBase = 39,
    ViewCollectionBase = 40,
    SceneObjectsBase = 41,
    GreasePencilEffectBase = 42,
    GreasePencilEffect = 43,
    LibraryOverrideBase = 44,
    LibraryOverride = 45,
    LibraryOverrideOperation = 46,
    GenericLabel = 47,
    GreasePencilNode = 48,
    LinkedNodeTree = 49,
    ActionSlot = 50,
    ShapeKeyBlock = 51,
    ShapeKeyBase = 52,
}

impl TreeStoreElemType {
    /// Kinds whose store entry does not point at a real ID.
    pub fn is_real_id(self) -> bool {
        !matches!(
            self,
            Self::Nla
                | Self::NlaTrack
                | Self::DriverBase
                | Self::Strip
                | Self::StripData
                | Self::StripDup
                | Self::RnaStruct
                | Self::RnaProperty
                | Self::RnaArrayElem
                | Self::IdBase
                | Self::GreasePencilLayer
                | Self::GenericLabel
        )
    }
}

/// Display modes (eSpaceOutliner_Mode, DNA space enums).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum SpaceOutlinerMode {
    Scenes = 0,
    Libraries = 7,
    Sequence = 10,
    DataApi = 11,
    IdOrphans = 14,
    ViewLayer = 15,
    OverridesLibrary = 16,
}

pub mod so_flag {
    pub const SO_SYNC_SELECT: i16 = 1 << 5;
    pub const SO_MODE_COLUMN: i16 = 1 << 6;
    pub const SO_SCROLL_TO_ACTIVE: i16 = 1 << 7;
    pub const SO_EXPAND_ON_FOCUS: i16 = 1 << 8;
    pub const SO_USERS_COLUMN: i16 = 1 << 9;
}

pub mod so_search {
    pub const SO_FIND_CASE_SENSITIVE: u8 = 1 << 0;
    pub const SO_FIND_COMPLETE: u8 = 1 << 1;
    pub const SO_SEARCH_RECURSIVE: u8 = 1 << 2;
}

pub mod so_restrict {
    pub const SO_RESTRICT_ENABLE: u8 = 1 << 0;
    pub const SO_RESTRICT_SELECT: u8 = 1 << 1;
    pub const SO_RESTRICT_HIDE: u8 = 1 << 2;
    pub const SO_RESTRICT_VIEWPORT: u8 = 1 << 3;
    pub const SO_RESTRICT_RENDER: u8 = 1 << 4;
    pub const SO_RESTRICT_HOLDOUT: u8 = 1 << 5;
    pub const SO_RESTRICT_INDIRECT_ONLY: u8 = 1 << 6;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TreeElementInsertType {
    Before,
    After,
    Into,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TreeTraversalAction {
    Continue = 0,
    Break = 1,
    SkipChildren = 2,
}

/// Non-persisted per-element flags (TreeElementFlag).
pub mod te_flag {
    pub const TE_ACTIVE: u32 = 1 << 0;
    pub const TE_ICONROW: u32 = 1 << 1;
    pub const TE_PRETEND_HAS_CHILDREN: u32 = 1 << 2;
    pub const TE_FREE_NAME: u32 = 1 << 3;
    pub const TE_DRAGGING: u32 = 1 << 4;
    pub const TE_CHILD_NOT_IN_COLLECTION: u32 = 1 << 6;
    pub const TE_ICONROW_MERGED: u32 = 1 << 7;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum DrawState {
    None = 0,
    Normal = 1,
    Active = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum SetState {
    None = 0,
    Normal = 1,
    Extend = 2,
}

pub mod item_select {
    pub const OL_ITEM_DESELECT: u32 = 0;
    pub const OL_ITEM_SELECT: u32 = 1 << 0;
    pub const OL_ITEM_SELECT_DATA: u32 = 1 << 1;
    pub const OL_ITEM_ACTIVATE: u32 = 1 << 2;
    pub const OL_ITEM_EXTEND: u32 = 1 << 3;
    pub const OL_ITEM_RECURSIVE: u32 = 1 << 4;
}

pub const OL_Y_OFFSET: i32 = 2;
pub fn ol_tog_user_buts_users(ui_unit_x: f32, scroll_width: f32) -> f32 {
    ui_unit_x * 1.2 + scroll_width
}
pub fn ol_rna_colx(ui_unit_x: f32) -> f32 {
    ui_unit_x * 15.0
}
pub fn ol_rna_col_sizex(ui_unit_x: f32) -> f32 {
    ui_unit_x * 7.5
}
pub fn ol_rna_col_spacex(ui_unit_x: f32) -> f32 {
    ui_unit_x * 2.5
}

/// Tree-store entry: kind, index, flags, ID referred to by uid + code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeStoreElem {
    pub elem_type: TreeStoreElemType,
    pub nr: i16,
    pub flag: i16,
    pub used: i16,
    pub id_uid: Option<u32>,
    pub idcode: u16,
}

impl TreeStoreElem {
    pub fn new(elem_type: TreeStoreElemType, id_uid: Option<u32>, idcode: u16) -> Self {
        Self { elem_type, nr: 0, flag: 0, used: 0, id_uid, idcode }
    }
}

/// Abstract element pendant stand-in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AbstractTreeElement {
    pub warning: Option<String>,
    pub kind_name: &'static str,
}

/// One outliner tree row; children owned, coords assigned at layout.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeElement {
    pub abstract_element: Option<AbstractTreeElement>,
    pub subtree: Vec<TreeElement>,
    pub xs: i32,
    pub ys: i32,
    pub store_elem: Option<TreeStoreElem>,
    pub flag: u32,
    pub index: i16,
    pub idcode: u16,
    pub xend: i16,
    pub name: String,
    pub directdata: Option<u64>,
}

impl TreeElement {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), ..Self::default() }
    }
    pub fn has_children(&self) -> bool {
        !self.subtree.is_empty() || (self.flag & te_flag::TE_PRETEND_HAS_CHILDREN) != 0
    }
    pub fn is_iconrow(&self) -> bool {
        (self.flag & te_flag::TE_ICONROW) != 0
    }
    pub fn warning(&self) -> Option<&str> {
        self.abstract_element
            .as_ref()
            .and_then(|a| a.warning.as_deref())
            .filter(|w| !w.is_empty())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TreeElementIcon {
    pub drag_id_uid: Option<u32>,
    pub drag_parent_uid: Option<u32>,
    pub icon: i32,
}

#[derive(Clone, Debug, Default)]
pub struct SpaceOutlinerRuntime {
    pub tree_display_supports_mode_column: bool,
    pub tree_hash_len: usize,
    pub tree: Vec<TreeElement>,
}

impl SpaceOutlinerRuntime {
    pub fn duplicated(&self) -> Self {
        Self {
            tree_display_supports_mode_column: self.tree_display_supports_mode_column,
            tree_hash_len: 0,
            tree: self.tree.clone(),
        }
    }
}

/// SpaceOutliner stand-in (DNA fields this editor reads/writes).
#[derive(Clone, Debug)]
pub struct SpaceOutliner {
    pub search_string: String,
    pub flag: i16,
    pub outlinevis: SpaceOutlinerMode,
    pub lib_override_view_mode: i16,
    pub storeflag: i16,
    pub search_flags: u8,
    pub sync_select_dirty: u8,
    pub filter: i32,
    pub filter_state: u8,
    pub show_restrict_flags: u8,
    pub filter_id_type: i16,
    pub sort_method: i16,
    pub runtime: SpaceOutlinerRuntime,
}

impl Default for SpaceOutliner {
    fn default() -> Self {
        Self {
            search_string: String::new(),
            flag: 0,
            outlinevis: SpaceOutlinerMode::Scenes,
            lib_override_view_mode: 0,
            storeflag: 0,
            search_flags: 0,
            sync_select_dirty: 0,
            filter: 0,
            filter_state: 0,
            show_restrict_flags: 0,
            filter_id_type: 0,
            sort_method: 2,
            runtime: SpaceOutlinerRuntime::default(),
        }
    }
}

pub fn support_filter_outliner(space: &SpaceOutliner) -> bool {
    matches!(
        space.outlinevis,
        SpaceOutlinerMode::ViewLayer | SpaceOutlinerMode::OverridesLibrary
    )
}

pub fn searching_outliner(space: &SpaceOutliner) -> bool {
    (space.search_flags & so_search::SO_SEARCH_RECURSIVE) != 0
}

/// Open when not closed, or when recursive search matched inside it.
pub fn tselem_open(store: &TreeStoreElem, space: &SpaceOutliner) -> bool {
    (store.flag & tse_flag::TSE_CLOSED) == 0
        || (searching_outliner(space) && (store.flag & tse_flag::TSE_CHILDSEARCH) != 0)
}

/// Cached context handles (uids) passed through draw/select code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TreeViewContext {
    pub workspace_uid: Option<u32>,
    pub scene_uid: Option<u32>,
    pub view_layer_uid: Option<u32>,
    pub layer_collection_uid: Option<u32>,
    pub obact_uid: Option<u32>,
    pub ob_edit_uid: Option<u32>,
    pub ob_pose_uid: Option<u32>,
}

#[derive(Clone, Debug, Default)]
pub struct IdsSelectedData {
    pub selected: Vec<u32>,
}

/// Pre-order traversal with optional flag filters; false on break.
pub fn outliner_tree_traverse<F>(
    tree: &mut [TreeElement],
    filter_te_flag: u32,
    filter_tselem_flag: i16,
    func: &mut F,
) -> bool
where
    F: FnMut(&mut TreeElement) -> TreeTraversalAction,
{
    for te in tree.iter_mut() {
        let te_ok = filter_te_flag == 0 || (te.flag & filter_te_flag) != 0;
        let tse_ok = filter_tselem_flag == 0
            || te.store_elem.as_ref().is_some_and(|s| (s.flag & filter_tselem_flag) != 0);
        let mut skip_children = false;
        if te_ok && tse_ok {
            match func(te) {
                TreeTraversalAction::Continue => {}
                TreeTraversalAction::Break => return false,
                TreeTraversalAction::SkipChildren => skip_children = true,
            }
        }
        if !skip_children
            && !outliner_tree_traverse(&mut te.subtree, filter_te_flag, filter_tselem_flag, func)
        {
            return false;
        }
    }
    true
}

/// Safe cast to a named abstract kind.
pub fn tree_element_cast<'a>(
    te: &'a TreeElement,
    kind_name: &str,
) -> Option<&'a AbstractTreeElement> {
    te.abstract_element.as_ref().filter(|a| a.kind_name == kind_name)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Declaration {
    pub name: &'static str,
    pub defined_in: &'static str,
}

const fn decl(name: &'static str, defined_in: &'static str) -> Declaration {
    Declaration { name, defined_in }
}

/// Functions declared by the header, grouped by defining module.
pub const DECLARATIONS: &[Declaration] = &[
    decl("outliner_free_tree", "outliner_tree.cc"),
    decl("outliner_cleanup_tree", "outliner_tree.cc"),
    decl("outliner_free_tree_element", "outliner_tree.cc"),
    decl("outliner_build_tree", "outliner_tree.cc"),
    decl("outliner_add_collection_recursive", "outliner_tree.cc"),
    decl("outliner_requires_rebuild_on_select_or_active_change", "outliner_tree.cc"),
    decl("outliner_collect_selected_collections", "outliner_tree.cc"),
    decl("outliner_collect_selected_objects", "outliner_tree.cc"),
    decl("outliner_treesort_tiebreak", "outliner_tree.cc"),
    decl("draw_outliner", "outliner_draw.cc"),
    decl("outliner_tree_dimensions", "outliner_draw.cc"),
    decl("tree_element_get_icon", "outliner_draw.cc"),
    decl("outliner_collection_isolate_flag", "outliner_draw.cc"),
    decl("tree_element_id_type_to_index", "outliner_draw.cc"),
    decl("tree_element_type_active_set", "outliner_select.cc"),
    decl("tree_element_type_active_state_get", "outliner_select.cc"),
    decl("tree_element_activate", "outliner_select.cc"),
    decl("tree_element_active_state_get", "outliner_select.cc"),
    decl("outliner_find_parent_bone", "outliner_select.cc"),
    decl("outliner_item_select", "outliner_select.cc"),
    decl("outliner_item_is_co_over_name_icons", "outliner_select.cc"),
    decl("outliner_item_is_co_over_icon", "outliner_select.cc"),
    decl("outliner_item_is_co_over_name", "outliner_select.cc"),
    decl("outliner_item_is_co_within_close_toggle", "outliner_select.cc"),
    decl("outliner_is_co_within_mode_column", "outliner_select.cc"),
    decl("outliner_item_mode_toggle", "outliner_select.cc"),
    decl("outliner_do_object_operation_ex", "outliner_edit.cc"),
    decl("outliner_do_object_operation", "outliner_edit.cc"),
    decl("outliner_flag_is_any_test", "outliner_edit.cc"),
    decl("outliner_flag_set", "outliner_edit.cc"),
    decl("outliner_flag_flip", "outliner_edit.cc"),
    decl("item_rename_fn", "outliner_edit.cc"),
    decl("lib_relocate_fn", "outliner_edit.cc"),
    decl("lib_reload_fn", "outliner_edit.cc"),
    decl("id_delete_tag_fn", "outliner_edit.cc"),
    decl("id_remap_fn", "outliner_edit.cc"),
    decl("outliner_set_coordinates", "outliner_edit.cc"),
    decl("outliner_item_openclose", "outliner_edit.cc"),
    decl("outliner_scroll_to_element", "outliner_edit.cc"),
    decl("outliner_scroll_to_active", "outliner_edit.cc"),
    decl("outliner_dropboxes", "outliner_dragdrop.cc"),
    decl("merged_element_search_menu_invoke", "outliner_tools.cc"),
    decl("outliner_shows_mode_column", "outliner_query.cc"),
    decl("outliner_has_element_warnings", "outliner_query.cc"),
    decl("outliner_operatortypes", "outliner_ops.cc"),
    decl("outliner_keymap", "outliner_ops.cc"),
    decl("outliner_is_collection_tree_element", "outliner_collections.cc"),
    decl("outliner_collection_from_tree_element", "outliner_collections.cc"),
    decl("outliner_collection_delete", "outliner_collections.cc"),
    decl("outliner_viewcontext_init", "outliner_utils.cc"),
    decl("outliner_find_item_at_y", "outliner_utils.cc"),
    decl("outliner_find_item_at_x_in_row", "outliner_utils.cc"),
    decl("outliner_find_tree_element", "outliner_utils.cc"),
    decl("outliner_find_parent_element", "outliner_utils.cc"),
    decl("outliner_find_id", "outliner_utils.cc"),
    decl("outliner_find_posechannel", "outliner_utils.cc"),
    decl("outliner_find_editbone", "outliner_utils.cc"),
    decl("outliner_search_back_te", "outliner_utils.cc"),
    decl("outliner_search_back", "outliner_utils.cc"),
    decl("outliner_tree_traverse", "outliner_utils.cc"),
    decl("outliner_right_columns_width", "outliner_utils.cc"),
    decl("outliner_find_element_with_flag", "outliner_utils.cc"),
    decl("outliner_is_element_visible", "outliner_utils.cc"),
    decl("outliner_is_element_in_view", "outliner_utils.cc"),
    decl("outliner_scroll_view", "outliner_utils.cc"),
    decl("outliner_tag_redraw_avoid_rebuild_on_open_change", "outliner_utils.cc"),
    decl("outliner_sync_selection", "outliner_sync.cc"),
    decl("outliner_main_region_context", "outliner_context.cc"),
];

/// Operator types declared by the header.
pub const OPERATOR_DECLARATIONS: &[Declaration] = &[
    decl("OUTLINER_OT_item_drag_drop", "outliner_dragdrop.cc"),
    decl("OUTLINER_OT_parent_drop", "outliner_dragdrop.cc"),
    decl("OUTLINER_OT_parent_clear", "outliner_dragdrop.cc"),
    decl("OUTLINER_OT_scene_drop", "outliner_dragdrop.cc"),
    decl("OUTLINER_OT_material_drop", "outliner_dragdrop.cc"),
    decl("OUTLINER_OT_datastack_drop", "outliner_dragdrop.cc"),
    decl("OUTLINER_OT_collection_drop", "outliner_dragdrop.cc"),
    decl("OUTLINER_OT_highlight_update", "outliner_edit.cc"),
    decl("OUTLINER_OT_item_activate", "outliner_select.cc"),
    decl("OUTLINER_OT_item_openclose", "outliner_edit.cc"),
    decl("OUTLINER_OT_item_rename", "outliner_edit.cc"),
    decl("OUTLINER_OT_lib_relocate", "outliner_edit.cc"),
    decl("OUTLINER_OT_lib_reload", "outliner_edit.cc"),
    decl("OUTLINER_OT_id_delete", "outliner_edit.cc"),
    decl("OUTLINER_OT_id_linked_relocate", "outliner_edit.cc"),
    decl("OUTLINER_OT_show_one_level", "outliner_edit.cc"),
    decl("OUTLINER_OT_show_active", "outliner_edit.cc"),
    decl("OUTLINER_OT_show_hierarchy", "outliner_edit.cc"),
    decl("OUTLINER_OT_select_box", "outliner_select.cc"),
    decl("OUTLINER_OT_select_walk", "outliner_select.cc"),
    decl("OUTLINER_OT_select_all", "outliner_edit.cc"),
    decl("OUTLINER_OT_expanded_toggle", "outliner_edit.cc"),
    decl("OUTLINER_OT_start_filter", "outliner_edit.cc"),
    decl("OUTLINER_OT_clear_filter", "outliner_edit.cc"),
    decl("OUTLINER_OT_scroll_page", "outliner_edit.cc"),
    decl("OUTLINER_OT_keyingset_add_selected", "outliner_edit.cc"),
    decl("OUTLINER_OT_keyingset_remove_selected", "outliner_edit.cc"),
    decl("OUTLINER_OT_drivers_add_selected", "outliner_edit.cc"),
    decl("OUTLINER_OT_drivers_delete_selected", "outliner_edit.cc"),
    decl("OUTLINER_OT_orphans_purge", "outliner_edit.cc"),
    decl("OUTLINER_OT_orphans_manage", "outliner_edit.cc"),
    decl("OUTLINER_OT_operation", "outliner_tools.cc"),
    decl("OUTLINER_OT_scene_operation", "outliner_tools.cc"),
    decl("OUTLINER_OT_object_operation", "outliner_tools.cc"),
    decl("OUTLINER_OT_lib_operation", "outliner_tools.cc"),
    decl("OUTLINER_OT_liboverride_operation", "outliner_tools.cc"),
    decl("OUTLINER_OT_liboverride_troubleshoot_operation", "outliner_tools.cc"),
    decl("OUTLINER_OT_liboverride_property_remove", "outliner_tools.cc"),
    decl("OUTLINER_OT_id_operation", "outliner_tools.cc"),
    decl("OUTLINER_OT_pack_data", "outliner_tools.cc"),
    decl("OUTLINER_OT_id_remap", "outliner_edit.cc"),
    decl("OUTLINER_OT_id_copy", "outliner_edit.cc"),
    decl("OUTLINER_OT_id_paste", "outliner_edit.cc"),
    decl("OUTLINER_OT_data_operation", "outliner_tools.cc"),
    decl("OUTLINER_OT_animdata_operation", "outliner_tools.cc"),
    decl("OUTLINER_OT_action_set", "outliner_tools.cc"),
    decl("OUTLINER_OT_constraint_operation", "outliner_tools.cc"),
    decl("OUTLINER_OT_modifier_operation", "outliner_tools.cc"),
    decl("OUTLINER_OT_delete", "outliner_tools.cc"),
    decl("OUTLINER_OT_collection_new", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_duplicate_linked", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_duplicate", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_hierarchy_delete", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_objects_select", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_objects_deselect", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_link", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_instance", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_exclude_set", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_exclude_clear", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_holdout_set", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_holdout_clear", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_indirect_only_set", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_indirect_only_clear", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_isolate", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_show", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_hide", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_show_inside", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_hide_inside", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_enable", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_disable", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_enable_render", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_disable_render", "outliner_collections.cc"),
    decl("OUTLINER_OT_hide", "outliner_collections.cc"),
    decl("OUTLINER_OT_unhide_all", "outliner_collections.cc"),
    decl("OUTLINER_OT_collection_color_tag_set", "outliner_collections.cc"),
];

pub fn find_declaration(name: &str) -> Option<&'static Declaration> {
    DECLARATIONS.iter().chain(OPERATOR_DECLARATIONS.iter()).find(|d| d.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dna_values_match() {
        assert_eq!(SpaceOutlinerMode::ViewLayer as i16, 15);
        assert_eq!(SpaceOutlinerMode::OverridesLibrary as i16, 16);
        assert_eq!(TreeStoreElemType::LayerCollection as i16, 38);
        assert_eq!(tse_flag::TSE_ACTIVE, 1 << 9);
        assert!(treestore_id_type(id_type::ID_GR));
        assert!(!treestore_id_type(make_id2(b'Z', b'Z')));
    }

    #[test]
    fn open_state_honours_search() {
        let mut store = TreeStoreElem::new(TreeStoreElemType::SomeId, Some(1), id_type::ID_OB);
        store.flag = tse_flag::TSE_CLOSED;
        let mut space = SpaceOutliner::default();
        assert!(!tselem_open(&store, &space));
        store.flag |= tse_flag::TSE_CHILDSEARCH;
        assert!(!tselem_open(&store, &space));
        space.search_flags = so_search::SO_SEARCH_RECURSIVE;
        assert!(tselem_open(&store, &space));
        store.flag = 0;
        assert!(tselem_open(&store, &SpaceOutliner::default()));
    }

    #[test]
    fn filter_modes() {
        let mut space = SpaceOutliner::default();
        assert!(!support_filter_outliner(&space));
        space.outlinevis = SpaceOutlinerMode::ViewLayer;
        assert!(support_filter_outliner(&space));
        space.outlinevis = SpaceOutlinerMode::OverridesLibrary;
        assert!(support_filter_outliner(&space));
    }

    #[test]
    fn traversal_filters_and_breaks() {
        let mut a = TreeElement::new("a");
        a.flag = te_flag::TE_ACTIVE;
        a.subtree.push(TreeElement::new("a1"));
        let mut tree = vec![a, TreeElement::new("b")];
        let mut seen = Vec::new();
        let done = outliner_tree_traverse(&mut tree, 0, 0, &mut |te| {
            seen.push(te.name.clone());
            TreeTraversalAction::Continue
        });
        assert!(done);
        assert_eq!(seen, ["a", "a1", "b"]);
        let mut count = 0;
        let done = outliner_tree_traverse(&mut tree, te_flag::TE_ACTIVE, 0, &mut |_| {
            count += 1;
            TreeTraversalAction::Break
        });
        assert!(!done);
        assert_eq!(count, 1);
    }

    #[test]
    fn declarations_cover_operators() {
        assert_eq!(OPERATOR_DECLARATIONS.len(), 74);
        assert_eq!(
            find_declaration("OUTLINER_OT_select_walk").map(|d| d.defined_in),
            Some("outliner_select.cc")
        );
        assert!(find_declaration("nope").is_none());
    }

    #[test]
    fn real_id_classification() {
        assert!(TreeStoreElemType::SomeId.is_real_id());
        assert!(!TreeStoreElemType::Strip.is_real_id());
        assert!(!TreeStoreElemType::RnaProperty.is_real_id());
    }
}
