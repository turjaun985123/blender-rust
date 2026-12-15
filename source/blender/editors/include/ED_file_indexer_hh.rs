//! File indexer entries used to build searchable datablock indexes for the file browser.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_file_indexer.hh";
pub const ORIGINAL_LINES: u32 = 140;
pub const STATUS: &str = "written-partial: index entry logic over stand-ins; datablock info gathering recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eFileIndexerResult {
    FILE_INDEXER_ENTRIES_LOADED,
    FILE_INDEXER_NEEDS_UPDATE,
}
impl eFileIndexerResult {
    pub const ALL: &[eFileIndexerResult] = &[
        eFileIndexerResult::FILE_INDEXER_ENTRIES_LOADED,
        eFileIndexerResult::FILE_INDEXER_NEEDS_UPDATE,
    ];
    pub fn name(self) -> &'static str { match self {
        eFileIndexerResult::FILE_INDEXER_ENTRIES_LOADED => "FILE_INDEXER_ENTRIES_LOADED",
        eFileIndexerResult::FILE_INDEXER_NEEDS_UPDATE => "FILE_INDEXER_NEEDS_UPDATE",
    } }
    pub fn from_name(name: &str) -> Option<eFileIndexerResult> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "LinkNode"),
    ("struct", "FileIndexerEntry"),
    ("struct", "FileIndexerEntries"),
    ("struct", "FileIndexerType"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_file_indexer_entries_clear", signature: "void ED_file_indexer_entries_clear(FileIndexerEntries *indexer_entries)", category: "editor" },
    FunctionSpec { name: "ED_file_indexer_entries_extend_from_datablock_infos", signature: "void ED_file_indexer_entries_extend_from_datablock_infos(FileIndexerEntries *indexer_entries, LinkNode * datablock_infos, int idcode)", category: "editor" },
];

pub fn find_function(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
pub fn functions_in_category(category: &str) -> Vec<&'static FunctionSpec> {
    FUNCTIONS.iter().filter(|f| f.category == category).collect()
}

/// Host-side effect recorded instead of performed (UI/RNA/depsgraph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostAction {
    Register(&'static str),
    Notify(&'static str),
    TagUpdate(&'static str),
}
/// Registration entry points declared by this header, as actions.
pub fn registration_actions() -> Vec<HostAction> {
    FUNCTIONS.iter()
        .filter(|f| f.category.ends_with("registration") || f.category == "menu")
        .map(|f| HostAction::Register(f.name))
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileIndexerEntry { pub name: String, pub id_type: String, pub catalog: String,
    pub tags: Vec<String> }
#[derive(Clone, Debug, Default)]
pub struct FileIndexerEntries { pub entries: Vec<FileIndexerEntry> }
impl FileIndexerEntries {
    pub fn clear(&mut self) { self.entries.clear(); }
    /// Extend from datablock infos, skipping duplicate (name, type) pairs.
    pub fn extend_from_datablock_infos(&mut self, infos: Vec<FileIndexerEntry>) -> usize {
        let mut added = 0;
        for info in infos {
            if !self.entries.iter().any(|e| e.name == info.name && e.id_type == info.id_type) {
                self.entries.push(info); added += 1;
            }
        }
        added
    }
    pub fn search(&self, query: &str) -> Vec<&FileIndexerEntry> {
        let q = query.to_lowercase();
        self.entries.iter().filter(|e| q.is_empty()
            || e.name.to_lowercase().contains(&q)
            || e.tags.iter().any(|t| t.to_lowercase().contains(&q))).collect()
    }
    pub fn result_for(&self, expected_count: usize) -> eFileIndexerResult {
        if self.entries.len() >= expected_count {
            eFileIndexerResult::FILE_INDEXER_ENTRIES_LOADED
        } else { eFileIndexerResult::FILE_INDEXER_NEEDS_UPDATE }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_file_indexer_entries_clear").is_some());
        assert!(find_function("__missing__").is_none());
        assert_eq!(eFileIndexerResult::ALL.len(), 2);
        for v in eFileIndexerResult::ALL { assert_eq!(eFileIndexerResult::from_name(v.name()), Some(*v)); }
        let _ = registration_actions();
    }
}
