//! Temporary-ID consumer API declarations.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/ED_asset_temp_id_consumer.hh` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/ED_asset_temp_id_consumer.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 40;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Debug, PartialEq)]
pub struct AssetRef { pub name: String, pub id_type: String, pub library_path: String,
    pub local_id: Option<String> }
#[derive(Clone, Debug, PartialEq)]
pub enum TempIdAction { UseLocal(String), ImportTemp { path: String, name: String, id_type: String },
    FreeTemp(String), ReportError(String) }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TempIdConsumer { pub asset: Option<AssetRef>, pub imported_id: Option<String> }
pub fn temp_id_consumer_create(asset: AssetRef) -> TempIdConsumer {
    TempIdConsumer { asset: Some(asset), imported_id: None }
}
/// Local ID when the asset lives in the current file; otherwise a temporary
/// import. Repeated calls reuse the imported ID.
pub fn temp_id_consumer_ensure_local_id(consumer: &mut TempIdConsumer,
                                        id_type: &str) -> Vec<TempIdAction> {
    let asset = match &consumer.asset { Some(a) => a.clone(),
        None => return vec![TempIdAction::ReportError("No asset".into())] };
    if asset.id_type != id_type {
        return vec![TempIdAction::ReportError(format!(
            "Asset '{}' is not of type {}", asset.name, id_type))];
    }
    if let Some(local) = &asset.local_id { return vec![TempIdAction::UseLocal(local.clone())]; }
    if let Some(imported) = &consumer.imported_id {
        return vec![TempIdAction::UseLocal(imported.clone())];
    }
    if asset.library_path.is_empty() {
        return vec![TempIdAction::ReportError(format!("Asset '{}' has no library path", asset.name))];
    }
    consumer.imported_id = Some(asset.name.clone());
    vec![TempIdAction::ImportTemp { path: asset.library_path, name: asset.name,
                                    id_type: id_type.into() }]
}
pub fn temp_id_consumer_free(consumer: &mut Option<TempIdConsumer>) -> Vec<TempIdAction> {
    match consumer.take() {
        Some(c) => c.imported_id.map(|id| vec![TempIdAction::FreeTemp(id)]).unwrap_or_default(),
        None => Vec::new(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn import_once_then_free() {
        let mut c = Some(temp_id_consumer_create(AssetRef { name: "Mat".into(),
            id_type: "MA".into(), library_path: "/a.blend".into(), local_id: None }));
        let a = temp_id_consumer_ensure_local_id(c.as_mut().unwrap(), "MA");
        assert!(matches!(a[0], TempIdAction::ImportTemp { .. }));
        let b = temp_id_consumer_ensure_local_id(c.as_mut().unwrap(), "MA");
        assert!(matches!(b[0], TempIdAction::UseLocal(_)));
        assert_eq!(temp_id_consumer_free(&mut c).len(), 1);
        assert!(c.is_none());
    }
}
