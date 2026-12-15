//! Default no-op indexer plus helpers moving datablock infos into
//! indexer entries (ownership of asset data transfers to the entry).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/file_indexer.cc";
pub const ORIGINAL_LINES: u32 = 82;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FileIndexerResult { EntriesLoaded = 0, NeedsUpdate = 1 }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataBlockInfo {
    pub name: String,
    pub asset_catalog_id: Option<String>,
    /// Set false on the source once an entry has stolen the asset data.
    pub free_asset_data: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct FileIndexerEntry {
    pub datablock_info: DataBlockInfo,
    pub idcode: i16,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileIndexerEntries { pub entries: Vec<FileIndexerEntry> }

fn read_index(
    _file_name: &str,
    _entries: &mut FileIndexerEntries,
) -> (FileIndexerResult, i32) {
    (FileIndexerResult::NeedsUpdate, 0)
}
fn update_index(_file_name: &str, _entries: &FileIndexerEntries) {}

#[derive(Clone, Copy)]
pub struct FileIndexerType {
    pub name: &'static str,
    pub read_index: fn(&str, &mut FileIndexerEntries) -> (FileIndexerResult, i32),
    pub update_index: fn(&str, &FileIndexerEntries),
}
pub const fn default_indexer() -> FileIndexerType {
    FileIndexerType { name: "file_indexer_noop", read_index, update_index }
}
pub const FILE_INDEXER_NOOP: FileIndexerType = default_indexer();

fn entry_create_from_datablock_info(
    info: &mut DataBlockInfo,
    idcode: i32,
) -> FileIndexerEntry {
    let stolen = info.clone();
    info.free_asset_data = false;
    FileIndexerEntry { datablock_info: stolen, idcode: idcode as i16 }
}

/// Prepend one entry per datablock info (so the resulting order is the
/// reverse of the input list, matching the linked-list prepend).
pub fn ed_file_indexer_entries_extend_from_datablock_infos(
    indexer_entries: &mut FileIndexerEntries,
    datablock_infos: &mut [DataBlockInfo],
    idcode: i32,
) {
    for info in datablock_infos.iter_mut() {
        let entry = entry_create_from_datablock_info(info, idcode);
        indexer_entries.entries.insert(0, entry);
    }
}

pub fn ed_file_indexer_entries_clear(indexer_entries: &mut FileIndexerEntries) {
    // Dropping frees each entry's datablock info, as the original does.
    indexer_entries.entries.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn noop_needs_update() {
        let mut e = FileIndexerEntries::default();
        assert_eq!((FILE_INDEXER_NOOP.read_index)("x.blend", &mut e),
                   (FileIndexerResult::NeedsUpdate, 0));
        (FILE_INDEXER_NOOP.update_index)("x.blend", &e);
    }
    #[test]
    fn extend_prepends_and_steals() {
        let mut infos = vec![
            DataBlockInfo { name: "A".into(), free_asset_data: true, ..Default::default() },
            DataBlockInfo { name: "B".into(), free_asset_data: true, ..Default::default() },
        ];
        let mut entries = FileIndexerEntries::default();
        ed_file_indexer_entries_extend_from_datablock_infos(&mut entries, &mut infos, 0x4f42);
        assert_eq!(entries.entries.len(), 2);
        assert_eq!(entries.entries[0].datablock_info.name, "B");
        assert!(infos.iter().all(|i| !i.free_asset_data));
        ed_file_indexer_entries_clear(&mut entries);
        assert!(entries.entries.is_empty());
    }
}
