//! Grid view: tile layout over the abstract view — tile sizing,
//! columns-per-row computation, 2D keyboard navigation, scrolling and
//! page scrolling, item filtering counts, reconstruction matching,
//! grid drop targets, the layout builder, and preview grid items.
//! Tile geometry/navigation is real; button creation and drawing are
//! recorded as actions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/UI_grid_view.hh";
pub const ORIGINAL_LINES: u32 = 271;
pub const STATUS: &str = "written-partial: tile button creation/drawing recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageScrollDirection { Up, Down }

#[derive(Clone, Debug, PartialEq)]
pub enum GridAction {
    BuildGridTile { identifier: String },
    BuildGridTileButton { identifier: String, hide_label: bool },
    Activate { identifier: String },
    Drop { identifier: String },
    ScrollActiveIntoView { center: bool },
    PageScroll { direction: PageScrollDirection },
}

#[derive(Clone, Debug)]
pub struct GridViewItem {
    pub identifier: String,
    pub label: String,
    pub is_active: bool,
    pub is_selected: bool,
    pub is_filtered_visible: bool,
    pub preview_icon_id: i32,
    pub hide_label: bool,
}
impl GridViewItem {
    pub fn new(identifier: &str, label: &str) -> Self {
        Self { identifier: identifier.into(), label: label.into(),
            is_active: false, is_selected: false, is_filtered_visible: true,
            preview_icon_id: 0, hide_label: false }
    }
    pub fn build_grid_tile(&self) -> GridAction {
        GridAction::BuildGridTile { identifier: self.identifier.clone() }
    }
    pub fn add_grid_tile_button(&self) -> GridAction {
        GridAction::BuildGridTileButton {
            identifier: self.identifier.clone(), hide_label: self.hide_label }
    }
    pub fn create_drop_target(&self) -> GridDropTarget {
        GridDropTarget { identifier: Some(self.identifier.clone()) }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct GridViewStyle {
    pub tile_width: i32,
    pub tile_height: i32,
}
impl GridViewStyle {
    pub fn new(width: i32, height: i32) -> Self {
        Self { tile_width: width.max(1), tile_height: height.max(1) }
    }
}
impl Default for GridViewStyle {
    fn default() -> Self { Self::new(80, 80) }
}

#[derive(Clone, Debug, Default)]
pub struct GridDropTarget {
    pub identifier: Option<String>,
}
impl GridDropTarget {
    pub fn apply_drop(&self) -> Option<GridAction> {
        self.identifier.clone().map(|identifier| GridAction::Drop { identifier })
    }
}

#[derive(Clone, Debug)]
pub struct AbstractGridView {
    pub items: Vec<GridViewItem>,
    pub style: GridViewStyle,
    pub cols_per_row: i32,
    pub view_width: i32,
    pub view_height: i32,
    pub scroll_offset: i32,
    pub scroll_active_into_view_on_draw: bool,
}
impl Default for AbstractGridView {
    fn default() -> Self {
        Self { items: Vec::new(), style: GridViewStyle::default(),
            cols_per_row: 1, view_width: 0, view_height: 0,
            scroll_offset: 0, scroll_active_into_view_on_draw: false }
    }
}
impl AbstractGridView {
    pub fn new() -> Self { Self::default() }
    pub fn add_item(&mut self, item: GridViewItem) -> usize {
        self.items.push(item);
        self.items.len() - 1
    }
    pub fn item_count(&self) -> usize { self.items.len() }
    pub fn item_count_filtered(&self) -> usize {
        self.items.iter().filter(|i| i.is_filtered_visible).count()
    }
    pub fn visible_items(&self) -> Vec<&GridViewItem> {
        self.items.iter().filter(|i| i.is_filtered_visible).collect()
    }
    pub fn foreach_item(&self, mut f: impl FnMut(&GridViewItem)) {
        for item in &self.items { f(item); }
    }
    pub fn foreach_filtered_item(&self, mut f: impl FnMut(&GridViewItem)) {
        for item in self.visible_items() { f(item); }
    }

    pub fn set_tile_size(&mut self, tile_width: i32, tile_height: i32) {
        self.style = GridViewStyle::new(tile_width, tile_height);
        self.update_cols();
    }
    pub fn set_view_size(&mut self, width: i32, height: i32) {
        self.view_width = width.max(0);
        self.view_height = height.max(0);
        self.update_cols();
    }
    fn update_cols(&mut self) {
        self.cols_per_row = (self.view_width / self.style.tile_width.max(1)).max(1);
    }
    pub fn rows(&self) -> i32 {
        let count = self.item_count_filtered() as i32;
        if count == 0 { return 0; }
        (count + self.cols_per_row - 1) / self.cols_per_row
    }
    pub fn content_height(&self) -> i32 {
        self.rows() * self.style.tile_height
    }
    pub fn max_scroll(&self) -> i32 {
        (self.content_height() - self.view_height).max(0)
    }
    /// Tile rectangle (x, y, w, h) for a visible-item index.
    pub fn tile_rect(&self, visible_index: usize) -> (i32, i32, i32, i32) {
        let cols = self.cols_per_row.max(1) as usize;
        let col = (visible_index % cols) as i32;
        let row = (visible_index / cols) as i32;
        (col * self.style.tile_width,
         row * self.style.tile_height - self.scroll_offset,
         self.style.tile_width, self.style.tile_height)
    }

    pub fn find_active_or_visible_item(&self) -> Option<&GridViewItem> {
        self.items.iter().find(|i| i.is_active && i.is_filtered_visible)
            .or_else(|| self.items.iter().find(|i| i.is_filtered_visible))
    }
    fn visible_index_of(&self, identifier: &str) -> Option<usize> {
        self.visible_items().iter().position(|i| i.identifier == identifier)
    }
    fn navigate(&self, from: Option<&str>, delta: i32) -> Option<String> {
        let visible = self.visible_items();
        if visible.is_empty() { return None; }
        let current = from
            .and_then(|id| visible.iter().position(|i| i.identifier == id))
            .unwrap_or(0) as i32;
        let next = (current + delta).clamp(0, visible.len() as i32 - 1);
        Some(visible[next as usize].identifier.clone())
    }
    pub fn navigate_left(&self, from: Option<&str>) -> Option<String> {
        self.navigate(from, -1)
    }
    pub fn navigate_right(&self, from: Option<&str>) -> Option<String> {
        self.navigate(from, 1)
    }
    pub fn navigate_up(&self, from: Option<&str>) -> Option<String> {
        self.navigate(from, -self.cols_per_row.max(1))
    }
    pub fn navigate_down(&self, from: Option<&str>) -> Option<String> {
        self.navigate(from, self.cols_per_row.max(1))
    }

    pub fn scroll_active_into_view(&mut self, center: bool) -> GridAction {
        if let Some(active) = self.items.iter()
            .find(|i| i.is_active && i.is_filtered_visible) {
            if let Some(index) = self.visible_index_of(&active.identifier.clone()) {
                let row = (index as i32) / self.cols_per_row.max(1);
                let tile_top = row * self.style.tile_height;
                if center {
                    self.scroll_offset = tile_top
                        - (self.view_height - self.style.tile_height) / 2;
                } else if tile_top < self.scroll_offset {
                    self.scroll_offset = tile_top;
                } else if tile_top + self.style.tile_height
                    > self.scroll_offset + self.view_height {
                    self.scroll_offset = tile_top + self.style.tile_height
                        - self.view_height;
                }
                self.scroll_offset = self.scroll_offset.clamp(0, self.max_scroll());
            }
        }
        self.scroll_active_into_view_on_draw = false;
        GridAction::ScrollActiveIntoView { center }
    }
    pub fn page_scroll(&mut self, direction: PageScrollDirection) -> GridAction {
        let page = self.view_height.max(self.style.tile_height);
        self.scroll_offset = match direction {
            PageScrollDirection::Up => self.scroll_offset - page,
            PageScrollDirection::Down => self.scroll_offset + page,
        }.clamp(0, self.max_scroll());
        GridAction::PageScroll { direction }
    }

    pub fn find_matching_item<'a>(&'a self, item_to_match: &GridViewItem)
                                  -> Option<&'a GridViewItem> {
        self.items.iter().find(|i| i.identifier == item_to_match.identifier)
    }
    pub fn update_children_from_old(&mut self, old: &AbstractGridView) {
        for item in &mut self.items {
            if let Some(old_item) = old.items.iter()
                .find(|i| i.identifier == item.identifier) {
                item.is_active = old_item.is_active;
                item.is_selected = old_item.is_selected;
            }
        }
        self.scroll_offset = old.scroll_offset.clamp(0, self.max_scroll());
    }
    pub fn activate(&mut self, identifier: &str) -> Vec<GridAction> {
        let mut actions = Vec::new();
        for item in &mut self.items {
            item.is_active = item.identifier == identifier;
        }
        if self.items.iter().any(|i| i.is_active) {
            actions.push(GridAction::Activate { identifier: identifier.into() });
        }
        actions
    }
}

/// Layout builder: emits tile actions row by row for visible items.
#[derive(Clone, Debug, Default)]
pub struct GridViewBuilder {
    pub built_rows: i32,
}
impl GridViewBuilder {
    pub fn build_grid_view(&mut self, view: &AbstractGridView) -> Vec<GridAction> {
        self.built_rows = view.rows();
        view.visible_items().iter()
            .map(|item| item.add_grid_tile_button())
            .collect()
    }
}

/// Preview tile with icon, label and activate/active callbacks
/// (recorded by name).
#[derive(Clone, Debug)]
pub struct PreviewGridItem {
    pub item: GridViewItem,
    pub on_activate_fn: Option<String>,
    pub is_active_fn: Option<String>,
}
impl PreviewGridItem {
    pub fn new(identifier: &str, label: &str, preview_icon_id: i32) -> Self {
        let mut item = GridViewItem::new(identifier, label);
        item.preview_icon_id = preview_icon_id;
        Self { item, on_activate_fn: None, is_active_fn: None }
    }
    pub fn set_on_activate_fn(&mut self, name: &str) {
        self.on_activate_fn = Some(name.into());
    }
    pub fn set_is_active_fn(&mut self, name: &str) {
        self.is_active_fn = Some(name.into());
    }
    pub fn hide_label(&mut self) { self.item.hide_label = true; }
    pub fn build_grid_tile(&self) -> GridAction { self.item.build_grid_tile() }
    pub fn build_grid_tile_button(&self) -> GridAction {
        self.item.add_grid_tile_button()
    }
    pub fn on_activate(&mut self) -> GridAction {
        self.item.is_active = true;
        GridAction::Activate { identifier: self.item.identifier.clone() }
    }
    pub fn should_be_active(&self, external_state: bool) -> bool {
        if self.is_active_fn.is_some() { external_state }
        else { self.item.is_active }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn grid() -> AbstractGridView {
        let mut view = AbstractGridView::new();
        view.set_tile_size(50, 50);
        view.set_view_size(150, 100);
        for i in 0..7 {
            view.add_item(GridViewItem::new(&format!("item{i}"),
                &format!("Item {i}")));
        }
        view
    }
    #[test]
    fn layout_and_navigation() {
        let view = grid();
        assert_eq!(view.cols_per_row, 3);
        assert_eq!(view.rows(), 3);
        assert_eq!(view.tile_rect(4), (50, 50, 50, 50));
        assert_eq!(view.navigate_down(Some("item1")).as_deref(), Some("item4"));
        assert_eq!(view.navigate_up(Some("item4")).as_deref(), Some("item1"));
        assert_eq!(view.navigate_right(Some("item6")).as_deref(), Some("item6"));
    }
    #[test]
    fn scroll_and_builder() {
        let mut view = grid();
        view.activate("item6");
        view.scroll_active_into_view(false);
        assert_eq!(view.scroll_offset, 50);
        let mut builder = GridViewBuilder::default();
        let actions = builder.build_grid_view(&view);
        assert_eq!(actions.len(), 7);
        assert_eq!(builder.built_rows, 3);
        view.page_scroll(PageScrollDirection::Up);
        assert_eq!(view.scroll_offset, 0);
    }
}
