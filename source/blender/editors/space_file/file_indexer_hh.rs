//! Declaration of the default (no-op) file indexer.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/file_indexer.hh";
pub const ORIGINAL_LINES: u32 = 20;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FileIndexerResult {
    EntriesLoaded = 0,
    NeedsUpdate = 1,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataBlockInfo {
    pub name: String,
    pub asset_catalog_id: Option<String>,
    pub free_asset_data: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct FileIndexerEntry {
    pub datablock_info: DataBlockInfo,
    pub idcode: i16,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileIndexerEntries {
    pub entries: Vec<FileIndexerEntry>,
}

/// Callback table for an indexer implementation. Optional hooks are
/// `None`; the no-op indexer only fills read/update.
#[derive(Clone, Copy)]
pub struct FileIndexerType {
    pub name: &'static str,
    pub has_init_user_data: bool,
    pub has_free_user_data: bool,
    pub has_filelist_finished: bool,
    pub read_index: fn(&str, &mut FileIndexerEntries) -> (FileIndexerResult, i32),
    pub update_index: fn(&str, &FileIndexerEntries),
}

/// The default indexer: reading always reports that entries must come
/// from the blend file itself. Defined in the companion `.cc` port.
pub const FILE_INDEXER_NOOP_NAME: &str = "file_indexer_noop";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn result_values() {
        assert_eq!(FileIndexerResult::EntriesLoaded as i32, 0);
        assert_eq!(FileIndexerResult::NeedsUpdate as i32, 1);
    }
}
