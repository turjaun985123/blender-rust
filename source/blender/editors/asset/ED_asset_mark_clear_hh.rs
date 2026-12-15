//! Mark/clear/copy asset-metadata declarations over ID stand-ins.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/ED_asset_mark_clear.hh` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/ED_asset_mark_clear.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 63;

/// Conversion status of this file.
pub const STATUS: &str = "written";
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AssetMetaData { pub catalog_id: String, pub tags: Vec<String>,
    pub author: String, pub description: String }
#[derive(Clone, Debug, PartialEq)]
pub struct Id { pub name: String, pub id_type: String, pub can_be_asset: bool,
    pub fake_user: bool, pub asset_data: Option<AssetMetaData>, pub preview_dirty: bool }
impl Id { pub fn is_asset(&self) -> bool { self.asset_data.is_some() } }
#[derive(Clone, Debug, PartialEq)]
pub enum MarkAction { GeneratePreview { id: String }, TagMainDataDirty }
/// Mark as asset: sets fake user so the data-block is saved. False when the ID
/// cannot be an asset or already is one.
pub fn mark_id(id: &mut Id) -> bool {
    if !id.can_be_asset || id.is_asset() { return false; }
    id.asset_data = Some(AssetMetaData::default());
    id.fake_user = true;
    true
}
pub fn generate_preview(id: &mut Id) -> MarkAction {
    id.preview_dirty = true;
    MarkAction::GeneratePreview { id: id.name.clone() }
}
/// Remove asset metadata and clear fake user. False when not an asset.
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
/// Before saving, ensure every asset has fake user (and a preview request is
/// recorded for assets lacking one).
pub fn pre_save_assets(ids: &mut [Id]) -> Vec<MarkAction> {
    let mut out = Vec::new();
    for id in ids.iter_mut().filter(|i| i.is_asset()) {
        id.fake_user = true;
        if id.preview_dirty { out.push(generate_preview(id)); }
    }
    out
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarkContext { pub active_id: Option<String>, pub selected_ids: Vec<String>,
    pub active_can_be_asset: bool }
pub fn can_mark_single_from_context(ctx: &MarkContext) -> bool {
    ctx.active_id.is_some() && ctx.active_can_be_asset
}
#[cfg(test)]
mod tests {
    use super::*;
    fn id(can: bool) -> Id { Id { name: "Cube".into(), id_type: "OB".into(), can_be_asset: can,
        fake_user: false, asset_data: None, preview_dirty: false } }
    #[test] fn mark_clear_cycle() {
        let mut i = id(true);
        assert!(mark_id(&mut i) && i.fake_user && !mark_id(&mut i));
        assert!(clear_id(&mut i) && !i.fake_user && !clear_id(&mut i));
        assert!(!mark_id(&mut id(false)));
    }
}
