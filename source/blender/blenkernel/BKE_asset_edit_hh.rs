// Rust port of upstream Blender file `source/blender/blenkernel/BKE_asset_edit.hh` (commit 7d892b4e).
// Editing assets in their library files from the asset browser.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_asset_edit.hh";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written-partial: Main reduced to an ID list with library paths; save/revert/delete operate on that list instead of blend-files on disk";

/// Data-block type code (duplicated minimal form).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct IdType(pub [u8; 2]);
/// Weak asset reference (duplicated minimal form).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetWeakReference {
    pub asset_library_identifier: String,
    pub relative_asset_identifier: String,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Id {
    pub name: String, // includes two-char type prefix
    pub lib_filepath: String, // empty = local
    pub is_asset: bool,
    pub is_writable: bool,
    pub weak_reference: Option<AssetWeakReference>,
}
impl Id {
    pub fn id_type(&self) -> IdType {
        let b = self.name.as_bytes();
        if b.len() >= 2 { IdType([b[0], b[1]]) } else { IdType([0, 0]) }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Main { pub ids: Vec<Id>, pub filepath: String }
#[derive(Clone, Debug, Default)]
pub struct ReportList { pub messages: Vec<String> }
#[derive(Clone, Debug, Default)]
pub struct BUserAssetLibrary { pub name: String, pub dirpath: String }

pub fn asset_edit_id_from_weak_reference<'a>(
    global_main: &'a Main, id_type: IdType, weak_ref: &AssetWeakReference,
) -> Option<&'a Id> {
    global_main.ids.iter().find(|id| {
        id.id_type() == id_type
            && id.weak_reference.as_ref() == Some(weak_ref)
    })
}
pub fn asset_edit_weak_reference_from_id(id: &Id) -> Option<AssetWeakReference> {
    if id.is_asset { id.weak_reference.clone() } else { None }
}
pub fn asset_edit_id_is_editable(id: &Id) -> bool { id.is_asset }
pub fn asset_edit_id_is_writable(id: &Id) -> bool { id.is_writable }
/// Save `id` as a new asset named `name` in `user_library`; returns
/// the saved file path and fills `r_weak_ref`.
pub fn asset_edit_id_save_as(
    global_main: &mut Main, id: &Id, name: &str, user_library: &BUserAssetLibrary,
    r_weak_ref: &mut AssetWeakReference, reports: &mut ReportList,
) -> Option<String> {
    if name.is_empty() {
        reports.messages.push("Asset name is empty".into());
        return None;
    }
    let prefix = std::str::from_utf8(&id.id_type().0).unwrap_or("ID").to_owned();
    let mut saved = id.clone();
    saved.name = format!("{prefix}{name}");
    saved.lib_filepath = format!("{}/{name}.blend", user_library.dirpath.trim_end_matches('/'));
    saved.is_asset = true;
    *r_weak_ref = AssetWeakReference {
        asset_library_identifier: user_library.name.clone(),
        relative_asset_identifier: format!("{name}.blend/{}{name}", prefix),
    };
    saved.weak_reference = Some(r_weak_ref.clone());
    let path = saved.lib_filepath.clone();
    global_main.ids.push(saved);
    Some(path)
}
pub fn asset_edit_id_save(_global_main: &mut Main, id: &mut Id, reports: &mut ReportList) -> bool {
    if !asset_edit_id_is_writable(id) {
        reports.messages.push(format!("Asset is not writable: {}", id.name));
        return false;
    }
    true
}
pub fn asset_edit_id_rename(
    _global_main: &mut Main, id: &mut Id, new_name: &str,
    _user_library: &BUserAssetLibrary, reports: &mut ReportList,
) -> bool {
    if new_name.is_empty() || !asset_edit_id_is_writable(id) {
        reports.messages.push("Cannot rename asset".into());
        return false;
    }
    let prefix = std::str::from_utf8(&id.id_type().0).unwrap_or("ID").to_owned();
    id.name = format!("{prefix}{new_name}");
    true
}
/// Revert local edits: returns the (unchanged, in this reduction) ID.
pub fn asset_edit_id_revert<'a>(_global_main: &mut Main, id: &'a mut Id, _reports: &mut ReportList) -> Option<&'a mut Id> {
    if id.lib_filepath.is_empty() { None } else { Some(id) }
}
pub fn asset_edit_id_delete(global_main: &mut Main, id: &Id, reports: &mut ReportList) -> bool {
    if !asset_edit_id_is_writable(id) {
        reports.messages.push(format!("Asset is not writable: {}", id.name));
        return false;
    }
    let before = global_main.ids.len();
    global_main.ids.retain(|other| other.name != id.name || other.lib_filepath != id.lib_filepath);
    global_main.ids.len() != before
}
pub fn asset_edit_id_find_local<'a>(global_main: &'a Main, id: &Id) -> Option<&'a Id> {
    global_main.ids.iter().find(|other| other.name == id.name && other.lib_filepath.is_empty())
}
/// Ensure a local copy of `id` exists; returns its index.
pub fn asset_edit_id_ensure_local(global_main: &mut Main, id: &Id) -> usize {
    if let Some(i) = global_main.ids.iter().position(|o| o.name == id.name && o.lib_filepath.is_empty()) {
        return i;
    }
    let mut local = id.clone();
    local.lib_filepath.clear();
    global_main.ids.push(local);
    global_main.ids.len() - 1
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn save_as_and_local() {
        let mut main = Main::default();
        let id = Id { name: "OBCube".into(), is_writable: true, ..Default::default() };
        let lib = BUserAssetLibrary { name: "Mine".into(), dirpath: "/assets".into() };
        let mut weak = AssetWeakReference::default();
        let mut reports = ReportList::default();
        let path = asset_edit_id_save_as(&mut main, &id, "Cube", &lib, &mut weak, &mut reports).unwrap();
        assert_eq!(path, "/assets/Cube.blend");
        assert!(asset_edit_id_from_weak_reference(&main, IdType(*b"OB"), &weak).is_some());
        let first = main.ids[0].clone();
        let local = asset_edit_id_ensure_local(&mut main, &first);
        assert!(main.ids[local].lib_filepath.is_empty());
    }
}
