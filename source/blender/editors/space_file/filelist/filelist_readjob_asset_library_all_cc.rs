//! Read job for the "All" asset library: current-file assets first,
 //! then every other loaded library (remote ones via their download
 //! request when present, otherwise from their on-disk cache).


pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/filelist/filelist_readjob_asset_library_all.cc";
pub const ORIGINAL_LINES: u32 = 144;
pub const STATUS: &str = "written-partial: recursive directory walk and remote download are caller-provided entry sources";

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
pub struct NestedLibrary {
    pub root_path: String,
    pub is_current_file: bool,
    pub remote_url: Option<String>,
    pub has_remote_request: bool,
    pub entries: Vec<Entry>,
    pub remote_entries: Vec<Entry>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct JobParams {
    pub filelist: FileList,
    pub main_entries: Vec<Entry>,
    pub libraries: Vec<NestedLibrary>,
    pub only_main_data: bool,
    pub do_update: bool,
    pub stop: bool,
    pub progress: f32,
    pub catalogs_reloaded: bool,
    pub libraries_read: Vec<String>,
}

pub fn filelist_readjob_all_asset_library(job: &mut JobParams) {
    debug_assert!(job.filelist.entries.is_empty()
        && job.filelist.entries_num == FILEDIR_NBR_ENTRIES_UNSET);
    job.filelist.entries_num = 0;

    // Current-file library first.
    let main = std::mem::take(&mut job.main_entries);
    if !main.is_empty() {
        job.do_update = true;
    }
    job.filelist.entries_num += main.len() as i32;
    job.filelist.entries.extend(main);

    if job.only_main_data {
        return;
    }

    let library_count = job.libraries.len();
    let libraries = std::mem::take(&mut job.libraries);
    let mut done = 0usize;
    for lib in libraries {
        if lib.root_path.is_empty() || lib.is_current_file {
            continue;
        }
        job.filelist.root = lib.root_path.clone();
        job.libraries_read.push(lib.root_path.clone());
        let entries = if lib.remote_url.is_some() && lib.has_remote_request {
            // A download may have replaced the catalog file; propagate
            // it into the combined library.
            job.catalogs_reloaded = true;
            lib.remote_entries
        } else {
            lib.entries
        };
        job.filelist.entries_num += entries.len() as i32;
        job.filelist.entries.extend(entries);
        done += 1;
        if library_count > 0 {
            job.progress = done as f32 / library_count as f32;
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UserRemoteLibrary {
    pub remote_url: String,
    pub available: bool,
}
/// URLs to request downloads for: online essentials always, then each
/// available user remote library once.
pub fn filelist_start_job_all_asset_library(
    online_essentials_url: &str,
    user_libraries: &[UserRemoteLibrary],
) -> Vec<String> {
    let mut requested = vec![online_essentials_url.to_string()];
    for lib in user_libraries {
        if lib.available && !requested.contains(&lib.remote_url) {
            requested.push(lib.remote_url.clone());
        }
    }
    requested
}

pub fn filelist_set_readjob_all_asset_library(filelist: &mut FileList) {
    filelist.check_dir_fn = Some("filelist_checkdir_return_always_valid");
    filelist.start_job_fn = Some("filelist_start_job_all_asset_library");
    filelist.timer_step_fn = Some("filelist_timer_step_remote_asset_library");
    filelist.read_job_fn = Some("filelist_readjob_all_asset_library");
    filelist.prepare_filter_fn = Some("prepare_filter_asset_library");
    filelist.filter_fn = Some("is_filtered_asset_library");
    filelist.tags |= FILELIST_TAGS_USES_MAIN_DATA | FILELIST_TAGS_APPLY_FUZZY_SEARCH;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn entry(name: &str) -> Entry {
        Entry { name: name.into(), relpath: name.into(), ..Default::default() }
    }
    #[test]
    fn reads_main_then_libraries() {
        let mut job = JobParams {
            filelist: FileList::new_unread(),
            main_entries: vec![entry("main")],
            libraries: vec![
                NestedLibrary { root_path: "/local".into(), is_current_file: true,
                    entries: vec![entry("skip")], ..Default::default() },
                NestedLibrary { root_path: String::new(),
                    entries: vec![entry("skip2")], ..Default::default() },
                NestedLibrary { root_path: "/lib".into(),
                    entries: vec![entry("a"), entry("b")], ..Default::default() },
                NestedLibrary { root_path: "/remote".into(),
                    remote_url: Some("https://x".into()), has_remote_request: true,
                    remote_entries: vec![entry("r")], ..Default::default() },
            ],
            ..Default::default()
        };
        filelist_readjob_all_asset_library(&mut job);
        assert_eq!(job.filelist.entries_num, 4);
        assert!(job.catalogs_reloaded);
        assert_eq!(job.libraries_read, vec!["/lib".to_string(), "/remote".into()]);
    }
    #[test]
    fn only_main_data_stops_early() {
        let mut job = JobParams {
            filelist: FileList::new_unread(),
            main_entries: vec![entry("main")],
            only_main_data: true,
            libraries: vec![NestedLibrary { root_path: "/lib".into(),
                entries: vec![entry("a")], ..Default::default() }],
            ..Default::default()
        };
        filelist_readjob_all_asset_library(&mut job);
        assert_eq!(job.filelist.entries.len(), 1);
    }
    #[test]
    fn start_job_dedupes_urls() {
        let libs = vec![
            UserRemoteLibrary { remote_url: "https://a".into(), available: true },
            UserRemoteLibrary { remote_url: "https://a".into(), available: true },
            UserRemoteLibrary { remote_url: "https://b".into(), available: false },
        ];
        assert_eq!(filelist_start_job_all_asset_library("https://ess", &libs),
                   vec!["https://ess".to_string(), "https://a".into()]);
    }
}
