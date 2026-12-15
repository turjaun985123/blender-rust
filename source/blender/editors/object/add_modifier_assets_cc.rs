//! Add-modifier asset menus: catalog tree filtering (geometry-node
//! modifier assets), unassigned/local asset handling, root catalog
//! menu composition per object type, and the add-node-group operator.
pub const ORIGINAL_PATH: &str = "source/blender/editors/object/add_modifier_assets.cc";
pub const ORIGINAL_LINES: u32 = 447;
pub const STATUS: &str = "written-partial: asset-system library loading, UI menu drawing, RNA operator plumbing and modifier creation internals omitted; catalog filtering/tree, menu composition and operator resolution logic implemented over stand-ins";

pub const OPERATOR_IDNAME: &str = "OBJECT_OT_modifier_add_node_group";
pub const MENU_CATALOG_ASSETS: &str = "OBJECT_MT_add_modifier_catalog_assets";
pub const MENU_UNASSIGNED_ASSETS: &str = "OBJECT_MT_add_modifier_unassigned_assets";
pub const MENU_ROOT_CATALOGS: &str = "OBJECT_MT_modifier_add_root_catalogs";
pub const GEO_NODE_ASSET_MODIFIER: i32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryKind { Local, Essentials, OnlineEssentials, User, Project }
#[derive(Clone, Debug, PartialEq)]
pub struct Asset {
    pub name: String,
    /// Catalog path, '/'-separated; empty = unassigned.
    pub catalog_path: String,
    pub library: LibraryKind,
    /// Metadata "type" idprop: geometry node tree type value.
    pub tree_type_is_geometry: bool,
    /// Metadata geometry_node_asset_traits_flag.
    pub traits_flag: i32,
    pub is_node_tree: bool,
}
impl Asset {
    /// The metadata filter of build_catalog_tree.
    pub fn is_modifier_asset(&self) -> bool {
        self.is_node_tree && self.tree_type_is_geometry
            && self.traits_flag & GEO_NODE_ASSET_MODIFIER != 0
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CatalogNode {
    pub name: String,
    pub path: String,
    pub assets: Vec<String>,
    pub children: Vec<CatalogNode>,
}
impl CatalogNode {
    fn child_mut(&mut self, name: &str, path: &str) -> &mut CatalogNode {
        if let Some(pos) = self.children.iter().position(|c| c.name == name) {
            return &mut self.children[pos];
        }
        self.children.push(CatalogNode { name: name.to_string(), path: path.to_string(), ..Default::default() });
        self.children.last_mut().unwrap()
    }
    pub fn find(&self, path: &str) -> Option<&CatalogNode> {
        if self.path == path { return Some(self); }
        self.children.iter().find_map(|c| c.find(path))
    }
    pub fn is_empty(&self) -> bool { self.children.is_empty() && self.assets.is_empty() }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetItemTree {
    pub root: CatalogNode,
    pub unassigned_assets: Vec<String>,
}
/// build_catalog_tree: keep modifier assets only, nest by catalog
/// path, collect path-less assets as unassigned.
pub fn build_catalog_tree(assets: &[Asset]) -> AssetItemTree {
    let mut tree = AssetItemTree::default();
    for asset in assets.iter().filter(|a| a.is_modifier_asset()) {
        if asset.catalog_path.is_empty() {
            tree.unassigned_assets.push(asset.name.clone());
            continue;
        }
        let mut node = &mut tree.root;
        let mut path = String::new();
        for part in asset.catalog_path.split('/').filter(|p| !p.is_empty()) {
            if !path.is_empty() { path.push('/'); }
            path.push_str(part);
            node = node.child_mut(part, &path.clone());
        }
        node.assets.push(asset.name.clone());
    }
    tree
}
/// catalog_assets_draw content: assets at a path (optionally skipping
/// essentials) plus child catalog names; None when nothing to draw.
pub fn catalog_menu_items(tree: &AssetItemTree, assets: &[Asset], path: &str, skip_essentials: bool)
    -> Option<(Vec<String>, Vec<String>)>
{
    let node = tree.root.find(path)?;
    let items: Vec<String> = node.assets.iter().filter(|name| {
        !skip_essentials || assets.iter().find(|a| &a.name == *name)
            .map(|a| !matches!(a.library, LibraryKind::Essentials | LibraryKind::OnlineEssentials))
            .unwrap_or(true)
    }).cloned().collect();
    if items.is_empty() && node.children.is_empty() { return None; }
    Some((items, node.children.iter().map(|c| c.name.clone()).collect()))
}

#[derive(Clone, Debug, PartialEq)]
pub struct LocalNodeGroup {
    pub name: String,
    pub has_library_reference: bool,
    pub has_asset_data: bool,
    pub traits_flag: Option<i32>,
}
impl LocalNodeGroup {
    fn is_unassigned_local(&self) -> bool {
        !self.has_library_reference && !self.has_asset_data
            && self.traits_flag.map(|f| f & GEO_NODE_ASSET_MODIFIER != 0).unwrap_or(false)
    }
}
/// unassigned_local_poll.
pub fn unassigned_local_poll(groups: &[LocalNodeGroup]) -> bool {
    groups.iter().any(|g| g.is_unassigned_local())
}
/// unassigned_assets_draw content: unassigned assets, then a
/// "Non-Assets" section of local groups when any exist.
pub fn unassigned_menu_items(tree: &AssetItemTree, groups: &[LocalNodeGroup]) -> (Vec<String>, Vec<String>) {
    let locals: Vec<String> = groups.iter().filter(|g| g.is_unassigned_local()).map(|g| g.name.clone()).collect();
    (tree.unassigned_assets.clone(), locals)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType { Mesh, CurvesLegacy, Font, Surf, Lattice, Volume, GreasePencil, Other }
/// Built-in modifier menus already shown for the object type; root
/// catalogs with these names are not duplicated in the asset menu.
pub fn builtin_menus(object_type: ObjectType) -> Vec<&'static str> {
    use ObjectType::*;
    let mut menus = Vec::new();
    if matches!(object_type, Mesh | CurvesLegacy | Font | Surf | Lattice) { menus.push("Edit"); }
    if matches!(object_type, Mesh | CurvesLegacy | Font | Surf | Volume | GreasePencil) { menus.push("Generate"); }
    if matches!(object_type, Mesh | CurvesLegacy | Font | Surf | Lattice | Volume) { menus.push("Deform"); }
    if object_type == Mesh { menus.push("Normals"); }
    if matches!(object_type, Mesh | CurvesLegacy | Font | Surf | Lattice) { menus.push("Physics"); }
    menus
}
#[derive(Clone, Debug, PartialEq)]
pub struct RootMenu {
    pub loading_label: bool,
    pub catalogs: Vec<String>,
    pub show_unassigned: bool,
}
/// root_catalogs_draw composition. None = draw nothing (no object, or
/// empty tree once loading finished).
pub fn root_catalogs_menu(has_object: bool, object_type: ObjectType, tree: &AssetItemTree,
                          loading_finished: bool, has_unassigned_local: bool) -> Option<RootMenu> {
    if !has_object { return None; }
    if tree.root.is_empty() && loading_finished { return None; }
    let builtin = builtin_menus(object_type);
    let catalogs: Vec<String> = tree.root.children.iter()
        .filter(|c| !builtin.contains(&c.name.as_str()))
        .map(|c| c.name.clone()).collect();
    Some(RootMenu {
        loading_label: !loading_finished,
        catalogs,
        show_unassigned: !tree.unassigned_assets.is_empty() || has_unassigned_local,
    })
}

/// get_node_group / modifier_add_asset_exec resolution: an asset
/// reference wins, else a local group by name; error text otherwise.
pub fn resolve_node_group<'a>(asset_name: Option<&str>, local_name: Option<&str>,
                              assets: &'a [Asset], groups: &'a [LocalNodeGroup])
    -> Result<&'a str, String>
{
    if let Some(name) = asset_name {
        if let Some(asset) = assets.iter().find(|a| a.name == name && a.is_modifier_asset()) {
            return Ok(&asset.name);
        }
        return Err(format!("Asset '{name}' not found"));
    }
    if let Some(name) = local_name {
        if let Some(group) = groups.iter().find(|g| g.name == name) {
            return Ok(&group.name);
        }
        return Err(format!("Node group '{name}' not found"));
    }
    Err("No node group specified".to_string())
}
/// modifier_add_asset_get_description.
pub fn operator_description(asset_description: Option<&str>) -> String {
    match asset_description {
        Some(desc) if !desc.is_empty() => desc.to_string(),
        _ => "Add a procedural operation/effect to the active object".to_string(),
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str, pub description: &'static str }
pub const OPERATOR: OperatorDef = OperatorDef {
    idname: OPERATOR_IDNAME, name: "Add Modifier",
    description: "Add a procedural operation/effect to the active object",
};
/// Menu types registered by object_modifier_add_asset_register.
pub const MENU_TYPES: &[&str] = &[MENU_UNASSIGNED_ASSETS, MENU_CATALOG_ASSETS, MENU_ROOT_CATALOGS];

#[cfg(test)]
mod tests {
    use super::*;
    fn asset(name: &str, path: &str) -> Asset {
        Asset { name: name.into(), catalog_path: path.into(), library: LibraryKind::Essentials,
                tree_type_is_geometry: true, traits_flag: GEO_NODE_ASSET_MODIFIER, is_node_tree: true }
    }
    #[test] fn catalog_tree() {
        let assets = vec![asset("Scatter", "Generate"), asset("Smooth", "Deform/Smooth"),
                          asset("Loose", ""), Asset { traits_flag: 0, ..asset("NotMod", "Generate") }];
        let tree = build_catalog_tree(&assets);
        assert_eq!(tree.unassigned_assets, vec!["Loose"]);
        assert!(tree.root.find("Deform/Smooth").is_some());
        let (items, _) = catalog_menu_items(&tree, &assets, "Generate", false).unwrap();
        assert_eq!(items, vec!["Scatter"]);
        assert!(catalog_menu_items(&tree, &assets, "Generate", true).is_none());
    }
    #[test] fn root_menu_and_resolve() {
        let assets = vec![asset("Scatter", "Generate"), asset("Custom", "My Tools")];
        let tree = build_catalog_tree(&assets);
        let menu = root_catalogs_menu(true, ObjectType::Mesh, &tree, true, false).unwrap();
        assert_eq!(menu.catalogs, vec!["My Tools"]);
        assert!(root_catalogs_menu(false, ObjectType::Mesh, &tree, true, false).is_none());
        assert_eq!(resolve_node_group(Some("Scatter"), None, &assets, &[]), Ok("Scatter"));
        assert!(resolve_node_group(Some("Nope"), None, &assets, &[]).is_err());
    }
}
