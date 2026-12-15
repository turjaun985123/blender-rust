//! Rust equivalent of Blender `filelist_readjob_asset_library_on_disk.cc`:
//! on-disk asset-library read job, including the current-file library.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/space_file/filelist/filelist_readjob_asset_library_on_disk.cc";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written-partial: asset-system library loading and Main traversal omitted; job logic over stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadJobKind {
    Directories,
    Library,
    OnDiskAssetLibrary,
    RemoteAssetLibrary,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LibraryRef {
    CurrentFile,
    User { name: String, root: String },
    Essentials,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssetEntry {
    pub name: String,
    pub relpath: String,
    pub catalog: Option<String>,
    pub is_local_id: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ReadJob {
    pub library: Option<LibraryRef>,
    pub entries: Vec<AssetEntry>,
    pub cancelled: bool,
    pub needs_update: bool,
    pub loaded_library: bool,
}

#[derive(Clone, Debug)]
pub struct FileList {
    pub kind: Option<ReadJobKind>,
    pub library: Option<LibraryRef>,
    pub main_filepath: String,
}

impl FileList {
    pub fn new(main_filepath: impl Into<String>) -> Self {
        Self { kind: None, library: None, main_filepath: main_filepath.into() }
    }
}

pub fn filelist_set_readjob_on_disk_asset_library(filelist: &mut FileList) {
    filelist.kind = Some(ReadJobKind::OnDiskAssetLibrary);
}

/// True when the library is the current file itself: assets then come from
/// live datablocks rather than from disk.
pub fn filelist_contains_main(filelist: &FileList) -> bool {
    matches!(filelist.library, Some(LibraryRef::CurrentFile))
}

pub fn filelist_readjob_asset_library(
    job: &mut ReadJob,
    assets: &[AssetEntry],
    library_was_loaded: bool,
) {
    job.loaded_library = !library_was_loaded;
    job.entries.clear();
    for asset in assets {
        if job.cancelled {
            break;
        }
        job.entries.push(asset.clone());
    }
    job.needs_update = true;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contains_main_only_for_current_file() {
        let mut fl = FileList::new("/x/scene.blend");
        assert!(!filelist_contains_main(&fl));
        fl.library = Some(LibraryRef::CurrentFile);
        assert!(filelist_contains_main(&fl));
        fl.library = Some(LibraryRef::Essentials);
        assert!(!filelist_contains_main(&fl));
    }
    #[test]
    fn job_copies_and_marks_load() {
        let assets = vec![AssetEntry { name: "Chair".into(), ..Default::default() }];
        let mut job = ReadJob::default();
        filelist_readjob_asset_library(&mut job, &assets, false);
        assert_eq!(job.entries.len(), 1);
        assert!(job.loaded_library && job.needs_update);
        let mut fl = FileList::new("");
        filelist_set_readjob_on_disk_asset_library(&mut fl);
        assert_eq!(fl.kind, Some(ReadJobKind::OnDiskAssetLibrary));
    }
}
