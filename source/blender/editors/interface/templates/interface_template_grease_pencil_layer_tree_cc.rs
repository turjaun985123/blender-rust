//! Grease-pencil layer tree: layer/group hierarchy, row toggle
//! states with parent-gating, rename/delete, drag-and-drop moves.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/templates/interface_template_grease_pencil_layer_tree.cc";
pub const ORIGINAL_LINES: u32 = 590;
pub const STATUS: &str =
    "written-partial: AbstractTreeView rendering, RNA/msg-bus notifiers, undo push";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Layer,
    Group,
}
#[derive(Clone, Debug, PartialEq)]
pub struct TreeNodeData {
    pub name: String,
    pub kind: NodeKind,
    pub parent: i32,
    pub hide: bool,
    pub lock: bool,
    pub use_masks: bool,
    pub use_onion_skinning: bool,
    /// Groups: collapsed state and color tag (-1 = none).
    pub collapsed: bool,
    pub color_tag: i32,
}
impl TreeNodeData {
    pub fn layer(name: &str, parent: i32) -> Self {
        Self {
            name: name.into(),
            kind: NodeKind::Layer,
            parent,
            hide: false,
            lock: false,
            use_masks: false,
            use_onion_skinning: false,
            collapsed: false,
            color_tag: -1,
        }
    }
    pub fn group(name: &str, parent: i32) -> Self {
        Self {
            kind: NodeKind::Group,
            ..Self::layer(name, parent)
        }
    }
    pub fn is_visible(&self) -> bool {
        !self.hide
    }
}

#[derive(Clone, Debug, Default)]
pub struct GreasePencil {
    pub id: usize,
    pub nodes: Vec<TreeNodeData>,
    pub active_layer: Option<usize>,
    pub active_group: Option<usize>,
}
impl GreasePencil {
    pub fn parent_group(&self, index: usize) -> Option<usize> {
        let parent = self.nodes[index].parent;
        if parent >= 0 {
            Some(parent as usize)
        } else {
            None
        }
    }
    pub fn is_descendant_of(&self, ancestor: usize, index: usize) -> bool {
        let mut cur = self.nodes[index].parent;
        while cur >= 0 {
            if cur as usize == ancestor {
                return true;
            }
            cur = self.nodes[cur as usize].parent;
        }
        false
    }
    pub fn children_of(&self, parent: i32) -> Vec<usize> {
        self.nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.parent == parent)
            .map(|(i, _)| i)
            .collect()
    }
    pub fn set_active_node(&mut self, index: usize) {
        match self.nodes[index].kind {
            NodeKind::Layer => self.active_layer = Some(index),
            NodeKind::Group => self.active_group = Some(index),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TreeItem {
    pub node_index: usize,
    pub label: String,
    pub kind: NodeKind,
    pub children: Vec<TreeItem>,
}

/// `LayerTreeView::build_tree` (+ recursive helper).
pub fn build_tree(gp: &GreasePencil) -> Vec<TreeItem> {
    fn build_node(gp: &GreasePencil, index: usize) -> TreeItem {
        let node = &gp.nodes[index];
        TreeItem {
            node_index: index,
            label: node.name.clone(),
            kind: node.kind,
            children: if node.kind == NodeKind::Group {
                gp.children_of(index as i32)
                    .into_iter()
                    .map(|child| build_node(gp, child))
                    .collect()
            } else {
                vec![]
            },
        }
    }
    gp.children_of(-1)
        .into_iter()
        .map(|i| build_node(gp, i))
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToggleState {
    pub prop: &'static str,
    pub active: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct RowState {
    pub label: String,
    pub icon: String,
    pub is_active: Option<bool>,
    pub toggles: Vec<ToggleState>,
}

/// Shared layer/group row toggles, gated by the parent group state.
fn row_toggles(gp: &GreasePencil, index: usize) -> Vec<ToggleState> {
    let parent = gp.parent_group(index).map(|p| &gp.nodes[p]);
    vec![
        ToggleState {
            prop: "use_masks",
            active: parent.map(|p| p.use_masks).unwrap_or(true),
        },
        ToggleState {
            prop: "use_onion_skinning",
            active: true,
        },
        ToggleState {
            prop: "hide",
            active: parent.map(|p| p.is_visible()).unwrap_or(true),
        },
        ToggleState {
            prop: "lock",
            active: parent.map(|p| !p.lock).unwrap_or(true),
        },
    ]
}

/// `LayerViewItem::build_row` state.
pub fn layer_row_state(gp: &GreasePencil, index: usize) -> RowState {
    RowState {
        label: gp.nodes[index].name.clone(),
        icon: "GREASEPENCIL_LAYER".into(),
        is_active: Some(gp.active_layer == Some(index)),
        toggles: row_toggles(gp, index),
    }
}
/// `LayerGroupViewItem::build_row` state (color-tag icon offset).
pub fn group_row_state(gp: &GreasePencil, index: usize) -> RowState {
    let node = &gp.nodes[index];
    RowState {
        label: node.name.clone(),
        icon: if node.color_tag >= 0 {
            format!("LAYERGROUP_COLOR_{:02}", node.color_tag + 1)
        } else {
            "GREASEPENCIL_LAYER_GROUP".into()
        },
        is_active: Some(gp.active_group == Some(index)),
        toggles: row_toggles(gp, index),
    }
}

pub fn on_activate(gp: &mut GreasePencil, index: usize) {
    gp.set_active_node(index);
}
pub fn should_be_collapsed(gp: &GreasePencil, index: usize) -> Option<bool> {
    if gp.nodes[index].kind == NodeKind::Group {
        Some(gp.nodes[index].collapsed)
    } else {
        None
    }
}
pub fn set_collapsed(gp: &mut GreasePencil, index: usize, collapsed: bool) -> bool {
    if gp.nodes[index].kind != NodeKind::Group {
        return false;
    }
    gp.nodes[index].collapsed = collapsed;
    true
}
pub fn rename(gp: &mut GreasePencil, index: usize, new_name: &str) -> bool {
    if new_name.is_empty() {
        return false;
    }
    gp.nodes[index].name = new_name.to_string();
    true
}
pub fn delete_item(gp: &mut GreasePencil, index: usize) -> bool {
    if index >= gp.nodes.len() {
        return false;
    }
    // Children of a deleted group move up to its parent.
    let parent = gp.nodes[index].parent;
    for node in gp.nodes.iter_mut() {
        if node.parent == index as i32 {
            node.parent = parent;
        } else if node.parent > index as i32 {
            node.parent -= 1;
        }
    }
    gp.nodes.remove(index);
    if gp.active_layer == Some(index) {
        gp.active_layer = None;
    }
    if gp.active_group == Some(index) {
        gp.active_group = None;
    }
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragType {
    GreasePencilLayer,
    GreasePencilGroup,
    Other,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DragNode {
    pub grease_pencil_id: usize,
    pub node_index: usize,
    pub kind: NodeKind,
}
pub fn drag_type(gp: &GreasePencil, index: usize) -> DragType {
    match gp.nodes[index].kind {
        NodeKind::Layer => DragType::GreasePencilLayer,
        NodeKind::Group => DragType::GreasePencilGroup,
    }
}
/// Drag start activates the dragged node.
pub fn on_drag_start(gp: &mut GreasePencil, index: usize) -> DragNode {
    gp.set_active_node(index);
    DragNode {
        grease_pencil_id: gp.id,
        node_index: index,
        kind: gp.nodes[index].kind,
    }
}

/// `LayerNodeDropTarget::can_drop`.
pub fn can_drop(
    gp: &GreasePencil,
    drag: DragNode,
    drop_index: usize,
    kind: DragType,
) -> Result<(), Option<&'static str>> {
    if !matches!(
        kind,
        DragType::GreasePencilLayer | DragType::GreasePencilGroup
    ) {
        return Err(None);
    }
    if drag.grease_pencil_id != gp.id {
        return Err(Some(
            "Cannot drag & drop Grease Pencil Layers between different objects.",
        ));
    }
    if drag.kind == NodeKind::Layer {
        return Ok(());
    }
    // Groups cannot drop onto themselves or their descendants.
    if drag.node_index == drop_index || gp.is_descendant_of(drag.node_index, drop_index) {
        return Err(None);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropLocation {
    Into,
    Before,
    After,
}
pub fn drop_tooltip(
    gp: &GreasePencil,
    drag: DragNode,
    drop_index: usize,
    location: DropLocation,
) -> String {
    let drag_name = &gp.nodes[drag.node_index].name;
    let drop_name = &gp.nodes[drop_index].name;
    let node_type = match drag.kind {
        NodeKind::Layer => "layer",
        NodeKind::Group => "group",
    };
    match location {
        DropLocation::Into => format!("Move {node_type} {drag_name} into {drop_name}"),
        DropLocation::Before => format!("Move {node_type} {drag_name} above {drop_name}"),
        DropLocation::After => format!("Move {node_type} {drag_name} below {drop_name}"),
    }
}

/// `on_drop`: into = reparent to drop group; before/after = sibling
/// reorder. Returns false when refused (self-drop, into a layer).
pub fn on_drop(
    gp: &mut GreasePencil,
    drag: DragNode,
    drop_index: usize,
    location: DropLocation,
) -> bool {
    let kind = drag_type(gp, drag.node_index);
    if can_drop(gp, drag, drop_index, kind).is_err() {
        return false;
    }
    if drag.node_index == drop_index {
        return false;
    }
    match location {
        DropLocation::Into => {
            if gp.nodes[drop_index].kind != NodeKind::Group {
                return false;
            }
            gp.nodes[drag.node_index].parent = drop_index as i32;
            true
        }
        DropLocation::Before | DropLocation::After => {
            gp.nodes[drag.node_index].parent = gp.nodes[drop_index].parent;
            let node = gp.nodes.remove(drag.node_index);
            let mut to = drop_index;
            if drag.node_index < to {
                to -= 1;
            }
            let insert_at = if location == DropLocation::Before {
                to
            } else {
                to + 1
            };
            // Fix parent indices shifted by the removal/insertion.
            for n in gp.nodes.iter_mut() {
                if n.parent > drag.node_index as i32 {
                    n.parent -= 1;
                }
                if n.parent >= insert_at as i32 {
                    n.parent += 1;
                }
            }
            let mut node = node;
            if node.parent > drag.node_index as i32 {
                node.parent -= 1;
            }
            if node.parent >= insert_at as i32 {
                node.parent += 1;
            }
            gp.nodes.insert(insert_at, node);
            true
        }
    }
}

/// `template_grease_pencil_layer_tree`: None without a GP object.
pub fn template_grease_pencil_layer_tree(gp: Option<&GreasePencil>) -> Option<Vec<TreeItem>> {
    gp.map(build_tree)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn gp() -> GreasePencil {
        // 0: group "Sketch" (children 2,3), 1: layer "Ink", 2: layer, 3: group (child 4), 4: layer
        let mut gp = GreasePencil {
            id: 1,
            active_layer: Some(1),
            ..Default::default()
        };
        gp.nodes = vec![
            TreeNodeData::group("Sketch", -1),
            TreeNodeData::layer("Ink", -1),
            TreeNodeData::layer("Lines", 0),
            TreeNodeData::group("Fills", 0),
            TreeNodeData::layer("Color", 3),
        ];
        gp.nodes[0].color_tag = 2;
        gp
    }
    #[test]
    fn tree_shape() {
        let tree = build_tree(&gp());
        assert_eq!(tree.len(), 2);
        assert_eq!(tree[0].children.len(), 2);
        assert_eq!(tree[0].children[1].children[0].label, "Color");
    }
    #[test]
    fn row_states_and_parent_gating() {
        let mut gp = gp();
        assert_eq!(group_row_state(&gp, 0).icon, "LAYERGROUP_COLOR_03");
        assert_eq!(layer_row_state(&gp, 1).is_active, Some(true));
        gp.nodes[0].hide = true;
        gp.nodes[0].lock = true;
        let row = layer_row_state(&gp, 2);
        let hide = row.toggles.iter().find(|t| t.prop == "hide").unwrap();
        let lock = row.toggles.iter().find(|t| t.prop == "lock").unwrap();
        assert!(!hide.active && !lock.active);
    }
    #[test]
    fn drop_validation() {
        let gp = gp();
        let foreign = DragNode {
            grease_pencil_id: 2,
            node_index: 1,
            kind: NodeKind::Layer,
        };
        assert!(can_drop(&gp, foreign, 0, DragType::GreasePencilLayer).is_err());
        let group = DragNode {
            grease_pencil_id: 1,
            node_index: 0,
            kind: NodeKind::Group,
        };
        // Group onto its own descendant refused.
        assert!(can_drop(&gp, group, 4, DragType::GreasePencilGroup).is_err());
        assert!(can_drop(&gp, group, 1, DragType::GreasePencilGroup).is_ok());
        assert!(can_drop(&gp, group, 1, DragType::Other).is_err());
    }
    #[test]
    fn drop_into_and_reorder() {
        let mut gp = gp();
        let drag = on_drag_start(&mut gp, 1);
        assert_eq!(gp.active_layer, Some(1));
        assert!(on_drop(&mut gp, drag, 0, DropLocation::Into));
        assert_eq!(gp.nodes[1].parent, 0);
        // Into a layer refused.
        let drag2 = DragNode {
            grease_pencil_id: 1,
            node_index: 2,
            kind: NodeKind::Layer,
        };
        assert!(!on_drop(&mut gp, drag2, 1, DropLocation::Into));
        assert_eq!(
            drop_tooltip(&gp, drag2, 0, DropLocation::Before),
            "Move layer Lines above Sketch"
        );
    }
    #[test]
    fn delete_group_reparents_children() {
        let mut gp = gp();
        assert!(delete_item(&mut gp, 3));
        // "Color" now child of "Sketch" (index 0).
        let color = gp.nodes.iter().find(|n| n.name == "Color").unwrap();
        assert_eq!(color.parent, 0);
    }
}
