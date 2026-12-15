//! Mark/clear/copy/pre-save/preview implementation over ID stand-ins.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_mark_clear.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_mark_clear.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 135;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetMetaData { pub catalog_id: String, pub tags: Vec<String>,
    pub author: String, pub description: String }
#[derive(Clone, Debug, PartialEq)]
pub struct Id { pub name: String, pub id_type: String, pub can_be_asset: bool,
    pub fake_user: bool, pub asset_data: Option<AssetMetaData>,
    pub has_preview: bool, pub library: Option<String> }
impl Id { pub fn is_asset(&self) -> bool { self.asset_data.is_some() } }
#[derive(Clone, Debug, PartialEq)]
pub enum MarkAction { GeneratePreview(String), TagMainDataDirty, NotifyAssetList }
pub fn mark_id(id: &mut Id) -> bool {
    if !id.can_be_asset || id.is_asset() { return false; }
    id.asset_data = Some(AssetMetaData::default());
    id.fake_user = true;
    true
}
pub fn generate_preview(id: &Id) -> MarkAction { MarkAction::GeneratePreview(id.name.clone()) }
pub fn clear_id(id: &mut Id) -> bool {
    if !id.is_asset() { return false; }
    id.asset_data = None;
    id.fake_user = false;
    true
}
pub fn copy_to_id(asset_data: &AssetMetaData, destination: &mut Id) -> bool {
    if !destination.can_be_asset { return false; }
    destination.asset_data = Some(asset_data.clone());
    destination.fake_user = true;
    true
}
/// Before saving: assets keep fake user; missing previews are requested.
pub fn pre_save_assets(ids: &mut [Id]) -> Vec<MarkAction> {
    let mut out = Vec::new();
    for id in ids.iter_mut().filter(|i| i.is_asset()) {
        id.fake_user = true;
        if !id.has_preview { out.push(generate_preview(id)); }
    }
    if !out.is_empty() { out.push(MarkAction::TagMainDataDirty); }
    out
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarkContext { pub active_id: Option<Id>, pub space_is_asset_browser: bool }
pub fn can_mark_single_from_context(ctx: &MarkContext) -> bool {
    match &ctx.active_id {
        Some(id) => id.can_be_asset && id.library.is_none(),
        None => false,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn id(can: bool) -> Id { Id { name: "Cube".into(), id_type: "OB".into(), can_be_asset: can,
        fake_user: false, asset_data: None, has_preview: false, library: None } }
    #[test] fn cycle_and_presave() {
        let mut ids = vec![id(true), id(false)];
        assert!(mark_id(&mut ids[0]));
        let actions = pre_save_assets(&mut ids);
        assert!(actions.iter().any(|a| matches!(a, MarkAction::GeneratePreview(_))));
        assert!(clear_id(&mut ids[0]) && !ids[0].fake_user);
    }
    #[test] fn linked_id_cannot_mark_single() {
        let mut linked = id(true);
        linked.library = Some("/lib.blend".into());
        let ctx = MarkContext { active_id: Some(linked), space_is_asset_browser: false };
        assert!(!can_mark_single_from_context(&ctx));
    }
}
