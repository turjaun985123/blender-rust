//! Asset tooltip fields, preview icon choice, operator library lookup, save-library choice, catalog search.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_ui_utils.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_ui_utils.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 203;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RemoteFileStatus { #[default] Unset, NotOnDisk, Match, NoMatch }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryType { Local, All, Essentials, OnlineEssentials, Custom }
#[derive(Clone, Debug, PartialEq)]
pub struct Asset { pub name: String, pub description: String, pub id_type: String,
    pub library_type: LibraryType, pub full_library_path: String,
    pub is_online_only: bool, pub remote_file_status: RemoteFileStatus,
    pub download_size_bytes: Option<i64>, pub preview_icon: Option<i32>,
    pub preview_invalid: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipStyle { Header, Spacer, Normal }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipColor { Main, Normal, Value, Alert }
#[derive(Clone, Debug, PartialEq)]
pub struct TooltipField { pub text: String, pub style: TipStyle, pub color: TipColor }
fn field(text: &str, style: TipStyle, color: TipColor) -> TooltipField {
    TooltipField { text: text.into(), style, color }
}
pub fn split_dir_file(path: &str) -> (String, String) {
    match path.rfind('/') {
        Some(i) => (path[..i + 1].into(), path[i + 1..].into()),
        None => (String::new(), path.into()),
    }
}
pub fn format_byte_unit(bytes: i64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 { value /= 1024.0; unit += 1; }
    if unit == 0 { format!("{} {}", bytes, UNITS[0]) }
    else { format!("{value:.1} {}", UNITS[unit]) }
}
pub fn asset_tooltip(asset: &Asset, include_name: bool) -> Vec<TooltipField> {
    let mut tip = Vec::new();
    if include_name {
        tip.push(field(&asset.name, TipStyle::Header, TipColor::Main));
        tip.push(field("", TipStyle::Spacer, TipColor::Normal));
    }
    if !asset.description.is_empty() {
        tip.push(field(&asset.description, TipStyle::Header, TipColor::Main));
    }
    if asset.remote_file_status == RemoteFileStatus::NoMatch {
        tip.push(field("This asset was previously downloaded, but it is outdated or \
                        inconsistent.\nDownloading it again is recommended.",
                       TipStyle::Normal, TipColor::Alert));
    }
    match asset.library_type {
        LibraryType::Custom => {
            if !asset.is_online_only {
                tip.push(field("", TipStyle::Spacer, TipColor::Normal));
                let (dir, file) = split_dir_file(&asset.full_library_path);
                if !file.is_empty() { tip.push(field(&file, TipStyle::Normal, TipColor::Value)); }
                if !dir.is_empty() { tip.push(field(&dir, TipStyle::Normal, TipColor::Value)); }
            }
        }
        LibraryType::Local => {
            tip.push(field("", TipStyle::Spacer, TipColor::Normal));
            tip.push(field("Asset Library: Current File", TipStyle::Normal, TipColor::Value));
        }
        LibraryType::Essentials | LibraryType::OnlineEssentials => {
            tip.push(field("", TipStyle::Spacer, TipColor::Normal));
            tip.push(field("Asset Library: Essentials", TipStyle::Normal, TipColor::Value));
        }
        LibraryType::All => {}
    }
    if asset.is_online_only {
        if let Some(size) = asset.download_size_bytes {
            tip.push(field("", TipStyle::Spacer, TipColor::Normal));
            tip.push(field(&format!("Download Size: {}", format_byte_unit(size)),
                           TipStyle::Normal, TipColor::Value));
        }
    }
    tip
}
pub const ICON_NONE: i32 = 0;
pub fn asset_preview_icon_id(asset: &Asset) -> i32 {
    match asset.preview_icon {
        Some(icon) if !asset.preview_invalid => icon,
        _ => ICON_NONE,
    }
}
pub fn icon_from_id_type(id_type: &str) -> i32 {
    match id_type { "BR" => 101, "MA" => 102, "GR" => 103, "OB" => 104, "AC" => 105,
                    "WO" => 106, "NT" => 107, "SCE" => 108, _ => ICON_NONE }
}
pub fn asset_preview_or_icon(asset: &Asset) -> i32 {
    let preview = asset_preview_icon_id(asset);
    if preview != ICON_NONE { preview } else { icon_from_id_type(&asset.id_type) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AssetLibraryReference { pub ty: i32, pub custom_library_index: i32 }
pub fn library_reference_from_enum_value(value: i32, custom_count: i32)
    -> AssetLibraryReference {
    if value >= 100 {
        let index = value - 100;
        if index < custom_count {
            return AssetLibraryReference { ty: 100, custom_library_index: index };
        }
        return AssetLibraryReference { ty: 2, custom_library_index: -1 };
    }
    AssetLibraryReference { ty: value, custom_library_index: -1 }
}
pub fn get_asset_library_ref_from_opptr(enum_value: i32, custom_count: i32)
    -> AssetLibraryReference {
    library_reference_from_enum_value(enum_value, custom_count)
}
#[derive(Clone, Debug, PartialEq)]
pub struct UserLibrary { pub name: String, pub use_remote_url: bool, pub available: bool }
pub fn get_user_library_ref_for_save(preferred: Option<(AssetLibraryReference, bool)>,
                                     user_libraries: &[UserLibrary])
    -> Option<AssetLibraryReference> {
    if let Some((reference, read_only)) = preferred {
        if !read_only { return Some(reference); }
    }
    for (i, lib) in user_libraries.iter().enumerate() {
        if lib.use_remote_url || !lib.available { continue; }
        return Some(AssetLibraryReference { ty: 100, custom_library_index: i as i32 });
    }
    None
}
#[derive(Clone, Debug, PartialEq)]
pub struct SearchVisit { pub text: String, pub icon: Option<&'static str> }
pub fn visit_library_catalogs_catalog_for_search(catalog_paths: &[String], edit_text: &str)
    -> Vec<SearchVisit> {
    let mut out = Vec::new();
    if !edit_text.is_empty() && !catalog_paths.iter().any(|p| p == edit_text) {
        out.push(SearchVisit { text: edit_text.into(), icon: Some("ICON_ADD") });
    }
    for path in catalog_paths {
        out.push(SearchVisit { text: path.clone(), icon: None });
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    fn asset() -> Asset {
        Asset { name: "Chair".into(), description: "A chair".into(), id_type: "OB".into(),
            library_type: LibraryType::Custom, full_library_path: "/lib/props.blend".into(),
            is_online_only: false, remote_file_status: RemoteFileStatus::Match,
            download_size_bytes: None, preview_icon: None, preview_invalid: false }
    }
    #[test] fn tooltip_custom_library() {
        let tip = asset_tooltip(&asset(), true);
        assert!(tip.iter().any(|f| f.text == "props.blend"));
        assert!(tip.iter().any(|f| f.text == "/lib/"));
    }
    #[test] fn tooltip_online_and_icon() {
        let mut a = asset();
        a.is_online_only = true;
        a.download_size_bytes = Some(2048);
        a.remote_file_status = RemoteFileStatus::NoMatch;
        let tip = asset_tooltip(&a, false);
        assert!(tip.iter().any(|f| f.color == TipColor::Alert));
        assert!(tip.iter().any(|f| f.text.contains("2.0 KB")));
        assert_eq!(asset_preview_or_icon(&a), icon_from_id_type("OB"));
    }
    #[test] fn save_library_fallback() {
        let libs = vec![UserLibrary { name: "Remote".into(), use_remote_url: true,
                                      available: true },
                        UserLibrary { name: "Mine".into(), use_remote_url: false,
                                      available: true }];
        let r = get_user_library_ref_for_save(None, &libs).unwrap();
        assert_eq!(r.custom_library_index, 1);
    }
}
