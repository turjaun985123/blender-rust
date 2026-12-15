// Abstract view framework: the item/view base behaviour shared by
// tree and grid views — activation, selection (incl. multiselect),
// filtering/search highlight, renaming, hover/interaction flags,
// drag controllers, drop targets, persistent state, navigation and
// scrolling contracts, and reconstruction from the previous view.
// Items are stand-in records; state logic is real, drawing and
// operator execution are recorded as actions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/UI_abstract_view.hh";
pub const ORIGINAL_LINES: u32 = 495;
pub const STATUS: &str = "written-partial: button creation/drawing and drag execution recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewScrollDirection { Up, Down }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageScrollDirection { Up, Down }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl Rcti {
    pub fn width(&self) -> i32 { self.xmax - self.xmin }
    pub fn height(&self) -> i32 { self.ymax - self.ymin }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.xmin && x <= self.xmax && y >= self.ymin && y <= self.ymax
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ViewAction {
    Activate { identifier: String },
    Deactivate { identifier: String },
    SetSelected { identifier: String, select: bool },
    Rename { identifier: String, new_name: String },
    BeginDrag { identifier: String },
    Drop { identifier: String },
    Scroll { direction: ViewScrollDirection },
    PageScroll { direction: PageScrollDirection },
    ScrollActiveIntoView { center: bool },
    DrawOverlays,
    ContextMenu { identifier: String },
    ChangeStateDelayed,
}

#[derive(Clone, Debug)]
pub struct AbstractViewItem {
    pub identifier: String,
    pub label: String,
    pub is_activatable: bool,
    pub is_interactive: bool,
    pub is_hovered: bool,
    pub is_active: bool,
    pub is_selected: bool,
    pub is_renaming: bool,
    pub is_highlighted_search: bool,
    pub is_filtered_visible: bool,
    pub is_always_collapsible: bool,
    pub select_on_click: bool,
    pub reactivate_on_click: bool,
    pub activate_for_context_menu: bool,
    pub supports_renaming: bool,
    pub bounds: Option<Rcti>,
}
impl AbstractViewItem {
    pub fn new(identifier: &str, label: &str) -> Self {
        Self { identifier: identifier.into(), label: label.into(),
            is_activatable: true, is_interactive: true, is_hovered: false,
            is_active: false, is_selected: false, is_renaming: false,
            is_highlighted_search: false, is_filtered_visible: true,
            is_always_collapsible: false, select_on_click: false,
            reactivate_on_click: false, activate_for_context_menu: false,
            supports_renaming: false, bounds: None }
    }
    pub fn disable_interaction(&mut self) { self.is_interactive = false; }
    pub fn disable_activatable(&mut self) { self.is_activatable = false; }
    pub fn select_on_click_set(&mut self) { self.select_on_click = true; }
    pub fn always_reactivate_on_click(&mut self) {
        self.reactivate_on_click = true;
    }
    pub fn activate_for_context_menu_set(&mut self) {
        self.activate_for_context_menu = true;
    }
    pub fn debug_name(&self) -> String {
        format!("{} ({})", self.label, self.identifier)
    }
    /// Whether a click should (re)activate this item.
    pub fn click_activates(&self) -> bool {
        self.is_interactive && self.is_activatable
            && (!self.is_active || self.reactivate_on_click)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewState {
    pub active_identifier: Option<String>,
    pub selected_identifiers: Vec<String>,
    pub scroll_offset: i32,
}

#[derive(Clone, Debug, Default)]
pub struct AbstractView {
    pub items: Vec<AbstractViewItem>,
    pub is_reconstructed: bool,
    pub rename_buffer: Option<String>,
    pub prev_filter_string: String,
    pub needs_filtering: bool,
    pub bounds: Option<Rcti>,
    pub context_menu_title: String,
    pub popup_keep_open: bool,
    pub is_multiselect_supported: bool,
    pub scroll_offset: i32,
    pub view_height: i32,
    pub item_height: i32,
}
impl AbstractView {
    pub fn new() -> Self {
        Self { needs_filtering: true, item_height: 20, ..Default::default() }
    }
    pub fn register_item(&mut self, item: AbstractViewItem) -> usize {
        self.items.push(item);
        self.items.len() - 1
    }
    pub fn item_count(&self) -> usize { self.items.len() }
    pub fn visible_items(&self) -> Vec<&AbstractViewItem> {
        self.items.iter().filter(|i| i.is_filtered_visible).collect()
    }
    pub fn find_item(&self, identifier: &str) -> Option<&AbstractViewItem> {
        self.items.iter().find(|i| i.identifier == identifier)
    }
    pub fn active_item(&self) -> Option<&AbstractViewItem> {
        self.items.iter().find(|i| i.is_active)
    }
    pub fn find_active_or_visible_item(&self) -> Option<&AbstractViewItem> {
        self.active_item()
            .filter(|i| i.is_filtered_visible)
            .or_else(|| self.items.iter().find(|i| i.is_filtered_visible))
    }

    /// Activate one item, deactivating the previous active item.
    pub fn activate(&mut self, identifier: &str) -> Vec<ViewAction> {
        let mut actions = Vec::new();
        let Some(pos) = self.items.iter().position(|i| i.identifier == identifier)
        else { return actions };
        if !self.items[pos].is_activatable || !self.items[pos].is_interactive {
            return actions;
        }
        for item in &mut self.items {
            if item.is_active && item.identifier != identifier {
                item.is_active = false;
                actions.push(ViewAction::Deactivate {
                    identifier: item.identifier.clone() });
            }
        }
        let item = &mut self.items[pos];
        if !item.is_active || item.reactivate_on_click {
            item.is_active = true;
            actions.push(ViewAction::Activate {
                identifier: identifier.into() });
        }
        if self.items[pos].select_on_click {
            actions.extend(self.set_selected(identifier, true));
        }
        actions
    }
    pub fn activate_for_context_menu(&mut self, identifier: &str) -> Vec<ViewAction> {
        let mut actions = Vec::new();
        if self.find_item(identifier)
            .map(|i| i.activate_for_context_menu).unwrap_or(false) {
            actions.extend(self.activate(identifier));
        }
        actions.push(ViewAction::ContextMenu { identifier: identifier.into() });
        actions
    }
    pub fn deactivate(&mut self, identifier: &str) -> Vec<ViewAction> {
        match self.items.iter_mut().find(|i| i.identifier == identifier) {
            Some(item) if item.is_active => {
                item.is_active = false;
                vec![ViewAction::Deactivate { identifier: identifier.into() }]
            }
            _ => Vec::new(),
        }
    }
    pub fn set_selected(&mut self, identifier: &str, select: bool) -> Vec<ViewAction> {
        if select && !self.is_multiselect_supported {
            for item in &mut self.items {
                if item.identifier != identifier {
                    item.is_selected = false;
                }
            }
        }
        match self.items.iter_mut().find(|i| i.identifier == identifier) {
            Some(item) if item.is_selected != select => {
                item.is_selected = select;
                vec![ViewAction::SetSelected {
                    identifier: identifier.into(), select }]
            }
            _ => Vec::new(),
        }
    }
    pub fn allow_multiselect_items(&mut self) {
        self.is_multiselect_supported = true;
    }
    pub fn selected_identifiers(&self) -> Vec<String> {
        self.items.iter().filter(|i| i.is_selected)
            .map(|i| i.identifier.clone()).collect()
    }

    /// Apply a filter string: matching items stay visible and are
    /// search-highlighted; empty filter shows everything.
    pub fn filter(&mut self, filter_str: Option<&str>) {
        let filter = filter_str.unwrap_or("");
        if filter == self.prev_filter_string && !self.needs_filtering {
            return;
        }
        self.prev_filter_string = filter.to_string();
        self.needs_filtering = false;
        let needle = filter.to_ascii_lowercase();
        for item in &mut self.items {
            if needle.is_empty() {
                item.is_filtered_visible = true;
                item.is_highlighted_search = false;
            } else {
                let matches = item.label.to_ascii_lowercase().contains(&needle)
                    || item.identifier.to_ascii_lowercase().contains(&needle);
                item.is_filtered_visible = matches;
                item.is_highlighted_search = matches;
            }
        }
    }
    pub fn begin_filtering(&self) -> bool { self.needs_filtering }
    pub fn clear_search_highlight(&mut self) {
        for item in &mut self.items {
            item.is_highlighted_search = false;
        }
    }

    pub fn is_renaming(&self) -> bool {
        self.items.iter().any(|i| i.is_renaming)
    }
    pub fn begin_renaming(&mut self, identifier: &str) -> bool {
        let Some(item) = self.items.iter_mut()
            .find(|i| i.identifier == identifier) else { return false };
        if !item.supports_renaming { return false; }
        item.is_renaming = true;
        self.rename_buffer = Some(item.label.clone());
        true
    }
    pub fn end_renaming(&mut self, new_name: Option<&str>) -> Vec<ViewAction> {
        let mut actions = Vec::new();
        self.rename_buffer = None;
        for item in &mut self.items {
            if item.is_renaming {
                item.is_renaming = false;
                if let Some(name) = new_name {
                    if !name.is_empty() && name != item.label {
                        item.label = name.to_string();
                        actions.push(ViewAction::Rename {
                            identifier: item.identifier.clone(),
                            new_name: name.into() });
                    }
                }
            }
        }
        actions
    }

    pub fn get_bounds(&self) -> Option<Rcti> { self.bounds }
    pub fn set_context_menu_title(&mut self, title: &str) {
        self.context_menu_title = title.into();
    }
    pub fn get_context_menu_title(&self) -> &str { &self.context_menu_title }
    pub fn get_popup_keep_open(&self) -> bool { self.popup_keep_open }
    pub fn set_popup_keep_open(&mut self) { self.popup_keep_open = true; }
    pub fn is_reconstructed(&self) -> bool { self.is_reconstructed }
    pub fn listen(&self, notifier_matches: bool) -> bool { notifier_matches }
    pub fn draw_overlays(&self) -> ViewAction { ViewAction::DrawOverlays }
    pub fn change_state_delayed(&self) -> ViewAction {
        ViewAction::ChangeStateDelayed
    }

    pub fn supports_scrolling(&self) -> bool {
        self.visible_items().len() as i32 * self.item_height.max(1)
            > self.view_height
    }
    pub fn is_fully_visible(&self) -> bool { !self.supports_scrolling() }
    pub fn max_scroll(&self) -> i32 {
        (self.visible_items().len() as i32 * self.item_height.max(1)
            - self.view_height).max(0)
    }
    pub fn scroll(&mut self, direction: ViewScrollDirection) -> ViewAction {
        let step = self.item_height.max(1);
        self.scroll_offset = match direction {
            ViewScrollDirection::Up => self.scroll_offset - step,
            ViewScrollDirection::Down => self.scroll_offset + step,
        }.clamp(0, self.max_scroll());
        ViewAction::Scroll { direction }
    }
    pub fn page_scroll(&mut self, direction: PageScrollDirection) -> ViewAction {
        let page = self.view_height.max(self.item_height.max(1));
        self.scroll_offset = match direction {
            PageScrollDirection::Up => self.scroll_offset - page,
            PageScrollDirection::Down => self.scroll_offset + page,
        }.clamp(0, self.max_scroll());
        ViewAction::PageScroll { direction }
    }
    pub fn scroll_active_into_view(&mut self, center: bool) -> ViewAction {
        if let Some(pos) = self.visible_items().iter().position(|i| i.is_active) {
            let item_top = pos as i32 * self.item_height.max(1);
            if center {
                self.scroll_offset = item_top - self.view_height / 2;
            } else if item_top < self.scroll_offset {
                self.scroll_offset = item_top;
            } else if item_top + self.item_height
                > self.scroll_offset + self.view_height {
                self.scroll_offset = item_top + self.item_height - self.view_height;
            }
            self.scroll_offset = self.scroll_offset.clamp(0, self.max_scroll());
        }
        ViewAction::ScrollActiveIntoView { center }
    }

    /// Linear navigation over visible items (tree/grid override the
    /// geometry, the wrap/clamp contract is shared).
    pub fn navigate(&self, from: Option<&str>, delta: i32)
                    -> Option<String> {
        let visible = self.visible_items();
        if visible.is_empty() { return None; }
        let current = from
            .and_then(|id| visible.iter().position(|i| i.identifier == id))
            .unwrap_or(0) as i32;
        let next = (current + delta).clamp(0, visible.len() as i32 - 1);
        Some(visible[next as usize].identifier.clone())
    }
    pub fn navigate_up(&self, from: Option<&str>) -> Option<String> {
        self.navigate(from, -1)
    }
    pub fn navigate_down(&self, from: Option<&str>) -> Option<String> {
        self.navigate(from, 1)
    }

    pub fn persistent_state(&self) -> ViewState {
        ViewState {
            active_identifier: self.active_item().map(|i| i.identifier.clone()),
            selected_identifiers: self.selected_identifiers(),
            scroll_offset: self.scroll_offset,
        }
    }
    pub fn persistent_state_apply(&mut self, state: &ViewState) {
        for item in &mut self.items {
            item.is_active = Some(&item.identifier) == state.active_identifier.as_ref();
            item.is_selected = state.selected_identifiers.contains(&item.identifier);
        }
        self.scroll_offset = state.scroll_offset.clamp(0, self.max_scroll());
    }
    pub fn use_persistent_active_item(&self) -> bool { true }

    /// Reconstruction: carry active/selected/hover state from the old
    /// view's items with matching identifiers.
    pub fn update_children_from_old(&mut self, old: &AbstractView) {
        for item in &mut self.items {
            if let Some(old_item) = old.find_item(&item.identifier) {
                item.is_active = old_item.is_active;
                item.is_selected = old_item.is_selected;
                item.is_hovered = old_item.is_hovered;
            }
        }
        self.is_reconstructed = true;
        self.scroll_offset = old.scroll_offset.clamp(0, self.max_scroll());
        self.prev_filter_string = old.prev_filter_string.clone();
        self.needs_filtering = true;
    }
    pub fn update_from_old(&mut self, old: &AbstractView) {
        self.update_children_from_old(old);
    }
}

/// Drag controller for one item.
#[derive(Clone, Debug)]
pub struct ItemDragController {
    pub identifier: String,
    pub dragging: bool,
}
impl ItemDragController {
    pub fn new(identifier: &str) -> Self {
        Self { identifier: identifier.into(), dragging: false }
    }
    pub fn begin_drag(&mut self) -> ViewAction {
        self.dragging = true;
        ViewAction::BeginDrag { identifier: self.identifier.clone() }
    }
}

/// Drop target attached to a view or item.
#[derive(Clone, Debug, Default)]
pub struct DropTarget {
    pub identifier: Option<String>,
    pub can_drop: bool,
}
impl DropTarget {
    pub fn for_item(identifier: &str) -> Self {
        Self { identifier: Some(identifier.into()), can_drop: true }
    }
    pub fn apply_drop(&self) -> Option<ViewAction> {
        if !self.can_drop { return None; }
        self.identifier.clone().map(|identifier| ViewAction::Drop { identifier })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn make_view() -> AbstractView {
        let mut view = AbstractView::new();
        view.view_height = 40;
        for (id, label) in [("a", "Alpha"), ("b", "Beta"), ("c", "Gamma")] {
            let mut item = AbstractViewItem::new(id, label);
            item.supports_renaming = true;
            view.register_item(item);
        }
        view
    }
    #[test]
    fn activate_filter_rename() {
        let mut view = make_view();
        view.activate("a");
        view.activate("b");
        assert_eq!(view.active_item().map(|i| i.identifier.as_str()), Some("b"));
        view.filter(Some("amm"));
        assert_eq!(view.visible_items().len(), 1);
        view.filter(None);
        assert_eq!(view.visible_items().len(), 3);
        assert!(view.begin_renaming("c"));
        let actions = view.end_renaming(Some("Delta"));
        assert_eq!(actions.len(), 1);
        assert_eq!(view.find_item("c").unwrap().label, "Delta");
    }
    #[test]
    fn scroll_and_reconstruct() {
        let mut view = make_view();
        view.activate("c");
        view.scroll_active_into_view(false);
        assert_eq!(view.scroll_offset, 20);
        let state = view.persistent_state();
        let mut fresh = make_view();
        fresh.update_from_old(&view);
        assert!(fresh.is_reconstructed());
        assert_eq!(fresh.active_item().map(|i| i.identifier.as_str()), Some("c"));
        fresh.persistent_state_apply(&state);
        assert_eq!(fresh.navigate_down(Some("a")).as_deref(), Some("b"));
        assert_eq!(fresh.navigate_up(Some("a")).as_deref(), Some("a"));
    }
}
