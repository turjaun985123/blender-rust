//! All ASSET_OT operators: mark/clear, refresh, catalog CRUD/undo, bundle install, screenshot preview, download, rename.
//!
//! Rust conversion of upstream Blender file `source/blender/editors/asset/intern/asset_ops.cc` (editors convention:
//! definition tables plus substantive logic over stand-ins; UI/RNA/depsgraph
//! execution is recorded as actions where it cannot run here).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/editors/asset/intern/asset_ops.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1961;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: modal screenshot capture, file-browser bundle install, Python download and rename file IO recorded as actions; operator/poll/property tables and exec logic modeled";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpFlags(pub u32);
impl OpFlags {
    pub const REGISTER: Self = Self(1 << 0);
    pub const UNDO: Self = Self(1 << 1);
    pub const INTERNAL: Self = Self(1 << 2);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
}
impl std::ops::BitOr for OpFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
#[derive(Clone, Debug, PartialEq)]
pub struct RnaProp { pub identifier: &'static str, pub kind: &'static str,
    pub label: &'static str, pub description: &'static str }
#[derive(Clone, Debug, PartialEq)]
pub struct OperatorType { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub flags: OpFlags, pub poll: &'static str,
    pub exec: &'static str, pub invoke: Option<&'static str>,
    pub modal: Option<&'static str>, pub props: Vec<RnaProp> }
fn prop(id: &'static str, kind: &'static str, label: &'static str) -> RnaProp {
    RnaProp { identifier: id, kind, label, description: "" }
}
fn op(idname: &'static str, name: &'static str, description: &'static str, flags: OpFlags,
      poll: &'static str, exec: &'static str) -> OperatorType {
    OperatorType { idname, name, description, flags, poll, exec,
                   invoke: None, modal: None, props: Vec::new() }
}
pub fn operatortypes_asset() -> Vec<OperatorType> {
    let reg_undo = OpFlags::REGISTER | OpFlags::UNDO;
    let mut mark = op("ASSET_OT_mark", "Mark as Asset",
        "Mark selected data-blocks as assets", reg_undo, "asset_mark_poll", "asset_mark_exec");
    let mut mark_single = op("ASSET_OT_mark_single", "Mark as Single Asset",
        "Mark the active data-block as an asset", reg_undo, "asset_mark_poll", "asset_mark_single_exec");
    let mut clear = op("ASSET_OT_clear", "Clear Asset",
        "Clear asset status from selected data-blocks", reg_undo, "asset_clear_poll", "asset_clear_exec");
    clear.props.push(prop("set_fake_user", "bool", "Set Fake User"));
    let mut clear_single = op("ASSET_OT_clear_single", "Clear Single Asset",
        "Clear asset status from the active data-block", reg_undo, "asset_clear_poll", "asset_clear_single_exec");
    clear_single.props.push(prop("set_fake_user", "bool", "Set Fake User"));
    let mut catalog_new = op("ASSET_OT_catalog_new", "New Asset Catalog",
        "Create a new catalog to put assets in", reg_undo,
        "asset_catalog_operator_poll", "asset_catalog_new_exec");
    catalog_new.props.push(prop("parent_path", "string", "Parent Path"));
    let mut catalog_delete = op("ASSET_OT_catalog_delete", "Delete Asset Catalog",
        "Delete the catalog", reg_undo, "asset_catalog_operator_poll", "asset_catalog_delete_exec");
    catalog_delete.props.push(RnaProp { identifier: "catalog_id", kind: "string",
        label: "Catalog ID", description: "ID of the catalog to delete" });
    let catalogs_save = op("ASSET_OT_catalogs_save", "Save Asset Catalogs",
        "Save the asset catalogs to disk", OpFlags::REGISTER,
        "asset_catalogs_save_poll", "asset_catalogs_save_exec");
    let catalog_undo = op("ASSET_OT_catalog_undo", "Undo Catalog Edits",
        "Undo the last edit to the asset catalogs", OpFlags::REGISTER,
        "asset_catalog_undo_poll", "asset_catalog_undo_exec");
    let catalog_redo = op("ASSET_OT_catalog_redo", "Redo Catalog Edits",
        "Redo the last undone edit to the asset catalogs", OpFlags::REGISTER,
        "asset_catalog_redo_poll", "asset_catalog_redo_exec");
    let catalog_undo_push = op("ASSET_OT_catalog_undo_push",
        "Store undo snapshot for asset catalog edits",
        "Store the current state of the asset catalogs in the undo buffer",
        OpFlags::INTERNAL, "asset_catalog_undo_push_poll", "asset_catalog_undo_push_exec");
    let mut bundle = op("ASSET_OT_bundle_install", "Copy to Asset Library",
        "Copy the current file to an asset library", OpFlags::REGISTER,
        "asset_bundle_install_poll", "asset_bundle_install_exec");
    bundle.invoke = Some("asset_bundle_install_invoke");
    bundle.props.push(prop("asset_library_reference", "enum", "Asset Library"));
    let mut refresh = op("ASSET_OT_library_refresh", "Refresh Asset Library",
        "Reread assets and asset catalogs from the asset library on disk",
        OpFlags::REGISTER, "asset_library_refresh_poll", "asset_library_refresh_exec");
    refresh.invoke = Some("asset_library_refresh_invoke");
    refresh.props.push(prop("use_remote_listing", "bool", "Use Remote Listing"));
    refresh.props.push(prop("use_shift_for_remote_listing", "bool", "Use Shift for Remote Listing"));
    let reload = op("ASSET_OT_library_reload_listing", "Reload Remote Asset Library Listing",
        "Reload the remote asset library listing", OpFlags::REGISTER,
        "asset_library_reload_listing_poll", "asset_library_reload_listing_exec");
    let mut screenshot = op("ASSET_OT_screenshot_preview", "Capture Screenshot Preview",
        "Capture a screenshot to use as a preview for the selected asset",
        OpFlags::REGISTER, "screenshot_preview_poll", "screenshot_preview_exec");
    screenshot.invoke = Some("screenshot_preview_invoke");
    screenshot.modal = Some("screenshot_preview_modal");
    screenshot.props.push(prop("p1", "int_array[2]", "First Corner"));
    screenshot.props.push(prop("p2", "int_array[2]", "Second Corner"));
    screenshot.props.push(prop("force_square", "bool", "Force Square"));
    let downloads = op("ASSET_OT_assets_download", "Download Assets",
        "Download the selected asset(s)", OpFlags::REGISTER,
        "assets_download_poll", "assets_download_exec");
    let download = op("ASSET_OT_asset_download", "Download Asset",
        "Make the asset available without internet access", OpFlags::REGISTER,
        "assets_download_any_poll", "asset_download_exec");
    let mut rename = op("ASSET_OT_external_asset_rename", "Rename Asset",
        "Rename the asset in its library file", OpFlags::REGISTER,
        "external_asset_rename_poll", "external_asset_rename_exec");
    rename.invoke = Some("external_asset_rename_invoke");
    rename.props.push(prop("new_name", "string", "New Name"));
    let _ = &mut mark; let _ = &mut mark_single;
    vec![mark, mark_single, clear, clear_single, catalog_new, catalog_delete, catalogs_save,
         catalog_undo, catalog_redo, catalog_undo_push, bundle, refresh, reload,
         screenshot, downloads, download, rename]
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled, RunningModal }
#[derive(Clone, Debug, PartialEq)]
pub struct Id { pub name: String, pub can_be_asset: bool, pub is_asset: bool,
    pub fake_user: bool, pub library: Option<String> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarkStats { pub tot_created: usize, pub tot_skipped: usize }
pub fn asset_mark_exec(ids: &mut [Id]) -> (OpStatus, MarkStats, Vec<String>) {
    let mut stats = MarkStats::default();
    for id in ids.iter_mut() {
        if id.can_be_asset && !id.is_asset && id.library.is_none() {
            id.is_asset = true; id.fake_user = true; stats.tot_created += 1;
        } else { stats.tot_skipped += 1; }
    }
    let report = if stats.tot_created == 1 { "Marked 1 data-block as asset".into() }
        else { format!("Marked {} data-blocks as assets", stats.tot_created) };
    (if stats.tot_created > 0 { OpStatus::Finished } else { OpStatus::Cancelled },
     stats, vec![report])
}
pub fn asset_mark_poll(ids: &[Id]) -> bool {
    ids.iter().any(|i| i.can_be_asset && !i.is_asset && i.library.is_none())
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClearStats { pub tot_cleared: usize }
pub fn asset_clear_exec(ids: &mut [Id], set_fake_user: bool) -> (OpStatus, ClearStats) {
    let mut stats = ClearStats::default();
    for id in ids.iter_mut().filter(|i| i.is_asset) {
        id.is_asset = false;
        id.fake_user = set_fake_user;
        stats.tot_cleared += 1;
    }
    (if stats.tot_cleared > 0 { OpStatus::Finished } else { OpStatus::Cancelled }, stats)
}
pub fn asset_clear_poll(ids: &[Id]) -> bool { ids.iter().any(|i| i.is_asset) }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CatalogContext { pub has_library: bool, pub read_only: bool,
    pub has_unsaved_changes: bool, pub undo_available: bool, pub redo_available: bool }
pub fn asset_catalog_operator_poll(ctx: &CatalogContext) -> bool {
    ctx.has_library && !ctx.read_only
}
pub fn asset_catalogs_save_poll(ctx: &CatalogContext) -> bool {
    ctx.has_library && !ctx.read_only && ctx.has_unsaved_changes
}
pub fn asset_catalog_undo_poll(ctx: &CatalogContext) -> bool {
    asset_catalog_operator_poll(ctx) && ctx.undo_available
}
pub fn asset_catalog_redo_poll(ctx: &CatalogContext) -> bool {
    asset_catalog_operator_poll(ctx) && ctx.redo_available
}
#[derive(Clone, Debug, PartialEq)]
pub enum OpAction { CatalogNew { parent_path: String }, CatalogDelete { catalog_id: String },
    CatalogUndo, CatalogRedo, CatalogUndoPush, CatalogsSave,
    RefreshLibrary { remote_listing: bool }, ReloadListing,
    BundleInstall { library: String, filepath: String },
    ScreenshotPreview { p1: [i32; 2], p2: [i32; 2], force_square: bool },
    DownloadAssets(Vec<String>), RenameExternal { old: String, new_name: String },
    ReportError(String), ReportInfo(String) }
pub fn asset_catalog_new_exec(ctx: &CatalogContext, parent_path: &str) -> (OpStatus, Vec<OpAction>) {
    if !asset_catalog_operator_poll(ctx) {
        return (OpStatus::Cancelled, vec![OpAction::ReportError(
            "Asset catalogs cannot be edited in this asset library".into())]);
    }
    (OpStatus::Finished, vec![OpAction::CatalogNew { parent_path: parent_path.into() }])
}
pub fn asset_library_refresh_exec(use_remote_listing: bool, shift_held: bool,
                                  use_shift_for_remote_listing: bool) -> Vec<OpAction> {
    let remote = use_remote_listing || (use_shift_for_remote_listing && shift_held);
    vec![OpAction::RefreshLibrary { remote_listing: remote }]
}
pub fn could_be_asset_bundle(filepath: &str, has_assets: bool) -> bool {
    filepath.ends_with(".blend") && has_assets
}
pub fn is_contained_in_selected_asset_library(library_path: &str, filepath: &str) -> bool {
    !library_path.is_empty() && filepath.starts_with(library_path)
}
pub fn asset_bundle_install_exec(filepath: &str, library_path: &str, has_external_files: bool)
    -> (OpStatus, Vec<OpAction>) {
    if has_external_files {
        return (OpStatus::Cancelled, vec![OpAction::ReportError(
            "File has external dependencies that cannot be copied".into())]);
    }
    if is_contained_in_selected_asset_library(library_path, filepath) {
        return (OpStatus::Cancelled, vec![OpAction::ReportError(
            "File is already inside the selected asset library".into())]);
    }
    let filename = filepath.rsplit('/').next().unwrap_or(filepath);
    (OpStatus::Finished, vec![OpAction::BundleInstall {
        library: library_path.into(), filepath: format!("{library_path}/{filename}") }])
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScreenshotState { pub p1: [i32; 2], pub p2: [i32; 2], pub is_mouse_down: bool,
    pub force_square: bool }
impl ScreenshotState {
    pub fn rect(&self) -> ([i32; 2], [i32; 2]) {
        let mut max = [self.p1[0].max(self.p2[0]), self.p1[1].max(self.p2[1])];
        let min = [self.p1[0].min(self.p2[0]), self.p1[1].min(self.p2[1])];
        if self.force_square {
            let side = (max[0] - min[0]).max(max[1] - min[1]);
            max = [min[0] + side, min[1] + side];
        }
        (min, max)
    }
    pub fn modal_mouse(&mut self, pos: [i32; 2], pressed: bool, released: bool) -> OpStatus {
        if pressed { self.p1 = pos; self.p2 = pos; self.is_mouse_down = true; }
        else if self.is_mouse_down { self.p2 = pos; }
        if released && self.is_mouse_down {
            self.is_mouse_down = false;
            return OpStatus::Finished;
        }
        OpStatus::RunningModal
    }
}
pub fn preview_square_size(size_x: i32, size_y: i32) -> i32 { size_x.max(size_y) }
pub fn assets_download_poll(selected_needing_download: usize, python_available: bool) -> bool {
    selected_needing_download > 0 && python_available
}
pub fn assets_download_exec(names: Vec<String>, python_available: bool)
    -> (OpStatus, Vec<OpAction>) {
    if !python_available {
        return (OpStatus::Cancelled, vec![OpAction::ReportError(
            "Asset downloading requires Python".into())]);
    }
    if names.is_empty() { return (OpStatus::Cancelled, Vec::new()); }
    (OpStatus::Finished, vec![OpAction::DownloadAssets(names)])
}
pub fn external_asset_rename_poll(asset: Option<&Id>) -> bool {
    asset.map(|a| a.is_asset).unwrap_or(false)
}
pub fn external_asset_rename_exec(asset: &Id, new_name: &str) -> (OpStatus, Vec<OpAction>) {
    if asset.library.is_none() {
        return (OpStatus::Cancelled, vec![OpAction::ReportError(
            "Asset is local to this file and can be renamed directly.".into())]);
    }
    if new_name.trim().is_empty() || new_name == asset.name {
        return (OpStatus::Cancelled, Vec::new());
    }
    (OpStatus::Finished, vec![OpAction::RenameExternal {
        old: asset.name.clone(), new_name: new_name.into() }])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn operator_table() {
        let ops = operatortypes_asset();
        assert_eq!(ops.len(), 17);
        assert!(ops.iter().any(|o| o.idname == "ASSET_OT_mark"
            && o.flags.contains(OpFlags::UNDO)));
        assert!(ops.iter().any(|o| o.idname == "ASSET_OT_catalog_undo_push"
            && o.flags.contains(OpFlags::INTERNAL)));
        assert!(ops.iter().any(|o| o.idname == "ASSET_OT_screenshot_preview"
            && o.modal.is_some()));
    }
    #[test] fn mark_clear() {
        let mut ids = vec![Id { name: "A".into(), can_be_asset: true, is_asset: false,
                                fake_user: false, library: None }];
        assert!(asset_mark_poll(&ids));
        let (status, stats, _) = asset_mark_exec(&mut ids);
        assert_eq!(status, OpStatus::Finished);
        assert_eq!(stats.tot_created, 1);
        let (_, cleared) = asset_clear_exec(&mut ids, true);
        assert_eq!(cleared.tot_cleared, 1);
        assert!(ids[0].fake_user);
    }
    #[test] fn screenshot_square() {
        let mut s = ScreenshotState { force_square: true, ..Default::default() };
        s.modal_mouse([0, 0], true, false);
        assert_eq!(s.modal_mouse([10, 4], false, true), OpStatus::Finished);
        assert_eq!(s.rect(), ([0, 0], [10, 10]));
    }
}
