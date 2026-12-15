//! Rust equivalent of Blender `filelist_readjob_directories.cc`:
//! plain-directory read-job wiring for the file browser.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/space_file/filelist/filelist_readjob_directories.cc";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written-partial: real filesystem scan and job-thread dispatch omitted; directory-entry logic over stand-ins";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DirEntry {
    pub name: String,
    pub relpath: String,
    pub is_dir: bool,
    pub is_parent: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ReadJob {
    pub dir: String,
    pub entries: Vec<DirEntry>,
    pub cancelled: bool,
    pub needs_update: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadJobKind {
    Directories,
    Library,
    OnDiskAssetLibrary,
    RemoteAssetLibrary,
}

#[derive(Clone, Debug)]
pub struct FileList {
    pub kind: Option<ReadJobKind>,
    pub dir: String,
}

impl FileList {
    pub fn new(dir: impl Into<String>) -> Self {
        Self { kind: None, dir: dir.into() }
    }
}

pub fn filelist_set_readjob_directories(filelist: &mut FileList) {
    filelist.kind = Some(ReadJobKind::Directories);
}

/// Fill a job from a directory listing (name, is_dir). `.` is dropped,
/// `..` kept first and flagged; cancellation stops ingestion part-way.
pub fn filelist_readjob_dir(job: &mut ReadJob, listing: &[(String, bool)]) {
    job.entries.clear();
    let mut rest = Vec::new();
    for (name, is_dir) in listing {
        if job.cancelled {
            break;
        }
        if name == "." {
            continue;
        }
        let entry = DirEntry {
            relpath: name.clone(),
            is_parent: name == "..",
            is_dir: *is_dir || name == "..",
            name: name.clone(),
        };
        if entry.is_parent {
            job.entries.insert(0, entry);
        } else {
            rest.push(entry);
        }
    }
    job.entries.extend(rest);
    job.needs_update = true;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parent_first_dot_dropped() {
        let mut job = ReadJob::default();
        filelist_readjob_dir(
            &mut job,
            &[("b.txt".into(), false), (".".into(), true), ("..".into(), true)],
        );
        assert_eq!(job.entries.len(), 2);
        assert!(job.entries[0].is_parent);
        assert!(job.needs_update);
    }
    #[test]
    fn set_kind_and_cancel() {
        let mut fl = FileList::new("/tmp");
        filelist_set_readjob_directories(&mut fl);
        assert_eq!(fl.kind, Some(ReadJobKind::Directories));
        let mut job = ReadJob { cancelled: true, ..Default::default() };
        filelist_readjob_dir(&mut job, &[("a".into(), false)]);
        assert!(job.entries.is_empty());
    }
}
