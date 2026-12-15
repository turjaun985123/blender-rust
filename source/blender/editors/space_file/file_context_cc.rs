//! Context members exposed by the file/asset browser: the active and
//! selected files, assets and IDs, plus the asset library reference.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/file_context.cc";
pub const ORIGINAL_LINES: u32 = 146;
pub const STATUS: &str = "written";

pub const FILE_CONTEXT_DIR: &[&str] = &[
    "active_file", "selected_files", "asset_library_reference",
    "asset", "selected_assets", "id", "selected_ids",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ContextResult { Ok = 0, NoData = 1, MemberNotFound = 2 }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileDirEntry {
    pub name: String,
    pub relpath: String,
    pub asset: Option<String>,
    pub id: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpaceFile {
    pub active_file: i32,
    pub entries: Vec<FileDirEntry>,
    pub selected: Vec<bool>,
    pub asset_library_ref: Option<String>,
    pub needs_refresh_before_draw: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ContextData {
    Dir(&'static [&'static str]),
    Pointer { owner: &'static str, rna_type: &'static str, value: String },
    Collection { owner: &'static str, rna_type: &'static str, values: Vec<String> },
    IdPointer(String),
    IdCollection(Vec<String>),
}

fn active_entry(sfile: &SpaceFile) -> Option<&FileDirEntry> {
    usize::try_from(sfile.active_file).ok().and_then(|i| sfile.entries.get(i))
}
fn selected_entries(sfile: &SpaceFile) -> impl Iterator<Item = &FileDirEntry> {
    sfile.entries.iter().zip(sfile.selected.iter())
        .filter_map(|(e, &sel)| sel.then_some(e))
}

/// Resolve one context member. `member == None` requests the directory
/// listing of member names.
pub fn file_context(
    sfile: &SpaceFile,
    member: Option<&str>,
) -> (ContextResult, Option<ContextData>) {
    if member.is_none() {
        return (ContextResult::Ok, Some(ContextData::Dir(FILE_CONTEXT_DIR)));
    }
    let member = member.unwrap();
    // Members below read the file list; bail out while it is stale.
    if sfile.needs_refresh_before_draw {
        return (ContextResult::NoData, None);
    }
    match member {
        "active_file" => match active_entry(sfile) {
            Some(f) => (ContextResult::Ok, Some(ContextData::Pointer {
                owner: "screen", rna_type: "FileSelectEntry", value: f.relpath.clone() })),
            None => (ContextResult::NoData, None),
        },
        "selected_files" => (ContextResult::Ok, Some(ContextData::Collection {
            owner: "screen", rna_type: "FileSelectEntry",
            values: selected_entries(sfile).map(|f| f.relpath.clone()).collect() })),
        "asset_library_reference" => match &sfile.asset_library_ref {
            Some(r) => (ContextResult::Ok, Some(ContextData::Pointer {
                owner: "screen", rna_type: "AssetLibraryReference", value: r.clone() })),
            None => (ContextResult::NoData, None),
        },
        "asset" => match active_entry(sfile).and_then(|f| f.asset.clone()) {
            Some(a) => (ContextResult::Ok, Some(ContextData::Pointer {
                owner: "", rna_type: "AssetRepresentation", value: a })),
            None => (ContextResult::NoData, None),
        },
        "selected_assets" => (ContextResult::Ok, Some(ContextData::Collection {
            owner: "", rna_type: "AssetRepresentation",
            values: selected_entries(sfile).filter_map(|f| f.asset.clone()).collect() })),
        "id" => match active_entry(sfile).and_then(|f| f.id.clone()) {
            Some(id) => (ContextResult::Ok, Some(ContextData::IdPointer(id))),
            None => (ContextResult::NoData, None),
        },
        "selected_ids" => (ContextResult::Ok, Some(ContextData::IdCollection(
            selected_entries(sfile).filter_map(|f| f.id.clone()).collect()))),
        _ => (ContextResult::MemberNotFound, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sfile() -> SpaceFile {
        SpaceFile {
            active_file: 1,
            entries: vec![
                FileDirEntry { name: "a".into(), relpath: "a".into(), ..Default::default() },
                FileDirEntry { name: "b".into(), relpath: "b".into(),
                    asset: Some("asset-b".into()), id: Some("OBb".into()) },
            ],
            selected: vec![true, true],
            asset_library_ref: Some("LOCAL".into()),
            needs_refresh_before_draw: false,
        }
    }
    #[test]
    fn dir_and_members() {
        let s = sfile();
        assert_eq!(file_context(&s, None).0, ContextResult::Ok);
        assert_eq!(file_context(&s, Some("nope")).0, ContextResult::MemberNotFound);
        match file_context(&s, Some("selected_assets")).1 {
            Some(ContextData::Collection { values, .. }) =>
                assert_eq!(values, vec!["asset-b".to_string()]),
            other => panic!("unexpected {other:?}"),
        }
        match file_context(&s, Some("id")).1 {
            Some(ContextData::IdPointer(id)) => assert_eq!(id, "OBb"),
            other => panic!("unexpected {other:?}"),
        }
    }
    #[test]
    fn stale_list_yields_no_data_but_dir_works() {
        let mut s = sfile(); s.needs_refresh_before_draw = true;
        assert_eq!(file_context(&s, Some("active_file")).0, ContextResult::NoData);
        assert_eq!(file_context(&s, None).0, ContextResult::Ok);
    }
}
