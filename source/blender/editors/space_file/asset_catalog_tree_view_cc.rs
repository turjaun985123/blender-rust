//! Asset catalog tree view: builds the All/catalogs/Unassigned tree,
 //! activation, rename/delete, drag sources and drop targets for
 //! catalogs and asset lists, plus the catalog filter settings used by
 //! the file list. UI rows/menus are expressed as layout data; catalog
 //! mutations are returned as actions for the caller to apply.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/space_file/asset_catalog_tree_view.cc";
pub const ORIGINAL_LINES: u32 = 874;
pub const STATUS: &str =
    "written-partial: tree-view widget internals and asset save/undo side effects are action data, not executed";

pub const FILE_SHOW_ASSETS_ALL_CATALOGS: i16 = 0;
pub const FILE_SHOW_ASSETS_FROM_CATALOG: i16 = 1;
pub const FILE_SHOW_ASSETS_WITHOUT_CATALOG: i16 = 2;
pub const ASSET_LIBRARY_ESSENTIALS: i32 = 3;
pub const FILE_SEL_SELECTED: i32 = 1 << 3;
pub const FILE_SEL_HIGHLIGHTED: i32 = 1 << 2;

pub type CatalogId = String;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CatalogTreeItem {
    pub name: String,
    pub simple_name: String,
    pub catalog_path: String,
    pub catalog_id: CatalogId,
    pub has_unsaved_changes: bool,
    pub children: Vec<CatalogTreeItem>,
}
impl CatalogTreeItem {
    pub fn parent_path(&self) -> &str {
        match self.catalog_path.rfind('/') {
            Some(i) => &self.catalog_path[..i],
            None => "",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetParams {
    pub asset_catalog_visibility: i16,
    pub catalog_id: CatalogId,
    pub asset_library_type: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TreeNodeKind { All, Catalog, Unassigned }
#[derive(Clone, Debug, PartialEq)]
pub struct TreeNode {
    pub kind: TreeNodeKind,
    pub label: String,
    pub icon: Option<&'static str>,
    pub catalog_id: Option<CatalogId>,
    pub catalog_path: Option<String>,
    pub uncollapse_by_default: bool,
    pub children: Vec<TreeNode>,
}
impl TreeNode {
    pub fn is_active(&self, params: &AssetParams) -> bool {
        match self.kind {
            TreeNodeKind::All =>
                params.asset_catalog_visibility == FILE_SHOW_ASSETS_ALL_CATALOGS,
            TreeNodeKind::Unassigned =>
                params.asset_catalog_visibility == FILE_SHOW_ASSETS_WITHOUT_CATALOG,
            TreeNodeKind::Catalog =>
                params.asset_catalog_visibility == FILE_SHOW_ASSETS_FROM_CATALOG
                    && self.catalog_id.as_deref() == Some(params.catalog_id.as_str()),
        }
    }
    /// Activation side effect on the params; returns the notifier tag.
    pub fn activate(&self, params: &mut AssetParams) -> &'static str {
        match self.kind {
            TreeNodeKind::All =>
                params.asset_catalog_visibility = FILE_SHOW_ASSETS_ALL_CATALOGS,
            TreeNodeKind::Unassigned =>
                params.asset_catalog_visibility = FILE_SHOW_ASSETS_WITHOUT_CATALOG,
            TreeNodeKind::Catalog => {
                params.asset_catalog_visibility = FILE_SHOW_ASSETS_FROM_CATALOG;
                if let Some(id) = &self.catalog_id {
                    params.catalog_id = id.clone();
                }
            }
        }
        "NC_SPACE|ND_SPACE_ASSET_PARAMS"
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetCatalogTreeView {
    pub has_library: bool,
    pub catalogs_read_only: bool,
    pub roots: Vec<CatalogTreeItem>,
    pub params: AssetParams,
}
impl AssetCatalogTreeView {
    pub fn build_tree(&self) -> Vec<TreeNode> {
        let mut all = TreeNode {
            kind: TreeNodeKind::All, label: "All".into(), icon: None,
            catalog_id: None, catalog_path: None,
            uncollapse_by_default: true, children: Vec::new(),
        };
        if self.has_library {
            for root in &self.roots {
                all.children.push(build_catalog_items_recursive(root));
            }
        }
        let mut nodes = vec![all];
        let is_essentials =
            self.params.asset_library_type == ASSET_LIBRARY_ESSENTIALS;
        let shows_unassigned = self.params.asset_catalog_visibility
            == FILE_SHOW_ASSETS_WITHOUT_CATALOG;
        if !is_essentials || shows_unassigned {
            nodes.push(TreeNode {
                kind: TreeNodeKind::Unassigned, label: "Unassigned".into(),
                icon: Some("ICON_FILE_HIDDEN"), catalog_id: None,
                catalog_path: None, uncollapse_by_default: false,
                children: Vec::new(),
            });
        }
        nodes
    }
    pub fn activate_catalog_by_id(&mut self, id: &str) -> &'static str {
        self.params.asset_catalog_visibility = FILE_SHOW_ASSETS_FROM_CATALOG;
        self.params.catalog_id = id.to_string();
        "NC_SPACE|ND_SPACE_ASSET_PARAMS"
    }
    pub fn is_active_catalog(&self, id: &str) -> bool {
        self.params.asset_catalog_visibility == FILE_SHOW_ASSETS_FROM_CATALOG
            && self.params.catalog_id == id
    }
}

pub fn build_catalog_items_recursive(item: &CatalogTreeItem) -> TreeNode {
    TreeNode {
        kind: TreeNodeKind::Catalog,
        label: item.name.clone(),
        icon: None,
        catalog_id: Some(item.catalog_id.clone()),
        catalog_path: Some(item.catalog_path.clone()),
        uncollapse_by_default: false,
        children: item.children.iter().map(build_catalog_items_recursive).collect(),
    }
}

/// Row plan for a catalog item: label (starred when unsaved) plus a
/// hover-only "new sub-catalog" operator button.
#[derive(Clone, Debug, PartialEq)]
pub struct RowPlan {
    pub label: String,
    pub hover_operators: Vec<RowOperator>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct RowOperator {
    pub idname: &'static str,
    pub icon: &'static str,
    pub parent_path: Option<String>,
}
pub fn catalog_item_build_row(item: &CatalogTreeItem, hovered: bool) -> RowPlan {
    let label = if item.has_unsaved_changes {
        format!("* {}", item.name)
    } else {
        item.name.clone()
    };
    let hover_operators = if hovered {
        vec![RowOperator { idname: "ASSET_OT_catalog_new", icon: "ICON_ADD",
                           parent_path: Some(item.catalog_path.clone()) }]
    } else {
        Vec::new()
    };
    RowPlan { label, hover_operators }
}

/// Row plan for the "All" item: save-catalogs and new-root-catalog
/// buttons are always present.
pub fn all_item_build_row() -> RowPlan {
    RowPlan {
        label: "All".into(),
        hover_operators: vec![
            RowOperator { idname: "ASSET_OT_catalogs_save",
                          icon: "ICON_FILE_TICK", parent_path: None },
            RowOperator { idname: "ASSET_OT_catalog_new",
                          icon: "ICON_ADD", parent_path: None },
        ],
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MenuItem {
    pub idname: &'static str,
    pub label: &'static str,
    pub props: Vec<(&'static str, String)>,
}
pub fn catalog_item_build_context_menu(
    item: &CatalogTreeItem,
    extension_menu_exists: bool,
) -> Vec<MenuItem> {
    let mut items = vec![
        MenuItem { idname: "ASSET_OT_catalog_new", label: "New Catalog",
                   props: vec![("parent_path", item.catalog_path.clone())] },
        MenuItem { idname: "ASSET_OT_catalog_delete", label: "Delete Catalog",
                   props: vec![("catalog_id", item.catalog_id.clone())] },
        MenuItem { idname: "UI_OT_view_item_rename", label: "Rename", props: vec![] },
    ];
    if extension_menu_exists {
        items.push(MenuItem {
            idname: "ASSETBROWSER_MT_catalog_context_menu", label: "", props: vec![] });
    }
    items
}

pub fn supports_renaming(catalogs_read_only: bool) -> bool { !catalogs_read_only }

#[derive(Clone, Debug, PartialEq)]
pub enum CatalogAction {
    Rename { catalog_id: CatalogId, new_name: String },
    Remove { catalog_id: CatalogId },
    Move { catalog_id: CatalogId, into: Option<CatalogId> },
}
pub fn catalog_item_rename(item: &CatalogTreeItem, new_name: &str) -> CatalogAction {
    CatalogAction::Rename { catalog_id: item.catalog_id.clone(),
                            new_name: new_name.to_string() }
}
pub fn catalog_item_delete(item: &CatalogTreeItem) -> CatalogAction {
    CatalogAction::Remove { catalog_id: item.catalog_id.clone() }
}

/// Drag payloads understood by the drop targets.
#[derive(Clone, Debug, PartialEq)]
pub enum Drag {
    AssetCatalog { catalog_id: CatalogId, from_same_library: bool,
                   path: String },
    AssetList(Vec<DragAsset>),
    Other,
}
#[derive(Clone, Debug, PartialEq)]
pub struct DragAsset {
    pub is_external: bool,
    pub potentially_editable_asset_blend: bool,
    pub is_linked: bool,
    pub editable_and_writable: bool,
    pub loadable: bool,
}

pub fn can_modify_catalogs(
    catalogs_read_only: bool,
) -> Result<(), &'static str> {
    if catalogs_read_only {
        Err("Catalogs cannot be edited in this asset library")
    } else {
        Ok(())
    }
}

pub fn has_droppable_asset(assets: &[DragAsset]) -> Result<(), &'static str> {
    for asset in assets {
        if !asset.is_external || asset.potentially_editable_asset_blend {
            return Ok(());
        }
    }
    Err("Only assets from the current file or asset system files \
         (.asset.blend) can be moved between catalogs")
}

fn path_is_contained_in(path: &str, container: &str) -> bool {
    path == container
        || path.strip_prefix(container)
            .map_or(false, |rest| rest.starts_with('/'))
}
fn path_parent(path: &str) -> &str {
    match path.rfind('/') {
        Some(i) => &path[..i],
        None => "",
    }
}
fn path_name(path: &str) -> &str {
    match path.rfind('/') {
        Some(i) => &path[i + 1..],
        None => path,
    }
}

/// Drop check for a catalog item target.
pub fn catalog_can_drop(
    item: &CatalogTreeItem,
    catalogs_read_only: bool,
    drag: &Drag,
) -> Result<(), &'static str> {
    match drag {
        Drag::AssetCatalog { from_same_library, path, .. } => {
            can_modify_catalogs(catalogs_read_only)?;
            if !from_same_library {
                return Err("Catalogs cannot be moved between asset libraries");
            }
            if path_is_contained_in(&item.catalog_path, path) {
                return Err("Catalog cannot be dropped into itself");
            }
            if item.catalog_path == path_parent(path) {
                return Err("Catalog is already placed inside this catalog");
            }
            Ok(())
        }
        Drag::AssetList(assets) => has_droppable_asset(assets),
        Drag::Other => Err(""),
    }
}

/// Drop check for the "All" (root level) target.
pub fn all_can_drop(
    has_library: bool,
    catalogs_read_only: bool,
    drag: &Drag,
) -> Result<(), &'static str> {
    let Drag::AssetCatalog { from_same_library, path, .. } = drag else {
        return Err("");
    };
    if !has_library {
        return Err("");
    }
    can_modify_catalogs(catalogs_read_only)?;
    if !from_same_library {
        return Err("Catalogs cannot be moved between asset libraries");
    }
    if path_parent(path).is_empty() {
        return Err("Catalog is already placed at the highest level");
    }
    Ok(())
}

/// Drop check for the "Unassigned" target.
pub fn unassigned_can_drop(drag: &Drag) -> Result<(), &'static str> {
    match drag {
        Drag::AssetList(assets) => has_droppable_asset(assets),
        _ => Err(""),
    }
}

pub fn drop_tooltip_catalog(item: &CatalogTreeItem, drag: &Drag) -> String {
    match drag {
        Drag::AssetCatalog { path, .. } =>
            format!("Move catalog {} into {}", path_name(path), item.name),
        _ => String::new(),
    }
}
pub fn drop_tooltip_asset_list(item: &CatalogTreeItem, asset_count: usize) -> String {
    let mut tip = if asset_count == 1 {
        format!("Move asset to catalog: {}", item.name)
    } else {
        format!("Move assets to catalog: {}", item.name)
    };
    if item.name != item.catalog_path {
        tip += &format!(" ({})", item.catalog_path);
    }
    tip
}
pub fn drop_tooltip_all(drag: &Drag) -> String {
    match drag {
        Drag::AssetCatalog { path, .. } =>
            format!("Move catalog {} to the top level of the tree", path_name(path)),
        _ => String::new(),
    }
}
pub fn drop_tooltip_unassigned(asset_count: usize) -> &'static str {
    if asset_count == 1 {
        "Move asset out of any catalog"
    } else {
        "Move assets out of any catalog"
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DropAssetsOutcome {
    pub assigned: usize,
    pub skipped: usize,
    pub local_id_modified: bool,
    pub saved_external: usize,
    pub notifiers: Vec<&'static str>,
    pub deselect_flags: i32,
    pub undo_label: Option<&'static str>,
}

/// Assign dragged assets to a catalog (nil ID = unassigned). External
/// assets that cannot be loaded or are linked and not editable are
/// skipped; linked ones are saved, local ones get an undo step.
pub fn drop_assets_into_catalog(
    assets: &[DragAsset],
    _catalog_id: &str,
) -> Option<DropAssetsOutcome> {
    let mut out = DropAssetsOutcome {
        assigned: 0, skipped: 0, local_id_modified: false, saved_external: 0,
        notifiers: vec!["NC_SPACE|ND_SPACE_FILE_LIST", "NC_ASSET|ND_ASSET_CATALOGS"],
        deselect_flags: FILE_SEL_SELECTED | FILE_SEL_HIGHLIGHTED,
        undo_label: None,
    };
    for asset in assets {
        if asset.is_external {
            if !asset.loadable {
                out.skipped += 1;
                continue;
            }
            if asset.is_linked && !asset.editable_and_writable {
                out.skipped += 1;
                continue;
            }
        }
        out.assigned += 1;
        if asset.is_linked {
            out.saved_external += 1;
        } else {
            out.local_id_modified = true;
        }
    }
    if out.local_id_modified {
        out.undo_label = Some("Assign Asset Catalog");
    }
    Some(out)
}

pub fn drop_asset_catalog_into_catalog(
    drag: &Drag,
    into: Option<CatalogId>,
    params: &mut AssetParams,
) -> Option<CatalogAction> {
    let Drag::AssetCatalog { catalog_id, .. } = drag else { return None };
    params.asset_catalog_visibility = FILE_SHOW_ASSETS_FROM_CATALOG;
    params.catalog_id = catalog_id.clone();
    Some(CatalogAction::Move { catalog_id: catalog_id.clone(), into })
}

/// Drag controller data for a catalog item.
#[derive(Clone, Debug, PartialEq)]
pub struct CatalogDragData {
    pub drag_type: &'static str,
    pub catalog_id: CatalogId,
}
pub fn create_drag_controller(item: &CatalogTreeItem) -> CatalogDragData {
    CatalogDragData { drag_type: "WM_DRAG_ASSET_CATALOG",
                      catalog_id: item.catalog_id.clone() }
}

/// Filter settings shared with the file list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetCatalogFilterSettings {
    pub asset_catalog_visibility: i16,
    pub asset_catalog_id: CatalogId,
    /// Catalog IDs contained in the active catalog (incl. itself), and
    /// all known catalog IDs; refreshed from the library.
    pub contained_ids: Vec<CatalogId>,
    pub known_ids: Vec<CatalogId>,
    pub filter_built: bool,
}
pub fn file_create_asset_catalog_filter_settings() -> AssetCatalogFilterSettings {
    AssetCatalogFilterSettings::default()
}
pub fn file_delete_asset_catalog_filter_settings(
    settings: &mut Option<AssetCatalogFilterSettings>,
) {
    *settings = None;
}
/// Returns true when the filtered results need updating.
pub fn file_set_asset_catalog_filter_settings(
    settings: &mut AssetCatalogFilterSettings,
    visibility: i16,
    catalog_id: &str,
) -> bool {
    let mut needs_update = false;
    if settings.asset_catalog_visibility != visibility {
        settings.asset_catalog_visibility = visibility;
        needs_update = true;
    }
    if settings.asset_catalog_visibility == FILE_SHOW_ASSETS_FROM_CATALOG
        && settings.asset_catalog_id != catalog_id
    {
        settings.asset_catalog_id = catalog_id.to_string();
        needs_update = true;
    }
    needs_update
}
pub fn file_ensure_updated_catalog_filter_data(
    settings: &mut AssetCatalogFilterSettings,
    contained_ids: Vec<CatalogId>,
    known_ids: Vec<CatalogId>,
) {
    if settings.asset_catalog_visibility != FILE_SHOW_ASSETS_ALL_CATALOGS {
        settings.contained_ids = contained_ids;
        settings.known_ids = known_ids;
        settings.filter_built = true;
    }
}
pub fn file_is_asset_visible_in_catalog_filter_settings(
    settings: &AssetCatalogFilterSettings,
    asset_catalog_id: Option<&str>,
) -> bool {
    match settings.asset_catalog_visibility {
        FILE_SHOW_ASSETS_WITHOUT_CATALOG => asset_catalog_id
            .map_or(true, |id| !settings.known_ids.iter().any(|k| k == id)),
        FILE_SHOW_ASSETS_FROM_CATALOG => asset_catalog_id
            .map_or(false, |id| settings.contained_ids.iter().any(|k| k == id)),
        FILE_SHOW_ASSETS_ALL_CATALOGS => true,
        _ => false,
    }
}

/// Layout plan for inserting the tree view into a panel layout.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeViewLayoutPlan {
    pub view_id: &'static str,
    pub context_menu_title: &'static str,
    pub nodes: Vec<TreeNode>,
}
pub fn file_create_asset_catalog_tree_view_in_layout(
    view: &AssetCatalogTreeView,
) -> TreeViewLayoutPlan {
    TreeViewLayoutPlan {
        view_id: "asset catalog tree view",
        context_menu_title: "Catalog",
        nodes: view.build_tree(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn item(name: &str, path: &str) -> CatalogTreeItem {
        CatalogTreeItem { name: name.into(), simple_name: name.into(),
            catalog_path: path.into(), catalog_id: format!("id-{path}"),
            ..Default::default() }
    }
    #[test]
    fn tree_hides_unassigned_for_essentials() {
        let mut view = AssetCatalogTreeView { has_library: true,
            roots: vec![item("Props", "Props")], ..Default::default() };
        assert_eq!(view.build_tree().len(), 2);
        view.params.asset_library_type = ASSET_LIBRARY_ESSENTIALS;
        assert_eq!(view.build_tree().len(), 1);
        view.params.asset_catalog_visibility = FILE_SHOW_ASSETS_WITHOUT_CATALOG;
        assert_eq!(view.build_tree().len(), 2);
    }
    #[test]
    fn drop_rules() {
        let parent = item("A", "A");
        let drag = Drag::AssetCatalog { catalog_id: "x".into(),
            from_same_library: true, path: "A/B".into() };
        assert_eq!(catalog_can_drop(&parent, false, &drag),
                   Err("Catalog is already placed inside this catalog"));
        let drag = Drag::AssetCatalog { catalog_id: "x".into(),
            from_same_library: true, path: "C".into() };
        assert!(catalog_can_drop(&parent, false, &drag).is_ok());
        assert!(all_can_drop(true, false, &drag).is_err());
        let external = Drag::AssetList(vec![DragAsset { is_external: true,
            potentially_editable_asset_blend: false, is_linked: true,
            editable_and_writable: false, loadable: true }]);
        assert!(unassigned_can_drop(&external).is_err());
    }
    #[test]
    fn filter_settings() {
        let mut s = file_create_asset_catalog_filter_settings();
        assert!(file_set_asset_catalog_filter_settings(
            &mut s, FILE_SHOW_ASSETS_FROM_CATALOG, "id-a"));
        assert!(!file_set_asset_catalog_filter_settings(
            &mut s, FILE_SHOW_ASSETS_FROM_CATALOG, "id-a"));
        file_ensure_updated_catalog_filter_data(
            &mut s, vec!["id-a".into(), "id-b".into()], vec!["id-a".into()]);
        assert!(file_is_asset_visible_in_catalog_filter_settings(&s, Some("id-b")));
        assert!(!file_is_asset_visible_in_catalog_filter_settings(&s, None));
    }
    #[test]
    fn tooltips() {
        let nested = item("Chairs", "Props/Chairs");
        assert_eq!(drop_tooltip_asset_list(&nested, 2),
                   "Move assets to catalog: Chairs (Props/Chairs)");
        assert_eq!(drop_tooltip_unassigned(1), "Move asset out of any catalog");
    }
}
