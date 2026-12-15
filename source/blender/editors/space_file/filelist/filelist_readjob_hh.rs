//! Rust equivalent of Blender `filelist_readjob.hh`: shared declarations
//! for the file-list background read jobs.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/space_file/filelist/filelist_readjob.hh";
pub const ORIGINAL_LINES: u32 = 164;
pub const STATUS: &str = "written-partial: declarations only in original; job/thread types are stand-ins";

/// Which flavour of listing a read job produces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadJobKind {
    Directories,
    Library,
    OnDiskAssetLibrary,
    RemoteAssetLibrary,
}

/// Datablock summary read from a blend handle without loading the ID.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BloDataBlockInfo {
    pub name: String,
    pub idcode: i32,
    pub is_asset: bool,
    pub catalog: Option<String>,
}

/// One raw entry produced by a read job before filtering/sorting.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileListInternEntry {
    pub name: String,
    pub relpath: String,
    pub typeflag: u32,
    pub blentype: i32,
    pub size: u64,
    pub mtime: i64,
    pub is_local_id: bool,
    pub catalog: Option<String>,
}

/// State of a remote asset-library download/index request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoteRequestState {
    Idle,
    Requested,
    Downloading,
    IndexReady,
    Failed,
}

#[derive(Clone, Debug)]
pub struct RemoteLibraryRequest {
    pub library_name: String,
    pub state: RemoteRequestState,
    pub progress: f32,
    pub error: Option<String>,
}

impl RemoteLibraryRequest {
    pub fn new(library_name: impl Into<String>) -> Self {
        Self {
            library_name: library_name.into(),
            state: RemoteRequestState::Idle,
            progress: 0.0,
            error: None,
        }
    }
    pub fn is_loading(&self) -> bool {
        matches!(self.state, RemoteRequestState::Requested | RemoteRequestState::Downloading)
    }
}

/// Parameters handed to a read-job worker; results accumulate in `entries`
/// and are merged into the file list on the main thread.
#[derive(Clone, Debug)]
pub struct FileListReadJob {
    pub kind: ReadJobKind,
    pub dir: String,
    pub entries: Vec<FileListInternEntry>,
    pub cancelled: bool,
    pub needs_update: bool,
    pub recursion_level: i32,
    pub remote: Option<RemoteLibraryRequest>,
}

impl FileListReadJob {
    pub fn new(kind: ReadJobKind, dir: impl Into<String>) -> Self {
        Self {
            kind,
            dir: dir.into(),
            entries: Vec::new(),
            cancelled: false,
            needs_update: false,
            recursion_level: 0,
            remote: None,
        }
    }
    /// Append worker results; returns false (appending nothing) when the
    /// job was cancelled, so stale results never reach the list.
    pub fn append_entries(&mut self, new_entries: Vec<FileListInternEntry>) -> bool {
        if self.cancelled {
            return false;
        }
        self.entries.extend(new_entries);
        self.needs_update = true;
        true
    }
    pub fn is_partial_read(&self) -> bool {
        self.cancelled && !self.entries.is_empty()
    }
}

/// Directory validity check result used by the checkdir callbacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckDirResult {
    Valid,
    Invalid,
    /// Directory was rewritten to an existing ancestor.
    Adjusted,
}

pub fn checkdir_return_always_valid(_dir: &str) -> CheckDirResult {
    CheckDirResult::Valid
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn append_and_cancel() {
        let mut job = FileListReadJob::new(ReadJobKind::Directories, "/tmp");
        assert!(job.append_entries(vec![FileListInternEntry::default()]));
        assert!(job.needs_update);
        job.cancelled = true;
        assert!(!job.append_entries(vec![FileListInternEntry::default()]));
        assert_eq!(job.entries.len(), 1);
        assert!(job.is_partial_read());
    }
    #[test]
    fn remote_loading_states() {
        let mut r = RemoteLibraryRequest::new("lib");
        assert!(!r.is_loading());
        r.state = RemoteRequestState::Downloading;
        assert!(r.is_loading());
    }
}
