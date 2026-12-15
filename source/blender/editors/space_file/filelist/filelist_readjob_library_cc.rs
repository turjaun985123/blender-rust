//! Rust equivalent of Blender `filelist_readjob_library.cc`:
//! .blend-library (datablock browsing) read-job wiring.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/space_file/filelist/filelist_readjob_library.cc";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written-partial: blendfile handle opening and indexer omitted; library-entry logic over stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadJobKind {
    Directories,
    Library,
    OnDiskAssetLibrary,
    RemoteAssetLibrary,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LibEntry {
    pub name: String,
    pub relpath: String,
    pub blentype: i32,
    pub is_dir: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ReadJob {
    pub dir: String,
    pub entries: Vec<LibEntry>,
    pub cancelled: bool,
    pub needs_update: bool,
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

pub fn filelist_set_readjob_library(filelist: &mut FileList) {
    filelist.kind = Some(ReadJobKind::Library);
}

/// Datablock as enumerated from a blend handle: (group, ID name, ID code).
pub type DatablockInfo = (String, String, i32);

/// With no group filter, list one directory-like entry per distinct group
/// (plus `..`); with a group, list that group's datablocks.
pub fn filelist_readjob_lib(job: &mut ReadJob, group: Option<&str>, datablocks: &[DatablockInfo]) {
    job.entries.clear();
    job.entries.push(LibEntry {
        name: "..".into(),
        relpath: "..".into(),
        blentype: 0,
        is_dir: true,
    });
    match group {
        None => {
            let mut seen: Vec<&str> = Vec::new();
            for (g, _, code) in datablocks {
                if job.cancelled {
                    break;
                }
                if !seen.contains(&g.as_str()) {
                    seen.push(g);
                    job.entries.push(LibEntry {
                        name: g.clone(),
                        relpath: g.clone(),
                        blentype: *code,
                        is_dir: true,
                    });
                }
            }
        }
        Some(want) => {
            for (g, name, code) in datablocks {
                if job.cancelled {
                    break;
                }
                if g == want {
                    job.entries.push(LibEntry {
                        name: name.clone(),
                        relpath: format!("{g}/{name}"),
                        blentype: *code,
                        is_dir: false,
                    });
                }
            }
        }
    }
    job.needs_update = true;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn data() -> Vec<DatablockInfo> {
        vec![
            ("Object".into(), "Cube".into(), 0x4f42),
            ("Object".into(), "Lamp".into(), 0x4f42),
            ("Material".into(), "Steel".into(), 0x4d41),
        ]
    }
    #[test]
    fn groups_and_members() {
        let mut job = ReadJob::default();
        filelist_readjob_lib(&mut job, None, &data());
        let names: Vec<_> = job.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["..", "Object", "Material"]);
        filelist_readjob_lib(&mut job, Some("Object"), &data());
        assert_eq!(job.entries.len(), 3);
        assert_eq!(job.entries[1].relpath, "Object/Cube");
    }
    #[test]
    fn set_kind() {
        let mut fl = FileList::new("x.blend");
        filelist_set_readjob_library(&mut fl);
        assert_eq!(fl.kind, Some(ReadJobKind::Library));
    }
}
