//! Rust equivalent of Blender `filelist_readjob.cc`: lifecycle of the
//! background job that fills a file list (init/start/update/timer/end/free),
//! plus blocking-run and stop/running queries.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/space_file/filelist/filelist_readjob.cc";
pub const ORIGINAL_LINES: u32 = 285;
pub const STATUS: &str = "written-partial: wm job system and threading omitted; lifecycle state machine over stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadJobKind {
    Directories,
    Library,
    OnDiskAssetLibrary,
    RemoteAssetLibrary,
}

/// Window-manager job type a file list maps to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WmJobType {
    FileListRead,
    AssetLibraryRead,
}

pub fn filelist_jobtype_get(kind: ReadJobKind) -> WmJobType {
    match kind {
        ReadJobKind::Directories | ReadJobKind::Library => WmJobType::FileListRead,
        ReadJobKind::OnDiskAssetLibrary | ReadJobKind::RemoteAssetLibrary => {
            WmJobType::AssetLibraryRead
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobPhase {
    Created,
    Running,
    /// Worker finished; results not yet merged.
    Done,
    Freed,
}

#[derive(Clone, Debug)]
pub struct FileList {
    pub kind: ReadJobKind,
    pub dir: String,
    pub entries: Vec<String>,
    pub job: Option<ReadJob>,
    pub space_notifier: i32,
    pub notifications: u32,
}

#[derive(Clone, Debug)]
pub struct ReadJob {
    pub phase: JobPhase,
    pub pending: Vec<String>,
    pub cancelled: bool,
    pub timer_steps: u32,
}

impl FileList {
    pub fn new(kind: ReadJobKind, dir: impl Into<String>) -> Self {
        Self {
            kind,
            dir: dir.into(),
            entries: Vec::new(),
            job: None,
            space_notifier: 0,
            notifications: 0,
        }
    }
}

fn initjob(filelist: &mut FileList) {
    filelist.job = Some(ReadJob {
        phase: JobPhase::Created,
        pending: Vec::new(),
        cancelled: false,
        timer_steps: 0,
    });
}

/// Worker body stand-in: `produce` yields entry names; cancellation between
/// items leaves a partial result.
fn startjob(filelist: &mut FileList, produce: &[String]) {
    if let Some(job) = &mut filelist.job {
        job.phase = JobPhase::Running;
        for item in produce {
            if job.cancelled {
                break;
            }
            job.pending.push(item.clone());
        }
        job.phase = JobPhase::Done;
    }
}

pub fn readjob_is_partial_read(filelist: &FileList) -> bool {
    filelist
        .job
        .as_ref()
        .is_some_and(|j| j.cancelled && !j.pending.is_empty())
}

/// Main-thread merge of worker results into the visible list.
fn update(filelist: &mut FileList) {
    if let Some(job) = &mut filelist.job {
        if !job.pending.is_empty() {
            filelist.entries = std::mem::take(&mut job.pending);
            filelist.notifications += 1;
        }
    }
}

/// Periodic main-thread step while the job runs: merge what is ready.
fn timer_step(filelist: &mut FileList) {
    if let Some(job) = &mut filelist.job {
        job.timer_steps += 1;
    }
    update(filelist);
}

fn endjob(filelist: &mut FileList) {
    update(filelist);
    if let Some(job) = &mut filelist.job {
        job.phase = JobPhase::Done;
    }
}

fn free_job(filelist: &mut FileList) {
    if let Some(job) = &mut filelist.job {
        job.phase = JobPhase::Freed;
        job.pending.clear();
    }
    filelist.job = None;
}

/// Start a read job (asynchronously in Blender; here the producer slice is
/// consumed immediately, preserving the phase/notification sequence).
pub fn filelist_readjob_start(
    filelist: &mut FileList,
    space_notifier: i32,
    produce: &[String],
) {
    filelist.space_notifier = space_notifier;
    initjob(filelist);
    startjob(filelist, produce);
    timer_step(filelist);
    endjob(filelist);
    free_job(filelist);
}

/// Run to completion on the calling thread, ignoring any running job.
pub fn filelist_readjob_blocking_run(
    filelist: &mut FileList,
    space_notifier: i32,
    produce: &[String],
) {
    filelist_readjob_stop(filelist);
    filelist_readjob_start(filelist, space_notifier, produce);
}

pub fn filelist_readjob_stop(filelist: &mut FileList) {
    if let Some(job) = &mut filelist.job {
        job.cancelled = true;
    }
    free_job(filelist);
}

pub fn filelist_readjob_running(filelist: &FileList) -> bool {
    filelist
        .job
        .as_ref()
        .is_some_and(|j| j.phase == JobPhase::Running)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn job_type_mapping() {
        assert_eq!(filelist_jobtype_get(ReadJobKind::Library), WmJobType::FileListRead);
        assert_eq!(
            filelist_jobtype_get(ReadJobKind::RemoteAssetLibrary),
            WmJobType::AssetLibraryRead
        );
    }
    #[test]
    fn start_merges_and_frees() {
        let mut fl = FileList::new(ReadJobKind::Directories, "/tmp");
        filelist_readjob_start(&mut fl, 7, &["a".into(), "b".into()]);
        assert_eq!(fl.entries, ["a", "b"]);
        assert_eq!(fl.space_notifier, 7);
        assert!(fl.notifications >= 1);
        assert!(!filelist_readjob_running(&fl));
    }
    #[test]
    fn stop_cancels() {
        let mut fl = FileList::new(ReadJobKind::Directories, "/tmp");
        initjob(&mut fl);
        filelist_readjob_stop(&mut fl);
        assert!(fl.job.is_none());
    }
}
