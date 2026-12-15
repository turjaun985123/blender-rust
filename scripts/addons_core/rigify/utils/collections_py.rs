//! Layer-collection search/filter/ensure logic over an owned tree model.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/utils/collections.py";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str = "written-partial: bpy Collection/LayerCollection/Context objects and linking";
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Collection { pub name: String, pub hide_viewport: bool, pub hide_render: bool,
    pub hide_select: bool, pub library: bool, pub objects: Vec<String>, pub children: Vec<String> }
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LayerCollection { pub collection: Collection, pub exclude: bool,
    pub hide_viewport: bool, pub children: Vec<LayerCollection> }
impl LayerCollection {
    pub fn new(name: &str) -> Self { Self { collection: Collection{name:name.into(),..Default::default()}, ..Default::default() } }
}
pub fn find_layer_collection_by_collection(root: &LayerCollection, name: &str) -> Option<Vec<usize>> {
    if root.collection.name == name { return Some(vec![]); }
    for (i, child) in root.children.iter().enumerate() {
        if let Some(mut p) = find_layer_collection_by_collection(child, name) {
            let mut out = vec![i]; out.append(&mut p); return Some(out);
        }
    }
    None
}
pub fn get_at<'a>(mut node: &'a LayerCollection, path: &[usize]) -> Option<&'a LayerCollection> {
    for &i in path { node = node.children.get(i)?; } Some(node)
}
/// Excluded/filtered nodes prune their subtree (matching original).
pub fn list_layer_collections(root: &LayerCollection, visible: bool, selectable: bool) -> Vec<String> {
    if root.exclude { return vec![]; }
    let is_visible = !(root.hide_viewport || root.collection.hide_viewport);
    let is_selectable = is_visible && !root.collection.hide_select;
    if (selectable && !is_selectable) || (visible && !is_visible) { return vec![]; }
    let mut out = vec![root.collection.name.clone()];
    for c in &root.children { out.extend(list_layer_collections(c, visible, selectable)); }
    out
}
pub fn filter_layer_collections_by_object<'a>(lcs: &[&'a LayerCollection], obj: &str) -> Vec<&'a LayerCollection> {
    lcs.iter().copied().filter(|lc| lc.collection.objects.iter().any(|o| o==obj)).collect()
}
#[derive(Debug, Clone, PartialEq)]
pub enum EnsureAction { ReuseExisting, CreateAndLinkExcluded, LinkExistingExcluded }
pub fn ensure_collection_plan(exists_local: bool, in_view_layer: bool) -> EnsureAction {
    if !exists_local { EnsureAction::CreateAndLinkExcluded }
    else if !in_view_layer { EnsureAction::LinkExistingExcluded }
    else { EnsureAction::ReuseExisting }
}
pub fn new_collection(name: &str, hidden: bool) -> Collection {
    Collection { name: name.into(), hide_viewport: hidden, hide_render: hidden, ..Default::default() }
}
#[cfg(test)]
mod tests { use super::*;
 #[test] fn tree() {
   let mut root = LayerCollection::new("Scene");
   let mut a = LayerCollection::new("A"); a.collection.objects.push("Cube".into());
   a.children.push(LayerCollection::new("B")); root.children.push(a);
   assert_eq!(find_layer_collection_by_collection(&root,"B"), Some(vec![0,0]));
   assert_eq!(list_layer_collections(&root,false,false), vec!["Scene","A","B"]);
   root.children[0].exclude = true;
   assert_eq!(list_layer_collections(&root,false,false), vec!["Scene"]);
 } }
