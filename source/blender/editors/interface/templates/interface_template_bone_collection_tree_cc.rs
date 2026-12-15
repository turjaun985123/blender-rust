//! Bone-collection tree view: hierarchy build, row state (active /
//! selected / visibility / solo), rename/delete gating and
//! drag-and-drop validation + reordering over a stand-in armature.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/templates/interface_template_bone_collection_tree.cc";
pub const ORIGINAL_LINES: u32 = 507;
pub const STATUS: &str =
    "written-partial: AbstractTreeView rendering, RNA update notifiers, undo push";

use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub struct BoneCollection {
    pub name: String,
    /// Children are the contiguous range child_index..+child_count
    /// in the armature's collection array (upstream layout).
    pub child_index: usize,
    pub child_count: usize,
    pub visible: bool,
    pub solo: bool,
    pub expanded: bool,
    pub editable: bool,
    /// Bones assigned to this collection (names).
    pub bones: Vec<String>,
}
impl BoneCollection {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.into(),
            child_index: 0,
            child_count: 0,
            visible: true,
            solo: false,
            expanded: true,
            editable: true,
            bones: vec![],
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Armature {
    pub id: usize,
    pub collections: Vec<BoneCollection>,
    pub root_count: usize,
    pub active_index: i32,
    pub solo_active: bool,
    pub active_bone: Option<String>,
    pub selected_bones: HashSet<String>,
    /// Parent index per collection, -1 for roots (derived upstream
    /// from the contiguous child ranges; kept explicit here).
    pub parents: Vec<i32>,
}
impl Armature {
    pub fn parent_index(&self, index: usize) -> i32 {
        self.parents.get(index).copied().unwrap_or(-1)
    }
    pub fn is_descendant_of(&self, ancestor: usize, index: usize) -> bool {
        let mut cur = self.parent_index(index);
        while cur >= 0 {
            if cur as usize == ancestor {
                return true;
            }
            cur = self.parent_index(cur as usize);
        }
        false
    }
    pub fn is_visible_ancestors(&self, index: usize) -> bool {
        let mut cur = self.parent_index(index);
        while cur >= 0 {
            if !self.collections[cur as usize].visible {
                return false;
            }
            cur = self.parent_index(cur as usize);
        }
        true
    }
    pub fn contains_active_bone(&self, index: usize) -> bool {
        match &self.active_bone {
            Some(bone) => self.collections[index].bones.iter().any(|b| b == bone),
            None => false,
        }
    }
    /// `build_bcolls_with_selected_bones`.
    pub fn collections_with_selected_bones(&self) -> HashSet<usize> {
        let mut set = HashSet::new();
        for (i, coll) in self.collections.iter().enumerate() {
            if coll.bones.iter().any(|b| self.selected_bones.contains(b)) {
                set.insert(i);
            }
        }
        set
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TreeItem {
    pub bcoll_index: usize,
    pub label: String,
    pub has_any_selected_bones: bool,
    pub children: Vec<TreeItem>,
}

/// `BoneCollectionTreeView::build_tree` (+ recursive helper).
pub fn build_tree(armature: &Armature) -> Vec<TreeItem> {
    let with_selected = armature.collections_with_selected_bones();
    fn build_node(arm: &Armature, index: usize, with_selected: &HashSet<usize>) -> TreeItem {
        let coll = &arm.collections[index];
        let mut item = TreeItem {
            bcoll_index: index,
            label: coll.name.clone(),
            has_any_selected_bones: with_selected.contains(&index),
            children: vec![],
        };
        for child in coll.child_index..coll.child_index + coll.child_count {
            if child < arm.collections.len() {
                item.children.push(build_node(arm, child, with_selected));
            }
        }
        item
    }
    (0..armature.root_count.min(armature.collections.len()))
        .map(|i| build_node(armature, i, &with_selected))
        .collect()
}

/// Notifier check: rebuild only on bone-collection changes.
pub fn listen(notifier_data: &str) -> bool {
    notifier_data == "ND_BONE_COLLECTION"
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowIcon {
    LayerActive,
    LayerUsed,
    Blank,
    HideOff,
    HideOn,
    SoloOn,
    SoloOff,
}
#[derive(Clone, Debug, PartialEq)]
pub struct RowState {
    pub label: String,
    pub label_inactive: bool,
    pub contains_icon: RowIcon,
    pub visibility_icon: RowIcon,
    pub visibility_active: bool,
    pub solo_icon: RowIcon,
    pub is_active: bool,
    pub is_collapsed: bool,
    pub supports_renaming: bool,
}

/// `BoneCollectionItem::build_row` state + item predicates.
pub fn row_state(armature: &Armature, index: usize, has_selected: bool) -> RowState {
    let coll = &armature.collections[index];
    RowState {
        label: coll.name.clone(),
        label_inactive: !coll.editable,
        contains_icon: if armature.contains_active_bone(index) {
            RowIcon::LayerActive
        } else if has_selected {
            RowIcon::LayerUsed
        } else {
            RowIcon::Blank
        },
        visibility_icon: if coll.visible {
            RowIcon::HideOff
        } else {
            RowIcon::HideOn
        },
        visibility_active: !armature.solo_active && armature.is_visible_ancestors(index),
        solo_icon: if coll.solo {
            RowIcon::SoloOn
        } else {
            RowIcon::SoloOff
        },
        is_active: armature.active_index == index as i32,
        is_collapsed: !coll.expanded,
        supports_renaming: coll.editable,
    }
}

pub fn on_activate(armature: &mut Armature, index: usize) -> String {
    armature.active_index = index as i32;
    "Change Armature's Active Bone Collection".to_string()
}
pub fn set_collapsed(armature: &mut Armature, index: usize, collapsed: bool) -> bool {
    armature.collections[index].expanded = !collapsed;
    true
}
pub fn rename(armature: &mut Armature, index: usize, new_name: &str) -> Option<String> {
    if !armature.collections[index].editable || new_name.is_empty() {
        return None;
    }
    armature.collections[index].name = new_name.to_string();
    Some("Rename Armature Bone Collection".to_string())
}
pub fn delete_item(armature: &mut Armature, index: usize) -> Option<String> {
    if index >= armature.collections.len() {
        return None;
    }
    armature.collections.remove(index);
    if index < armature.parents.len() {
        armature.parents.remove(index);
    }
    if armature.active_index as usize >= armature.collections.len() {
        armature.active_index = armature.collections.len() as i32 - 1;
    }
    Some("Delete Bone Collection".to_string())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArmatureBoneCollection {
    pub armature_id: usize,
    pub bcoll_index: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropLocation {
    Into,
    Before,
    After,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragType {
    BoneCollection,
    Other,
}

/// Drag controller: only editable collections can be dragged.
pub fn create_drag_controller(
    armature: &Armature,
    index: usize,
) -> Option<ArmatureBoneCollection> {
    if !armature.collections[index].editable {
        return None;
    }
    Some(ArmatureBoneCollection {
        armature_id: armature.id,
        bcoll_index: index,
    })
}
pub fn drag_type() -> DragType {
    DragType::BoneCollection
}

/// `BoneCollectionDropTarget::can_drop`.
pub fn can_drop(
    armature: &Armature,
    drag: ArmatureBoneCollection,
    drop_index: usize,
    kind: DragType,
) -> Result<(), Option<&'static str>> {
    if kind != DragType::BoneCollection {
        return Err(None);
    }
    if drag.armature_id != armature.id {
        return Err(Some(
            "Cannot drag & drop bone collections between Armatures.",
        ));
    }
    if drag.bcoll_index == drop_index {
        return Err(None);
    }
    if armature.is_descendant_of(drag.bcoll_index, drop_index) {
        return Err(Some("Cannot drag a collection onto a descendent"));
    }
    Ok(())
}

pub fn drop_tooltip(
    armature: &Armature,
    drag: ArmatureBoneCollection,
    drop_index: usize,
    location: DropLocation,
) -> String {
    let drag_name = &armature.collections[drag.bcoll_index].name;
    let drop_name = &armature.collections[drop_index].name;
    match location {
        DropLocation::Into => format!("Move {drag_name} into {drop_name}"),
        DropLocation::Before => format!("Move {drag_name} above {drop_name}"),
        DropLocation::After => format!("Move {drag_name} below {drop_name}"),
    }
}

/// `on_drop`: reorder/reparent in the flat collection list, make the
/// moved collection active. Returns new index, or None if refused.
/// The flat order is maintained as a simple list here; child ranges
/// are recomputed by the caller in the full implementation.
pub fn on_drop(
    armature: &mut Armature,
    drag: ArmatureBoneCollection,
    drop_index: usize,
    location: DropLocation,
) -> Option<usize> {
    if can_drop(armature, drag, drop_index, DragType::BoneCollection).is_err() {
        return None;
    }
    if location == DropLocation::Into && !armature.collections[drop_index].editable {
        return None;
    }
    let from = drag.bcoll_index;
    let coll = armature.collections.remove(from);
    let parent = armature.parents.remove(from);
    let mut to = drop_index;
    if from < to {
        to -= 1;
    }
    let insert_at = match location {
        DropLocation::Before => to,
        DropLocation::After => to + 1,
        // Into: becomes last child -> insert right after the parent
        // block start; simplified to after the drop target.
        DropLocation::Into => to + 1,
    };
    armature.collections.insert(insert_at, coll);
    let new_parent = if location == DropLocation::Into {
        drop_index as i32
    } else {
        parent
    };
    armature.parents.insert(insert_at, new_parent);
    armature.active_index = insert_at as i32;
    Some(insert_at)
}

/// `template_bone_collection_tree`: None when there is no armature.
pub fn template_bone_collection_tree(armature: Option<&Armature>) -> Option<Vec<TreeItem>> {
    armature.map(build_tree)
}

pub const CONTEXT_MENU_IDNAME: &str = "ARMATURE_MT_collection_tree_context_menu";

#[cfg(test)]
mod tests {
    use super::*;
    fn armature() -> Armature {
        // Roots: 0 (children 2,3), 1. Collection 2 has child 4.
        let mut a = Armature {
            id: 1,
            root_count: 2,
            active_index: 0,
            ..Default::default()
        };
        let mut root = BoneCollection::new("Root");
        root.child_index = 2;
        root.child_count = 2;
        root.bones = vec!["hip".into()];
        let mut other = BoneCollection::new("Other");
        other.bones = vec!["arm".into()];
        let mut child = BoneCollection::new("Child");
        child.child_index = 4;
        child.child_count = 1;
        a.collections = vec![
            root,
            other,
            child,
            BoneCollection::new("Sibling"),
            BoneCollection::new("Grandchild"),
        ];
        a.parents = vec![-1, -1, 0, 0, 2];
        a.selected_bones = ["arm".to_string()].into_iter().collect();
        a.active_bone = Some("hip".into());
        a
    }
    #[test]
    fn tree_shape_and_selected() {
        let tree = build_tree(&armature());
        assert_eq!(tree.len(), 2);
        assert_eq!(tree[0].children.len(), 2);
        assert_eq!(tree[0].children[0].children[0].label, "Grandchild");
        assert!(tree[1].has_any_selected_bones);
        assert!(!tree[0].has_any_selected_bones);
    }
    #[test]
    fn row_icons() {
        let a = armature();
        let row = row_state(&a, 0, false);
        assert_eq!(row.contains_icon, RowIcon::LayerActive);
        assert!(row.is_active);
        let row = row_state(&a, 1, true);
        assert_eq!(row.contains_icon, RowIcon::LayerUsed);
    }
    #[test]
    fn drop_validation() {
        let a = armature();
        let drag = ArmatureBoneCollection {
            armature_id: 1,
            bcoll_index: 0,
        };
        // Onto own descendant refused with hint.
        assert_eq!(
            can_drop(&a, drag, 4, DragType::BoneCollection),
            Err(Some("Cannot drag a collection onto a descendent"))
        );
        let foreign = ArmatureBoneCollection {
            armature_id: 2,
            bcoll_index: 0,
        };
        assert!(can_drop(&a, foreign, 1, DragType::BoneCollection).is_err());
        assert!(can_drop(&a, drag, 0, DragType::BoneCollection).is_err());
        assert!(can_drop(&a, drag, 1, DragType::Other).is_err());
        assert!(can_drop(&a, drag, 1, DragType::BoneCollection).is_ok());
    }
    #[test]
    fn drop_reorders_and_activates() {
        let mut a = armature();
        let drag = ArmatureBoneCollection {
            armature_id: 1,
            bcoll_index: 1,
        };
        let new_index = on_drop(&mut a, drag, 0, DropLocation::Before).unwrap();
        assert_eq!(new_index, 0);
        assert_eq!(a.collections[0].name, "Other");
        assert_eq!(a.active_index, 0);
        assert_eq!(
            drop_tooltip(&a, drag, 1, DropLocation::Into),
            "Move Other into Root"
        );
    }
    #[test]
    fn rename_and_drag_gating() {
        let mut a = armature();
        a.collections[1].editable = false;
        assert!(rename(&mut a, 1, "New").is_none());
        assert!(create_drag_controller(&a, 1).is_none());
        assert!(rename(&mut a, 0, "Base").is_some());
        assert_eq!(a.collections[0].name, "Base");
    }
}
