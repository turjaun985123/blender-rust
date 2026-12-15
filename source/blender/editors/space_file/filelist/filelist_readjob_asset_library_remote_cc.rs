//! Rust equivalent of Blender `filelist_readjob_asset_library_remote.cc`:
//! remote (online) asset-library read job: request, index download state,
//! loading flags and timer-driven completion.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/space_file/filelist/filelist_readjob_asset_library_remote.cc";
pub const ORIGINAL_LINES: u32 = 359;
pub const STATUS: &str = "written-partial: network download, asset-system index parsing and online-asset previews omitted; request/state logic over stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadJobKind {
    Directories,
    Library,
    OnDiskAssetLibrary,
    RemoteAssetLibrary,
}

/// User-preference remote library definition (stand-in).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserAssetLibrary {
    pub name: String,
    pub url: String,
    pub enabled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoteState {
    Idle,
    Requested,
    DownloadingIndex,
    IndexReady,
    Failed,
}

#[derive(Clone, Debug)]
pub struct RemoteLibraryRequest {
    pub library_name: String,
    pub state: RemoteState,
    pub progress: f32,
    pub error: Option<String>,
    /// Entries known from the downloaded index.
    pub indexed_assets: Vec<String>,
}

impl RemoteLibraryRequest {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            library_name: name.into(),
            state: RemoteState::Idle,
            progress: 0.0,
            error: None,
            indexed_assets: Vec::new(),
        }
    }
    pub fn is_loading(&self) -> bool {
        matches!(self.state, RemoteState::Requested | RemoteState::DownloadingIndex)
    }
}

#[derive(Clone, Debug, Default)]
pub struct ReadJob {
    pub entries: Vec<String>,
    pub cancelled: bool,
    pub needs_update: bool,
    pub request: Option<RemoteLibraryRequest>,
    /// Mirrors the file-list "loading" flag shown in the UI.
    pub loading_flag: bool,
}

#[derive(Clone, Debug)]
pub struct FileList {
    pub kind: Option<ReadJobKind>,
    pub library_name: String,
}

impl FileList {
    pub fn new(library_name: impl Into<String>) -> Self {
        Self { kind: None, library_name: library_name.into() }
    }
}

pub fn filelist_set_readjob_remote_asset_library(filelist: &mut FileList) {
    filelist.kind = Some(ReadJobKind::RemoteAssetLibrary);
}

/// Find the enabled user library a job refers to, by name.
pub fn lookup_remote_library<'a>(
    job_library_name: &str,
    libraries: &'a [UserAssetLibrary],
) -> Option<&'a UserAssetLibrary> {
    libraries.iter().find(|l| l.enabled && l.name == job_library_name)
}

fn update_loading_flags(job: &mut ReadJob) {
    job.loading_flag = job.request.as_ref().is_some_and(|r| r.is_loading());
}

/// Begin (or restart) the remote request for the job's library.
pub fn remote_asset_library_request(job: &mut ReadJob, library_name: &str) {
    job.request = Some(RemoteLibraryRequest {
        state: RemoteState::Requested,
        ..RemoteLibraryRequest::new(library_name)
    });
    update_loading_flags(job);
}

/// Index download finished: store asset names, or record the failure.
pub fn remote_asset_library_index_read(
    job: &mut ReadJob,
    result: Result<Vec<String>, String>,
) {
    if let Some(req) = &mut job.request {
        match result {
            Ok(names) => {
                req.indexed_assets = names;
                req.state = RemoteState::IndexReady;
                req.progress = 1.0;
                req.error = None;
            }
            Err(e) => {
                req.state = RemoteState::Failed;
                req.error = Some(e);
            }
        }
    }
    update_loading_flags(job);
}

/// Load indexed assets into the job entries once the index is ready.
pub fn remote_asset_library_load(job: &mut ReadJob) {
    if job.cancelled {
        return;
    }
    if let Some(req) = &job.request {
        if req.state == RemoteState::IndexReady {
            job.entries = req.indexed_assets.clone();
            job.needs_update = true;
        }
    }
    update_loading_flags(job);
}

/// Timer step on the main thread: advance a requested download and, when
/// the index lands, load it. Returns true while still loading.
pub fn filelist_timer_step_remote_asset_library(job: &mut ReadJob) -> bool {
    if let Some(req) = &mut job.request {
        if req.state == RemoteState::Requested {
            req.state = RemoteState::DownloadingIndex;
        }
    }
    update_loading_flags(job);
    if job.request.as_ref().is_some_and(|r| r.state == RemoteState::IndexReady) {
        remote_asset_library_load(job);
    }
    job.loading_flag
}

/// Full job entry: request if needed, then load whatever is ready.
pub fn filelist_readjob_remote_asset_library(job: &mut ReadJob, library_name: &str) {
    if job.request.is_none() {
        remote_asset_library_request(job, library_name);
    }
    remote_asset_library_load(job);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lookup_skips_disabled() {
        let libs = vec![
            UserAssetLibrary { name: "a".into(), url: "u".into(), enabled: false },
            UserAssetLibrary { name: "b".into(), url: "u".into(), enabled: true },
        ];
        assert!(lookup_remote_library("a", &libs).is_none());
        assert_eq!(lookup_remote_library("b", &libs).unwrap().name, "b");
    }
    #[test]
    fn request_index_load_flow() {
        let mut job = ReadJob::default();
        filelist_readjob_remote_asset_library(&mut job, "lib");
        assert!(job.loading_flag);
        assert!(filelist_timer_step_remote_asset_library(&mut job));
        remote_asset_library_index_read(&mut job, Ok(vec!["Chair".into()]));
        assert!(!filelist_timer_step_remote_asset_library(&mut job));
        assert_eq!(job.entries, ["Chair"]);
        assert!(job.needs_update);
    }
    #[test]
    fn failure_clears_loading() {
        let mut job = ReadJob::default();
        remote_asset_library_request(&mut job, "lib");
        remote_asset_library_index_read(&mut job, Err("offline".into()));
        assert!(!job.loading_flag);
        assert_eq!(job.request.unwrap().error.as_deref(), Some("offline"));
    }
}
