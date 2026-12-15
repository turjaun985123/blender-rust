//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_screen.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Screen/area/region/panel/menu/header/asset-shelf type registries and
//! runtime state. Omissions: DNA ScrArea/bScreen storage, RNA, blend-file
//! I/O, gizmo/UI drawing internals; callback tables are typed as named
//! hook slots and registry/lookup logic is implemented.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_screen.hh";
pub const ORIGINAL_LINES: u32 = 1154;
pub const STATUS: &str = "written-partial";


use std::collections::{HashMap, HashSet};
pub const BKE_ST_MAXNAME: usize = 64;
pub const ASSET_SHELF_PREVIEW_SIZE_DEFAULT: i16 = 48;
pub type RectI = [i32; 4]; // xmin, xmax, ymin, ymax (rcti order)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ARegionTypeFlag(pub u32);
impl ARegionTypeFlag {
    pub const USE_PANEL_CATEGORIES: Self = Self(1 << 0);
    pub const USE_PANEL_CATEGORY_TABS: Self = Self(1 << 1);
    pub const HIDE_SINGLE_PANEL_CATEGORIES: Self = Self(1 << 2);
    pub const USE_PANEL_CATEGORIES_SEARCH: Self = Self(1 << 3);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ARegionDrawLockFlags(pub u32);
pub const REGION_DRAW_LOCK_NONE: ARegionDrawLockFlags = ARegionDrawLockFlags(0);
pub const REGION_DRAW_LOCK_RENDER: ARegionDrawLockFlags = ARegionDrawLockFlags(1 << 0);
pub const REGION_DRAW_LOCK_BAKING: ARegionDrawLockFlags = ARegionDrawLockFlags(1 << 1);
pub const REGION_DRAW_LOCK_ALL: ARegionDrawLockFlags = ARegionDrawLockFlags(0b11);
#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i8)]
pub enum ARegionImeCursorState { PositionSet, PositionPending }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ARegionImeCursor { pub rect: RectI, pub font_size: i32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AzEdge { RightToTopLeft, LeftToTopRight, TopToBottomRight, BottomToTopLeft }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AzScrollDirection { Vert, Hor }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AZoneKind { Edge(AzEdge), Scroll(AzScrollDirection) }
#[derive(Clone, Debug)]
pub struct AZone { pub region_id: usize, pub kind: AZoneKind, pub x1: i16, pub y1: i16,
    pub x2: i16, pub y2: i16, pub rect: RectI, pub alpha: f32 }
#[derive(Clone, Debug, Default)]
pub struct RegionDrawCb { pub name: String, pub draw_hook: Option<String>, pub kind: i32 }
/// Names of the optional callbacks a type registers (upstream function
/// pointers); presence is what registration/lookup logic branches on.
#[derive(Clone, Debug, Default)]
pub struct HookSet(pub HashSet<&'static str>);
impl HookSet {
    pub fn set(&mut self, name: &'static str) { self.0.insert(name); }
    pub fn has(&self, name: &str) -> bool { self.0.contains(name) }
}
#[derive(Clone, Debug, Default)]
pub struct SpaceType {
    pub name: String, pub spaceid: i32, pub iconid: i32, pub struct_size: i32,
    pub hooks: HookSet, pub regiontypes: Vec<ARegionType>, pub keymapflag: i32,
}
impl SpaceType {
    pub fn new(name: &str, spaceid: i32) -> Self {
        Self { name: name.chars().take(BKE_ST_MAXNAME - 1).collect(), spaceid, ..Default::default() }
    }
    pub fn regiontype_from_id(&self, regionid: i32) -> Option<&ARegionType> {
        self.regiontypes.iter().find(|r| r.regionid == regionid)
    }
}
#[derive(Clone, Debug, Default)]
pub struct ARegionType {
    pub regionid: i32, pub hooks: HookSet, pub flag: ARegionTypeFlag,
    pub drawcalls: Vec<RegionDrawCb>, pub paneltypes: Vec<PanelType>,
    pub headertypes: Vec<HeaderType>, pub minsizex: i32, pub minsizey: i32,
    pub prefsizex: i32, pub prefsizey: i32, pub keymapflag: i32,
    pub do_lock: i16, pub lock: i16, pub clip_gizmo_events_by_ui: bool, pub event_cursor: i16,
}
impl ARegionType {
    pub fn uses_categories(&self) -> bool { self.flag.contains(ARegionTypeFlag::USE_PANEL_CATEGORIES) }
    pub fn uses_category_tabs(&self) -> bool { self.flag.contains(ARegionTypeFlag::USE_PANEL_CATEGORY_TABS) }
    pub fn uses_panel_categories_search(&self) -> bool {
        self.flag.contains(ARegionTypeFlag::USE_PANEL_CATEGORIES_SEARCH)
    }
    /// Effective size honouring minimums (snap_size default behaviour).
    pub fn clamped_size(&self, w: i32, h: i32) -> (i32, i32) {
        (w.max(self.minsizex), h.max(self.minsizey))
    }
}
pub const PANEL_TYPE_DEFAULT_CLOSED: i32 = 1 << 0;
pub const PANEL_TYPE_NO_HEADER: i32 = 1 << 1;
pub const PANEL_TYPE_HEADER_EXPAND: i32 = 1 << 2;
pub const PANEL_TYPE_LAYOUT_VERT_BAR: i32 = 1 << 3;
pub const PANEL_TYPE_INSTANCED: i32 = 1 << 4;
pub const PANEL_TYPE_NO_SEARCH: i32 = 1 << 7;
#[derive(Clone, Debug, Default)]
pub struct PanelType {
    pub idname: String, pub label: String, pub description: Option<String>, pub icon: i32,
    pub translation_context: String, pub context: String, pub category: String,
    pub owner_id: String, pub parent_id: String, pub active_property: String,
    pub pin_to_last_property: String, pub space_type: i16, pub region_type: i16,
    pub ui_units_x: i32, pub offset_units_xy: [f32; 2], pub order: i32, pub flag: i32,
    pub hooks: HookSet, pub children: Vec<String>,
}
impl PanelType {
    pub fn default_closed(&self) -> bool { self.flag & PANEL_TYPE_DEFAULT_CLOSED != 0 }
    pub fn searchable(&self) -> bool { self.flag & PANEL_TYPE_NO_SEARCH == 0 }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct LayoutPanelHeader { pub start_y: f32, pub end_y: f32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct LayoutPanelBody { pub start_y: f32, pub end_y: f32 }
#[derive(Clone, Debug, Default)]
pub struct LayoutPanels { pub headers: Vec<LayoutPanelHeader>, pub bodies: Vec<LayoutPanelBody> }
impl LayoutPanels { pub fn clear(&mut self) { self.headers.clear(); self.bodies.clear(); } }
#[derive(Clone, Debug, Default)]
pub struct PanelRuntime { pub region_ofsx: i32, pub has_custom_data: bool,
    pub has_block: bool, pub layout_panels: LayoutPanels }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] #[repr(u8)]
pub enum ARegionQuadviewIndex { #[default] None = 0, BottomLeft = 1, TopLeft = 2, BottomRight = 3, TopRight = 4 }
pub const HUD_PADDING: u8 = 1 << 0;
#[derive(Clone, Debug, Default)]
pub struct ARegionRuntime {
    pub drawrct: RectI, pub visible_rect: RectI, pub offset_x: i32, pub offset_y: i32,
    pub category: Option<String>, pub block_names: HashSet<String>,
    pub headerstr: Option<String>, pub has_gizmo_map: bool, pub has_regiontimer: bool,
    pub visible: i16, pub do_draw: i16, pub do_ime: bool,
    pub ime_cursor: Option<ARegionImeCursor>, pub quadview_index: ARegionQuadviewIndex,
    pub flag: u8, pub search_filter: String, pub categories_search_match: HashSet<String>,
}
impl ARegionRuntime {
    pub fn panel_categories_search_filter_visible(&self) -> bool { !self.search_filter.is_empty() }
}
#[derive(Clone, Debug, Default)]
pub struct UiListType { pub idname: String, pub hooks: HookSet }
#[derive(Clone, Debug, Default)]
pub struct HeaderType { pub idname: String, pub space_type: i32, pub region_type: i32, pub hooks: HookSet }
#[derive(Clone, Debug, Default)]
pub struct Header { pub type_idname: String, pub has_layout: bool }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MenuTypeFlag(pub u32);
impl MenuTypeFlag {
    pub const CONTEXT_DEPENDENT: Self = Self(1 << 0);
    pub const SEARCH_ON_KEY_PRESS: Self = Self(1 << 1);
    pub const KEEP_ORDER: Self = Self(1 << 2);
}
#[derive(Clone, Debug, Default)]
pub struct MenuType { pub idname: String, pub label: String, pub translation_context: String,
    pub owner_id: String, pub description: Option<String>, pub hooks: HookSet, pub flag: MenuTypeFlag }
#[derive(Clone, Debug, Default)]
pub struct Menu { pub type_idname: String, pub has_layout: bool }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AssetShelfTypeFlag(pub u32);
impl AssetShelfTypeFlag {
    pub const NO_ASSET_DRAG: Self = Self(1 << 0);
    pub const DEFAULT_VISIBLE: Self = Self(1 << 1);
    pub const STORE_CATALOGS_IN_PREFS: Self = Self(1 << 2);
    pub const ACTIVATE_FOR_CONTEXT_MENU: Self = Self(1 << 3);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
}
#[derive(Clone, Debug)]
pub struct AssetShelfType {
    pub idname: String, pub space_type: i32, pub id_types_prefilter: u64,
    pub activate_operator: String, pub drag_operator: String, pub flag: AssetShelfTypeFlag,
    pub default_preview_size: i16, pub hooks: HookSet,
}
impl Default for AssetShelfType {
    fn default() -> Self { Self { idname: String::new(), space_type: 0, id_types_prefilter: 0,
        activate_operator: String::new(), drag_operator: String::new(),
        flag: AssetShelfTypeFlag::default(), default_preview_size: ASSET_SHELF_PREVIEW_SIZE_DEFAULT,
        hooks: HookSet::default() } }
}
/// Registry replacing the global spacetypes list.
#[derive(Default)]
pub struct SpaceTypeRegistry { types: Vec<SpaceType>, draw_locks: ARegionDrawLockFlags,
    active_item_states: HashMap<String, i32> }
impl SpaceTypeRegistry {
    pub fn register(&mut self, st: SpaceType) { self.types.push(st); }
    pub fn from_id(&self, spaceid: i32) -> Option<&SpaceType> {
        self.types.iter().find(|t| t.spaceid == spaceid)
    }
    pub fn exists(&self, spaceid: i32) -> bool { self.from_id(spaceid).is_some() }
    pub fn list(&self) -> &[SpaceType] { &self.types }
    pub fn free_all(&mut self) { self.types.clear(); }
    pub fn set_draw_locks(&mut self, flags: ARegionDrawLockFlags) { self.draw_locks = flags; }
    pub fn draw_locks(&self) -> ARegionDrawLockFlags { self.draw_locks }
    pub fn active_item_state_ensure(&mut self, idname: &str) -> &mut i32 {
        self.active_item_states.entry(idname.to_string()).or_insert(0)
    }
}
/// View3D camera zoom conversions (upstream screen.cc formulas).
pub fn view3d_zoom_to_fac(camzoom: f32) -> f32 {
    (2.0f32).sqrt() + camzoom / 50.0
}
pub fn view3d_zoom_from_fac(zoomfac: f32) -> f32 {
    50.0 * (zoomfac - (2.0f32).sqrt())
}
#[derive(Clone, Copy, Debug, Default)]
pub struct ScrVert { pub vec: [f32; 2], pub newv: bool }
#[derive(Clone, Copy, Debug, Default)]
pub struct ScrEdge { pub v1: usize, pub v2: usize, pub border: i16 }
pub fn find_edge(edges: &[ScrEdge], v1: usize, v2: usize) -> Option<usize> {
    edges.iter().position(|e| (e.v1 == v1 && e.v2 == v2) || (e.v1 == v2 && e.v2 == v1))
}
/// Remove duplicate screen verts (same position), remapping edge indices.
pub fn remove_double_scrverts(verts: &mut Vec<ScrVert>, edges: &mut [ScrEdge]) {
    let mut remap = vec![0usize; verts.len()];
    let mut kept: Vec<ScrVert> = Vec::new();
    for (i, v) in verts.iter().enumerate() {
        match kept.iter().position(|k| k.vec == v.vec) {
            Some(p) => remap[i] = p,
            None => { remap[i] = kept.len(); kept.push(*v); }
        }
    }
    for e in edges.iter_mut() { e.v1 = remap[e.v1]; e.v2 = remap[e.v2]; }
    *verts = kept;
}
pub fn remove_unused_scredges(edges: &mut Vec<ScrEdge>, used: &[bool]) {
    let mut i = 0;
    edges.retain(|_| { let u = used.get(i).copied().unwrap_or(false); i += 1; u });
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn registry_and_zoom() {
        let mut r = SpaceTypeRegistry::default();
        r.register(SpaceType::new("VIEW_3D", 1));
        assert!(r.exists(1) && !r.exists(2));
        assert!((view3d_zoom_from_fac(view3d_zoom_to_fac(10.0)) - 10.0).abs() < 1e-4);
    }
    #[test] fn dedupe_verts() {
        let mut v = vec![ScrVert{vec:[0.0,0.0],newv:false}, ScrVert{vec:[0.0,0.0],newv:false}, ScrVert{vec:[1.0,0.0],newv:false}];
        let mut e = vec![ScrEdge{v1:1,v2:2,border:0}];
        remove_double_scrverts(&mut v, &mut e);
        assert_eq!(v.len(), 2); assert_eq!(e[0].v1, 0);
    }
}
