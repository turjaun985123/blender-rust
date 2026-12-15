//! Node-group asset entries in the Add/Swap menus: builtin menu paths per
//! tree type, catalog-tree filtering, and the menu layout decisions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_node/add_menu_assets.cc";
pub const ORIGINAL_LINES: u32 = 395;
pub const STATUS: &str =
    "written-partial: asset library loading and menu drawing modelled as data/layout items";

/// DNA `eNodeTree_Type` values.
pub const NTREE_SHADER: i32 = 0;
pub const NTREE_COMPOSIT: i32 = 1;
pub const NTREE_TEXTURE: i32 = 2;
pub const NTREE_GEOMETRY: i32 = 3;

pub const ADD_OPERATOR_ID: &str = "NODE_OT_add_group_asset";
pub const SWAP_OPERATOR_ID: &str = "NODE_OT_swap_group_asset";
pub const CATALOG_MENU_ID: &str = "NODE_MT_node_catalog_assets";
pub const UNASSIGNED_MENU_ID: &str = "NODE_MT_node_unassigned_assets";
pub const ADD_ROOT_MENU_ID: &str = "NODE_MT_node_add_root_catalogs";
pub const SWAP_ROOT_MENU_ID: &str = "NODE_MT_node_swap_root_catalogs";

/// Catalog paths already covered by builtin menus; assets filed under them
/// must not get a duplicate root catalog entry.
pub fn get_builtin_menus(tree_type: i32) -> &'static [&'static str] {
    match tree_type {
        NTREE_GEOMETRY => &[
            "Attribute", "Input", "Input/Constant", "Input/Gizmo", "Input/Group",
            "Input/Import", "Input/Scene", "Output", "Geometry", "Geometry/Material",
            "Geometry/Read", "Geometry/Sample", "Geometry/Write", "Geometry/Operations",
            "Curve", "Curve/Read", "Curve/Sample", "Curve/Write", "Curve/Operations",
            "Curve/Primitives", "Curve/Topology", "Grease Pencil", "Grease Pencil/Read",
            "Grease Pencil/Operations", "Grease Pencil/Write", "Instances", "Mesh",
            "Mesh/Read", "Mesh/Sample", "Mesh/Write", "Mesh/Operations",
            "Mesh/Primitives", "Mesh/Topology", "Mesh/UV", "Point", "Volume",
            "Volume/Read", "Volume/Sample", "Volume/Write", "Volume/Operations",
            "Volume/Primitives", "Simulation", "Color", "Texture", "Utilities",
            "Utilities/Bundle", "Utilities/Closure", "Utilities/Text",
            "Utilities/Vector", "Utilities/Field", "Utilities/List", "Utilities/Math",
            "Utilities/Matrix", "Utilities/Rotation", "Utilities/Sound",
            "Utilities/Deprecated", "Group", "Layout",
        ],
        NTREE_COMPOSIT => &[
            "Input", "Input/Constant", "Input/Scene", "Output", "Color",
            "Color/Adjust", "Creative", "Filter", "Filter/Blur", "Keying", "Mask",
            "Tracking", "Transform", "Texture", "Utilities", "Utilities/Bundle",
            "Utilities/Closure", "Utilities/Math", "Utilities/Matrix",
            "Utilities/Rotation", "Utilities/Text", "Utilities/Vector", "Group",
            "Layout",
        ],
        NTREE_SHADER => &[
            "Input", "Input/Constant", "Output", "Shader", "Displacement", "Color",
            "Texture", "Utilities", "Utilities/Bundle", "Utilities/Closure",
            "Utilities/Math", "Utilities/Text", "Utilities/Vector", "Group", "Layout",
        ],
        _ => &[],
    }
}

pub fn node_add_menu_poll(has_space_node: bool) -> bool {
    has_space_node
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    /// Value of the `type` metadata property, when present.
    pub tree_type: Option<i32>,
    pub catalog_path: Option<String>,
}

/// An asset belongs in the menu only when it is a node tree whose recorded
/// type matches the edited tree.
pub fn asset_matches_tree(asset: &Asset, tree_type: i32) -> bool {
    asset.tree_type == Some(tree_type)
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CatalogNode {
    pub path: String,
    pub children: Vec<CatalogNode>,
}

impl CatalogNode {
    pub fn has_children(&self) -> bool {
        !self.children.is_empty()
    }
    pub fn find(&self, path: &str) -> Option<&CatalogNode> {
        if self.path == path {
            return Some(self);
        }
        self.children.iter().find_map(|c| c.find(path))
    }
}

#[derive(Debug, Clone, Default)]
pub struct AssetItemTree {
    pub roots: Vec<CatalogNode>,
    pub assets_per_path: Vec<(String, Vec<Asset>)>,
    pub unassigned_assets: Vec<Asset>,
}

impl AssetItemTree {
    pub fn assets_at(&self, path: &str) -> &[Asset] {
        self.assets_per_path
            .iter()
            .find(|(p, _)| p == path)
            .map(|(_, a)| a.as_slice())
            .unwrap_or(&[])
    }
    pub fn catalog_item(&self, path: &str) -> Option<&CatalogNode> {
        self.roots.iter().find_map(|r| r.find(path))
    }
    pub fn catalogs_empty(&self) -> bool {
        self.roots.is_empty()
    }
}

/// Build the filtered tree: keep matching assets, split assigned/unassigned,
/// and materialise catalog nodes for every assigned path prefix.
pub fn build_catalog_tree(assets: &[Asset], tree_type: i32) -> AssetItemTree {
    let mut tree = AssetItemTree::default();
    for asset in assets.iter().filter(|a| asset_matches_tree(a, tree_type)) {
        match &asset.catalog_path {
            None => tree.unassigned_assets.push(asset.clone()),
            Some(path) => {
                ensure_catalog_path(&mut tree.roots, path);
                if let Some((_, list)) =
                    tree.assets_per_path.iter_mut().find(|(p, _)| p == path)
                {
                    list.push(asset.clone());
                } else {
                    tree.assets_per_path.push((path.clone(), vec![asset.clone()]));
                }
            }
        }
    }
    tree
}

fn ensure_catalog_path(roots: &mut Vec<CatalogNode>, path: &str) {
    let mut prefix = String::new();
    let mut level = roots;
    for part in path.split('/') {
        if !prefix.is_empty() {
            prefix.push('/');
        }
        prefix.push_str(part);
        let idx = match level.iter().position(|n| n.path == prefix) {
            Some(i) => i,
            None => {
                level.push(CatalogNode { path: prefix.clone(), children: Vec::new() });
                level.len() - 1
            }
        };
        level = &mut level[idx].children;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuItem {
    Separator,
    LoadingLabel,
    Asset { name: String, operator_id: String },
    CatalogMenu { path: String, operator_id: String },
    UnassignedMenu,
}

/// Layout for one catalog submenu: assets first, then child catalogs that
/// are not already builtin menus, one leading separator overall.
pub fn node_catalog_assets_draw(
    tree: &AssetItemTree,
    tree_type: i32,
    menu_path: Option<&str>,
    operator_id: Option<&str>,
) -> Vec<MenuItem> {
    let (Some(menu_path), Some(operator_id)) = (menu_path, operator_id) else {
        return Vec::new();
    };
    let Some(catalog) = tree.catalog_item(menu_path) else {
        return Vec::new();
    };
    let assets = tree.assets_at(menu_path);
    if assets.is_empty() && !catalog.has_children() {
        return Vec::new();
    }
    let builtin = get_builtin_menus(tree_type);
    let mut items = Vec::new();
    let mut separator_pending = true;
    for asset in assets {
        if separator_pending {
            items.push(MenuItem::Separator);
            separator_pending = false;
        }
        items.push(MenuItem::Asset {
            name: asset.name.clone(),
            operator_id: operator_id.to_string(),
        });
    }
    for child in &catalog.children {
        if builtin.contains(&child.path.as_str()) {
            continue;
        }
        if separator_pending {
            items.push(MenuItem::Separator);
            separator_pending = false;
        }
        items.push(MenuItem::CatalogMenu {
            path: child.path.clone(),
            operator_id: operator_id.to_string(),
        });
    }
    items
}

pub fn node_unassigned_assets_draw(
    tree: &AssetItemTree,
    operator_id: Option<&str>,
) -> Vec<MenuItem> {
    let Some(operator_id) = operator_id else {
        return Vec::new();
    };
    tree.unassigned_assets
        .iter()
        .map(|a| MenuItem::Asset {
            name: a.name.clone(),
            operator_id: operator_id.to_string(),
        })
        .collect()
}

/// Root-level layout shared by the Add and Swap menus.
pub fn root_catalogs_draw(
    tree: &AssetItemTree,
    tree_type: i32,
    loading_finished: bool,
    operator_id: &str,
) -> Vec<MenuItem> {
    if tree.catalogs_empty() && loading_finished && tree.unassigned_assets.is_empty() {
        return Vec::new();
    }
    let builtin = get_builtin_menus(tree_type);
    let mut items = vec![MenuItem::Separator];
    if !loading_finished {
        items.push(MenuItem::LoadingLabel);
    }
    for root in &tree.roots {
        if !builtin.contains(&root.path.as_str()) {
            items.push(MenuItem::CatalogMenu {
                path: root.path.clone(),
                operator_id: operator_id.to_string(),
            });
        }
    }
    if !tree.unassigned_assets.is_empty() {
        items.push(MenuItem::Separator);
        items.push(MenuItem::UnassignedMenu);
    }
    items
}

pub fn add_root_catalogs_draw(
    tree: &AssetItemTree,
    tree_type: i32,
    loading_finished: bool,
) -> Vec<MenuItem> {
    root_catalogs_draw(tree, tree_type, loading_finished, ADD_OPERATOR_ID)
}

pub fn swap_root_catalogs_draw(
    tree: &AssetItemTree,
    tree_type: i32,
    loading_finished: bool,
) -> Vec<MenuItem> {
    root_catalogs_draw(tree, tree_type, loading_finished, SWAP_OPERATOR_ID)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuType {
    pub idname: &'static str,
    pub context_dependent: bool,
    pub description: Option<&'static str>,
}

pub fn catalog_assets_menu_type() -> MenuType {
    MenuType { idname: CATALOG_MENU_ID, context_dependent: true, description: None }
}
pub fn unassigned_assets_menu_type() -> MenuType {
    MenuType {
        idname: UNASSIGNED_MENU_ID,
        context_dependent: true,
        description: Some(
            "Node group assets not assigned to a catalog.\nCatalogs can be assigned in the Asset Browser",
        ),
    }
}
pub fn add_root_catalogs_menu_type() -> MenuType {
    MenuType { idname: ADD_ROOT_MENU_ID, context_dependent: false, description: None }
}
pub fn swap_root_catalogs_menu_type() -> MenuType {
    MenuType { idname: SWAP_ROOT_MENU_ID, context_dependent: false, description: None }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeAssetMenuOperatorType {
    Add,
    Swap,
}

/// Resolves the operator and catalog path a template menu item would use;
/// `None` when the catalog path is unknown.
pub fn ui_template_node_asset_menu_items(
    tree: Option<&AssetItemTree>,
    catalog_path: &str,
    operator_type: NodeAssetMenuOperatorType,
) -> Option<(String, &'static str)> {
    let tree = tree?;
    let item = tree.catalog_item(catalog_path)?;
    let operator_id = match operator_type {
        NodeAssetMenuOperatorType::Swap => SWAP_OPERATOR_ID,
        NodeAssetMenuOperatorType::Add => ADD_OPERATOR_ID,
    };
    Some((item.path.clone(), operator_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assets() -> Vec<Asset> {
        vec![
            Asset { name: "A".into(), tree_type: Some(NTREE_GEOMETRY),
                    catalog_path: Some("Custom/Sub".into()) },
            Asset { name: "B".into(), tree_type: Some(NTREE_SHADER),
                    catalog_path: Some("Custom".into()) },
            Asset { name: "C".into(), tree_type: Some(NTREE_GEOMETRY), catalog_path: None },
            Asset { name: "D".into(), tree_type: None, catalog_path: Some("Custom".into()) },
        ]
    }

    #[test]
    fn builtin_tables() {
        assert!(get_builtin_menus(NTREE_GEOMETRY).contains(&"Mesh/Primitives"));
        assert!(get_builtin_menus(NTREE_SHADER).contains(&"Shader"));
        assert!(get_builtin_menus(NTREE_TEXTURE).is_empty());
        assert_eq!(get_builtin_menus(NTREE_COMPOSIT).len(), 24);
    }

    #[test]
    fn build_and_draw() {
        let tree = build_catalog_tree(&assets(), NTREE_GEOMETRY);
        assert_eq!(tree.unassigned_assets.len(), 1);
        assert_eq!(tree.assets_at("Custom/Sub").len(), 1);
        let items = add_root_catalogs_draw(&tree, NTREE_GEOMETRY, true);
        assert_eq!(items[0], MenuItem::Separator);
        assert!(items.contains(&MenuItem::UnassignedMenu));
        let sub = node_catalog_assets_draw(&tree, NTREE_GEOMETRY, Some("Custom"), Some(ADD_OPERATOR_ID));
        assert!(sub.iter().any(|i| matches!(i, MenuItem::CatalogMenu { path, .. } if path == "Custom/Sub")));
        assert!(node_catalog_assets_draw(&tree, NTREE_GEOMETRY, None, Some(ADD_OPERATOR_ID)).is_empty());
    }

    #[test]
    fn loading_and_empty() {
        let empty = AssetItemTree::default();
        assert!(root_catalogs_draw(&empty, NTREE_GEOMETRY, true, ADD_OPERATOR_ID).is_empty());
        let loading = root_catalogs_draw(&empty, NTREE_GEOMETRY, false, ADD_OPERATOR_ID);
        assert!(loading.contains(&MenuItem::LoadingLabel));
    }
}
