//! Asset editor helpers: tooltips, preview icons and asset-library resolution for operators.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_asset.hh";
pub const ORIGINAL_LINES: u32 = 76;
pub const STATUS: &str = "written-partial: library resolution logic over stand-ins; tooltip/icon UI execution recorded as actions";

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "PointerRNA"),
    ("struct", "TooltipData"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "asset_tooltip", signature: "void asset_tooltip(const asset_system::AssetRepresentation &asset, ui::TooltipData &tip, bool include_name = true)", category: "editor" },
    FunctionSpec { name: "asset_preview_icon_id", signature: "BIFIconID asset_preview_icon_id(const asset_system::AssetRepresentation &asset)", category: "editor" },
    FunctionSpec { name: "asset_preview_or_icon", signature: "BIFIconID asset_preview_or_icon(const asset_system::AssetRepresentation &asset)", category: "editor" },
    FunctionSpec { name: "operatortypes_asset", signature: "void operatortypes_asset()", category: "operator-registration" },
    FunctionSpec { name: "get_asset_library_from_opptr", signature: "const bUserAssetLibrary * get_asset_library_from_opptr(PointerRNA &ptr)", category: "editor" },
    FunctionSpec { name: "get_asset_library_ref_from_opptr", signature: "AssetLibraryReference get_asset_library_ref_from_opptr(PointerRNA &ptr)", category: "editor" },
    FunctionSpec { name: "get_user_library_ref_for_save", signature: "std::optional<AssetLibraryReference> get_user_library_ref_for_save(const asset_system::AssetLibrary *preferred_library = nullptr)", category: "editor" },
    FunctionSpec { name: "visit_library_catalogs_catalog_for_search", signature: "void visit_library_catalogs_catalog_for_search(const Main &bmain, const AssetLibraryReference lib, StringRef edit_text, const FunctionRef<void(StringPropertySearchVisitParams)> visit_fn)", category: "editor" },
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetLibraryRef { pub name: String, pub path: String, pub is_builtin: bool }
#[derive(Clone, Debug)]
pub struct AssetInfo { pub name: String, pub id_type: String, pub library: Option<AssetLibraryRef>,
    pub has_preview: bool, pub catalog: String, pub tags: Vec<String> }
impl AssetInfo {
    pub fn tooltip_lines(&self) -> Vec<String> {
        let mut lines = vec![self.name.clone(), format!("Type: {}", self.id_type)];
        if !self.catalog.is_empty() { lines.push(format!("Catalog: {}", self.catalog)); }
        if let Some(lib) = &self.library { lines.push(format!("Library: {}", lib.name)); }
        if !self.tags.is_empty() { lines.push(format!("Tags: {}", self.tags.join(", "))); }
        lines
    }
    /// Preview icon wins over the generic id-type icon when present.
    pub fn preview_or_icon(&self) -> String {
        if self.has_preview { format!("preview:{}", self.name) }
        else { format!("icon:{}", self.id_type) }
    }
}
pub fn library_for_save<'a>(libraries: &'a [AssetLibraryRef], preferred: &str)
    -> Option<&'a AssetLibraryRef> {
    libraries.iter().find(|l| l.name == preferred && !l.is_builtin)
        .or_else(|| libraries.iter().find(|l| !l.is_builtin))
}
pub fn catalogs_for_search<'a>(assets: &'a [AssetInfo], query: &str) -> Vec<&'a str> {
    let q = query.to_lowercase();
    let mut out: Vec<&str> = assets.iter()
        .filter(|a| q.is_empty() || a.name.to_lowercase().contains(&q))
        .map(|a| a.catalog.as_str()).collect();
    out.sort_unstable(); out.dedup(); out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("asset_tooltip").is_some());
        assert!(find_function("__missing__").is_none());
        let _ = registration_actions();
    }
}
