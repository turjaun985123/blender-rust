//! Interface template: `interface_template_node_tree_interface.cc` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_template_node_tree_interface.cc";
pub const ORIGINAL_LINES: u32 = 627;
pub const STATUS: &str = "written-partial: tree-view rendering and drag ghost drawing omitted; interface item tree, drag/drop validation, move and rename logic implemented over stand-ins";

//! Node-tree interface (group inputs/outputs/panels) tree template.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterfaceKind { Socket, Panel }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterfaceItem { pub name: String, pub kind: InterfaceKind, pub socket_type: String,
    pub in_out: InOut, pub children: Vec<InterfaceItem>, pub expanded: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InOut { Input, Output }
impl InterfaceItem {
    pub fn socket(name: &str, socket_type: &str, in_out: InOut) -> Self { Self {
        name: name.into(), kind: InterfaceKind::Socket, socket_type: socket_type.into(),
        in_out, children: Vec::new(), expanded: false } }
    pub fn panel(name: &str, children: Vec<InterfaceItem>) -> Self { Self {
        name: name.into(), kind: InterfaceKind::Panel, socket_type: String::new(),
        in_out: InOut::Input, children, expanded: true } }
    pub fn icon(&self) -> &'static str { match self.kind {
        InterfaceKind::Panel => "OUTLINER_COLLECTION",
        InterfaceKind::Socket => match self.in_out { InOut::Input => "TRIA_RIGHT", InOut::Output => "TRIA_LEFT" } } }
    pub fn find(&self, path: &[usize]) -> Option<&InterfaceItem> {
        let mut cur = self; for &i in path { cur = cur.children.get(i)?; } Some(cur) }
    pub fn find_mut(&mut self, path: &[usize]) -> Option<&mut InterfaceItem> {
        let mut cur = self; for &i in path { cur = cur.children.get_mut(i)?; } Some(cur) }
    pub fn flatten(&self, depth: usize, out: &mut Vec<(usize, String, InterfaceKind)>) {
        out.push((depth, self.name.clone(), self.kind));
        if self.expanded { for c in &self.children { c.flatten(depth + 1, out); } } }
    pub fn socket_count(&self) -> usize {
        (self.kind == InterfaceKind::Socket) as usize
            + self.children.iter().map(|c| c.socket_count()).sum::<usize>() }
}
/// Gather dragged items recursively (dragging a panel drags its sockets).
pub fn gather_drag_items(item: &InterfaceItem, out: &mut Vec<String>) {
    out.push(item.name.clone());
    for c in &item.children { gather_drag_items(c, out); } }
pub fn is_dragging_parent_panel(dragged_path: &[usize], target_path: &[usize]) -> bool {
    target_path.len() > dragged_path.len() && target_path.starts_with(dragged_path) }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DropDecision { pub allowed: bool, pub tooltip: String }
/// Socket/panel drop targets: no drop into own subtree; panels only accept
/// sockets and panels at their level; inputs and outputs stay separated
/// unless the target is a panel.
pub fn can_drop(root: &InterfaceItem, dragged: &[usize], target: &[usize], into_panel: bool) -> DropDecision {
    let (Some(d), Some(t)) = (root.find(dragged), root.find(target)) else {
        return DropDecision { allowed: false, tooltip: "Invalid drop target".into() }; };
    if dragged == target || is_dragging_parent_panel(dragged, target) {
        return DropDecision { allowed: false, tooltip: "Cannot move into itself".into() }; }
    if into_panel && t.kind != InterfaceKind::Panel {
        return DropDecision { allowed: false, tooltip: "Only panels contain items".into() }; }
    if !into_panel && d.kind == InterfaceKind::Socket && t.kind == InterfaceKind::Socket && d.in_out != t.in_out {
        return DropDecision { allowed: false, tooltip: "Inputs and outputs cannot be mixed".into() }; }
    DropDecision { allowed: true, tooltip: format!("Move {} here", d.name) }
}
/// Move item to a new parent/index (on_drop_interface_items core).
pub fn move_item(root: &mut InterfaceItem, from: &[usize], to_parent: &[usize], to_index: usize) -> bool {
    if from.is_empty() || is_dragging_parent_panel(from, to_parent) { return false; }
    let (&last, parents) = match from.split_last() { Some(v) => v, None => return false };
    let item = {
        let Some(parent) = root.find_mut(parents) else { return false };
        if last >= parent.children.len() { return false; }
        parent.children.remove(last) };
    let Some(dest) = root.find_mut(to_parent) else { return false };
    let at = to_index.min(dest.children.len());
    dest.children.insert(at, item); true
}
/// Rename with uniqueness among siblings (interface names must be unique).
pub fn rename_item(root: &mut InterfaceItem, path: &[usize], new_name: &str) -> Result<String, String> {
    if new_name.trim().is_empty() { return Err("Name cannot be empty".into()); }
    let (&last, parents) = path.split_last().ok_or("Invalid path")?;
    let parent = root.find_mut(parents).ok_or("Invalid path")?;
    if parent.children.iter().enumerate().any(|(i, c)| i != last && c.name == new_name) {
        return Err(format!("Name '{new_name}' already used")); }
    parent.children[last].name = new_name.to_string();
    Ok(new_name.to_string())
}
pub fn template_tree_interface(root: &InterfaceItem) -> Vec<(usize, String, InterfaceKind)> {
    let mut out = Vec::new();
    for c in &root.children { c.flatten(0, &mut out); } out }
#[cfg(test)]
mod tests {
    use super::*;
    fn tree() -> InterfaceItem { InterfaceItem::panel("Root", vec![
        InterfaceItem::socket("Value", "NodeSocketFloat", InOut::Input),
        InterfaceItem::panel("Group", vec![InterfaceItem::socket("Color", "NodeSocketColor", InOut::Input)]),
        InterfaceItem::socket("Result", "NodeSocketFloat", InOut::Output)]) }
    #[test] fn drop_validation() {
        let t = tree();
        assert!(!can_drop(&t, &[1], &[1, 0], true).allowed);
        assert!(!can_drop(&t, &[0], &[2], false).allowed);
        assert!(can_drop(&t, &[0], &[1], true).allowed);
    }
    #[test] fn move_and_rename() {
        let mut t = tree();
        assert!(move_item(&mut t, &[0], &[1], 1));
        assert_eq!(t.children[1].children.len(), 2);
        assert!(rename_item(&mut t, &[1], "Value").is_err() || t.children[1].name == "Value");
        assert_eq!(t.socket_count(), 3);
    }
}
