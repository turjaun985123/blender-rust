//! UIList example 2: vertex-group filtering (empty/name) and ordering (name/importance).
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.UIList.2.py";
pub const ORIGINAL_LINES: u32 = 216;
pub const STATUS: &str = "written-partial: bpy UIList/Panel, bmesh edit-mesh access and UI_UL_list helpers (filter/order logic written)";
#[derive(Clone, Debug, PartialEq)]
pub enum LayoutItem { Label(&'static str), Operator { idname: &'static str, action: Option<&'static str> },
    Box(Vec<LayoutItem>), Row(Vec<LayoutItem>), TemplateList { list_type: &'static str, list_id: &'static str,
    data_prop: &'static str, active_prop: &'static str, kind: Option<&'static str> }, Prop(&'static str) }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Context { pub has_object: bool }

pub const LIST_TYPE: &str = "MESH_UL_vgroups_slow";
pub const VGROUP_EMPTY: i64 = 1 << 0;
pub const BITFLAG_FILTER_ITEM: i64 = 1 << 30; // UIList.bitflag_filter_item value
pub const PANEL_IDNAME: &str = "OBJECT_PT_ui_list_example_2";
pub const PROPERTIES: &[(&str, &str, &str)] = &[
    ("use_filter_empty", "Filter Empty", "Whether to filter empty vertex groups"),
    ("use_filter_empty_reverse", "Reverse Empty", "Reverse empty filtering"),
    ("use_filter_name_reverse", "Reverse Name", "Reverse name filtering"),
    ("use_filter_orderby_invert", "Reverse Order", "Reverse order filtering"),
    ("use_order_name", "Name", "Sort groups by their name (case-insensitive)"),
    ("use_order_importance", "Importance", "Sort groups by their average weight in the mesh")];
#[derive(Clone, Debug, Default)] pub struct VertexGroup { pub name: String, pub index: usize, pub lock_weight: bool }
#[derive(Clone, Debug, Default)] pub struct FilterState { pub filter_name: String,
    pub use_filter_empty: bool, pub use_filter_empty_reverse: bool, pub use_filter_name_reverse: bool,
    pub use_filter_orderby_invert: bool, pub use_order_name: bool, pub use_order_importance: bool }
impl FilterState {
    /// The `_gen_order_update` mutual exclusion: enabling one order clears the other.
    pub fn set_order_name(&mut self, value: bool) { self.use_order_name = value;
        if value { self.use_order_importance = false; } }
    pub fn set_order_importance(&mut self, value: bool) { self.use_order_importance = value;
        if value { self.use_order_name = false; } }
    pub fn filter_icons(&self) -> (&'static str, &'static str, &'static str) {
        (if self.use_filter_name_reverse { "ZOOM_OUT" } else { "ZOOM_IN" },
         if self.use_filter_empty_reverse { "ZOOM_OUT" } else { "ZOOM_IN" },
         if self.use_filter_orderby_invert { "TRIA_UP" } else { "TRIA_DOWN" }) }
}
/// Per-group (is_empty, average weight). `vertex_groups` holds, per vertex
/// (or point), its (group index, weight) entries; the average divides by
/// the vertex count exactly as the original's `fact = 1/len(...)`.
pub fn empty_vgroups(vgroups: &[VertexGroup], vertex_groups: &[Vec<(usize, f64)>])
        -> Vec<(bool, f64)> {
    let mut ret: Vec<(bool, f64)> = vgroups.iter().map(|_| (true, 0.0)).collect();
    if vertex_groups.is_empty() { return ret; }
    let fact = 1.0 / vertex_groups.len() as f64;
    for entries in vertex_groups { for (group, weight) in entries {
        if let Some(slot) = ret.get_mut(*group) { slot.0 = false; slot.1 += weight * fact; } } }
    ret }
fn filter_by_name(pattern: &str, vgroups: &[VertexGroup], reverse: bool) -> Vec<i64> {
    // UI_UL_list.filter_items_by_name: case-insensitive substring match,
    // `*` wildcards in the pattern are honoured by fnmatch in the original;
    // here a leading/trailing `*` is stripped for the substring test.
    let needle = pattern.trim_matches('*').to_lowercase();
    vgroups.iter().map(|vg| {
        let hit = vg.name.to_lowercase().contains(&needle);
        if hit != reverse { BITFLAG_FILTER_ITEM } else { 0 } }).collect() }
/// `filter_items`: name filter, empty-group flagging/filtering, then ordering.
/// Returns (flags, new_order) where new_order maps display slot -> group index.
pub fn filter_items(state: &FilterState, vgroups: &[VertexGroup],
        vertex_groups: &[Vec<(usize, f64)>]) -> (Vec<i64>, Vec<usize>) {
    let empty = empty_vgroups(vgroups, vertex_groups);
    let mut flags = if state.filter_name.is_empty() { Vec::new() }
        else { filter_by_name(&state.filter_name, vgroups, state.use_filter_name_reverse) };
    if flags.is_empty() { flags = vec![BITFLAG_FILTER_ITEM; vgroups.len()]; }
    for (idx, vg) in vgroups.iter().enumerate() {
        if empty[vg.index].0 { flags[idx] |= VGROUP_EMPTY;
            if state.use_filter_empty && state.use_filter_empty_reverse { flags[idx] &= !BITFLAG_FILTER_ITEM; } }
        else if state.use_filter_empty && !state.use_filter_empty_reverse { flags[idx] &= !BITFLAG_FILTER_ITEM; } }
    let mut order: Vec<usize> = Vec::new();
    if state.use_order_name { order = (0..vgroups.len()).collect();
        order.sort_by(|&a, &b| vgroups[a].name.to_lowercase().cmp(&vgroups[b].name.to_lowercase()));
        if state.use_filter_orderby_invert { order.reverse(); } }
    else if state.use_order_importance { order = (0..vgroups.len()).collect();
        let highest_first = !state.use_filter_orderby_invert;
        order.sort_by(|&a, &b| { let (x, y) = (empty[vgroups[a].index].1, empty[vgroups[b].index].1);
            if highest_first { y.partial_cmp(&x).unwrap() } else { x.partial_cmp(&y).unwrap() } }); }
    (flags, order) }
#[derive(Clone, Debug, PartialEq)] pub struct DrawItem { pub disabled: bool, pub lock_icon: &'static str }
pub fn draw_item(vgroup: &VertexGroup, flt_flag: i64) -> DrawItem {
    DrawItem { disabled: flt_flag & VGROUP_EMPTY != 0,
        lock_icon: if vgroup.lock_weight { "LOCKED" } else { "UNLOCKED" } } }
pub fn panel_draw() -> Vec<LayoutItem> { vec![LayoutItem::TemplateList { list_type: LIST_TYPE,
    list_id: "", data_prop: "vertex_groups", active_prop: "active_index", kind: None }] }
pub fn register() -> Vec<&'static str> { vec!["register_class(MESH_UL_vgroups_slow)",
    "register_class(UIListPanelExample2)"] }
pub fn unregister() -> Vec<&'static str> { vec!["unregister_class(UIListPanelExample2)",
    "unregister_class(MESH_UL_vgroups_slow)"] }
#[cfg(test)] mod tests { use super::*;
    fn groups() -> Vec<VertexGroup> { vec![
        VertexGroup { name: "Beta".into(), index: 0, lock_weight: false },
        VertexGroup { name: "alpha".into(), index: 1, lock_weight: true }] }
    #[test] fn empty_and_order() { let vg = groups();
        let verts = vec![vec![(1usize, 1.0)], vec![(1usize, 0.5)]];
        let mut state = FilterState::default(); state.set_order_name(true);
        let (flags, order) = filter_items(&state, &vg, &verts);
        assert_eq!(order, vec![1, 0]); assert!(flags[0] & VGROUP_EMPTY != 0);
        assert_eq!(flags[1] & VGROUP_EMPTY, 0);
        state.use_filter_empty = true;
        let (flags, _) = filter_items(&state, &vg, &verts);
        assert_eq!(flags[0] & BITFLAG_FILTER_ITEM, BITFLAG_FILTER_ITEM); // empty kept
        assert_eq!(flags[1] & BITFLAG_FILTER_ITEM, 0); } }
