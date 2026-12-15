//! Add-scene-strip menu built from asset catalogs.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_add_menu_scene.cc";
pub const ORIGINAL_LINES: u32 = 249;
pub const STATUS: &str = "written-partial: asset catalog loading and menu drawing omitted";

/// Asset catalog node stand-in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogNode { pub name: String, pub assets: Vec<String>, pub children: Vec<CatalogNode> }
impl CatalogNode {
    pub fn asset_count(&self) -> usize {
        self.assets.len() + self.children.iter().map(|c| c.asset_count()).sum::<usize>()
    }
    /// Keep only branches containing scene assets (names ending in the scene
    /// marker used by the filtered catalog tree).
    pub fn filtered(&self, keep: &dyn Fn(&str) -> bool) -> Option<CatalogNode> {
        let assets: Vec<String> = self.assets.iter().filter(|a| keep(a)).cloned().collect();
        let children: Vec<CatalogNode> = self.children.iter().filter_map(|c| c.filtered(keep)).collect();
        if assets.is_empty() && children.is_empty() { None }
        else { Some(CatalogNode{name:self.name.clone(), assets, children}) }
    }
}
/// Menu entry produced for the add-scene menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SceneMenuEntry { pub catalog_path: String, pub asset_name: String,
    pub operator_idname: &'static str }
pub const ADD_SCENE_ASSET_OPERATOR: &str = "SEQUENCER_OT_add_scene_strip_from_scene_asset";
/// Flatten a catalog tree into menu entries, depth-first.
pub fn menu_entries(root: &CatalogNode) -> Vec<SceneMenuEntry> {
    fn walk(node: &CatalogNode, path: &str, out: &mut Vec<SceneMenuEntry>) {
        let here = if path.is_empty() { node.name.clone() } else { format!("{path}/{}", node.name) };
        for asset in &node.assets {
            out.push(SceneMenuEntry{catalog_path:here.clone(), asset_name:asset.clone(),
                operator_idname:ADD_SCENE_ASSET_OPERATOR});
        }
        for child in &node.children { walk(child, &here, out); }
    }
    let mut out = Vec::new(); walk(root, "", &mut out); out
}
/// Menu polls only in the sequencer with a scene that has an editing context,
/// and assets must have finished loading for catalog entries to show.
pub fn add_menu_poll(has_sequencer: bool) -> bool { has_sequencer }
pub fn all_loading_finished(pending_libraries: usize) -> bool { pending_libraries == 0 }
/// Assets not assigned to any catalog get their own menu section.
pub fn unassigned_entries(unassigned: &[String]) -> Vec<SceneMenuEntry> {
    unassigned.iter().map(|a| SceneMenuEntry{catalog_path:String::new(), asset_name:a.clone(),
        operator_idname:ADD_SCENE_ASSET_OPERATOR}).collect()
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn catalog_filter_and_flatten(){
   let root = CatalogNode{name:"Scenes".into(), assets:vec!["Intro".into()],
     children:vec![CatalogNode{name:"Empty".into(),assets:vec![],children:vec![]}]};
   let filtered = root.filtered(&|_| true).unwrap();
   assert_eq!(filtered.children.len(),0);
   let entries = menu_entries(&filtered);
   assert_eq!(entries.len(),1); assert_eq!(entries[0].catalog_path,"Scenes");
   assert!(all_loading_finished(0));
 }
}
