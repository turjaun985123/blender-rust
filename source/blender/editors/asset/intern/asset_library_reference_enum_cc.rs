//! Enum-value conversion with owner-grouped RNA enum items and separators.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_library_reference_enum.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_library_reference_enum.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 194;

/// Conversion status of this file.
pub const STATUS: &str = "written";
pub const ASSET_LIBRARY_LOCAL: i32 = 1;
pub const ASSET_LIBRARY_ALL: i32 = 2;
pub const ASSET_LIBRARY_ESSENTIALS: i32 = 3;
pub const ASSET_LIBRARY_ONLINE_ESSENTIALS: i32 = 4;
pub const ASSET_LIBRARY_CUSTOM: i32 = 100;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AssetLibraryReference { pub ty: i32, pub custom_library_index: i32 }
impl AssetLibraryReference {
    pub fn predefined(ty: i32) -> Self { Self { ty, custom_library_index: -1 } }
    pub fn custom(index: i32) -> Self { Self { ty: ASSET_LIBRARY_CUSTOM, custom_library_index: index } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryOwner { User, Project, Extension }
#[derive(Clone, Debug, PartialEq)]
pub struct UserAssetLibrary { pub name: String, pub dirpath: String,
    pub resolved_dirpath: String, pub remote_url: String, pub disabled: bool,
    pub use_remote_url: bool, pub owner: LibraryOwner, pub path_valid: bool }
pub fn custom_library_is_valid(lib: &UserAssetLibrary) -> bool {
    !lib.disabled && !lib.name.is_empty() && lib.path_valid
}
pub fn library_reference_to_enum_value(library: &AssetLibraryReference,
                                       user_libraries: &[UserAssetLibrary]) -> i32 {
    if library.ty < ASSET_LIBRARY_CUSTOM { return library.ty; }
    if user_libraries.get(library.custom_library_index as usize).is_some() {
        ASSET_LIBRARY_CUSTOM + library.custom_library_index
    } else { ASSET_LIBRARY_LOCAL }
}
pub fn library_reference_from_enum_value(value: i32,
                                         user_libraries: &[UserAssetLibrary])
    -> AssetLibraryReference {
    if value < ASSET_LIBRARY_CUSTOM {
        debug_assert!([ASSET_LIBRARY_ALL, ASSET_LIBRARY_LOCAL, ASSET_LIBRARY_ESSENTIALS,
                       ASSET_LIBRARY_ONLINE_ESSENTIALS].contains(&value));
        return AssetLibraryReference::predefined(value);
    }
    let index = value - ASSET_LIBRARY_CUSTOM;
    match user_libraries.get(index as usize) {
        None => AssetLibraryReference::predefined(ASSET_LIBRARY_ALL),
        Some(lib) if custom_library_is_valid(lib) => AssetLibraryReference::custom(index),
        // Invalid custom library: upstream leaves the default (local) reference.
        Some(_) => AssetLibraryReference::predefined(ASSET_LIBRARY_LOCAL),
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum EnumItem { Separator,
    Item { value: i32, identifier: String, name: String, description: String } }
fn add_custom_libraries(items: &mut Vec<EnumItem>, user_libraries: &[UserAssetLibrary],
                        include_remote: bool) {
    let mut add_separator = false;
    for owner in [LibraryOwner::User, LibraryOwner::Project, LibraryOwner::Extension] {
        let mut has_items = false;
        for (i, lib) in user_libraries.iter().enumerate() {
            if lib.owner != owner { continue; }
            if !include_remote && lib.use_remote_url { continue; }
            if !custom_library_is_valid(lib) { continue; }
            if !has_items {
                if add_separator { items.push(EnumItem::Separator); }
                has_items = true;
            }
            let description = if lib.use_remote_url { lib.remote_url.clone() }
                else if owner == LibraryOwner::Project { lib.dirpath.clone() }
                else { lib.resolved_dirpath.clone() };
            items.push(EnumItem::Item {
                value: library_reference_to_enum_value(
                    &AssetLibraryReference::custom(i as i32), user_libraries),
                identifier: lib.name.clone(), name: lib.name.clone(), description });
        }
        if has_items { add_separator = true; }
    }
}
pub fn library_reference_to_rna_enum_itemf(include_readonly: bool, include_current_file: bool,
    include_remote: bool, include_separate_online_essentials: bool,
    user_libraries: &[UserAssetLibrary]) -> Vec<EnumItem> {
    let mut items = Vec::new();
    let predefined = |value: i32, id: &str, name: &str| EnumItem::Item {
        value, identifier: id.into(), name: name.into(), description: String::new() };
    if include_readonly {
        items.push(predefined(ASSET_LIBRARY_ALL, "ALL", "All"));
        items.push(EnumItem::Separator);
    }
    if include_current_file { items.push(predefined(ASSET_LIBRARY_LOCAL, "LOCAL", "Current File")); }
    if include_readonly { items.push(predefined(ASSET_LIBRARY_ESSENTIALS, "ESSENTIALS", "Essentials")); }
    if include_separate_online_essentials {
        items.push(predefined(ASSET_LIBRARY_ONLINE_ESSENTIALS, "ONLINE_ESSENTIALS", "Online Essentials"));
    }
    let mut custom = Vec::new();
    add_custom_libraries(&mut custom, user_libraries, include_remote);
    if !custom.is_empty() && (include_readonly || include_current_file) {
        items.push(EnumItem::Separator);
    }
    items.extend(custom);
    items
}
pub fn custom_libraries_rna_enum_itemf(user_libraries: &[UserAssetLibrary]) -> Vec<EnumItem> {
    let mut items = Vec::new();
    add_custom_libraries(&mut items, user_libraries, false);
    items
}
#[cfg(test)]
mod tests {
    use super::*;
    fn lib(name: &str, owner: LibraryOwner, remote: bool) -> UserAssetLibrary {
        UserAssetLibrary { name: name.into(), dirpath: format!("/{name}"),
            resolved_dirpath: format!("/resolved/{name}"),
            remote_url: "https://example.com".into(), disabled: false,
            use_remote_url: remote, owner, path_valid: true }
    }
    #[test] fn conversion_fallbacks() {
        let libs = vec![lib("Mine", LibraryOwner::User, false)];
        assert_eq!(library_reference_to_enum_value(&AssetLibraryReference::custom(0), &libs), 100);
        assert_eq!(library_reference_to_enum_value(&AssetLibraryReference::custom(9), &libs),
                   ASSET_LIBRARY_LOCAL);
        assert_eq!(library_reference_from_enum_value(109, &libs).ty, ASSET_LIBRARY_ALL);
        assert_eq!(library_reference_from_enum_value(100, &libs),
                   AssetLibraryReference::custom(0));
    }
    #[test] fn owner_grouping_and_remote_skip() {
        let libs = vec![lib("U", LibraryOwner::User, false),
                        lib("P", LibraryOwner::Project, false),
                        lib("R", LibraryOwner::User, true)];
        let items = custom_libraries_rna_enum_itemf(&libs);
        assert_eq!(items.iter().filter(|i| matches!(i, EnumItem::Separator)).count(), 1);
        assert_eq!(items.len(), 3);
    }
}
