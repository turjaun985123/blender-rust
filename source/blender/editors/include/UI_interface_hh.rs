//! UI interface (C++ side): button callbacks, context-path
//! breadcrumbs, attribute / grease-pencil layer search items, asset
//! shelf popover, drag-and-drop targets and behaviour, UI list
//! filtering/sorting, and alert dialogs. Search/filter/drop logic is
//! real; layout construction and operator execution are recorded as
//! actions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/UI_interface.hh";
pub const ORIGINAL_LINES: u32 = 282;
pub const STATUS: &str = "written-partial: layout/button construction and operator execution recorded as actions";

#[derive(Clone, Debug, PartialEq)]
pub enum InterfaceAction {
    ButtonFunc { button: u64, func_name: String },
    ButtonPushedStateFunc { button: u64, func_name: String },
    TemplateBreadcrumbs { path: Vec<String> },
    AssetShelfPopover { shelf_idname: String },
    Alert { title: String, message: String, icon: AlertIcon, compact: bool },
    DropApplied { target: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum AlertIcon { Question = 0, Warning = 1, Info = 2, Error = 3 }

#[derive(Clone, Debug, Default)]
pub struct ButtonCallbacks {
    pub button: u64,
    pub func_name: Option<String>,
    pub pushed_state_func_name: Option<String>,
    pub pushed_state: bool,
}
impl ButtonCallbacks {
    pub fn func_set(&mut self, func_name: &str) -> InterfaceAction {
        self.func_name = Some(func_name.into());
        InterfaceAction::ButtonFunc {
            button: self.button, func_name: func_name.into() }
    }
    pub fn func_pushed_state_set(&mut self, func_name: &str) -> InterfaceAction {
        self.pushed_state_func_name = Some(func_name.into());
        InterfaceAction::ButtonPushedStateFunc {
            button: self.button, func_name: func_name.into() }
    }
    pub fn invoke(&self) -> Option<String> { self.func_name.clone() }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextPathItem {
    pub name: String,
    pub icon: i32,
    pub is_active: bool,
}
pub fn context_path_add_generic(path: &mut Vec<ContextPathItem>, name: &str,
                                icon: i32) {
    for item in path.iter_mut() { item.is_active = false; }
    path.push(ContextPathItem { name: name.into(), icon, is_active: true });
}
pub fn template_breadcrumbs(path: &[ContextPathItem]) -> InterfaceAction {
    InterfaceAction::TemplateBreadcrumbs {
        path: path.iter().map(|item| item.name.clone()).collect() }
}
pub fn breadcrumbs_text(path: &[ContextPathItem]) -> String {
    path.iter().map(|item| item.name.as_str()).collect::<Vec<_>>().join(" > ")
}

/// Search items: (name, icon, identifier) filtered by substring.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchItem {
    pub name: String,
    pub icon: i32,
    pub identifier: String,
}
pub fn search_add_items(candidates: &[SearchItem], filter: &str)
                        -> Vec<SearchItem> {
    let needle = filter.to_ascii_lowercase();
    let mut items: Vec<SearchItem> = candidates.iter()
        .filter(|item| needle.is_empty()
            || item.name.to_ascii_lowercase().contains(&needle))
        .cloned()
        .collect();
    // Prefix matches first, then alphabetical.
    items.sort_by(|a, b| {
        let a_prefix = a.name.to_ascii_lowercase().starts_with(&needle);
        let b_prefix = b.name.to_ascii_lowercase().starts_with(&needle);
        b_prefix.cmp(&a_prefix).then_with(|| a.name.cmp(&b.name))
    });
    items
}
pub fn attribute_search_add_items(attributes: &[(String, String)], filter: &str)
                                  -> Vec<SearchItem> {
    let candidates: Vec<SearchItem> = attributes.iter()
        .map(|(name, domain)| SearchItem {
            name: name.clone(), icon: 0,
            identifier: format!("{domain}:{name}") })
        .collect();
    search_add_items(&candidates, filter)
}
pub fn grease_pencil_layer_search_add_items(layers: &[String], filter: &str)
                                            -> Vec<SearchItem> {
    let candidates: Vec<SearchItem> = layers.iter()
        .map(|name| SearchItem {
            name: name.clone(), icon: 0, identifier: name.clone() })
        .collect();
    search_add_items(&candidates, filter)
}

pub fn asset_shelf_popover_invoke(shelf_idname: &str, shelf_exists: bool)
                                  -> Result<InterfaceAction, String> {
    if !shelf_exists {
        return Err(format!("Asset shelf {shelf_idname} not found"));
    }
    Ok(InterfaceAction::AssetShelfPopover {
        shelf_idname: shelf_idname.into() })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropBehavior { Insert, Replace, Link }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropLocation { Before, After, Into }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DragInfo {
    pub drag_type: String,
    pub name: String,
    pub id: Option<u64>,
    pub behavior: DropBehavior,
}

#[derive(Clone, Debug, Default)]
pub struct DropTarget {
    pub name: String,
    pub accepted_types: Vec<String>,
    pub location: Option<DropLocation>,
}
impl DropTarget {
    pub fn can_drop(&self, drag: &DragInfo) -> bool {
        self.accepted_types.iter().any(|t| t == &drag.drag_type)
    }
    pub fn apply_drop(&self, drag: &DragInfo) -> Option<InterfaceAction> {
        self.can_drop(drag).then(|| InterfaceAction::DropApplied {
            target: self.name.clone() })
    }
}
pub fn drop_target_apply_drop(target: &DropTarget, drag: &DragInfo) -> bool {
    target.apply_drop(drag).is_some()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum UiListFilterResult { Filtered = 0, Shown = 1 }

#[derive(Clone, Debug, Default)]
pub struct UiListNameFilter {
    pub filter_string: String,
    pub use_filter_invert: bool,
    pub use_filter_sort_alpha: bool,
    pub use_filter_sort_reverse: bool,
}
impl UiListNameFilter {
    pub fn matches(&self, name: &str) -> UiListFilterResult {
        let needle = self.filter_string.to_ascii_lowercase();
        let mut shown = needle.is_empty()
            || name.to_ascii_lowercase().contains(&needle);
        if self.use_filter_invert && !needle.is_empty() {
            shown = !shown;
        }
        if shown { UiListFilterResult::Shown } else { UiListFilterResult::Filtered }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiListItem {
    pub name: String,
    pub index: i32,
    pub filter_flag: UiListFilterResult,
}

/// Filter and sort UI list items; returns items in display order with
/// their original indices preserved.
pub fn uilist_filter_and_sort_items(names: &[String],
                                    filter: &UiListNameFilter)
                                    -> Vec<UiListItem> {
    let mut items: Vec<UiListItem> = names.iter().enumerate()
        .map(|(i, name)| UiListItem {
            name: name.clone(), index: i as i32,
            filter_flag: filter.matches(name) })
        .collect();
    if filter.use_filter_sort_alpha {
        items.sort_by(|a, b| {
            let ord = a.name.to_ascii_lowercase()
                .cmp(&b.name.to_ascii_lowercase());
            if filter.use_filter_sort_reverse { ord.reverse() } else { ord }
        });
    } else if filter.use_filter_sort_reverse {
        items.reverse();
    }
    items
}
pub fn uilist_visible_indices(items: &[UiListItem]) -> Vec<i32> {
    items.iter()
        .filter(|item| item.filter_flag == UiListFilterResult::Shown)
        .map(|item| item.index)
        .collect()
}

pub fn alert(title: &str, message: &str, icon: AlertIcon,
             compact: bool) -> InterfaceAction {
    InterfaceAction::Alert {
        title: title.into(), message: message.into(), icon, compact }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn breadcrumbs_and_search() {
        let mut path = Vec::new();
        context_path_add_generic(&mut path, "Scene", 1);
        context_path_add_generic(&mut path, "Cube", 2);
        assert_eq!(breadcrumbs_text(&path), "Scene > Cube");
        assert!(path[1].is_active && !path[0].is_active);
        let items = attribute_search_add_items(
            &[("position".into(), "point".into()),
              ("pos_index".into(), "point".into()),
              ("normal".into(), "face".into())], "pos");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].name, "pos_index");
    }
    #[test]
    fn list_filter_sort_and_drop() {
        let names = vec!["Beta".to_string(), "alpha".to_string(),
            "Gamma".to_string()];
        let filter = UiListNameFilter {
            filter_string: "a".into(), use_filter_sort_alpha: true,
            ..Default::default() };
        let items = uilist_filter_and_sort_items(&names, &filter);
        assert_eq!(items[0].name, "alpha");
        assert_eq!(uilist_visible_indices(&items).len(), 3);
        let target = DropTarget { name: "slot".into(),
            accepted_types: vec!["material".into()], location: None };
        let drag = DragInfo { drag_type: "material".into(),
            name: "Mat".into(), id: Some(1), behavior: DropBehavior::Replace };
        assert!(drop_target_apply_drop(&target, &drag));
    }
}
