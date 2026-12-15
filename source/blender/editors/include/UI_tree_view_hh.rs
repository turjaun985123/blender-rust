//! Tree-view API: containers owning child items, the abstract tree
//! view (row metrics, scrolling, sorting, filtering, persistent
//! state), abstract items (collapse/rename/activate/drop), the basic
//! label+icon item, drop targets and the builder.
//!
//! Row button creation/drawing is recorded as [`TreeAction`]s; tree
//! structure, iteration, sorting, filtering, collapse state and
//! navigation are computed for real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/UI_tree_view.hh";
pub const ORIGINAL_LINES: u32 = 538;
pub const STATUS: &str = "written-partial: row button creation/drawing and hierarchy-line GPU draw recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(u8)]
pub enum TreeViewSortOrder { None = 0, InvertRoot = 1, InvertNested = 2 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IterOptions(pub u32);
impl IterOptions {
    pub const NONE: Self = Self(0);
    pub const SKIP_COLLAPSED: Self = Self(1 << 0);
    pub const SKIP_FILTERED: Self = Self(1 << 1);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl std::ops::BitOr for IterOptions {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropBehavior { Insert, Reorder }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropLocation { Into, Before, After }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewScrollDirection { Up, Down }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageScrollDirection { Up, Down }

#[derive(Clone, Debug, PartialEq)]
pub enum TreeAction {
    BuildRow { label: String },
    AddLabel { label: String, icon: i32 },
    AddTreerowButton { label: String },
    AddCollapseChevron { label: String, collapsed: bool },
    AddRenameButton { label: String },
    AddIndent { width: i32 },
    DrawOverlays,
    DrawHierarchyLines { segments: usize },
    BeginRenaming { label: String },
    CollapseChanged { label: String, collapsed: bool },
    Activated { label: String },
    EnsureMinRows { added: usize },
}

/// One tree item; children are owned by their parent container.
#[derive(Clone, Debug)]
pub struct AbstractTreeViewItem {
    pub label: String,
    pub icon: i32,
    pub children: Vec<AbstractTreeViewItem>,
    pub is_open: bool,
    pub is_flat: bool,
    pub content_sortable: bool,
    pub supports_collapsing: bool,
    /// External collapse control (`should_be_collapsed`).
    pub should_be_collapsed: Option<bool>,
    pub should_be_active: Option<bool>,
    pub is_active: bool,
    pub is_filtered_visible: bool,
    pub renaming: bool,
    pub depth: usize,
    pub actions: Vec<TreeAction>,
}

impl AbstractTreeViewItem {
    pub fn new(label: &str) -> Self {
        Self { label: label.into(), icon: 0, children: Vec::new(), is_open: false,
            is_flat: false, content_sortable: true, supports_collapsing: true,
            should_be_collapsed: None, should_be_active: None, is_active: false,
            is_filtered_visible: true, renaming: false, depth: 0, actions: Vec::new() }
    }
    pub fn add_tree_item(&mut self, mut item: AbstractTreeViewItem) -> &mut AbstractTreeViewItem {
        item.depth = self.depth + 1;
        item.set_depth_recursive();
        self.children.push(item);
        self.children.last_mut().unwrap()
    }
    fn set_depth_recursive(&mut self) {
        for c in &mut self.children { c.depth = self.depth + 1; c.set_depth_recursive(); }
    }
    pub fn is_content_sortable(&self) -> bool { self.content_sortable }
    pub fn label(&self) -> &str { &self.label }
    pub fn debug_name(&self) -> Option<String> { Some(self.label.clone()) }
    pub fn is_collapsible(&self) -> bool { self.supports_collapsing && !self.children.is_empty() }
    pub fn is_collapsed(&self) -> bool {
        self.should_be_collapsed.unwrap_or(!self.is_open)
    }
    pub fn set_collapsed(&mut self, collapsed: bool) -> bool {
        if !self.is_collapsible() && collapsed { return false; }
        let was = self.is_collapsed();
        self.is_open = !collapsed;
        self.should_be_collapsed = None;
        was != collapsed
    }
    pub fn toggle_collapsed(&mut self) -> bool {
        let target = !self.is_collapsed();
        self.set_collapsed(target)
    }
    pub fn toggle_collapsed_from_view(&mut self) {
        if self.toggle_collapsed() {
            let collapsed = self.is_collapsed();
            self.actions.push(TreeAction::CollapseChanged { label: self.label.clone(), collapsed });
        }
    }
    pub fn uncollapse_by_default(&mut self) { self.is_open = true; }
    pub fn begin_renaming(&mut self) {
        self.renaming = true;
        self.actions.push(TreeAction::BeginRenaming { label: self.label.clone() });
    }
    pub fn rename(&mut self, new_name: &str) -> bool {
        if new_name.is_empty() { return false; }
        self.label = new_name.into();
        self.renaming = false;
        true
    }
    pub fn get_rename_string(&self) -> &str { &self.label }
    pub fn count_parents(&self) -> usize { self.depth }
    pub fn get_child(&self) -> Option<&AbstractTreeViewItem> { self.children.first() }
    pub fn has_active_child(&self) -> bool {
        self.children.iter().any(|c| c.is_active || c.has_active_child())
    }
    pub fn matches_single(&self, other: &AbstractTreeViewItem) -> bool { self.label == other.label }
    pub fn matches(&self, other: &AbstractTreeViewItem) -> bool {
        self.depth == other.depth && self.matches_single(other)
    }
    /// Carry persistent state (open/active) over from the old item.
    pub fn update_from_old(&mut self, old: &AbstractTreeViewItem) {
        self.is_open = old.is_open;
        self.is_active = old.is_active;
    }
    pub fn should_be_filtered_visible(&self, filter: &str) -> bool {
        filter.is_empty()
            || self.label.to_lowercase().contains(&filter.to_lowercase())
            || self.children.iter().any(|c| c.should_be_filtered_visible(filter))
    }
    pub fn on_filter(&mut self, filter: &str) {
        self.is_filtered_visible = self.should_be_filtered_visible(filter);
        for c in &mut self.children { c.on_filter(filter); }
    }
    pub fn ensure_parents_uncollapsed(&mut self) {
        // Parents are ancestors in the owning tree; the view drives this
        // via paths. Here: open self so descendants become visible.
        self.is_open = true;
    }
    pub fn indent_width(&self, indent_scale: f32, unit_x: i32) -> i32 {
        (self.depth as f32 * indent_scale * unit_x as f32 * 0.6) as i32
    }
    pub fn build_row(&mut self) {
        self.actions.push(TreeAction::AddTreerowButton { label: self.label.clone() });
        if self.is_collapsible() {
            self.actions.push(TreeAction::AddCollapseChevron {
                label: self.label.clone(), collapsed: self.is_collapsed() });
        }
        self.actions.push(TreeAction::BuildRow { label: self.label.clone() });
    }
    pub fn create_drop_target(&self, behavior: DropBehavior) -> TreeViewItemDropTarget {
        TreeViewItemDropTarget { item_label: self.label.clone(), behavior }
    }
    pub fn sort_alpha(&mut self) {
        if !self.content_sortable { return; }
        self.children.sort_by(|a, b| a.label.to_lowercase().cmp(&b.label.to_lowercase()));
        for c in &mut self.children { c.sort_alpha(); }
    }
    pub fn foreach_sort_invert(&mut self, order: TreeViewSortOrder, is_root: bool) {
        let invert = match order {
            TreeViewSortOrder::None => false,
            TreeViewSortOrder::InvertRoot => is_root,
            TreeViewSortOrder::InvertNested => !is_root,
        };
        if invert { self.children.reverse(); }
        for c in &mut self.children { c.foreach_sort_invert(order, false); }
    }
    fn collect<'a>(&'a self, options: IterOptions, out: &mut Vec<&'a AbstractTreeViewItem>) {
        for c in &self.children {
            if options.contains(IterOptions::SKIP_FILTERED) && !c.is_filtered_visible { continue; }
            out.push(c);
            if options.contains(IterOptions::SKIP_COLLAPSED) && c.is_collapsed() { continue; }
            c.collect(options, out);
        }
    }
    pub fn count_visible_descendants(&self) -> usize {
        let mut out = Vec::new();
        self.collect(IterOptions::SKIP_COLLAPSED | IterOptions::SKIP_FILTERED, &mut out);
        out.len()
    }
}

/// The tree view itself: root container plus view state.
#[derive(Clone, Debug)]
pub struct AbstractTreeView {
    pub root: AbstractTreeViewItem,
    pub custom_height: Option<i32>,
    pub scroll_value: i32,
    pub row_height: i32,
    pub height_scale: f32,
    pub row_padding: i32,
    pub indent_scale: f32,
    pub default_rows: i32,
    pub last_tot_items: i32,
    pub scroll_active_into_view_on_draw: bool,
    pub show_display_options: bool,
    pub invert_search_filter: bool,
    pub search_string: String,
    pub sort_alpha_enabled: bool,
    pub invert_sort_type: TreeViewSortOrder,
    pub actions: Vec<TreeAction>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiViewState { pub scroll_offset: i32, pub custom_height: Option<i32> }

impl Default for AbstractTreeView {
    fn default() -> Self {
        Self { root: AbstractTreeViewItem::new(""), custom_height: None, scroll_value: 0,
            row_height: 20, height_scale: 1.0, row_padding: 2, indent_scale: 1.0,
            default_rows: 0, last_tot_items: 0, scroll_active_into_view_on_draw: false,
            show_display_options: false, invert_search_filter: false, search_string: String::new(),
            sort_alpha_enabled: false, invert_sort_type: TreeViewSortOrder::None, actions: Vec::new() }
    }
}

impl AbstractTreeView {
    pub fn add_tree_item(&mut self, item: AbstractTreeViewItem) -> &mut AbstractTreeViewItem {
        item_depth_fix(&mut self.root);
        self.root.add_tree_item(item)
    }
    pub fn set_default_rows(&mut self, rows: i32) { self.default_rows = rows.max(0); }
    pub fn set_row_height(&mut self, h: i32) { self.row_height = h.max(1); }
    pub fn row_height(&self) -> i32 { self.row_height }
    pub fn set_row_scale_y(&mut self, s: f32) { self.height_scale = s.max(0.01); }
    pub fn row_scale_y(&self) -> f32 { self.height_scale }
    pub fn set_row_padding(&mut self, p: i32) { self.row_padding = p.max(0); }
    pub fn set_indent_scale(&mut self, s: f32) { self.indent_scale = s; }
    pub fn indent_scale(&self) -> f32 { self.indent_scale }
    pub fn unpadded_item_height(&self) -> i32 { (self.row_height as f32 * self.height_scale) as i32 }
    pub fn padded_item_height(&self) -> i32 { self.unpadded_item_height() + self.row_padding }
    pub fn invert_sort_type_get(&self) -> TreeViewSortOrder { self.invert_sort_type }
    pub fn supports_scrolling(&self) -> bool { true }
    pub fn is_fully_visible(&self) -> bool {
        self.tot_visible_row_count().map_or(true, |n| n as i32 <= self.default_rows.max(n as i32))
    }
    pub fn foreach_item(&self, options: IterOptions) -> Vec<&AbstractTreeViewItem> {
        let mut out = Vec::new();
        self.root.collect(options, &mut out);
        out
    }
    pub fn foreach_root_item(&self) -> &[AbstractTreeViewItem] { &self.root.children }
    pub fn tot_visible_row_count(&self) -> Option<usize> {
        Some(self.foreach_item(IterOptions::SKIP_COLLAPSED | IterOptions::SKIP_FILTERED).len())
    }
    pub fn scroll(&mut self, direction: ViewScrollDirection) {
        let max = self.tot_visible_row_count().unwrap_or(0) as i32;
        self.scroll_value = match direction {
            ViewScrollDirection::Up => (self.scroll_value - 1).max(0),
            ViewScrollDirection::Down => (self.scroll_value + 1).min(max.saturating_sub(1).max(0)),
        };
    }
    pub fn page_scroll(&mut self, direction: PageScrollDirection) {
        let page = self.default_rows.max(1);
        for _ in 0..page {
            self.scroll(match direction { PageScrollDirection::Up => ViewScrollDirection::Up,
                                          PageScrollDirection::Down => ViewScrollDirection::Down });
        }
    }
    pub fn scroll_active_into_view(&mut self, center: bool) {
        let items = self.foreach_item(IterOptions::SKIP_COLLAPSED | IterOptions::SKIP_FILTERED);
        if let Some(idx) = items.iter().position(|i| i.is_active) {
            self.scroll_value = if center {
                (idx as i32 - self.default_rows / 2).max(0)
            } else if (idx as i32) < self.scroll_value {
                idx as i32
            } else if idx as i32 >= self.scroll_value + self.default_rows.max(1) {
                idx as i32 - self.default_rows.max(1) + 1
            } else { self.scroll_value };
        }
        self.scroll_active_into_view_on_draw = false;
    }
    pub fn persistent_state(&self) -> Option<UiViewState> {
        Some(UiViewState { scroll_offset: self.scroll_value, custom_height: self.custom_height })
    }
    pub fn persistent_state_apply(&mut self, state: &UiViewState) {
        self.scroll_value = state.scroll_offset;
        self.custom_height = state.custom_height;
    }
    pub fn sort_inverted(&mut self) {
        let order = self.invert_sort_type;
        self.root.foreach_sort_invert(order, true);
    }
    pub fn apply_sort_and_filter(&mut self) {
        if self.sort_alpha_enabled { self.root.sort_alpha(); }
        self.sort_inverted();
        let filter = self.search_string.clone();
        for c in &mut self.root.children { c.on_filter(&filter); }
        if self.invert_search_filter {
            fn invert(item: &mut AbstractTreeViewItem) {
                item.is_filtered_visible = !item.is_filtered_visible;
                for c in &mut item.children { invert(c); }
            }
            for c in &mut self.root.children { invert(c); }
        }
        self.last_tot_items = self.tot_visible_row_count().unwrap_or(0) as i32;
    }
    pub fn find_active_or_visible_item(&self) -> Option<&AbstractTreeViewItem> {
        let items = self.foreach_item(IterOptions::SKIP_COLLAPSED | IterOptions::SKIP_FILTERED);
        items.iter().find(|i| i.is_active).copied().or_else(|| items.first().copied())
    }
    /// Keyboard navigation over the visible flattened list.
    pub fn navigate(&self, from_label: &str, delta: i32) -> Option<String> {
        let items = self.foreach_item(IterOptions::SKIP_COLLAPSED | IterOptions::SKIP_FILTERED);
        let idx = items.iter().position(|i| i.label == from_label)? as i32;
        let next = (idx + delta).clamp(0, items.len().saturating_sub(1) as i32);
        items.get(next as usize).map(|i| i.label.clone())
    }
    pub fn navigate_down(&self, from: &str) -> Option<String> { self.navigate(from, 1) }
    pub fn navigate_up(&self, from: &str) -> Option<String> { self.navigate(from, -1) }
    /// Left collapses (or goes to parent), right expands — label-level model.
    pub fn navigate_left(&mut self, from: &str) -> Option<String> {
        fn find<'a>(item: &'a mut AbstractTreeViewItem, label: &str)
            -> Option<&'a mut AbstractTreeViewItem> {
            if item.label == label { return Some(item); }
            for c in &mut item.children { if let Some(f) = find(c, label) { return Some(f); } }
            None
        }
        let item = find(&mut self.root, from)?;
        if item.is_collapsible() && !item.is_collapsed() {
            item.set_collapsed(true);
            Some(from.to_string())
        } else { None }
    }
    pub fn navigate_right(&mut self, from: &str) -> Option<String> {
        fn find<'a>(item: &'a mut AbstractTreeViewItem, label: &str)
            -> Option<&'a mut AbstractTreeViewItem> {
            if item.label == label { return Some(item); }
            for c in &mut item.children { if let Some(f) = find(c, label) { return Some(f); } }
            None
        }
        let item = find(&mut self.root, from)?;
        if item.is_collapsible() && item.is_collapsed() {
            item.set_collapsed(false);
            Some(from.to_string())
        } else {
            item.children.first().map(|c| c.label.clone())
        }
    }
    /// Hierarchy line segments as (x, y0, y1) in row units.
    pub fn hierarchy_lines(&self) -> Vec<(i32, i32, i32)> {
        let items = self.foreach_item(IterOptions::SKIP_COLLAPSED | IterOptions::SKIP_FILTERED);
        let mut lines = Vec::new();
        for (row, item) in items.iter().enumerate() {
            if item.depth > 0 {
                lines.push((item.indent_width(self.indent_scale, 20), row as i32, row as i32 + 1));
            }
        }
        lines
    }
    pub fn draw_hierarchy_lines(&mut self) {
        let n = self.hierarchy_lines().len();
        self.actions.push(TreeAction::DrawHierarchyLines { segments: n });
    }
    pub fn draw_overlays(&mut self) { self.actions.push(TreeAction::DrawOverlays); }
    /// Rebuild matching: carry open/active state from the old tree.
    pub fn update_children_from_old(&mut self, old: &AbstractTreeView) {
        fn rec(new: &mut [AbstractTreeViewItem], old: &[AbstractTreeViewItem]) {
            for n in new.iter_mut() {
                if let Some(o) = old.iter().find(|o| n.matches_single(o)) {
                    n.update_from_old(o);
                    rec(&mut n.children, &o.children);
                }
            }
        }
        rec(&mut self.root.children, &old.root.children);
    }
}

fn item_depth_fix(root: &mut AbstractTreeViewItem) { root.depth = 0; }

/// Label + icon item with activate/active callbacks (recorded).
#[derive(Clone, Debug)]
pub struct BasicTreeViewItem {
    pub item: AbstractTreeViewItem,
    pub has_activate_fn: bool,
    pub has_is_active_fn: bool,
}
impl BasicTreeViewItem {
    pub fn new(label: &str, icon: i32) -> Self {
        let mut item = AbstractTreeViewItem::new(label);
        item.icon = icon;
        Self { item, has_activate_fn: false, has_is_active_fn: false }
    }
    pub fn add_label(&mut self, label_override: &str) {
        let label = if label_override.is_empty() { self.item.label.clone() }
                    else { label_override.to_string() };
        self.item.actions.push(TreeAction::AddLabel { label, icon: self.item.icon });
    }
    pub fn build_row(&mut self) { self.item.build_row(); self.add_label(""); }
    pub fn set_on_activate_fn(&mut self) { self.has_activate_fn = true; }
    pub fn set_is_active_fn(&mut self) { self.has_is_active_fn = true; }
    pub fn should_be_active(&self) -> Option<bool> { self.item.should_be_active }
    pub fn on_activate(&mut self) {
        self.item.is_active = true;
        self.item.actions.push(TreeAction::Activated { label: self.item.label.clone() });
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeViewItemDropTarget { pub item_label: String, pub behavior: DropBehavior }
impl TreeViewItemDropTarget {
    pub fn new(item_label: &str, behavior: DropBehavior) -> Self {
        Self { item_label: item_label.into(), behavior }
    }
    /// Choose drop location from the cursor's vertical fraction in the row.
    pub fn choose_drop_location(&self, row_fraction: f32) -> Option<DropLocation> {
        match self.behavior {
            DropBehavior::Insert => Some(DropLocation::Into),
            DropBehavior::Reorder => Some(if row_fraction < 0.25 { DropLocation::Before }
                                          else if row_fraction > 0.75 { DropLocation::After }
                                          else { DropLocation::Into }),
        }
    }
}

pub struct TreeViewBuilder;
impl TreeViewBuilder {
    pub fn build_tree_view(view: &mut AbstractTreeView, add_box: bool) -> Vec<TreeAction> {
        view.apply_sort_and_filter();
        Self::ensure_min_rows_items(view);
        let mut actions = Vec::new();
        if add_box { actions.push(TreeAction::DrawOverlays); }
        fn rows(item: &mut AbstractTreeViewItem, actions: &mut Vec<TreeAction>) {
            for c in &mut item.children {
                c.build_row();
                actions.append(&mut c.actions);
                if !c.is_collapsed() { rows(c, actions); }
            }
        }
        rows(&mut view.root, &mut actions);
        actions
    }
    fn ensure_min_rows_items(view: &mut AbstractTreeView) {
        let visible = view.tot_visible_row_count().unwrap_or(0) as i32;
        if visible < view.default_rows {
            view.actions.push(TreeAction::EnsureMinRows {
                added: (view.default_rows - visible) as usize });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tree() -> AbstractTreeView {
        let mut v = AbstractTreeView::default();
        let mut a = AbstractTreeViewItem::new("Alpha");
        a.uncollapse_by_default();
        a.add_tree_item(AbstractTreeViewItem::new("Beta"));
        a.add_tree_item(AbstractTreeViewItem::new("Apple"));
        v.add_tree_item(a);
        v.add_tree_item(AbstractTreeViewItem::new("Gamma"));
        v
    }
    #[test]
    fn iteration_sort_filter() {
        let mut v = tree();
        assert_eq!(v.tot_visible_row_count(), Some(4));
        v.sort_alpha_enabled = true;
        v.apply_sort_and_filter();
        let labels: Vec<_> = v.foreach_item(IterOptions::SKIP_COLLAPSED)
            .iter().map(|i| i.label.as_str()).collect();
        assert_eq!(labels, ["Alpha", "Apple", "Beta", "Gamma"]);
        v.search_string = "app".into();
        v.apply_sort_and_filter();
        assert!(v.root.children[0].should_be_filtered_visible("app"));
    }
    #[test]
    fn collapse_and_navigation() {
        let mut v = tree();
        assert_eq!(v.navigate_down("Alpha").as_deref(), Some("Beta"));
        assert_eq!(v.navigate_left("Alpha").as_deref(), Some("Alpha"));
        assert_eq!(v.tot_visible_row_count(), Some(2));
        assert_eq!(v.navigate_right("Alpha").as_deref(), Some("Alpha"));
        assert_eq!(v.tot_visible_row_count(), Some(4));
    }
    #[test]
    fn metrics_and_drop() {
        let mut v = tree();
        v.set_row_height(24); v.set_row_scale_y(1.5); v.set_row_padding(4);
        assert_eq!(v.unpadded_item_height(), 36);
        assert_eq!(v.padded_item_height(), 40);
        let dt = TreeViewItemDropTarget::new("Alpha", DropBehavior::Reorder);
        assert_eq!(dt.choose_drop_location(0.1), Some(DropLocation::Before));
        assert_eq!(dt.choose_drop_location(0.5), Some(DropLocation::Into));
    }
}
