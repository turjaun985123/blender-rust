//! Import method resolution (incl. no-packing fallback) and link/append flag assembly.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_import.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_import.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 107;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetImportMethod { Link, Append, AppendReuse, Pack }
pub const FILE_RELPATH: i32 = 1 << 0;
pub const BLO_LIBLINK_PACK: i32 = 1 << 1;
pub const BLO_LIBLINK_APPEND_RECURSIVE: i32 = 1 << 2;
pub const BLO_LIBLINK_APPEND_ASSET_DATA_CLEAR: i32 = 1 << 3;
pub const BLO_LIBLINK_APPEND_LOCAL_ID_REUSE: i32 = 1 << 4;
#[derive(Clone, Debug, PartialEq)]
pub struct Asset { pub name: String, pub id_type: String, pub library_path: String,
    pub local_id: Option<String>, pub import_method: Option<AssetImportMethod>,
    pub use_relative_path: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InstantiateContext { pub scene: Option<String>, pub view_layer: Option<String>,
    pub view3d: Option<String> }
#[derive(Clone, Debug, PartialEq)]
pub enum ImportAction {
    ReuseLocal(String),
    LinkDatablock { path: String, id_type: String, name: String, flags: i32,
                    scene: Option<String>, view_layer: Option<String>, view3d: Option<String> },
    AppendDatablock { path: String, id_type: String, name: String, flags: i32,
                      scene: Option<String>, view_layer: Option<String>, view3d: Option<String> },
}
pub fn resolve_method(requested: Option<AssetImportMethod>, asset_method: Option<AssetImportMethod>,
                      no_data_block_packing: bool) -> AssetImportMethod {
    let method = requested.or(asset_method).unwrap_or(AssetImportMethod::AppendReuse);
    if no_data_block_packing && method == AssetImportMethod::Pack {
        AssetImportMethod::AppendReuse
    } else { method }
}
pub fn method_flags(method: AssetImportMethod, base_flags: i32, use_relative_path: bool) -> i32 {
    let rel = if use_relative_path { FILE_RELPATH } else { 0 };
    base_flags | rel | match method {
        AssetImportMethod::Link => 0,
        AssetImportMethod::Pack => BLO_LIBLINK_PACK,
        AssetImportMethod::Append => BLO_LIBLINK_APPEND_RECURSIVE | BLO_LIBLINK_APPEND_ASSET_DATA_CLEAR,
        AssetImportMethod::AppendReuse => BLO_LIBLINK_APPEND_RECURSIVE
            | BLO_LIBLINK_APPEND_ASSET_DATA_CLEAR | BLO_LIBLINK_APPEND_LOCAL_ID_REUSE,
    }
}
/// `None` mirrors the nullable return: empty library path cannot import.
pub fn asset_local_id_ensure_imported(asset: &Asset, flags: i32,
    import_method: Option<AssetImportMethod>, instantiate: Option<&InstantiateContext>,
    no_data_block_packing: bool) -> Option<ImportAction> {
    if let Some(local) = &asset.local_id { return Some(ImportAction::ReuseLocal(local.clone())); }
    if asset.library_path.is_empty() { return None; }
    let method = resolve_method(import_method, asset.import_method, no_data_block_packing);
    let (scene, view_layer, view3d) = match instantiate {
        Some(c) => (c.scene.clone(), c.view_layer.clone(), c.view3d.clone()),
        None => (None, None, None),
    };
    let flags = method_flags(method, flags, asset.use_relative_path);
    Some(match method {
        AssetImportMethod::Link | AssetImportMethod::Pack => ImportAction::LinkDatablock {
            path: asset.library_path.clone(), id_type: asset.id_type.clone(),
            name: asset.name.clone(), flags, scene, view_layer, view3d },
        AssetImportMethod::Append | AssetImportMethod::AppendReuse => ImportAction::AppendDatablock {
            path: asset.library_path.clone(), id_type: asset.id_type.clone(),
            name: asset.name.clone(), flags, scene, view_layer, view3d },
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    fn asset() -> Asset { Asset { name: "Chair".into(), id_type: "OB".into(),
        library_path: "/lib.blend".into(), local_id: None, import_method: None,
        use_relative_path: true } }
    #[test] fn pack_fallback_and_flags() {
        assert_eq!(resolve_method(Some(AssetImportMethod::Pack), None, true),
                   AssetImportMethod::AppendReuse);
        let a = asset_local_id_ensure_imported(&asset(), 0, None, None, false).unwrap();
        match a { ImportAction::AppendDatablock { flags, .. } => {
            assert!(flags & BLO_LIBLINK_APPEND_LOCAL_ID_REUSE != 0);
            assert!(flags & FILE_RELPATH != 0);
        } _ => panic!("expected append") }
    }
    #[test] fn empty_path_none() {
        let mut a = asset(); a.library_path.clear();
        assert!(asset_local_id_ensure_imported(&a, 0, None, None, false).is_none());
    }
}
