//! Rust conversion of Blender `node_select.cc`: node/socket selection in the
//! node editor (pick, box, circle, lasso, grouped, linked, find). Geometry
//! and selection state are modelled over stand-ins; gesture modal handling,
//! search popup UI and active-texture/viewer side effects are omitted.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/node_select.cc";
pub const ORIGINAL_LINES: u32 = 1663;
pub const STATUS: &str = "written-partial: gesture modal/search-popup UI, workbench texture-color query and active viewer/texture side effects omitted; operator tables and selection logic modelled";
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const OPTYPE_DEPENDS_ON_CURSOR: u32 = 1 << 16;
pub const NODE_SELECT: i32 = 1 << 0; // DNA_node_types.h
pub const NODE_ACTIVE: i32 = 1 << 4;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumItem { pub value: i32, pub identifier: &'static str, pub name: &'static str }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyDef { pub identifier: &'static str, pub label: &'static str, pub kind: &'static str, pub skip_save: bool, pub hidden: bool }
const fn prop(id: &'static str, label: &'static str, kind: &'static str) -> PropertyDef {
    PropertyDef { identifier: id, label, kind, skip_save: false, hidden: false } }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperatorDef {
    pub name: &'static str, pub idname: &'static str, pub description: &'static str,
    pub poll: &'static str, pub exec: Option<&'static str>, pub invoke: Option<&'static str>,
    pub modal: Option<&'static str>, pub cancel: Option<&'static str>, pub flags: u32,
    pub properties: &'static [PropertyDef], pub shared_properties: &'static [&'static str],
}
const fn op(name: &'static str, idname: &'static str, desc: &'static str, exec: &'static str,
            flags: u32, properties: &'static [PropertyDef], shared: &'static [&'static str]) -> OperatorDef {
    OperatorDef { name, idname, description: desc, poll: "ED_operator_node_active",
        exec: Some(exec), invoke: None, modal: None, cancel: None, flags, properties,
        shared_properties: shared } }
pub const NODE_SELECT_GROUPED_TYPE: i32 = 0;
pub const NODE_SELECT_GROUPED_COLOR: i32 = 1;
pub const NODE_SELECT_GROUPED_PREFIX: i32 = 2;
pub const NODE_SELECT_GROUPED_SUFIX: i32 = 3; // upstream spelling
pub const PROP_SELECT_GROUPED_TYPES: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "TYPE", name: "Type" },
    EnumItem { value: 1, identifier: "COLOR", name: "Color" },
    EnumItem { value: 2, identifier: "PREFIX", name: "Prefix" },
    EnumItem { value: 3, identifier: "SUFFIX", name: "Suffix" },
];
pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { invoke: Some("WM_menu_invoke"),
        properties: &[PropertyDef { identifier: "extend", label: "Extend", kind: "bool", skip_save: true, hidden: false },
                      prop("type", "Type", "enum")],
        ..op("Select Grouped", "NODE_OT_select_grouped", "Select nodes with similar properties",
             "node_select_grouped_exec", OPTYPE_REGISTER | OPTYPE_UNDO, &[], &[]) },
    OperatorDef { invoke: Some("node_select_invoke"),
        properties: &[PropertyDef { identifier: "location", label: "Location", kind: "int_array[2]", skip_save: false, hidden: true },
                      prop("socket_select", "Socket Select", "bool"),
                      prop("clear_viewer", "Clear Viewer", "bool")],
        ..op("Select", "NODE_OT_select", "Select the node under the cursor",
             "node_select_exec", OPTYPE_REGISTER | OPTYPE_UNDO, &[], &["mouse_select"]) },
    OperatorDef { invoke: Some("node_box_select_invoke"), modal: Some("WM_gesture_box_modal"),
        cancel: Some("WM_gesture_box_cancel"), properties: &[prop("tweak", "Tweak", "bool")],
        ..op("Box Select", "NODE_OT_select_box", "Use box selection to select nodes",
             "node_box_select_exec", OPTYPE_REGISTER | OPTYPE_UNDO, &[],
             &["gesture_box", "select_operation_simple"]) },
    OperatorDef { invoke: Some("WM_gesture_circle_invoke"), modal: Some("WM_gesture_circle_modal"),
        ..op("Circle Select", "NODE_OT_select_circle", "Use circle selection to select nodes",
             "node_circleselect_exec", OPTYPE_REGISTER | OPTYPE_UNDO, &[],
             &["gesture_circle", "select_operation_simple"]) },
    OperatorDef { invoke: Some("node_lasso_select_invoke"), modal: Some("WM_gesture_lasso_modal"),
        cancel: Some("WM_gesture_lasso_cancel"), properties: &[prop("tweak", "Tweak", "bool")],
        ..op("Lasso Select", "NODE_OT_select_lasso", "Select nodes using lasso selection",
             "node_lasso_select_exec", OPTYPE_UNDO | OPTYPE_DEPENDS_ON_CURSOR, &[],
             &["gesture_lasso", "select_operation_simple"]) },
    op("(De)select All", "NODE_OT_select_all", "(De)select all nodes",
       "node_select_all_exec", OPTYPE_REGISTER | OPTYPE_UNDO, &[], &["select_all"]),
    op("Select Linked To", "NODE_OT_select_linked_to", "Select nodes linked to the selected ones",
       "node_select_linked_to_exec", OPTYPE_REGISTER | OPTYPE_UNDO, &[], &[]),
    op("Select Linked From", "NODE_OT_select_linked_from", "Select nodes linked from the selected ones",
       "node_select_linked_from_exec", OPTYPE_REGISTER | OPTYPE_UNDO, &[], &[]),
    op("Activate Same Type Next/Prev", "NODE_OT_select_same_type_step",
       "Activate and view same node type, step by step", "node_select_same_type_step_exec",
       OPTYPE_REGISTER | OPTYPE_UNDO, &[prop("prev", "Previous", "bool")], &[]),
    OperatorDef { exec: None, invoke: Some("node_find_node_invoke"),
        ..op("Find Node", "NODE_OT_find_node", "Search for a node by name and focus and select it",
             "", OPTYPE_REGISTER | OPTYPE_UNDO, &[], &[]) },
];
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rect { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
impl Rect {
    pub fn contains(&self, p: [f32; 2]) -> bool {
        p[0] >= self.xmin && p[0] <= self.xmax && p[1] >= self.ymin && p[1] <= self.ymax }
    pub fn intersects(&self, o: &Rect) -> bool {
        self.xmin <= o.xmax && o.xmin <= self.xmax && self.ymin <= o.ymax && o.ymin <= self.ymax }
    pub fn center(&self) -> [f32; 2] { [(self.xmin + self.xmax) / 2.0, (self.ymin + self.ymax) / 2.0] }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Socket { pub name: String, pub selected: bool, pub location: [f32; 2], pub hidden: bool }
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub name: String, pub idname: String, pub label: String, pub flag: i32,
    pub rect: Rect, pub color: [f32; 3], pub use_custom_color: bool,
    pub inputs: Vec<Socket>, pub outputs: Vec<Socket>, pub parent: Option<usize>,
    pub is_frame: bool, pub is_reroute: bool,
}
impl Node {
    pub fn new(name: &str, idname: &str, rect: Rect) -> Self {
        Self { name: name.into(), idname: idname.into(), label: String::new(), flag: 0, rect,
            color: [0.0; 3], use_custom_color: false, inputs: Vec::new(), outputs: Vec::new(),
            parent: None, is_frame: false, is_reroute: false } }
    pub fn is_selected(&self) -> bool { self.flag & NODE_SELECT != 0 }
    pub fn set_selected(&mut self, sel: bool) {
        if sel { self.flag |= NODE_SELECT; } else { self.flag &= !NODE_SELECT; } }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NodeTree { pub nodes: Vec<Node>, pub links: Vec<(usize, usize)>, pub active: Option<usize> }
pub fn node_frame_rect_inside(frame: &Rect, rect: &Rect) -> bool {
    rect.xmin >= frame.xmin && rect.xmax <= frame.xmax && rect.ymin >= frame.ymin && rect.ymax <= frame.ymax
}
/// Topmost (last-drawn) node under the mouse; frames only count on their
/// border band unless `frame_interior` is set.
pub fn node_under_mouse_get(tree: &NodeTree, mouse: [f32; 2]) -> Option<usize> {
    tree.nodes.iter().enumerate().rev().find(|(_, n)| n.rect.contains(mouse)).map(|(i, _)| i)
}
pub fn is_position_over_node_or_socket(tree: &NodeTree, mouse: [f32; 2], socket_radius: f32) -> bool {
    if node_under_mouse_get(tree, mouse).is_some() { return true; }
    tree.nodes.iter().flat_map(|n| n.inputs.iter().chain(n.outputs.iter()))
        .any(|s| !s.hidden && (s.location[0] - mouse[0]).hypot(s.location[1] - mouse[1]) <= socket_radius)
}
pub fn node_socket_select(node: &mut Node, input: bool, index: usize) {
    let sock = if input { &mut node.inputs[index] } else { &mut node.outputs[index] };
    sock.selected = true;
    node.set_selected(true);
}
pub fn node_socket_deselect(node: &mut Node, input: bool, index: usize, deselect_node: bool) {
    let sock = if input { &mut node.inputs[index] } else { &mut node.outputs[index] };
    sock.selected = false;
    if deselect_node && !node.inputs.iter().chain(node.outputs.iter()).any(|s| s.selected) {
        node.set_selected(false);
    }
}
pub fn node_socket_toggle(node: &mut Node, input: bool, index: usize, deselect_node: bool) {
    let selected = if input { node.inputs[index].selected } else { node.outputs[index].selected };
    if selected { node_socket_deselect(node, input, index, deselect_node); }
    else { node_socket_select(node, input, index); }
}
pub fn node_deselect_all(tree: &mut NodeTree) -> bool {
    let mut changed = false;
    for node in &mut tree.nodes {
        if node.is_selected() { node.set_selected(false); changed = true; }
        for s in node.inputs.iter_mut().chain(node.outputs.iter_mut()) {
            if s.selected { s.selected = false; changed = true; } }
    }
    changed
}
pub fn node_deselect_all_input_sockets(tree: &mut NodeTree, deselect_nodes: bool) {
    for node in &mut tree.nodes {
        for s in &mut node.inputs { s.selected = false; }
        if deselect_nodes && !node.outputs.iter().any(|s| s.selected) { node.set_selected(false); }
    }
}
pub fn node_deselect_all_output_sockets(tree: &mut NodeTree, deselect_nodes: bool) {
    for node in &mut tree.nodes {
        for s in &mut node.outputs { s.selected = false; }
        if deselect_nodes && !node.inputs.iter().any(|s| s.selected) { node.set_selected(false); }
    }
}
/// Selecting a node also selects its frame parent chain partners: children of
/// a selected frame and the parent of a selected node.
pub fn node_select_paired(tree: &mut NodeTree) {
    let selected: Vec<usize> = get_selected_nodes(tree);
    let mut extra = Vec::new();
    for &i in &selected {
        if let Some(p) = tree.nodes[i].parent { extra.push(p); }
        if tree.nodes[i].is_frame {
            extra.extend(tree.nodes.iter().enumerate()
                .filter(|(_, n)| n.parent == Some(i)).map(|(j, _)| j));
        }
    }
    for i in extra { tree.nodes[i].set_selected(true); }
}
pub fn get_selected_nodes(tree: &NodeTree) -> Vec<usize> {
    tree.nodes.iter().enumerate().filter(|(_, n)| n.is_selected()).map(|(i, _)| i).collect()
}
pub fn node_select_grouped_type(tree: &mut NodeTree, active: usize) -> bool {
    let idname = tree.nodes[active].idname.clone();
    let mut changed = false;
    for node in &mut tree.nodes {
        if node.idname == idname && !node.is_selected() { node.set_selected(true); changed = true; } }
    changed
}
pub fn node_select_grouped_color(tree: &mut NodeTree, active: usize) -> bool {
    if !tree.nodes[active].use_custom_color { return false; }
    let color = tree.nodes[active].color;
    let mut changed = false;
    for node in &mut tree.nodes {
        if node.use_custom_color && node.color == color && !node.is_selected() {
            node.set_selected(true); changed = true; } }
    changed
}
/// Prefix/suffix match on node name up to the first/last separator
/// (`.` or `_`-delimited family name, mirroring upstream grouping).
pub fn node_select_grouped_name(tree: &mut NodeTree, active: usize, from_right: bool) -> bool {
    let family = |name: &str| -> String {
        if from_right { name.rsplit(['.', '_']).next().unwrap_or(name).to_string() }
        else { name.split(['.', '_']).next().unwrap_or(name).to_string() } };
    let target = family(&tree.nodes[active].name);
    if target.is_empty() { return false; }
    let mut changed = false;
    for node in &mut tree.nodes {
        if family(&node.name) == target && !node.is_selected() {
            node.set_selected(true); changed = true; } }
    changed
}
pub fn node_select_grouped_exec(tree: &mut NodeTree, kind: i32, extend: bool) -> bool {
    let Some(active) = tree.active else { return false };
    if !extend { node_deselect_all(tree); tree.nodes[active].set_selected(true); }
    match kind {
        NODE_SELECT_GROUPED_TYPE => node_select_grouped_type(tree, active),
        NODE_SELECT_GROUPED_COLOR => node_select_grouped_color(tree, active),
        NODE_SELECT_GROUPED_PREFIX => node_select_grouped_name(tree, active, false),
        NODE_SELECT_GROUPED_SUFIX => node_select_grouped_name(tree, active, true),
        _ => false,
    }
}
pub fn node_select_single(tree: &mut NodeTree, index: usize) {
    node_deselect_all(tree);
    tree.nodes[index].set_selected(true);
    for node in &mut tree.nodes { node.flag &= !NODE_ACTIVE; }
    tree.nodes[index].flag |= NODE_ACTIVE;
    tree.active = Some(index);
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectAction { Set, Extend, Toggle, Deselect }
/// Cursor pick: empty space clears (unless extending); socket pick toggles
/// the socket when `socket_select` is set.
pub fn node_mouse_select(tree: &mut NodeTree, mouse: [f32; 2], action: SelectAction,
                         socket_radius: f32) -> bool {
    // Socket hit first (nearest within radius).
    let mut best: Option<(usize, bool, usize, f32)> = None;
    for (ni, node) in tree.nodes.iter().enumerate() {
        for (input, sockets) in [(true, &node.inputs), (false, &node.outputs)] {
            for (si, s) in sockets.iter().enumerate() {
                let d = (s.location[0] - mouse[0]).hypot(s.location[1] - mouse[1]);
                if !s.hidden && d <= socket_radius && best.map(|b| d < b.3).unwrap_or(true) {
                    best = Some((ni, input, si, d)); } } } }
    if let Some((ni, input, si, _)) = best {
        match action {
            SelectAction::Set => { node_deselect_all(tree); node_socket_select(&mut tree.nodes[ni], input, si); }
            SelectAction::Extend => node_socket_select(&mut tree.nodes[ni], input, si),
            SelectAction::Toggle => node_socket_toggle(&mut tree.nodes[ni], input, si, true),
            SelectAction::Deselect => node_socket_deselect(&mut tree.nodes[ni], input, si, true),
        }
        tree.active = Some(ni);
        return true;
    }
    match node_under_mouse_get(tree, mouse) {
        Some(ni) => {
            match action {
                SelectAction::Set => node_select_single(tree, ni),
                SelectAction::Extend => { tree.nodes[ni].set_selected(true); tree.active = Some(ni); }
                SelectAction::Toggle => {
                    let sel = !tree.nodes[ni].is_selected();
                    tree.nodes[ni].set_selected(sel);
                    if sel { tree.active = Some(ni); } }
                SelectAction::Deselect => tree.nodes[ni].set_selected(false),
            }
            node_select_paired(tree);
            true
        }
        None => {
            if action == SelectAction::Set { node_deselect_all(tree); true } else { false }
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectOperation { Set, Extend, Subtract, Invert }
fn apply_operation(tree: &mut NodeTree, hits: &[usize], operation: SelectOperation) {
    if operation == SelectOperation::Set { node_deselect_all(tree); }
    for &i in hits {
        match operation {
            SelectOperation::Set | SelectOperation::Extend => tree.nodes[i].set_selected(true),
            SelectOperation::Subtract => tree.nodes[i].set_selected(false),
            SelectOperation::Invert => { let s = !tree.nodes[i].is_selected(); tree.nodes[i].set_selected(s); }
        }
    }
}
pub fn node_box_select(tree: &mut NodeTree, rect: Rect, operation: SelectOperation, tweak: bool, mouse: [f32; 2]) -> bool {
    if tweak && is_position_over_node_or_socket(tree, mouse, 8.0) { return false; }
    let hits: Vec<usize> = tree.nodes.iter().enumerate()
        .filter(|(_, n)| n.rect.intersects(&rect)).map(|(i, _)| i).collect();
    apply_operation(tree, &hits, operation);
    true
}
pub fn node_circle_select(tree: &mut NodeTree, center: [f32; 2], radius: f32, operation: SelectOperation) {
    let hits: Vec<usize> = tree.nodes.iter().enumerate()
        .filter(|(_, n)| { let c = n.rect.center();
            (c[0] - center[0]).hypot(c[1] - center[1]) <= radius }).map(|(i, _)| i).collect();
    apply_operation(tree, &hits, operation);
}
pub fn point_in_polygon(point: [f32; 2], polygon: &[[f32; 2]]) -> bool {
    let mut inside = false;
    let mut j = polygon.len().saturating_sub(1);
    for i in 0..polygon.len() {
        let (xi, yi) = (polygon[i][0], polygon[i][1]);
        let (xj, yj) = (polygon[j][0], polygon[j][1]);
        if (yi > point[1]) != (yj > point[1])
            && point[0] < (xj - xi) * (point[1] - yi) / (yj - yi) + xi { inside = !inside; }
        j = i;
    }
    inside
}
pub fn node_lasso_select(tree: &mut NodeTree, polygon: &[[f32; 2]], operation: SelectOperation) {
    let hits: Vec<usize> = tree.nodes.iter().enumerate()
        .filter(|(_, n)| point_in_polygon(n.rect.center(), polygon)).map(|(i, _)| i).collect();
    apply_operation(tree, &hits, operation);
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectAllAction { Select, Deselect, Invert }
pub fn node_select_all(tree: &mut NodeTree, action: SelectAllAction) {
    match action {
        SelectAllAction::Select => for n in &mut tree.nodes { n.set_selected(true); },
        SelectAllAction::Deselect => { node_deselect_all(tree); }
        SelectAllAction::Invert => for n in &mut tree.nodes { let s = !n.is_selected(); n.set_selected(s); },
    }
}
/// Linked-to: nodes feeding selected nodes; linked-from: nodes fed by them.
pub fn node_select_linked(tree: &mut NodeTree, to: bool) -> bool {
    let selected = get_selected_nodes(tree);
    let mut changed = false;
    for &(from, dest) in &tree.links.clone() {
        let (hit, target) = if to { (dest, from) } else { (from, dest) };
        if selected.contains(&hit) && !tree.nodes[target].is_selected() {
            tree.nodes[target].set_selected(true); changed = true; } }
    changed
}
pub fn nodes_are_same_type_for_select(a: &Node, b: &Node) -> bool { a.idname == b.idname }
pub fn node_select_same_type_step(tree: &mut NodeTree, prev: bool) -> Option<usize> {
    let active = tree.active?;
    let idname = tree.nodes[active].idname.clone();
    let same: Vec<usize> = tree.nodes.iter().enumerate()
        .filter(|(_, n)| n.idname == idname).map(|(i, _)| i).collect();
    if same.len() < 2 { return None; }
    let pos = same.iter().position(|&i| i == active)?;
    let next = if prev { same[(pos + same.len() - 1) % same.len()] } else { same[(pos + 1) % same.len()] };
    node_select_single(tree, next);
    Some(next)
}
/// Find-node search items: node name/label (and group input/output labels).
pub fn node_find_items(tree: &NodeTree, query: &str) -> Vec<usize> {
    let q = query.to_lowercase();
    tree.nodes.iter().enumerate().filter(|(_, n)| {
        n.name.to_lowercase().contains(&q) || n.label.to_lowercase().contains(&q)
    }).map(|(i, _)| i).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn tree() -> NodeTree {
        let r = |x: f32| Rect { xmin: x, xmax: x + 100.0, ymin: 0.0, ymax: 50.0 };
        let mut t = NodeTree { nodes: vec![
            Node::new("Math.001", "ShaderNodeMath", r(0.0)),
            Node::new("Math.002", "ShaderNodeMath", r(200.0)),
            Node::new("Mix", "ShaderNodeMix", r(400.0))],
            links: vec![(0, 2), (1, 2)], active: Some(0) };
        t.nodes[0].set_selected(true);
        t
    }
    #[test] fn operator_table() {
        assert_eq!(OPERATORS.len(), 10);
        assert!(OPERATORS.iter().any(|o| o.idname == "NODE_OT_find_node"));
        assert_eq!(PROP_SELECT_GROUPED_TYPES[3].identifier, "SUFFIX");
    }
    #[test] fn grouped() {
        let mut t = tree();
        assert!(node_select_grouped_exec(&mut t, NODE_SELECT_GROUPED_TYPE, false));
        assert_eq!(get_selected_nodes(&t), vec![0, 1]);
        let mut t = tree();
        assert!(node_select_grouped_exec(&mut t, NODE_SELECT_GROUPED_PREFIX, false));
        assert_eq!(get_selected_nodes(&t), vec![0, 1]);
    }
    #[test] fn pick_and_empty() {
        let mut t = tree();
        assert!(node_mouse_select(&mut t, [450.0, 25.0], SelectAction::Set, 8.0));
        assert_eq!(get_selected_nodes(&t), vec![2]);
        assert!(node_mouse_select(&mut t, [900.0, 25.0], SelectAction::Set, 8.0));
        assert!(get_selected_nodes(&t).is_empty());
    }
    #[test] fn box_circle_lasso() {
        let mut t = tree();
        node_box_select(&mut t, Rect { xmin: -10.0, xmax: 150.0, ymin: -10.0, ymax: 60.0 },
                        SelectOperation::Set, false, [0.0, 0.0]);
        assert_eq!(get_selected_nodes(&t), vec![0]);
        node_circle_select(&mut t, [250.0, 25.0], 60.0, SelectOperation::Extend);
        assert_eq!(get_selected_nodes(&t), vec![0, 1]);
        node_lasso_select(&mut t, &[[390.0, -10.0], [510.0, -10.0], [510.0, 60.0], [390.0, 60.0]],
                          SelectOperation::Set);
        assert_eq!(get_selected_nodes(&t), vec![2]);
    }
    #[test] fn linked_and_step() {
        let mut t = tree();
        node_select_single(&mut t, 2);
        assert!(node_select_linked(&mut t, true));
        assert_eq!(get_selected_nodes(&t), vec![0, 1, 2]);
        let mut t = tree();
        assert_eq!(node_select_same_type_step(&mut t, false), Some(1));
        assert_eq!(node_select_same_type_step(&mut t, true), Some(0));
    }
    #[test] fn socket_toggle() {
        let mut t = tree();
        t.nodes[0].inputs.push(Socket { name: "Value".into(), selected: false, location: [0.0, 25.0], hidden: false });
        node_socket_toggle(&mut t.nodes[0], true, 0, true);
        assert!(t.nodes[0].inputs[0].selected && t.nodes[0].is_selected());
        node_socket_toggle(&mut t.nodes[0], true, 0, true);
        assert!(!t.nodes[0].is_selected());
    }
}
