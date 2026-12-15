//! Read job for the "Current File" asset library: every local,
 //! non-linked datablock carrying asset metadata becomes an entry.


pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/filelist/filelist_readjob_asset_library_current_file.cc";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str = "written";

pub const FILE_TYPE_BLENDERLIB: u32 = 1 << 31;
pub const FILE_TYPE_ASSET: u32 = 1 << 28;
pub const FILEDIR_NBR_ENTRIES_UNSET: i32 = -1;
pub const FILELIST_TAGS_USES_MAIN_DATA: i16 = 1 << 0;
pub const FILELIST_TAGS_APPLY_FUZZY_SEARCH: i16 = 1 << 1;
pub const FILELIST_TAGS_NO_THREADS: i16 = 1 << 2;
pub const ASSET_LIBRARY_LOCAL: i32 = 1;
pub const ASSET_LIBRARY_ALL: i32 = 2;
pub const ASSET_LIBRARY_ESSENTIALS: i32 = 3;
pub const ASSET_LIBRARY_ONLINE_ESSENTIALS: i32 = 4;
pub const ASSET_LIBRARY_CUSTOM: i32 = 100;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub relpath: String,
    pub name: String,
    pub typeflag: u32,
    pub blentype: i32,
    pub uid: u32,
    pub local_id: Option<String>,
    pub has_preview: bool,
    pub asset_registered: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileList {
    pub entries: Vec<Entry>,
    pub entries_num: i32,
    pub entries_filtered_num: i32,
    pub root: String,
    pub check_dir_fn: Option<&'static str>,
    pub start_job_fn: Option<&'static str>,
    pub timer_step_fn: Option<&'static str>,
    pub read_job_fn: Option<&'static str>,
    pub prepare_filter_fn: Option<&'static str>,
    pub filter_fn: Option<&'static str>,
    pub tags: i16,
    pub curr_uid: u32,
}
impl FileList {
    pub fn new_unread() -> Self {
        Self { entries_num: FILEDIR_NBR_ENTRIES_UNSET,
               entries_filtered_num: FILEDIR_NBR_ENTRIES_UNSET, ..Default::default() }
    }
    pub fn uid_generate(&mut self) -> u32 { self.curr_uid += 1; self.curr_uid }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Id {
    /// Two-letter ID code prefix followed by the name, as stored.
    pub name: String,
    pub id_code_name: String,
    pub idcode: i32,
    pub has_asset_data: bool,
    pub is_linked: bool,
    pub has_preview: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct JobParams {
    pub filelist: FileList,
    pub main_ids: Vec<Id>,
    pub has_load_asset_library: bool,
    pub current_relpath_prefix: String,
    pub do_update: bool,
    pub stop: bool,
    pub progress: f32,
}

fn current_relpath_append(job: &JobParams, path: &str) -> String {
    if job.current_relpath_prefix.is_empty() {
        path.to_string()
    } else {
        format!("{}/{}", job.current_relpath_prefix.trim_end_matches('/'), path)
    }
}

/// Append entries for main-data assets. The caller holds the main lock
/// upstream; here the ID snapshot is already taken.
pub fn filelist_readjob_main_assets_add_items(job: &mut JobParams) {
    let mut tmp: Vec<Entry> = Vec::new();
    let ids = job.main_ids.clone();
    for id in &ids {
        if !id.has_asset_data || id.is_linked {
            continue;
        }
        let datablock_path = format!("{}/{}", id.id_code_name, &id.name[2.min(id.name.len())..]);
        let uid = job.filelist.uid_generate();
        tmp.push(Entry {
            relpath: current_relpath_append(job, &datablock_path),
            name: id.name[2.min(id.name.len())..].to_string(),
            typeflag: FILE_TYPE_BLENDERLIB | FILE_TYPE_ASSET,
            blentype: id.idcode,
            uid,
            local_id: Some(id.name.clone()),
            has_preview: id.has_preview,
            asset_registered: job.has_load_asset_library,
        });
    }
    if !tmp.is_empty() {
        job.do_update = true;
        job.filelist.entries_num += tmp.len() as i32;
        job.filelist.entries.extend(tmp);
        job.filelist.entries_filtered_num = -1;
    }
}

pub fn filelist_readjob_main_assets(job: &mut JobParams) {
    debug_assert!(job.filelist.entries.is_empty()
        && job.filelist.entries_num == FILEDIR_NBR_ENTRIES_UNSET);
    // Asset-library data (catalogs) is loaded by the common helper.
    job.filelist.entries_num = 0;
    filelist_readjob_main_assets_add_items(job);
}

pub fn filelist_set_readjob_current_file_asset_library(filelist: &mut FileList) {
    filelist.check_dir_fn = Some("filelist_checkdir_return_always_valid");
    filelist.read_job_fn = Some("filelist_readjob_main_assets");
    filelist.prepare_filter_fn = Some("prepare_filter_asset_library");
    filelist.filter_fn = Some("is_filtered_main_assets");
    filelist.tags |= FILELIST_TAGS_USES_MAIN_DATA
        | FILELIST_TAGS_NO_THREADS
        | FILELIST_TAGS_APPLY_FUZZY_SEARCH;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_local_assets_become_entries() {
        let mut job = JobParams {
            filelist: FileList::new_unread(),
            has_load_asset_library: true,
            main_ids: vec![
                Id { name: "OBCube".into(), id_code_name: "Object".into(),
                     idcode: 0x4f42, has_asset_data: true, has_preview: true,
                     ..Default::default() },
                Id { name: "OBLinked".into(), id_code_name: "Object".into(),
                     has_asset_data: true, is_linked: true, ..Default::default() },
                Id { name: "OBPlain".into(), id_code_name: "Object".into(),
                     ..Default::default() },
            ],
            ..Default::default()
        };
        filelist_readjob_main_assets(&mut job);
        assert_eq!(job.filelist.entries_num, 1);
        let e = &job.filelist.entries[0];
        assert_eq!(e.relpath, "Object/Cube");
        assert_eq!(e.name, "Cube");
        assert_eq!(e.typeflag, FILE_TYPE_BLENDERLIB | FILE_TYPE_ASSET);
        assert!(job.do_update);
        assert_eq!(job.filelist.entries_filtered_num, -1);
    }
    #[test]
    fn installer_tags() {
        let mut fl = FileList::default();
        filelist_set_readjob_current_file_asset_library(&mut fl);
        assert_eq!(fl.tags, 1 | 4 | 2);
        assert_eq!(fl.filter_fn, Some("is_filtered_main_assets"));
    }
}
