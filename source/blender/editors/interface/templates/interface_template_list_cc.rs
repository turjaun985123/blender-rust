//! Interface template: `interface_template_list.cc` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_template_list.cc";
pub const ORIGINAL_LINES: u32 = 1116;
pub const STATUS: &str = "written-partial: RNA collection retrieval, button drawing and resize operators omitted; filter/sort, visibility, active-item and layout-size logic implemented over stand-ins";

//! UIList template: filtering, sorting, visibility and sizing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListItem { pub name: String, pub index: usize, pub selected: bool,
    pub filter_flag: i32, pub icon: &'static str }
impl ListItem { pub fn new(name: &str, index: usize) -> Self { Self { name: name.into(),
    index, selected: false, filter_flag: 0, icon: "NONE" } } }
pub mod filter_flags { pub const FILTER_ITEM: i32 = 1 << 0; pub const SORT_ALPHA: i32 = 1 << 1;
    pub const SORT_REVERSE: i32 = 1 << 2; pub const INVERT_FILTER: i32 = 1 << 3; }
#[derive(Clone, Debug)]
pub struct UiList {
    pub list_type: String, pub filter_name: String, pub filter_flags: i32,
    pub active_index: i32, pub rows: i32, pub min_rows: i32, pub max_rows: i32,
    pub columns: i32, pub compact: bool, pub show_filter: bool,
}
impl Default for UiList { fn default() -> Self { Self { list_type: String::new(),
    filter_name: String::new(), filter_flags: 0, active_index: 0, rows: 5,
    min_rows: 1, max_rows: 5, columns: 1, compact: false, show_filter: true } } }
/// Default filter: every query word must appear in the item name;
/// INVERT_FILTER flips the result; FILTER_ITEM marks visible items.
pub fn item_matches_filter(name: &str, query: &str, invert: bool) -> bool {
    let lower = name.to_lowercase();
    let matched = query.split_whitespace().all(|w| lower.contains(&w.to_lowercase()));
    matched != invert
}
/// uilist_filter_and_sort_items: returns display order of original indices
/// plus per-item visibility flags in original order.
pub fn filter_and_sort(items: &[ListItem], list: &UiList) -> (Vec<usize>, Vec<bool>) {
    let invert = list.filter_flags & filter_flags::INVERT_FILTER != 0;
    let visible: Vec<bool> = items.iter()
        .map(|i| item_matches_filter(&i.name, &list.filter_name, invert)).collect();
    let mut order: Vec<usize> = (0..items.len()).filter(|&i| visible[i]).collect();
    if list.filter_flags & filter_flags::SORT_ALPHA != 0 {
        order.sort_by(|&a, &b| items[a].name.to_lowercase().cmp(&items[b].name.to_lowercase())
            .then(a.cmp(&b)));
    }
    if list.filter_flags & filter_flags::SORT_REVERSE != 0 { order.reverse(); }
    (order, visible)
}
pub fn item_index_is_filtered_visible(visible: &[bool], idx: usize) -> bool {
    visible.get(idx).copied().unwrap_or(false)
}
/// Active index clamped into the visible set; -1 when nothing is visible.
pub fn clamp_active(list: &UiList, order: &[usize]) -> i32 {
    if order.is_empty() { return -1; }
    if order.contains(&(list.active_index.max(0) as usize)) { list.active_index }
    else { order[0] as i32 }
}
/// Visible row count: rows clamped to [min,max] and to the item count
/// (at least one row so the empty list still draws).
pub fn display_rows(list: &UiList, visible_count: usize) -> i32 {
    let want = list.rows.clamp(list.min_rows.max(1), list.max_rows.max(list.min_rows.max(1)));
    want.min((visible_count as i32).max(1))
}
/// Scroll offset keeping the active display position inside the window.
pub fn scroll_offset(active_pos: usize, rows: usize, total: usize, current: usize) -> usize {
    if rows == 0 || total <= rows { return 0; }
    let max_off = total - rows;
    let mut off = current.min(max_off);
    if active_pos < off { off = active_pos; }
    if active_pos >= off + rows { off = active_pos + 1 - rows; }
    off.min(max_off)
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListLayout { pub rows: i32, pub columns: i32, pub show_filter_row: bool,
    pub show_resize_grip: bool, pub compact: bool }
pub fn layout_plan(list: &UiList, visible_count: usize) -> ListLayout {
    ListLayout { rows: display_rows(list, visible_count), columns: list.columns.max(1),
        show_filter_row: list.show_filter, show_resize_grip: !list.compact, compact: list.compact }
}
/// Resize drag: rows follow the drag in whole row heights, clamped.
pub fn resize_rows(list: &mut UiList, drag_rows: i32) {
    list.rows = (list.rows + drag_rows).clamp(list.min_rows.max(1), list.max_rows.max(1));
}
/// Dynamic tooltip: name plus index/selection state.
pub fn item_tooltip(item: &ListItem) -> String {
    let mut s = item.name.clone();
    if item.selected { s += "\nSelected"; }
    s
}
/// Registry of known list types (uilisttypes_ui stand-in).
pub fn known_list_types() -> &'static [&'static str] {
    &["UI_UL_list", "MATERIAL_UL_matslots", "MESH_UL_vgroups", "OBJECT_UL_vgroups",
      "TEXTURE_UL_texslots", "RENDER_UL_renderviews", "SCENE_UL_rigid_body_worlds"]
}
#[cfg(test)]
mod tests {
    use super::*;
    fn items() -> Vec<ListItem> { ["Cube", "Camera", "Light"].iter().enumerate()
        .map(|(i, n)| ListItem::new(n, i)).collect() }
    #[test] fn filter_sort_reverse() {
        let mut list = UiList::default();
        list.filter_name = "c".into();
        list.filter_flags = filter_flags::SORT_ALPHA;
        let (order, vis) = filter_and_sort(&items(), &list);
        assert_eq!(order, vec![1, 0]); assert_eq!(vis, vec![true, true, false]);
        list.filter_flags |= filter_flags::SORT_REVERSE;
        assert_eq!(filter_and_sort(&items(), &list).0, vec![0, 1]);
    }
    #[test] fn invert_and_clamp() {
        let mut list = UiList::default();
        list.filter_name = "cube".into();
        list.filter_flags = filter_flags::INVERT_FILTER;
        let (order, _) = filter_and_sort(&items(), &list);
        assert_eq!(order, vec![1, 2]); assert_eq!(clamp_active(&list, &order), 1);
    }
    #[test] fn rows_and_scroll() {
        let list = UiList { rows: 99, max_rows: 5, ..Default::default() };
        assert_eq!(display_rows(&list, 3), 3);
        assert_eq!(scroll_offset(9, 5, 20, 0), 5);
        assert_eq!(scroll_offset(2, 5, 20, 10), 2);
    }
}
