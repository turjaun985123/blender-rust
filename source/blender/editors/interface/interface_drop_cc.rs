//! Drop-target dispatch: accept check, drop location, applying
//! the drop, including the before/after flip for inverted
//! tree-view sorting. Views/drags are stand-ins; the target is a
//! trait mirroring `DropTargetInterface`.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_drop.cc";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str = "written";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropLocation {
    Before,
    Into,
    After,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeViewSortOrder {
    None,
    InvertRoot,
    InvertNested,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drag {
    pub drag_type: String,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    pub xy: [i32; 2],
}

/// Region stand-in carrying what view lookup under the mouse finds.
#[derive(Debug, Clone, Default)]
pub struct Region {
    pub tree_sort_order: Option<TreeViewSortOrder>,
    /// Sortable container under mouse; `None` = no drop item, so
    /// the tree view itself is the container.
    pub container_sortable: Option<bool>,
    pub has_drop_item: bool,
    pub drop_item_is_root: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DragInfo {
    pub drag: Drag,
    pub event: Event,
    pub drop_location: DropLocation,
}

impl DragInfo {
    pub fn new(drag: Drag, event: Event, drop_location: DropLocation) -> Self {
        Self { drag, event, drop_location }
    }
}

pub trait DropTarget {
    fn can_drop(&self, drag: &Drag) -> (bool, Option<&'static str>);
    fn choose_drop_location(&self, _region: &Region, _event: &Event) -> Option<DropLocation> {
        Some(DropLocation::Into)
    }
    fn on_drop(&self, info: &DragInfo) -> bool;
    fn drop_tooltip(&self, _info: &DragInfo) -> String {
        String::new()
    }
}

/// Inverted-sort flip: in a sortable container `InvertNested`
/// always swaps before/after, `InvertRoot` only on root items.
/// Non-sortable containers are never reversed; `Into` never flips.
pub fn effective_drop_location(region: &Region, location: DropLocation) -> DropLocation {
    let Some(order) = region.tree_sort_order else { return location };
    if order == TreeViewSortOrder::None || !region.container_sortable.unwrap_or(true) {
        return location;
    }
    let mut change = order == TreeViewSortOrder::InvertNested;
    if order == TreeViewSortOrder::InvertRoot {
        change |= region.has_drop_item && region.drop_item_is_root;
    }
    if change {
        match location {
            DropLocation::After => DropLocation::Before,
            DropLocation::Before => DropLocation::After,
            DropLocation::Into => DropLocation::Into,
        }
    } else {
        location
    }
}

/// Only the first drag is considered (upstream returns in-loop);
/// rejection at any step fails the whole drop.
pub fn drop_target_apply_drop(
    region: &Region,
    event: &Event,
    target: &dyn DropTarget,
    drags: &[Drag],
) -> bool {
    for drag in drags {
        if !target.can_drop(drag).0 {
            return false;
        }
        let Some(location) = target.choose_drop_location(region, event) else {
            return false;
        };
        let info = DragInfo::new(drag.clone(), *event, effective_drop_location(region, location));
        return target.on_drop(&info);
    }
    false
}

/// Empty when the drag cannot drop or no location is chosen.
/// Upstream does not apply the sort flip for the tooltip.
pub fn drop_target_tooltip(region: &Region, target: &dyn DropTarget, drag: &Drag, event: &Event) -> String {
    if !target.can_drop(drag).0 {
        return String::new();
    }
    let Some(location) = target.choose_drop_location(region, event) else {
        return String::new();
    };
    target.drop_tooltip(&DragInfo::new(drag.clone(), *event, location))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    struct Target {
        accept: bool,
        location: Option<DropLocation>,
        dropped: Cell<Option<DropLocation>>,
    }
    impl DropTarget for Target {
        fn can_drop(&self, _d: &Drag) -> (bool, Option<&'static str>) {
            (self.accept, None)
        }
        fn choose_drop_location(&self, _r: &Region, _e: &Event) -> Option<DropLocation> {
            self.location
        }
        fn on_drop(&self, info: &DragInfo) -> bool {
            self.dropped.set(Some(info.drop_location));
            true
        }
        fn drop_tooltip(&self, info: &DragInfo) -> String {
            format!("drop {:?}", info.drop_location)
        }
    }
    fn drag() -> Drag {
        Drag { drag_type: "ID".into(), name: "Cube".into() }
    }
    #[test]
    fn rejects_and_empty() {
        let r = Region::default();
        let e = Event { xy: [10, 20] };
        let t = Target { accept: false, location: Some(DropLocation::Into), dropped: Cell::new(None) };
        assert!(!drop_target_apply_drop(&r, &e, &t, &[drag()]));
        assert_eq!(drop_target_tooltip(&r, &t, &drag(), &e), "");
        let t = Target { accept: true, location: None, dropped: Cell::new(None) };
        assert!(!drop_target_apply_drop(&r, &e, &t, &[drag()]));
        assert!(!drop_target_apply_drop(&r, &e, &t, &[]));
    }
    #[test]
    fn inverted_nested_flips_but_tooltip_does_not() {
        let r = Region {
            tree_sort_order: Some(TreeViewSortOrder::InvertNested),
            container_sortable: Some(true),
            ..Region::default()
        };
        let e = Event { xy: [0, 0] };
        let t = Target { accept: true, location: Some(DropLocation::After), dropped: Cell::new(None) };
        assert!(drop_target_apply_drop(&r, &e, &t, &[drag()]));
        assert_eq!(t.dropped.get(), Some(DropLocation::Before));
        assert_eq!(drop_target_tooltip(&r, &t, &drag(), &e), "drop After");
    }
    #[test]
    fn invert_root_gating() {
        let base = Region {
            tree_sort_order: Some(TreeViewSortOrder::InvertRoot),
            container_sortable: Some(true),
            has_drop_item: true,
            drop_item_is_root: false,
        };
        assert_eq!(effective_drop_location(&base, DropLocation::Before), DropLocation::Before);
        let root = Region { drop_item_is_root: true, ..base.clone() };
        assert_eq!(effective_drop_location(&root, DropLocation::Before), DropLocation::After);
        let unsortable = Region { container_sortable: Some(false), ..root.clone() };
        assert_eq!(effective_drop_location(&unsortable, DropLocation::Before), DropLocation::Before);
        assert_eq!(effective_drop_location(&root, DropLocation::Into), DropLocation::Into);
    }
}
