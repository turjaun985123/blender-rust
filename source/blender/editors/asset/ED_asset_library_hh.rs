//! Library-reference enum conversion, RNA enum items and refresh declarations.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/ED_asset_library.hh` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/ED_asset_library.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 87;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AssetLibraryType { Local, All, Essentials, OnlineEssentials, Custom }
impl AssetLibraryType {
    pub fn code(self) -> i32 { match self { Self::Local => 1, Self::All => 2,
        Self::Essentials => 3, Self::OnlineEssentials => 4, Self::Custom => 100 } }
    pub fn from_code(c: i32) -> Option<Self> { match c { 1 => Some(Self::Local),
        2 => Some(Self::All), 3 => Some(Self::Essentials), 4 => Some(Self::OnlineEssentials),
        100 => Some(Self::Custom), _ => None } }
    pub fn is_read_only(self) -> bool { matches!(self, Self::All | Self::Essentials | Self::OnlineEssentials) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AssetLibraryReference { pub ty: AssetLibraryType, pub custom_library_index: i32 }
impl AssetLibraryReference {
    pub fn local() -> Self { Self { ty: AssetLibraryType::Local, custom_library_index: -1 } }
    pub fn all() -> Self { Self { ty: AssetLibraryType::All, custom_library_index: -1 } }
    pub fn custom(index: i32) -> Self { Self { ty: AssetLibraryType::Custom, custom_library_index: index } }
}
/// Custom libraries get values offset past the built-in range so every library
/// has a unique enum value.
pub const CUSTOM_ENUM_OFFSET: i32 = 100;
pub fn library_reference_to_enum_value(library: Option<&AssetLibraryReference>) -> i32 {
    match library {
        None => 0,
        Some(r) if r.ty == AssetLibraryType::Custom => CUSTOM_ENUM_OFFSET + r.custom_library_index.max(0),
        Some(r) => r.ty.code(),
    }
}
pub fn library_reference_from_enum_value(value: i32) -> AssetLibraryReference {
    if value >= CUSTOM_ENUM_OFFSET {
        AssetLibraryReference::custom(value - CUSTOM_ENUM_OFFSET)
    } else {
        AssetLibraryReference { ty: AssetLibraryType::from_code(value).unwrap_or(AssetLibraryType::Local),
                                custom_library_index: -1 }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct UserAssetLibrary { pub name: String, pub path: String, pub url: String,
    pub index: i32, pub disabled: bool, pub project_defined: bool }
impl UserAssetLibrary {
    pub fn is_displayable(&self) -> bool { !self.name.is_empty() && (!self.path.is_empty() || !self.url.is_empty()) }
    pub fn is_remote(&self) -> bool { !self.url.is_empty() }
}
#[derive(Clone, Debug, PartialEq)]
pub struct EnumPropertyItem { pub value: i32, pub identifier: String, pub name: String, pub description: String }
pub fn library_reference_to_rna_enum_itemf(include_readonly: bool, include_current_file: bool,
    include_remote: bool, include_separate_online_essentials: bool,
    user_libraries: &[UserAssetLibrary]) -> Vec<EnumPropertyItem> {
    let mut items = Vec::new();
    let mut push = |r: AssetLibraryReference, id: &str, name: &str| {
        items.push(EnumPropertyItem { value: library_reference_to_enum_value(Some(&r)),
            identifier: id.into(), name: name.into(), description: String::new() });
    };
    if include_current_file { push(AssetLibraryReference::local(), "LOCAL", "Current File"); }
    if include_readonly {
        push(AssetLibraryReference::all(), "ALL", "All");
        push(AssetLibraryReference { ty: AssetLibraryType::Essentials, custom_library_index: -1 },
             "ESSENTIALS", "Essentials");
        if include_separate_online_essentials {
            push(AssetLibraryReference { ty: AssetLibraryType::OnlineEssentials, custom_library_index: -1 },
                 "ONLINE_ESSENTIALS", "Online Essentials");
        }
    }
    for lib in user_libraries {
        if !lib.is_displayable() || lib.disabled { continue; }
        if lib.is_remote() && !include_remote { continue; }
        items.push(EnumPropertyItem {
            value: library_reference_to_enum_value(Some(&AssetLibraryReference::custom(lib.index))),
            identifier: lib.name.clone(), name: lib.name.clone(), description: lib.path.clone() });
    }
    items
}
pub fn custom_libraries_rna_enum_itemf(user_libraries: &[UserAssetLibrary]) -> Vec<EnumPropertyItem> {
    user_libraries.iter().filter(|l| l.is_displayable() && !l.is_remote())
        .map(|l| EnumPropertyItem {
            value: library_reference_to_enum_value(Some(&AssetLibraryReference::custom(l.index))),
            identifier: l.name.clone(), name: l.name.clone(), description: l.path.clone() })
        .collect()
}
pub fn user_library_to_library_ref(user_library: &UserAssetLibrary) -> AssetLibraryReference {
    AssetLibraryReference::custom(user_library.index)
}
#[derive(Clone, Debug, PartialEq)]
pub enum LibraryAction { Refresh(AssetLibraryReference), EnsureCatalogPath(String) }
pub fn refresh_asset_library(library_ref: AssetLibraryReference) -> Vec<LibraryAction> {
    // Refreshing one library also refreshes the combined "All" library.
    let mut v = vec![LibraryAction::Refresh(library_ref)];
    if library_ref.ty != AssetLibraryType::All { v.push(LibraryAction::Refresh(AssetLibraryReference::all())); }
    v
}
pub fn library_ensure_catalogs_in_path(existing: &[String], path: &str) -> Vec<LibraryAction> {
    let mut out = Vec::new(); let mut cur = String::new();
    for part in path.split('/').filter(|p| !p.is_empty()) {
        cur = if cur.is_empty() { part.into() } else { format!("{cur}/{part}") };
        if !existing.contains(&cur) { out.push(LibraryAction::EnsureCatalogPath(cur.clone())); }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enum_roundtrip() {
        for r in [AssetLibraryReference::local(), AssetLibraryReference::all(),
                  AssetLibraryReference::custom(3)] {
            assert_eq!(library_reference_from_enum_value(library_reference_to_enum_value(Some(&r))), r);
        }
    }
    #[test] fn enum_items_skip_undisplayable() {
        let libs = vec![UserAssetLibrary { name: String::new(), path: "/x".into(), url: String::new(),
            index: 0, disabled: false, project_defined: false }];
        assert!(custom_libraries_rna_enum_itemf(&libs).is_empty());
    }
}
