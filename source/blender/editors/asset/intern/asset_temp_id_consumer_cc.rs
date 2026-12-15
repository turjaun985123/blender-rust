//! Temporary ID consumer: local ID reuse, temp import, cleanup.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_temp_id_consumer.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_temp_id_consumer.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 98;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Debug, PartialEq)]
pub struct Asset { pub name: String, pub id_type: String, pub library_path: String,
    pub local_id: Option<String> }
#[derive(Clone, Debug, PartialEq)]
pub enum TempAction { UseLocal(String),
    ImportTemp { path: String, name: String, id_type: String },
    FreeTemp(String), ReportError(String) }
#[derive(Clone, Debug, PartialEq)]
pub struct AssetTemporaryIdConsumer { pub asset: Asset, pub imported_id: Option<String> }
impl AssetTemporaryIdConsumer {
    pub fn new(asset: Asset) -> Self { Self { asset, imported_id: None } }
    pub fn get_local_id(&self) -> Option<&str> {
        self.asset.local_id.as_deref().or(self.imported_id.as_deref())
    }
    pub fn import_id(&mut self, id_type: &str) -> Vec<TempAction> {
        if let Some(local) = self.get_local_id() {
            return vec![TempAction::UseLocal(local.into())];
        }
        if self.asset.library_path.is_empty() {
            return vec![TempAction::ReportError(format!(
                "Could not import asset '{}': no library path", self.asset.name))];
        }
        self.imported_id = Some(self.asset.name.clone());
        vec![TempAction::ImportTemp { path: self.asset.library_path.clone(),
            name: self.asset.name.clone(), id_type: id_type.into() }]
    }
    pub fn ensure_local_id(&mut self, id_type: &str) -> Vec<TempAction> {
        if self.asset.id_type != id_type {
            return vec![TempAction::ReportError(format!(
                "Asset '{}' is not of the requested type", self.asset.name))];
        }
        self.import_id(id_type)
    }
}
pub fn temp_id_consumer_create(asset: Asset) -> AssetTemporaryIdConsumer {
    AssetTemporaryIdConsumer::new(asset)
}
pub fn temp_id_consumer_free(consumer: &mut Option<AssetTemporaryIdConsumer>)
    -> Vec<TempAction> {
    match consumer.take() {
        Some(c) => c.imported_id.map(|id| vec![TempAction::FreeTemp(id)]).unwrap_or_default(),
        None => Vec::new(),
    }
}
pub fn temp_id_consumer_ensure_local_id(consumer: &mut AssetTemporaryIdConsumer,
                                        id_type: &str) -> Vec<TempAction> {
    consumer.ensure_local_id(id_type)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn local_vs_temp() {
        let local = Asset { name: "Mat".into(), id_type: "MA".into(),
            library_path: String::new(), local_id: Some("Mat".into()) };
        let mut c = temp_id_consumer_create(local);
        assert!(matches!(temp_id_consumer_ensure_local_id(&mut c, "MA")[0],
                         TempAction::UseLocal(_)));
        let remote = Asset { name: "Mat".into(), id_type: "MA".into(),
            library_path: "/a.blend".into(), local_id: None };
        let mut slot = Some(temp_id_consumer_create(remote));
        assert!(matches!(temp_id_consumer_ensure_local_id(slot.as_mut().unwrap(), "MA")[0],
                         TempAction::ImportTemp { .. }));
        assert_eq!(temp_id_consumer_free(&mut slot).len(), 1);
    }
}
