//! Asset catalog menu drawing helpers and operator asset-reference properties.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_asset_menu_utils.hh";
pub const ORIGINAL_LINES: u32 = 87;
pub const STATUS: &str = "written-partial: catalog menu model over stand-ins; UI layout drawing recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "AssetWeakReference"),
    ("class", "AssetCatalogTreeItem"),
    ("class", "AssetLibrary"),
    ("class", "AssetRepresentation"),
    ("class", "StructBuilder"),
    ("struct", "Layout"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "draw_menu_for_catalog", signature: "void draw_menu_for_catalog(const asset_system::AssetCatalogTreeItem &item, StringRefNull menu_name, ui::Layout &layout)", category: "menu" },
    FunctionSpec { name: "draw_node_menu_for_catalog", signature: "void draw_node_menu_for_catalog(const asset_system::AssetCatalogTreeItem &item, StringRefNull operator_id, StringRefNull menu_name, ui::Layout &layout)", category: "menu" },
    FunctionSpec { name: "draw_asset_menu_item", signature: "void draw_asset_menu_item(const asset_system::AssetRepresentation *asset, StringRefNull opname, wm::OpCallContext operator_call_context, ui::Layout &layout)", category: "menu" },
    FunctionSpec { name: "draw_asset_menu_item", signature: "void draw_asset_menu_item(const asset_system::AssetRepresentation *asset, ui::Layout &layout, FunctionRef<void(ui::Layout &, BIFIconID)> draw_item_fn)", category: "menu" },
    FunctionSpec { name: "operator_asset_reference_props_set", signature: "void operator_asset_reference_props_set(const asset_system::AssetRepresentation &asset, PointerRNA &ptr)", category: "editor" },
    FunctionSpec { name: "operator_asset_reference_props_is_set", signature: "bool operator_asset_reference_props_is_set(PointerRNA &ptr)", category: "editor" },
    FunctionSpec { name: "operator_asset_reference_props_register", signature: "void operator_asset_reference_props_register(rna::StructBuilder srna)", category: "editor" },
    FunctionSpec { name: "operator_asset_reference_props_get_weak_ref", signature: "AssetWeakReference operator_asset_reference_props_get_weak_ref(PointerRNA &ptr)", category: "editor" },
    FunctionSpec { name: "find_asset_from_weak_ref", signature: "const asset_system::AssetRepresentation * find_asset_from_weak_ref(const bContext &C, const AssetWeakReference &weak_ref, ReportList *reports)", category: "editor" },
    FunctionSpec { name: "operator_asset_reference_props_get_asset_from_all_library", signature: "const asset_system::AssetRepresentation * operator_asset_reference_props_get_asset_from_all_library(const bContext &C, PointerRNA &ptr, ReportList *reports)", category: "editor" },
];

pub fn find_function(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
pub fn functions_in_category(category: &str) -> Vec<&'static FunctionSpec> {
    FUNCTIONS.iter().filter(|f| f.category == category).collect()
}

/// Host-side effect recorded instead of performed (UI/RNA/depsgraph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostAction {
    Register(&'static str),
    Notify(&'static str),
    TagUpdate(&'static str),
}
/// Registration entry points declared by this header, as actions.
pub fn registration_actions() -> Vec<HostAction> {
    FUNCTIONS.iter()
        .filter(|f| f.category.ends_with("registration") || f.category == "menu")
        .map(|f| HostAction::Register(f.name))
        .collect()
}

#[derive(Clone, Debug, Default)]
pub struct CatalogNode { pub name: String, pub path: String, pub asset_count: usize,
    pub children: Vec<CatalogNode> }
impl CatalogNode {
    pub fn total_assets(&self) -> usize {
        self.asset_count + self.children.iter().map(|c| c.total_assets()).sum::<usize>()
    }
    pub fn find(&self, path: &str) -> Option<&CatalogNode> {
        if self.path == path { return Some(self); }
        self.children.iter().find_map(|c| c.find(path))
    }
    /// Flatten to menu rows (depth, label, path), skipping empty branches.
    pub fn menu_rows(&self, depth: usize) -> Vec<(usize, String, String)> {
        if self.total_assets() == 0 { return Vec::new(); }
        let mut rows = vec![(depth, self.name.clone(), self.path.clone())];
        for c in &self.children { rows.extend(c.menu_rows(depth + 1)); }
        rows
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetReferenceProps { pub library: String, pub relative_path: String,
    pub asset_name: String }
impl AssetReferenceProps {
    pub fn is_set(&self) -> bool { !self.asset_name.is_empty() }
    pub fn weak_reference(&self) -> String {
        format!("{}|{}|{}", self.library, self.relative_path, self.asset_name)
    }
    pub fn from_weak_reference(text: &str) -> Option<Self> {
        let mut parts = text.splitn(3, '|');
        Some(Self { library: parts.next()?.to_string(),
            relative_path: parts.next()?.to_string(),
            asset_name: parts.next()?.to_string() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("draw_menu_for_catalog").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
