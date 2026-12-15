//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Logic is modelled over plain Rust data; bpy registration, context
//! access and datablock mutation are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/pose_library/functions.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 57;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy registration/context/datablock mutation omitted (descriptors, poll and logic modelled over plain data)";

/// One datablock collection in a blend file: attribute name (as from
/// `dir(data_from)`), datablock names, and which of them carry asset
/// data.
#[derive(Debug, Clone, PartialEq)]
pub struct DatablockCollection {
    pub attribute: String,
    pub names: Vec<String>,
    pub asset_names: Vec<String>,
}

/// `has_assets`: with `assets_only=True`, any non-empty collection in
/// the file means assets exist.
pub fn has_assets(collections: &[DatablockCollection]) -> bool {
    collections.iter().any(|c| !c.names.is_empty())
}

/// A loaded asset: name plus the fake-user flag upstream sets because
/// appending loses it.
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedAsset {
    pub name: String,
    pub use_fake_user: bool,
}

/// `load_assets_from`: nothing is appended when the file has no
/// assets; otherwise everything is appended and only datablocks with
/// asset data are returned, with fake user enabled.
pub fn load_assets_from(collections: &[DatablockCollection]) -> Vec<LoadedAsset> {
    if !has_assets(collections) { return Vec::new(); }
    collections.iter().flat_map(|c| c.asset_names.iter())
        .map(|name| LoadedAsset { name: name.clone(), use_fake_user: true })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_assets_returned_with_fake_user() {
        let collections = vec![
            DatablockCollection { attribute: "actions".into(),
                names: vec!["Pose".into(), "Walk".into()],
                asset_names: vec!["Pose".into()] },
            DatablockCollection { attribute: "objects".into(),
                names: vec![], asset_names: vec![] },
        ];
        assert!(has_assets(&collections));
        assert_eq!(load_assets_from(&collections),
            vec![LoadedAsset { name: "Pose".into(), use_fake_user: true }]);
        assert!(load_assets_from(&[]).is_empty());
    }
}
