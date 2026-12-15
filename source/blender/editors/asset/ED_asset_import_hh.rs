//! Asset import/instantiate context and method resolution.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/ED_asset_import.hh` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/ED_asset_import.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 52;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetImportMethod { Link, Append, AppendReuse, Pack }
impl Default for AssetImportMethod { fn default() -> Self { Self::AppendReuse } }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImportInstantiateContext { pub scene: Option<String>,
    pub view_layer: Option<String>, pub view3d: Option<String> }
#[derive(Clone, Debug, PartialEq)]
pub struct AssetRef { pub name: String, pub library_path: String,
    pub local_id: Option<String>, pub library_default_method: Option<AssetImportMethod> }
#[derive(Clone, Debug, PartialEq)]
pub enum ImportAction {
    ReuseLocal { id: String },
    Link { path: String, name: String },
    Append { path: String, name: String, reuse: bool },
    Pack { path: String, name: String },
    Instantiate { id: String, scene: Option<String>, view_layer: Option<String> },
    ReportError { message: String },
}
pub fn resolve_import_method(requested: Option<AssetImportMethod>,
                             library_default: Option<AssetImportMethod>) -> AssetImportMethod {
    requested.or(library_default).unwrap_or_default()
}
/// Plan importing `asset`: existing local ID wins; otherwise link/append/pack
/// per resolved method, then instantiate when a context is supplied. A missing
/// library file is a report, mirroring the nullable return upstream.
pub fn asset_local_id_ensure_imported(asset: &AssetRef, file_exists: bool,
    import_method: Option<AssetImportMethod>,
    instantiate: Option<&ImportInstantiateContext>) -> Vec<ImportAction> {
    if let Some(id) = &asset.local_id {
        let mut v = vec![ImportAction::ReuseLocal { id: id.clone() }];
        if let Some(ctx) = instantiate {
            v.push(ImportAction::Instantiate { id: id.clone(),
                scene: ctx.scene.clone(), view_layer: ctx.view_layer.clone() });
        }
        return v;
    }
    if !file_exists || asset.library_path.is_empty() {
        return vec![ImportAction::ReportError {
            message: format!("Asset '{}' could not be imported: file not found", asset.name) }];
    }
    let method = resolve_import_method(import_method, asset.library_default_method);
    let mut v = vec![match method {
        AssetImportMethod::Link => ImportAction::Link { path: asset.library_path.clone(), name: asset.name.clone() },
        AssetImportMethod::Append => ImportAction::Append { path: asset.library_path.clone(), name: asset.name.clone(), reuse: false },
        AssetImportMethod::AppendReuse => ImportAction::Append { path: asset.library_path.clone(), name: asset.name.clone(), reuse: true },
        AssetImportMethod::Pack => ImportAction::Pack { path: asset.library_path.clone(), name: asset.name.clone() },
    }];
    if let Some(ctx) = instantiate {
        v.push(ImportAction::Instantiate { id: asset.name.clone(),
            scene: ctx.scene.clone(), view_layer: ctx.view_layer.clone() });
    }
    v
}
#[cfg(test)]
mod tests {
    use super::*;
    fn asset() -> AssetRef { AssetRef { name: "Chair".into(), library_path: "/lib.blend".into(),
        local_id: None, library_default_method: None } }
    #[test] fn default_append_reuse() {
        let v = asset_local_id_ensure_imported(&asset(), true, None, None);
        assert!(matches!(v[0], ImportAction::Append { reuse: true, .. }));
    }
    #[test] fn missing_file_reports() {
        let v = asset_local_id_ensure_imported(&asset(), false, None, None);
        assert!(matches!(v[0], ImportAction::ReportError { .. }));
    }
}
