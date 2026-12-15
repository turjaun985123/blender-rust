//! Read job for the Essentials library: bundled on-disk assets plus,
 //! when enabled, the online essentials cache (downloaded via a remote
 //! library request started on the main thread).


pub const ORIGINAL_PATH: &str = "source/blender/editors/space_file/filelist/filelist_readjob_asset_library_essentials.cc";
pub const ORIGINAL_LINES: u32 = 96;
pub const STATUS: &str = "written-partial: recursive directory walk and remote download are caller-provided entry sources";
pub const USER_ASSETS_USE_ONLINE_ESSENTIALS: u32 = 1 << 0;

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
pub struct JobParams {
    pub filelist: FileList,
    pub library_type: i32,
    pub essentials_dir: String,
    pub online_cache_dir: String,
    pub user_asset_flags: u32,
    /// Number of registered remote-library requests (0 or 1 here).
    pub remote_requests: usize,
    pub bundled_entries: Vec<Entry>,
    pub online_entries: Vec<Entry>,
    pub do_update: bool,
    pub stop: bool,
    pub progress: f32,
    pub remote_load_used: bool,
    pub recursive_read_used: bool,
}

fn ensure_slash(path: &str) -> String {
    if path.ends_with('/') || path.is_empty() {
        path.to_string()
    } else {
        format!("{path}/")
    }
}
fn add_entries(job: &mut JobParams, entries: Vec<Entry>) {
    job.filelist.entries_num += entries.len() as i32;
    job.filelist.entries.extend(entries);
    job.do_update = true;
}

pub fn filelist_readjob_essentials_asset_library(job: &mut JobParams) {
    debug_assert!(job.filelist.entries.is_empty()
        && job.filelist.entries_num == FILEDIR_NBR_ENTRIES_UNSET);
    job.filelist.entries_num = 0;

    if job.library_type == ASSET_LIBRARY_ESSENTIALS {
        debug_assert_eq!(job.filelist.root.trim_end_matches('/'),
                         job.essentials_dir.trim_end_matches('/'));
        let entries = std::mem::take(&mut job.bundled_entries);
        job.recursive_read_used = true;
        add_entries(job, entries);
    } else {
        // Only online essentials, reachable via scripts.
        debug_assert_eq!(job.library_type, ASSET_LIBRARY_ONLINE_ESSENTIALS);
    }

    if job.user_asset_flags & USER_ASSETS_USE_ONLINE_ESSENTIALS == 0 {
        return;
    }

    job.filelist.root = ensure_slash(&job.online_cache_dir.clone());
    let entries = std::mem::take(&mut job.online_entries);
    if job.remote_requests == 0 {
        // No download in flight: list what is already cached.
        job.recursive_read_used = true;
        add_entries(job, entries);
        return;
    }
    debug_assert!(job.remote_requests <= 1);
    job.remote_load_used = true;
    add_entries(job, entries);
}

#[derive(Clone, Debug, PartialEq)]
pub struct RemoteLibraryRequest {
    pub url: &'static str,
    pub cache_dir: String,
}
pub fn filelist_start_job_essentials_asset_library(
    online_url: &'static str,
    cache_dir: &str,
) -> Vec<RemoteLibraryRequest> {
    // The request helper itself checks whether online access is on.
    vec![RemoteLibraryRequest { url: online_url, cache_dir: cache_dir.to_string() }]
}

pub fn filelist_set_readjob_essentials_asset_library(filelist: &mut FileList) {
    filelist.check_dir_fn = Some("filelist_checkdir_return_always_valid");
    filelist.start_job_fn = Some("filelist_start_job_essentials_asset_library");
    filelist.timer_step_fn = Some("filelist_timer_step_remote_asset_library");
    filelist.read_job_fn = Some("filelist_readjob_essentials_asset_library");
    filelist.prepare_filter_fn = Some("prepare_filter_asset_library");
    filelist.filter_fn = Some("is_filtered_asset_library");
    filelist.tags |= FILELIST_TAGS_APPLY_FUZZY_SEARCH;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn entry(name: &str) -> Entry {
        Entry { name: name.into(), relpath: name.into(), ..Default::default() }
    }
    #[test]
    fn bundled_only_when_online_disabled() {
        let mut job = JobParams {
            filelist: FileList { root: "/ess".into(), ..FileList::new_unread() },
            library_type: ASSET_LIBRARY_ESSENTIALS,
            essentials_dir: "/ess".into(),
            bundled_entries: vec![entry("a")],
            online_entries: vec![entry("b")],
            ..Default::default()
        };
        filelist_readjob_essentials_asset_library(&mut job);
        assert_eq!(job.filelist.entries.len(), 1);
        assert_eq!(job.filelist.root, "/ess");
    }
    #[test]
    fn online_cache_read_without_request() {
        let mut job = JobParams {
            filelist: FileList { root: "/ess".into(), ..FileList::new_unread() },
            library_type: ASSET_LIBRARY_ESSENTIALS,
            essentials_dir: "/ess".into(),
            online_cache_dir: "/cache".into(),
            user_asset_flags: USER_ASSETS_USE_ONLINE_ESSENTIALS,
            bundled_entries: vec![entry("a")],
            online_entries: vec![entry("b")],
            ..Default::default()
        };
        filelist_readjob_essentials_asset_library(&mut job);
        assert_eq!(job.filelist.entries.len(), 2);
        assert_eq!(job.filelist.root, "/cache/");
        assert!(!job.remote_load_used);
    }
    #[test]
    fn installer() {
        let mut fl = FileList::default();
        filelist_set_readjob_essentials_asset_library(&mut fl);
        assert_eq!(fl.tags, FILELIST_TAGS_APPLY_FUZZY_SEARCH);
        assert!(fl.start_job_fn.is_some());
    }
}
