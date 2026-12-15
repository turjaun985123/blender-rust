//! Interface template: `interface_template_light_linking.cc` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_template_light_linking.cc";
pub const ORIGINAL_LINES: u32 = 472;
pub const STATUS: &str = "written-partial: tree-view widget/drop-target rendering and RNA collection operators omitted; collection tree, drag/drop validation, reorder and link-state logic implemented over stand-ins";

//! Light-linking collection tree template.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkState { Include, Exclude, Mixed }
impl LinkState {
    pub fn icon(self) -> &'static str { match self {
        Self::Include => "CHECKBOX_HLT", Self::Exclude => "CHECKBOX_DEHLT", Self::Mixed => "REMOVE" } }
    pub fn toggled(self) -> Self { match self { Self::Include => Self::Exclude, _ => Self::Include } }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkItem { pub name: String, pub is_collection: bool, pub state: LinkState,
    pub children: Vec<LinkItem>, pub expanded: bool }
impl LinkItem {
    pub fn object(name: &str, state: LinkState) -> Self { Self { name: name.into(),
        is_collection: false, state, children: Vec::new(), expanded: false } }
    pub fn collection(name: &str, children: Vec<LinkItem>) -> Self {
        let mut c = Self { name: name.into(), is_collection: true, state: LinkState::Mixed,
            children, expanded: true }; c.refresh_state(); c }
    /// Collection state is derived: all-include, all-exclude, else mixed.
    pub fn refresh_state(&mut self) {
        if !self.is_collection { return; }
        for c in &mut self.children { c.refresh_state(); }
        self.state = if self.children.is_empty() { LinkState::Exclude }
            else if self.children.iter().all(|c| c.state == LinkState::Include) { LinkState::Include }
            else if self.children.iter().all(|c| c.state == LinkState::Exclude) { LinkState::Exclude }
            else { LinkState::Mixed };
    }
    pub fn set_recursive(&mut self, state: LinkState) {
        self.state = state;
        for c in &mut self.children { c.set_recursive(state); }
        self.refresh_state();
    }
    pub fn find_mut(&mut self, path: &[usize]) -> Option<&mut LinkItem> {
        let mut cur = self;
        for &i in path { cur = cur.children.get_mut(i)?; }
        Some(cur)
    }
    pub fn visible_rows(&self, depth: usize, out: &mut Vec<(usize, String, LinkState, bool)>) {
        out.push((depth, self.name.clone(), self.state, self.is_collection));
        if self.expanded { for c in &self.children { c.visible_rows(depth + 1, out); } }
    }
    pub fn count_linked(&self) -> usize {
        (if !self.is_collection && self.state == LinkState::Include { 1 } else { 0 })
            + self.children.iter().map(|c| c.count_linked()).sum::<usize>()
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DropKind { IntoCollection, InsertBefore, InsertAfter, Reorder }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DropDecision { pub allowed: bool, pub tooltip: String }
/// Drop-target validation: items may drop into collections or between
/// siblings; a collection may not drop into itself or its descendants.
pub fn can_drop(dragged_path: &[usize], target_path: &[usize], kind: DropKind,
                target_is_collection: bool) -> DropDecision {
    if dragged_path == target_path {
        return DropDecision { allowed: false, tooltip: "Cannot drop onto itself".into() }; }
    if target_path.starts_with(dragged_path) {
        return DropDecision { allowed: false, tooltip: "Cannot drop into own descendant".into() }; }
    if kind == DropKind::IntoCollection && !target_is_collection {
        return DropDecision { allowed: false, tooltip: "Only collections accept items".into() }; }
    let tip = match kind { DropKind::IntoCollection => "Add to collection",
        DropKind::InsertBefore => "Insert before", DropKind::InsertAfter => "Insert after",
        DropKind::Reorder => "Reorder" };
    DropDecision { allowed: true, tooltip: tip.into() }
}
/// Move a child within one parent list (reorder drop target).
pub fn reorder(children: &mut Vec<LinkItem>, from: usize, to: usize) -> bool {
    if from >= children.len() || to >= children.len() || from == to { return false; }
    let item = children.remove(from); children.insert(to, item); true
}
/// Insert a new empty collection at `index` (insert-collection drop target).
pub fn insert_collection(children: &mut Vec<LinkItem>, index: usize, name: &str) -> usize {
    let at = index.min(children.len());
    children.insert(at, LinkItem::collection(name, Vec::new())); at
}
/// Remove by path, refreshing ancestor states afterwards.
pub fn remove_at(root: &mut LinkItem, path: &[usize]) -> Option<LinkItem> {
    let (&last, parents) = path.split_last()?;
    let parent = root.find_mut(parents)?;
    if last >= parent.children.len() { return None; }
    let removed = parent.children.remove(last);
    root.refresh_state(); Some(removed)
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LightLinkingPanel { pub receiver_name: String, pub root: LinkItem, pub show_new_collection: bool }
pub fn template_light_linking_collection(receiver: &str, root: LinkItem) -> LightLinkingPanel {
    LightLinkingPanel { receiver_name: receiver.into(), root, show_new_collection: true }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn collection_state_derivation() {
        let mut c = LinkItem::collection("C", vec![
            LinkItem::object("A", LinkState::Include), LinkItem::object("B", LinkState::Exclude)]);
        assert_eq!(c.state, LinkState::Mixed);
        c.set_recursive(LinkState::Include);
        assert_eq!(c.state, LinkState::Include); assert_eq!(c.count_linked(), 2);
    }
    #[test] fn drop_rules() {
        assert!(!can_drop(&[0], &[0, 1], DropKind::IntoCollection, true).allowed);
        assert!(!can_drop(&[0], &[1], DropKind::IntoCollection, false).allowed);
        assert!(can_drop(&[0], &[1], DropKind::InsertBefore, false).allowed);
    }
    #[test] fn reorder_and_remove() {
        let mut v = vec![LinkItem::object("A", LinkState::Include),
                         LinkItem::object("B", LinkState::Include),
                         LinkItem::object("C", LinkState::Exclude)];
        assert!(reorder(&mut v, 2, 0)); assert_eq!(v[0].name, "C");
        let mut root = LinkItem::collection("R", v);
        assert_eq!(remove_at(&mut root, &[0]).unwrap().name, "C");
        assert_eq!(root.state, LinkState::Include);
    }
}
