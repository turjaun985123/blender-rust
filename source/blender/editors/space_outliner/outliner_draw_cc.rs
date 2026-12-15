//! Rust equivalent of outliner drawing.
//!
//! Upstream this unit lays out and paints the tree: row coordinates,
//! hierarchy lines, selection/highlight backgrounds, icons (including
//! merged icon-rows for closed parents), name buttons, restrict
//! columns with recursive/isolate toggling, mode and warning columns,
//! user-count buttons, RNA buttons in Data API mode, library-override
//! columns, and the top-level draw entry that rebuilds/syncs first.
//! Here painting becomes a draw plan: the same layout math and state
//! decisions produce typed draw items a UI backend could execute.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/outliner_draw.cc";
pub const ORIGINAL_LINES: u32 = 4021;
pub const STATUS: &str = "written-partial: GPU/UI button painting emitted as draw-plan items; RNA property buttons and override buttons modelled by layout/state, not live RNA; icon ids as names";

pub mod tse {
    pub const CLOSED: i16 = 1 << 0;
    pub const SELECTED: i16 = 1 << 1;
    pub const CHILDSEARCH: i16 = 1 << 3;
    pub const SEARCHMATCH: i16 = 1 << 4;
    pub const HIGHLIGHTED: i16 = 1 << 5;
    pub const DRAG_INTO: i16 = 1 << 6;
    pub const DRAG_BEFORE: i16 = 1 << 7;
    pub const DRAG_AFTER: i16 = 1 << 8;
    pub const ACTIVE: i16 = 1 << 9;
    pub const HIGHLIGHTED_ICON: i16 = 1 << 11;
}

pub mod tse_type {
    pub const SOME_ID: i16 = 0;
    pub const CONSTRAINT_BASE: i16 = 7;
    pub const CONSTRAINT: i16 = 8;
    pub const MODIFIER_BASE: i16 = 9;
    pub const MODIFIER: i16 = 10;
    pub const LAYER_COLLECTION: i16 = 38;
    pub const SCENE_COLLECTION_BASE: i16 = 39;
    pub const VIEW_COLLECTION_BASE: i16 = 40;
    pub const GPENCIL_EFFECT_BASE: i16 = 42;
    pub const GPENCIL_EFFECT: i16 = 43;
    pub const LIBRARY_OVERRIDE_BASE: i16 = 44;
    pub const GREASE_PENCIL_NODE: i16 = 48;
}

pub const TE_ACTIVE: u32 = 1 << 0;
pub const TE_ICONROW: u32 = 1 << 1;
pub const TE_PRETEND_HAS_CHILDREN: u32 = 1 << 2;
pub const TE_DRAGGING: u32 = 1 << 4;
pub const TE_ICONROW_MERGED: u32 = 1 << 7;

pub const SO_SCENES: i16 = 0;
pub const SO_LIBRARIES: i16 = 7;
pub const SO_DATA_API: i16 = 11;
pub const SO_ID_ORPHANS: i16 = 14;
pub const SO_VIEW_LAYER: i16 = 15;
pub const SO_OVERRIDES_LIBRARY: i16 = 16;
pub const SO_SYNC_SELECT: i16 = 1 << 5;
pub const SO_SCROLL_TO_ACTIVE: i16 = 1 << 7;
pub const SO_USERS_COLUMN: i16 = 1 << 9;
pub const SO_SEARCH_RECURSIVE: u8 = 1 << 2;
pub const SO_LIB_OVERRIDE_VIEW_PROPERTIES: i16 = 0;
pub const SO_LIB_OVERRIDE_VIEW_HIERARCHIES: i16 = 1;

pub const OL_Y_OFFSET: i32 = 2;

/// UI metrics supplied by the host (unit sizes, scale, scroll bars).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UiMetrics {
    pub unit_x: f32,
    pub unit_y: f32,
    pub scale: f32,
    pub scroll_width: f32,
    pub scroll_height: f32,
}

impl Default for UiMetrics {
    fn default() -> Self {
        Self { unit_x: 20.0, unit_y: 20.0, scale: 1.0, scroll_width: 16.0, scroll_height: 16.0 }
    }
}

impl UiMetrics {
    pub fn rna_colx(&self) -> f32 {
        self.unit_x * 15.0
    }
    pub fn rna_col_sizex(&self) -> f32 {
        self.unit_x * 7.5
    }
    pub fn rna_col_spacex(&self) -> f32 {
        self.unit_x * 2.5
    }
    pub fn user_buts_width(&self) -> f32 {
        self.unit_x * 1.2 + self.scroll_width
    }
}

/// One tree row with layout coordinates.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeElement {
    pub name: String,
    pub store_type: i16,
    pub flag: i16,
    pub te_flag: u32,
    pub idcode: u16,
    pub id_uid: Option<u32>,
    pub parent_id_uid: Option<u32>,
    pub object_type: Option<ObjectType>,
    pub xs: i32,
    pub ys: i32,
    pub xend: i16,
    pub warning: Option<String>,
    pub abstract_icon: Option<&'static str>,
    pub users: i32,
    pub subtree: Vec<TreeElement>,
}

impl TreeElement {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), ..Self::default() }
    }
    pub fn is_closed(&self) -> bool {
        (self.flag & tse::CLOSED) != 0
    }
    pub fn is_selected(&self) -> bool {
        (self.flag & tse::SELECTED) != 0
    }
    pub fn has_children(&self) -> bool {
        !self.subtree.is_empty() || (self.te_flag & TE_PRETEND_HAS_CHILDREN) != 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType {
    Empty = 0,
    Mesh = 1,
    Curve = 2,
    Surface = 3,
    Font = 4,
    Metaball = 5,
    Light = 10,
    Camera = 11,
    Speaker = 12,
    LightProbe = 13,
    Lattice = 14,
    Armature = 25,
    GreasePencil = 26,
    PointCloud = 27,
    Volume = 28,
}

/// Space stand-in.
#[derive(Clone, Debug, Default)]
pub struct SpaceOutliner {
    pub outlinevis: i16,
    pub lib_override_view_mode: i16,
    pub flag: i16,
    pub search_flags: u8,
    pub tree: Vec<TreeElement>,
    pub supports_mode_column: bool,
}

impl SpaceOutliner {
    pub fn searching(&self) -> bool {
        (self.search_flags & SO_SEARCH_RECURSIVE) != 0
    }
    /// Open for drawing: not closed, or search matched inside.
    pub fn tselem_open(&self, te: &TreeElement) -> bool {
        !te.is_closed() || (self.searching() && (te.flag & tse::CHILDSEARCH) != 0)
    }
    pub fn shows_mode_column(&self) -> bool {
        self.supports_mode_column && (self.flag & (1 << 6)) != 0
    }
}

/// Tree dimensions: width is the max row end over *all* rows (closed
/// subtrees still count for width), height counts open rows only.
pub fn outliner_tree_dimensions(space: &SpaceOutliner, unit_y: i32) -> (i32, i32) {
    fn walk(space: &SpaceOutliner, tree: &[TreeElement], unit_y: i32, w: &mut i32, h: Option<&mut i32>) {
        let mut h = h;
        for te in tree {
            *w = (*w).max(te.xend as i32);
            if let Some(height) = h.as_deref_mut() {
                *height += unit_y;
            }
            if space.tselem_open(te) {
                walk(space, &te.subtree, unit_y, w, h.as_deref_mut());
            } else {
                walk(space, &te.subtree, unit_y, w, None);
            }
        }
    }
    let (mut width, mut height) = (0, 0);
    walk(space, &space.tree, unit_y, &mut width, Some(&mut height));
    (width, height)
}

/// Whether object-data of this ID type is being edited via the active
/// object (drives edit-mode icon/row emphasis).
pub fn is_object_data_in_editmode(
    idcode: Option<u16>,
    active_object_in_editmode: bool,
    data_supports_editmode: bool,
) -> bool {
    idcode.is_some() && active_object_in_editmode && data_supports_editmode
}

/// Bone stand-in for restrict-button recursion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoneState {
    pub uid: u32,
    pub parent_uid: Option<u32>,
    pub hidden: bool,
    pub unselectable: bool,
    pub selected: bool,
    pub tip_selected: bool,
    pub root_selected: bool,
    pub pose_hidden: bool,
}

fn descendants<'a>(bones: &'a [BoneState], parent: u32) -> Vec<u32> {
    bones
        .iter()
        .filter(|b| {
            let mut cur = b.parent_uid;
            while let Some(p) = cur {
                if p == parent {
                    return true;
                }
                cur = bones.iter().find(|x| x.uid == p).and_then(|x| x.parent_uid);
            }
            false
        })
        .map(|b| b.uid)
        .collect()
}

/// Shift-click restrict recursion for bones: apply the parent's new
/// hidden/unselectable state to descendants, clearing their selection
/// when the flag is set.
pub fn restrict_bone_recursive(
    bones: &mut [BoneState],
    parent_uid: u32,
    set_hidden: Option<bool>,
    set_unselectable: Option<bool>,
) {
    for uid in descendants(bones, parent_uid) {
        if let Some(bone) = bones.iter_mut().find(|b| b.uid == uid) {
            if let Some(hidden) = set_hidden {
                bone.hidden = hidden;
                bone.pose_hidden = hidden;
                if hidden {
                    bone.selected = false;
                    bone.tip_selected = false;
                    bone.root_selected = false;
                }
            }
            if let Some(unselectable) = set_unselectable {
                bone.unselectable = unselectable;
                if unselectable {
                    bone.selected = false;
                    bone.tip_selected = false;
                    bone.root_selected = false;
                }
            }
        }
    }
}

/// Object/collection restrict state. One struct for both, with the
/// fields each kind uses; `children` models collection nesting and
/// object parentage uniformly for recursive toggling.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RestrictNode {
    pub uid: u32,
    pub is_collection: bool,
    pub is_master_collection: bool,
    pub linked: bool,
    pub editable: bool,
    pub hide_viewport: bool,
    pub hide_select: bool,
    pub hide_render: bool,
    pub exclude: bool,
    pub holdout: bool,
    pub indirect_only: bool,
    pub children: Vec<RestrictNode>,
}

impl RestrictNode {
    pub fn new(uid: u32, is_collection: bool) -> Self {
        Self { uid, is_collection, editable: true, ..Self::default() }
    }
    fn get(&self, prop: RestrictProp) -> bool {
        match prop {
            RestrictProp::HideViewport => self.hide_viewport,
            RestrictProp::HideSelect => self.hide_select,
            RestrictProp::HideRender => self.hide_render,
            RestrictProp::Exclude => self.exclude,
            RestrictProp::Holdout => self.holdout,
            RestrictProp::IndirectOnly => self.indirect_only,
        }
    }
    fn set(&mut self, prop: RestrictProp, value: bool) {
        match prop {
            RestrictProp::HideViewport => self.hide_viewport = value,
            RestrictProp::HideSelect => self.hide_select = value,
            RestrictProp::HideRender => self.hide_render = value,
            RestrictProp::Exclude => self.exclude = value,
            RestrictProp::Holdout => self.holdout = value,
            RestrictProp::IndirectOnly => self.indirect_only = value,
        }
    }
    fn contains(&self, uid: u32) -> bool {
        self.uid == uid || self.children.iter().any(|c| c.contains(uid))
    }
}

/// Restrict properties toggled from the columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestrictProp {
    HideViewport,
    HideSelect,
    HideRender,
    Exclude,
    Holdout,
    IndirectOnly,
}

impl RestrictProp {
    pub fn name(self) -> &'static str {
        match self {
            Self::HideViewport => "hide_viewport",
            Self::HideSelect => "hide_select",
            Self::HideRender => "hide_render",
            Self::Exclude => "exclude",
            Self::Holdout => "holdout",
            Self::IndirectOnly => "indirect_only",
        }
    }
    /// Hide-like properties isolate by clearing others; the rest isolate
    /// by setting others (upstream `is_hide` test on the property name).
    pub fn is_hide_like(self) -> bool {
        matches!(self, Self::HideViewport | Self::HideSelect | Self::HideRender | Self::Exclude)
    }
    pub fn default_value(self) -> bool {
        false
    }
}

/// Shift-click: set `prop` to `value` on a node and, recursively, its
/// nested collections/objects. Excluded layer collections do not push
/// the flag into their objects. Non-editable nodes stop recursion.
pub fn collection_set_flag_recursive(node: &mut RestrictNode, prop: RestrictProp, value: bool) {
    if !node.editable {
        return;
    }
    node.set(prop, value);
    if node.exclude && prop != RestrictProp::Exclude {
        // Objects under an excluded collection keep their own flags;
        // nested collections still update.
        for child in &mut node.children {
            if child.is_collection {
                collection_set_flag_recursive(child, prop, value);
            }
        }
        return;
    }
    for child in &mut node.children {
        collection_set_flag_recursive(child, prop, value);
    }
}

/// Object shift-click: apply the object's new flag value to descendants.
pub fn object_set_flag_recursive(node: &mut RestrictNode, prop: RestrictProp) {
    let value = node.get(prop);
    fn apply(node: &mut RestrictNode, prop: RestrictProp, value: bool) {
        for child in &mut node.children {
            if child.editable {
                child.set(prop, value);
            }
            apply(child, prop, value);
        }
    }
    apply(node, prop, value);
}

/// Is `target` isolated for `prop`: every sibling branch outside the
/// target has the opposite value, branches inside share its value.
/// Linked/non-editable branches are ignored, master collection counts
/// as containing everything.
pub fn collection_is_isolated(root: &RestrictNode, target_uid: u32, prop: RestrictProp) -> bool {
    fn find<'a>(node: &'a RestrictNode, uid: u32) -> Option<&'a RestrictNode> {
        if node.uid == uid {
            return Some(node);
        }
        node.children.iter().find_map(|c| find(c, uid))
    }
    let Some(target) = find(root, target_uid) else { return false };
    let target_value = target.get(prop);
    fn check(
        node: &RestrictNode,
        target_uid: u32,
        prop: RestrictProp,
        target_value: bool,
    ) -> bool {
        if !node.editable {
            return true;
        }
        if node.is_master_collection || node.contains(target_uid) && node.uid != target_uid {
            // Ancestor of target: only its other branches are checked.
            return node
                .children
                .iter()
                .all(|c| check(c, target_uid, prop, target_value));
        }
        if node.uid == target_uid || node.contains(target_uid) {
            return node.get(prop) == target_value
                && node.children.iter().all(|c| check(c, target_uid, prop, target_value));
        }
        // Outside branch: must differ, unless excluded (skipped upstream).
        if node.exclude {
            return true;
        }
        node.get(prop) != target_value
            && node.children.iter().all(|c| check(c, target_uid, prop, target_value))
    }
    check(root, target_uid, prop, target_value)
}

/// Alt-click isolate: if already isolated, restore defaults everywhere;
/// otherwise set the target branch to the "shown" side and every other
/// branch to the opposite, respecting hide-like polarity.
pub fn collection_isolate_flag(root: &mut RestrictNode, target_uid: u32, prop: RestrictProp) {
    if collection_is_isolated(root, target_uid, prop) {
        fn reset(node: &mut RestrictNode, prop: RestrictProp) {
            if node.editable {
                node.set(prop, prop.default_value());
            }
            for child in &mut node.children {
                reset(child, prop);
            }
        }
        reset(root, prop);
        return;
    }
    let shown_value = !prop.is_hide_like();
    fn apply(node: &mut RestrictNode, target_uid: u32, prop: RestrictProp, shown: bool) {
        if node.uid == target_uid {
            collection_set_flag_recursive(node, prop, shown);
            return;
        }
        if node.contains(target_uid) {
            if node.editable && !node.is_master_collection {
                node.set(prop, shown);
            }
            for child in &mut node.children {
                apply(child, target_uid, prop, shown);
            }
            return;
        }
        if node.editable {
            collection_set_flag_recursive(node, prop, !shown);
        }
    }
    apply(root, target_uid, prop, shown_value);
}

/// Which restrict buttons are enabled (not greyed) for a row, after
/// parent-collection overrides. Mirrors the enable-propagation rules:
/// excluded/hidden parents disable child columns, holdout disables
/// indirect-only, and so on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RestrictActive {
    pub exclude: bool,
    pub hide_viewport: bool,
    pub hide_select: bool,
    pub hide_render: bool,
    pub holdout: bool,
    pub indirect_only: bool,
    pub modifier_show_viewport: bool,
    pub modifier_show_render: bool,
    pub constraint_enable: bool,
}

impl Default for RestrictActive {
    fn default() -> Self {
        Self {
            exclude: true,
            hide_viewport: true,
            hide_select: true,
            hide_render: true,
            holdout: true,
            indirect_only: true,
            modifier_show_viewport: true,
            modifier_show_render: true,
            constraint_enable: true,
        }
    }
}

pub fn restrict_active_for(parent: &RestrictNode, node: &RestrictNode) -> RestrictActive {
    let mut active = RestrictActive::default();
    if parent.exclude {
        active.hide_viewport = false;
        active.hide_select = false;
        active.hide_render = false;
        active.holdout = false;
        active.indirect_only = false;
    }
    if parent.hide_viewport {
        active.hide_select = false;
        active.hide_viewport = false;
        active.modifier_show_viewport = false;
        active.constraint_enable = false;
    }
    if parent.hide_render {
        active.holdout = false;
        active.indirect_only = false;
        active.hide_render = false;
        active.modifier_show_render = false;
        active.constraint_enable = false;
    }
    if parent.hide_select {
        active.hide_select = false;
    }
    if node.holdout {
        active.indirect_only = false;
    }
    active
}

/// Rename callback result: renaming an ID row reports old/new names;
/// non-ID rows keep their label.
pub fn namebutton_rename(te: &mut TreeElement, old_name: &str, new_name: &str) -> bool {
    if te.store_type != tse_type::SOME_ID || new_name.is_empty() || new_name == old_name {
        return false;
    }
    te.name = new_name.to_string();
    true
}

const fn id2(a: u8, b: u8) -> u16 {
    ((b as u16) << 8) | a as u16
}

/// Sub-type facts that change an ID's icon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IdIconContext {
    pub object_type: Option<ObjectType>,
    /// Curve object type: font/surface/other.
    pub curve_kind: Option<CurveKind>,
    pub light_kind: Option<LightKind>,
    pub lightprobe_kind: Option<LightProbeKind>,
    pub library_missing: bool,
    pub library_is_archive: bool,
    pub library_indirect: bool,
    pub text_is_memory: bool,
    pub node_tree_icon: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveKind {
    Font,
    Surface,
    Curve,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightKind {
    Point,
    Sun,
    Spot,
    Area,
    Other,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightProbeKind {
    Sphere,
    Plane,
    Volume,
}

pub fn icon_from_object_type(ty: ObjectType) -> &'static str {
    match ty {
        ObjectType::Empty => "OUTLINER_OB_EMPTY",
        ObjectType::Mesh => "OUTLINER_OB_MESH",
        ObjectType::Curve => "OUTLINER_OB_CURVE",
        ObjectType::Surface => "OUTLINER_OB_SURFACE",
        ObjectType::Font => "OUTLINER_OB_FONT",
        ObjectType::Metaball => "OUTLINER_OB_META",
        ObjectType::Light => "OUTLINER_OB_LIGHT",
        ObjectType::Camera => "OUTLINER_OB_CAMERA",
        ObjectType::Speaker => "OUTLINER_OB_SPEAKER",
        ObjectType::LightProbe => "OUTLINER_OB_LIGHTPROBE",
        ObjectType::Lattice => "OUTLINER_OB_LATTICE",
        ObjectType::Armature => "OUTLINER_OB_ARMATURE",
        ObjectType::GreasePencil => "OUTLINER_OB_GREASEPENCIL",
        ObjectType::PointCloud => "OUTLINER_OB_POINTCLOUD",
        ObjectType::Volume => "OUTLINER_OB_VOLUME",
    }
}

/// Icon for an ID by type code (upstream `tree_element_get_icon_from_id`).
pub fn tree_element_get_icon_from_id(idcode: u16, ctx: &IdIconContext) -> &'static str {
    match idcode {
        c if c == id2(b'O', b'B') => {
            ctx.object_type.map_or("OUTLINER_OB_EMPTY", icon_from_object_type)
        }
        c if c == id2(b'S', b'C') => "SCENE_DATA",
        c if c == id2(b'O', b'V') => "DYNAMIC_OVERRIDE_DATA",
        c if c == id2(b'M', b'E') => "OUTLINER_DATA_MESH",
        c if c == id2(b'C', b'U') => match ctx.curve_kind {
            Some(CurveKind::Font) => "OUTLINER_DATA_FONT",
            Some(CurveKind::Surface) => "OUTLINER_DATA_SURFACE",
            _ => "OUTLINER_DATA_CURVE",
        },
        c if c == id2(b'M', b'B') => "OUTLINER_DATA_META",
        c if c == id2(b'L', b'T') => "OUTLINER_DATA_LATTICE",
        c if c == id2(b'L', b'A') => match ctx.light_kind {
            Some(LightKind::Point) => "LIGHT_POINT",
            Some(LightKind::Sun) => "LIGHT_SUN",
            Some(LightKind::Spot) => "LIGHT_SPOT",
            Some(LightKind::Area) => "LIGHT_AREA",
            _ => "OUTLINER_DATA_LIGHT",
        },
        c if c == id2(b'M', b'A') => "MATERIAL_DATA",
        c if c == id2(b'T', b'E') => "TEXTURE_DATA",
        c if c == id2(b'I', b'M') => "IMAGE_DATA",
        c if c == id2(b'S', b'K') || c == id2(b'S', b'O') => "OUTLINER_DATA_SPEAKER",
        c if c == id2(b'A', b'R') => "OUTLINER_DATA_ARMATURE",
        c if c == id2(b'C', b'A') => "OUTLINER_DATA_CAMERA",
        c if c == id2(b'K', b'E') => "SHAPEKEY_DATA",
        c if c == id2(b'W', b'O') => "WORLD_DATA",
        c if c == id2(b'A', b'C') => "ACTION",
        c if c == id2(b'T', b'X') => {
            if ctx.text_is_memory {
                "FILE_TEXT"
            } else {
                "FILE_TEXT"
            }
        }
        c if c == id2(b'G', b'R') => "OUTLINER_COLLECTION",
        c if c == id2(b'C', b'V') => "OUTLINER_DATA_CURVES",
        c if c == id2(b'P', b'T') => "OUTLINER_DATA_POINTCLOUD",
        c if c == id2(b'V', b'O') => "OUTLINER_DATA_VOLUME",
        c if c == id2(b'L', b'I') => {
            if ctx.library_missing {
                "LIBRARY_DATA_BROKEN"
            } else if ctx.library_is_archive {
                "PACKAGE"
            } else if ctx.library_indirect {
                "LIBRARY_DATA_INDIRECT"
            } else {
                "LIBRARY_DATA_DIRECT"
            }
        }
        c if c == id2(b'L', b'S') => "LINE_DATA",
        c if c == id2(b'G', b'P') || c == id2(b'G', b'D') => "OUTLINER_DATA_GREASEPENCIL",
        c if c == id2(b'L', b'P') => match ctx.lightprobe_kind {
            Some(LightProbeKind::Plane) => "LIGHTPROBE_PLANE",
            Some(LightProbeKind::Volume) => "LIGHTPROBE_VOLUME",
            _ => "LIGHTPROBE_SPHERE",
        },
        c if c == id2(b'B', b'R') => "BRUSH_DATA",
        c if c == id2(b'S', b'R') || c == id2(b'W', b'S') => "WORKSPACE",
        c if c == id2(b'M', b'S') => "MOD_MASK",
        c if c == id2(b'N', b'T') => ctx.node_tree_icon.unwrap_or("NODETREE"),
        c if c == id2(b'M', b'C') => "SEQUENCE",
        c if c == id2(b'P', b'C') => "CURVE_BEZCURVE",
        c if c == id2(b'P', b'A') => "PARTICLES",
        c if c == id2(b'P', b'L') => "COLOR",
        c if c == id2(b'V', b'F') => "FILE_FONT",
        _ => "NONE",
    }
}

/// Public wrapper (`ED_outliner_icon_from_id`).
pub fn ed_outliner_icon_from_id(idcode: u16, ctx: &IdIconContext) -> &'static str {
    tree_element_get_icon_from_id(idcode, ctx)
}

/// Icon + drag payload for a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TreeElementIcon {
    pub drag_id_uid: Option<u32>,
    pub drag_parent_uid: Option<u32>,
    pub icon: &'static str,
}

pub fn tree_element_get_icon(te: &TreeElement, ctx: &IdIconContext) -> TreeElementIcon {
    let mut data = TreeElementIcon { drag_id_uid: None, drag_parent_uid: None, icon: "DOT" };
    if te.store_type != tse_type::SOME_ID {
        match te.store_type {
            tse_type::CONSTRAINT
            | tse_type::CONSTRAINT_BASE
            | tse_type::MODIFIER_BASE
            | tse_type::MODIFIER
            | tse_type::GPENCIL_EFFECT_BASE
            | tse_type::GPENCIL_EFFECT => {
                data.drag_id_uid = te.id_uid;
            }
            tse_type::LIBRARY_OVERRIDE_BASE => {
                data.icon = tree_element_get_icon_from_id(te.idcode, ctx);
            }
            tse_type::LAYER_COLLECTION
            | tse_type::SCENE_COLLECTION_BASE
            | tse_type::VIEW_COLLECTION_BASE => {
                if te.id_uid.is_some() {
                    data.drag_id_uid = te.id_uid;
                    data.drag_parent_uid = te.parent_id_uid;
                }
                data.icon = "OUTLINER_COLLECTION";
            }
            _ => {}
        }
    } else if te.id_uid.is_some() {
        data.drag_id_uid = te.id_uid;
        data.drag_parent_uid = te.parent_id_uid;
        let mut ctx = *ctx;
        if ctx.object_type.is_none() {
            ctx.object_type = te.object_type;
        }
        data.icon = tree_element_get_icon_from_id(te.idcode, &ctx);
    }
    if let Some(icon) = te.abstract_icon {
        data.icon = icon;
    }
    data
}

/// Warning shown for a row: its own, else (when collapsed) the first
/// warning in its subtree, depth-first.
pub fn warning_for_element<'a>(space: &SpaceOutliner, te: &'a TreeElement) -> Option<&'a str> {
    if let Some(w) = te.warning.as_deref().filter(|w| !w.is_empty()) {
        return Some(w);
    }
    if !space.tselem_open(te) {
        fn first<'a>(tree: &'a [TreeElement]) -> Option<&'a str> {
            for child in tree {
                if let Some(w) = child.warning.as_deref().filter(|w| !w.is_empty()) {
                    return Some(w);
                }
                if let Some(w) = first(&child.subtree) {
                    return Some(w);
                }
            }
            None
        }
        return first(&te.subtree);
    }
    None
}

/// Mode-column icon for an object row, by its current mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModeColumnIcon {
    None,
    Edit,
    Pose,
    Sculpt,
    Paint,
    ParticleEdit,
}

pub fn mode_column_icon(
    is_object: bool,
    is_active_object: bool,
    mode: &str,
) -> ModeColumnIcon {
    if !is_object {
        return ModeColumnIcon::None;
    }
    match mode {
        "EDIT" => ModeColumnIcon::Edit,
        "POSE" => ModeColumnIcon::Pose,
        "SCULPT" => ModeColumnIcon::Sculpt,
        "PAINT" => ModeColumnIcon::Paint,
        "PARTICLE_EDIT" => ModeColumnIcon::ParticleEdit,
        _ => {
            let _ = is_active_object;
            ModeColumnIcon::None
        }
    }
}

/// Index space for merged icon-rows: ID type indices, with object
/// types expanded into their own slots after the object index.
pub const INDEX_ID_OB: i32 = 10;
pub const INDEX_ID_GR: i32 = 20;
pub const INDEX_ID_GP: i32 = 30;
pub const OB_TYPE_MAX: i32 = 32;

pub fn tree_element_id_type_to_index(
    store_type: i16,
    id_index: i32,
    object_type: Option<ObjectType>,
) -> i32 {
    let index = if store_type == tse_type::SOME_ID {
        id_index
    } else if store_type == tse_type::GREASE_PENCIL_NODE {
        INDEX_ID_GP
    } else {
        INDEX_ID_GR
    };
    if index < INDEX_ID_OB {
        index
    } else if index == INDEX_ID_OB {
        INDEX_ID_OB + object_type.map_or(0, |t| t as i32)
    } else {
        index + OB_TYPE_MAX
    }
}

/// One merged icon-row slot: count + strongest active state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MergedIconSlot {
    pub count: i32,
    pub active: bool,
    pub first_name: Option<String>,
}

/// Merge closed-parent child rows into per-type icon slots.
pub fn merged_icon_row(children: &[TreeElement], id_index_of: impl Fn(&TreeElement) -> i32) -> Vec<(i32, MergedIconSlot)> {
    let mut slots: Vec<(i32, MergedIconSlot)> = Vec::new();
    for child in children {
        let index = tree_element_id_type_to_index(child.store_type, id_index_of(child), child.object_type);
        match slots.iter_mut().find(|(i, _)| *i == index) {
            Some((_, slot)) => {
                slot.count += 1;
                slot.active |= (child.te_flag & TE_ACTIVE) != 0;
            }
            None => slots.push((
                index,
                MergedIconSlot {
                    count: 1,
                    active: (child.te_flag & TE_ACTIVE) != 0,
                    first_name: Some(child.name.clone()),
                },
            )),
        }
    }
    slots.sort_by_key(|(i, _)| *i);
    slots
}

/// Whether a row draws faded: excluded/hidden branches, non-matching
/// search rows, and rows outside the active collection context.
pub fn element_should_draw_faded(
    te: &TreeElement,
    parent_faded: bool,
    searching: bool,
    excluded: bool,
) -> bool {
    if excluded || parent_faded {
        return true;
    }
    searching && (te.flag & tse::SEARCHMATCH) == 0 && (te.flag & tse::CHILDSEARCH) == 0
}

/// A planned draw item.
#[derive(Clone, Debug, PartialEq)]
pub enum DrawItem {
    BackgroundRow { y: i32, height: i32, alternate: bool },
    Highlight { y: i32, kind: HighlightKind },
    HierarchyLine { x: i32, y_top: i32, y_bottom: i32, horizontal_to: Option<i32> },
    DisclosureToggle { x: i32, y: i32, open: bool },
    Icon { x: i32, y: i32, icon: &'static str, active_ring: bool },
    Name { x: i32, y: i32, text: String, faded: bool, selected: bool, active: bool },
    RestrictButton { x: f32, y: i32, prop: RestrictProp, value: bool, enabled: bool },
    ModeIcon { y: i32, icon: ModeColumnIcon },
    WarningIcon { x: i32, y: i32, message: String },
    UserCount { y: i32, users: i32, tooltip: String },
    Separator { x: i32 },
    RnaButton { x: i32, y: i32, label: String },
}

/// Highlight background kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HighlightKind {
    Selected,
    Active,
    Highlighted,
    DragInto,
    DragBefore,
    DragAfter,
    SearchMatch,
}

pub fn highlight_kind(te: &TreeElement) -> Option<HighlightKind> {
    if (te.flag & tse::DRAG_INTO) != 0 {
        Some(HighlightKind::DragInto)
    } else if (te.flag & tse::DRAG_BEFORE) != 0 {
        Some(HighlightKind::DragBefore)
    } else if (te.flag & tse::DRAG_AFTER) != 0 {
        Some(HighlightKind::DragAfter)
    } else if (te.flag & tse::ACTIVE) != 0 && te.is_selected() {
        Some(HighlightKind::Active)
    } else if te.is_selected() {
        Some(HighlightKind::Selected)
    } else if (te.flag & tse::HIGHLIGHTED) != 0 {
        Some(HighlightKind::Highlighted)
    } else if (te.flag & tse::SEARCHMATCH) != 0 {
        Some(HighlightKind::SearchMatch)
    } else {
        None
    }
}

/// Assign coordinates to open rows and set subtree coordinates.
/// Returns the next free y. Indent grows one unit per level; icon-row
/// children of closed parents share the parent's y.
pub fn set_subtree_coords(
    space: &SpaceOutliner,
    tree: &mut [TreeElement],
    metrics: &UiMetrics,
    start_y: i32,
    indent: i32,
) -> i32 {
    let mut y = start_y;
    for te in tree.iter_mut() {
        te.xs = indent;
        te.ys = y;
        y -= metrics.unit_y as i32;
        if space.tselem_open(te) {
            y = set_subtree_coords(
                space,
                &mut te.subtree,
                metrics,
                y,
                indent + metrics.unit_x as i32,
            );
        } else {
            // Closed: children become icon-row items on this row.
            for child in &mut te.subtree {
                child.te_flag |= TE_ICONROW;
                child.ys = te.ys;
                child.xs = te.xs + metrics.unit_x as i32;
            }
        }
    }
    y
}

/// User-count tooltip text.
pub fn user_tooltip(users: i32, fake_user: bool) -> String {
    match (users, fake_user) {
        (0, _) => "No users".to_string(),
        (1, true) => "1 user (fake user)".to_string(),
        (1, false) => "1 user".to_string(),
        (n, true) => format!("{n} users (including fake user)"),
        (n, false) => format!("{n} users"),
    }
}

/// Data-API RNA buttons start x.
pub fn data_api_buttons_start_x(metrics: &UiMetrics, max_tree_width: i32) -> i32 {
    (metrics.rna_colx() as i32).max(max_tree_width + metrics.rna_col_spacex() as i32)
}

/// Total content width for the view.
pub fn outliner_width(
    space: &SpaceOutliner,
    metrics: &UiMetrics,
    max_tree_width: i32,
    right_column_width: f32,
) -> i32 {
    if space.outlinevis == SO_DATA_API {
        data_api_buttons_start_x(metrics, max_tree_width)
            + metrics.rna_col_sizex() as i32
            + (10.0 * metrics.scale) as i32
    } else {
        max_tree_width + right_column_width as i32
    }
}

/// Viewable area (tot rect) size, including scroll bar + y offset.
pub fn viewable_area(
    space: &SpaceOutliner,
    metrics: &UiMetrics,
    tree_width: i32,
    tree_height: i32,
    right_column_width: f32,
) -> (i32, i32) {
    (
        outliner_width(space, metrics, tree_width, right_column_width),
        tree_height + metrics.scroll_height as i32 + OL_Y_OFFSET,
    )
}

/// Searching is unsupported only in override-hierarchies view.
pub fn ed_outliner_support_searching(space: &SpaceOutliner) -> bool {
    !(space.outlinevis == SO_OVERRIDES_LIBRARY
        && space.lib_override_view_mode == SO_LIB_OVERRIDE_VIEW_HIERARCHIES)
}

/// Which right-hand columns a draw pass produces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RightColumns {
    None,
    Restrict,
    RestrictAndUsers,
    UserCounts,
    RnaButtons,
    OverrideProperties,
    OverrideRestrict,
}

pub fn right_columns_for(space: &SpaceOutliner, right_column_width: f32) -> RightColumns {
    if space.outlinevis == SO_DATA_API {
        RightColumns::RnaButtons
    } else if space.outlinevis == SO_ID_ORPHANS || space.outlinevis == SO_LIBRARIES {
        RightColumns::UserCounts
    } else if space.outlinevis == SO_OVERRIDES_LIBRARY {
        if space.lib_override_view_mode == SO_LIB_OVERRIDE_VIEW_PROPERTIES {
            RightColumns::OverrideProperties
        } else {
            RightColumns::OverrideRestrict
        }
    } else if right_column_width > 0.0 {
        if (space.outlinevis == SO_VIEW_LAYER || space.outlinevis == SO_SCENES)
            && (space.flag & SO_USERS_COLUMN) != 0
        {
            RightColumns::RestrictAndUsers
        } else {
            RightColumns::Restrict
        }
    } else {
        RightColumns::None
    }
}

/// Full draw plan for the tree area: backgrounds, highlights, hierarchy
/// lines, toggles, icons, names, mode/warning columns. Coordinates are
/// assigned first (mutating the space, as upstream layout does).
pub fn draw_tree_plan(
    space: &mut SpaceOutliner,
    metrics: &UiMetrics,
    view_top_y: i32,
    active_object_uid: Option<u32>,
) -> Vec<DrawItem> {
    let searching = space.searching();
    let use_mode_column = space.shows_mode_column();
    let space_snapshot = space.clone();
    set_subtree_coords(
        &space_snapshot,
        &mut space.tree,
        metrics,
        view_top_y - metrics.unit_y as i32,
        if use_mode_column { metrics.unit_x as i32 } else { 0 },
    );
    let mut items = Vec::new();
    fn walk(
        space: &SpaceOutliner,
        tree: &[TreeElement],
        metrics: &UiMetrics,
        searching: bool,
        use_mode_column: bool,
        active_object_uid: Option<u32>,
        row_index: &mut i32,
        items: &mut Vec<DrawItem>,
    ) {
        for te in tree {
            items.push(DrawItem::BackgroundRow {
                y: te.ys,
                height: metrics.unit_y as i32,
                alternate: *row_index % 2 == 1,
            });
            *row_index += 1;
            if let Some(kind) = highlight_kind(te) {
                items.push(DrawItem::Highlight { y: te.ys, kind });
            }
            if te.has_children() {
                items.push(DrawItem::DisclosureToggle {
                    x: te.xs,
                    y: te.ys,
                    open: space.tselem_open(te),
                });
            }
            let icon = tree_element_get_icon(te, &IdIconContext::default());
            items.push(DrawItem::Icon {
                x: te.xs + metrics.unit_x as i32,
                y: te.ys,
                icon: icon.icon,
                active_ring: (te.flag & tse::ACTIVE) != 0
                    && te.id_uid != active_object_uid,
            });
            items.push(DrawItem::Name {
                x: te.xs + 2 * metrics.unit_x as i32,
                y: te.ys,
                text: te.name.clone(),
                faded: element_should_draw_faded(te, false, searching, false),
                selected: te.is_selected(),
                active: te.id_uid.is_some() && te.id_uid == active_object_uid,
            });
            if use_mode_column && te.object_type.is_some() {
                let mode = if te.id_uid == active_object_uid { "EDIT" } else { "OBJECT" };
                let icon = mode_column_icon(true, te.id_uid == active_object_uid, mode);
                if icon != ModeColumnIcon::None {
                    items.push(DrawItem::ModeIcon { y: te.ys, icon });
                }
            }
            if let Some(warning) = warning_for_element(space, te) {
                let x = if use_mode_column && space.outlinevis == SO_SCENES {
                    metrics.unit_x as i32
                } else {
                    0
                };
                items.push(DrawItem::WarningIcon {
                    x,
                    y: te.ys,
                    message: warning.to_string(),
                });
            }
            if space.tselem_open(te) {
                // Hierarchy line from this row down through its children.
                if let Some(last) = te.subtree.last() {
                    items.push(DrawItem::HierarchyLine {
                        x: te.xs + (metrics.unit_x as i32) / 2,
                        y_top: te.ys,
                        y_bottom: last.ys,
                        horizontal_to: Some(last.xs),
                    });
                }
                walk(
                    space,
                    &te.subtree,
                    metrics,
                    searching,
                    use_mode_column,
                    active_object_uid,
                    row_index,
                    items,
                );
            }
        }
    }
    let mut row_index = 0;
    let snapshot = space.clone();
    walk(
        &snapshot,
        &snapshot.tree,
        metrics,
        searching,
        use_mode_column,
        active_object_uid,
        &mut row_index,
        &mut items,
    );
    items
}

/// Top-level draw entry decisions: rebuild, sync, columns, dimensions.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawOutcome {
    pub rebuilt: bool,
    pub sync_performed: bool,
    pub scroll_to_active: bool,
    pub use_mode_column: bool,
    pub use_warning_column: bool,
    pub right_columns: RightColumns,
    pub tree_width: i32,
    pub tree_height: i32,
    pub viewable: (i32, i32),
    pub items: Vec<DrawItem>,
}

pub fn draw_outliner(
    space: &mut SpaceOutliner,
    metrics: &UiMetrics,
    do_rebuild: bool,
    right_column_width: f32,
    view_top_y: i32,
    active_object_uid: Option<u32>,
    sync_changed_active: bool,
) -> DrawOutcome {
    let sync_performed = do_rebuild
        && (space.flag & SO_SYNC_SELECT) != 0
        && !matches!(
            space.outlinevis,
            SO_LIBRARIES | SO_OVERRIDES_LIBRARY | SO_DATA_API | SO_ID_ORPHANS
        );
    let scroll_to_active =
        sync_performed && sync_changed_active && (space.flag & SO_SCROLL_TO_ACTIVE) != 0;
    let use_mode_column = space.shows_mode_column();
    let use_warning_column = {
        fn any(tree: &[TreeElement]) -> bool {
            tree.iter().any(|te| {
                te.warning.as_deref().is_some_and(|w| !w.is_empty()) || any(&te.subtree)
            })
        }
        any(&space.tree)
    };
    let items = draw_tree_plan(space, metrics, view_top_y, active_object_uid);
    let (tree_width, tree_height) = outliner_tree_dimensions(space, metrics.unit_y as i32);
    DrawOutcome {
        rebuilt: do_rebuild,
        sync_performed,
        scroll_to_active,
        use_mode_column,
        use_warning_column,
        right_columns: right_columns_for(space, right_column_width),
        tree_width,
        tree_height,
        viewable: viewable_area(space, metrics, tree_width, tree_height, right_column_width),
        items,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_space() -> SpaceOutliner {
        let mut root = TreeElement::new("Collection");
        root.store_type = tse_type::LAYER_COLLECTION;
        root.xend = 120;
        let mut cube = TreeElement::new("Cube");
        cube.id_uid = Some(1);
        cube.idcode = id2(b'O', b'B');
        cube.object_type = Some(ObjectType::Mesh);
        cube.xend = 200;
        cube.flag |= tse::SELECTED;
        let mut mesh = TreeElement::new("Mesh");
        mesh.xend = 90;
        mesh.warning = Some("missing texture".into());
        cube.subtree.push(mesh);
        root.subtree.push(cube);
        SpaceOutliner { outlinevis: SO_VIEW_LAYER, tree: vec![root], ..Default::default() }
    }

    #[test]
    fn dimensions_width_counts_closed_height_does_not() {
        let mut space = sample_space();
        assert_eq!(outliner_tree_dimensions(&space, 20), (200, 60));
        space.tree[0].subtree[0].flag |= tse::CLOSED;
        assert_eq!(outliner_tree_dimensions(&space, 20), (200, 40));
    }

    #[test]
    fn icons_by_id_type() {
        let ctx = IdIconContext::default();
        assert_eq!(tree_element_get_icon_from_id(id2(b'S', b'C'), &ctx), "SCENE_DATA");
        assert_eq!(tree_element_get_icon_from_id(id2(b'G', b'R'), &ctx), "OUTLINER_COLLECTION");
        let missing = IdIconContext { library_missing: true, ..Default::default() };
        assert_eq!(tree_element_get_icon_from_id(id2(b'L', b'I'), &missing), "LIBRARY_DATA_BROKEN");
        let sun = IdIconContext { light_kind: Some(LightKind::Sun), ..Default::default() };
        assert_eq!(tree_element_get_icon_from_id(id2(b'L', b'A'), &sun), "LIGHT_SUN");
        assert_eq!(tree_element_get_icon_from_id(id2(b'Z', b'Z'), &ctx), "NONE");
    }

    #[test]
    fn warning_bubbles_from_collapsed_subtree() {
        let mut space = sample_space();
        assert_eq!(warning_for_element(&space, &space.tree[0].subtree[0]), None);
        space.tree[0].subtree[0].flag |= tse::CLOSED;
        assert_eq!(
            warning_for_element(&space, &space.tree[0].subtree[0]),
            Some("missing texture")
        );
    }

    #[test]
    fn restrict_recursive_and_isolate() {
        let mut root = RestrictNode::new(0, true);
        root.is_master_collection = true;
        let mut a = RestrictNode::new(1, true);
        a.children.push(RestrictNode::new(3, false));
        let mut b = RestrictNode::new(2, true);
        b.children.push(RestrictNode::new(4, false));
        root.children = vec![a, b];
        // Isolate collection A for hide_viewport: A shown, B hidden.
        collection_isolate_flag(&mut root, 1, RestrictProp::HideViewport);
        assert!(!root.children[0].hide_viewport);
        assert!(!root.children[0].children[0].hide_viewport);
        assert!(root.children[1].hide_viewport);
        assert!(root.children[1].children[0].hide_viewport);
        assert!(collection_is_isolated(&root, 1, RestrictProp::HideViewport));
        // Isolating again restores defaults.
        collection_isolate_flag(&mut root, 1, RestrictProp::HideViewport);
        assert!(!root.children[1].hide_viewport);
        // Shift-click recursion.
        collection_set_flag_recursive(&mut root.children[0], RestrictProp::HideRender, true);
        assert!(root.children[0].children[0].hide_render);
    }

    #[test]
    fn restrict_active_greying() {
        let mut parent = RestrictNode::new(1, true);
        parent.exclude = true;
        let node = RestrictNode::new(2, false);
        let active = restrict_active_for(&parent, &node);
        assert!(!active.hide_viewport && !active.holdout);
        let mut parent = RestrictNode::new(1, true);
        parent.hide_viewport = true;
        let active = restrict_active_for(&parent, &node);
        assert!(!active.hide_select && !active.modifier_show_viewport);
        assert!(active.hide_render);
    }

    #[test]
    fn draw_plan_and_entry() {
        let mut space = sample_space();
        space.flag |= SO_SYNC_SELECT | SO_SCROLL_TO_ACTIVE;
        let metrics = UiMetrics::default();
        let outcome = draw_outliner(&mut space, &metrics, true, 60.0, 200, Some(1), true);
        assert!(outcome.rebuilt && outcome.sync_performed && outcome.scroll_to_active);
        assert!(outcome.use_warning_column);
        assert_eq!(outcome.right_columns, RightColumns::Restrict);
        assert!(outcome.items.iter().any(|i| matches!(i, DrawItem::Name { text, .. } if text == "Cube")));
        assert!(outcome.items.iter().any(|i| matches!(i, DrawItem::Highlight { kind: HighlightKind::Selected, .. })));
        assert_eq!(outcome.viewable.1, outcome.tree_height + 16 + OL_Y_OFFSET);
    }

    #[test]
    fn columns_by_mode_and_search_support() {
        let mut space = sample_space();
        space.outlinevis = SO_DATA_API;
        assert_eq!(right_columns_for(&space, 0.0), RightColumns::RnaButtons);
        space.outlinevis = SO_ID_ORPHANS;
        assert_eq!(right_columns_for(&space, 0.0), RightColumns::UserCounts);
        space.outlinevis = SO_OVERRIDES_LIBRARY;
        space.lib_override_view_mode = SO_LIB_OVERRIDE_VIEW_HIERARCHIES;
        assert_eq!(right_columns_for(&space, 0.0), RightColumns::OverrideRestrict);
        assert!(!ed_outliner_support_searching(&space));
        space.lib_override_view_mode = SO_LIB_OVERRIDE_VIEW_PROPERTIES;
        assert!(ed_outliner_support_searching(&space));
    }

    #[test]
    fn merged_icon_row_slots() {
        let mut a = TreeElement::new("Cube");
        a.object_type = Some(ObjectType::Mesh);
        let mut b = TreeElement::new("Sphere");
        b.object_type = Some(ObjectType::Mesh);
        b.te_flag |= TE_ACTIVE;
        let mut c = TreeElement::new("Light");
        c.object_type = Some(ObjectType::Light);
        let slots = merged_icon_row(&[a, b, c], |_| INDEX_ID_OB);
        assert_eq!(slots.len(), 2);
        let mesh_slot = slots.iter().find(|(i, _)| *i == INDEX_ID_OB + 1).unwrap();
        assert_eq!(mesh_slot.1.count, 2);
        assert!(mesh_slot.1.active);
    }

    #[test]
    fn bone_restrict_recursion() {
        let mut bones = vec![
            BoneState { uid: 1, parent_uid: None, hidden: true, unselectable: false, selected: true, tip_selected: true, root_selected: true, pose_hidden: true },
            BoneState { uid: 2, parent_uid: Some(1), hidden: false, unselectable: false, selected: true, tip_selected: true, root_selected: true, pose_hidden: false },
        ];
        restrict_bone_recursive(&mut bones, 1, Some(true), None);
        assert!(bones[1].hidden && !bones[1].selected);
    }
}
