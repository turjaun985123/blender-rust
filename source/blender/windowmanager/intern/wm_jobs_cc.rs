//! Rust equivalent of upstream `wm_jobs.cc`: threaded job manager state
//! machine over stand-in records. Worker threads, task pools, timers,
//! ticket mutex, QoS and progress bars are recorded actions, not executed;
//! the caller drives start/finish/timer transitions explicitly.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_jobs.cc";
pub const ORIGINAL_LINES: u32 = 867;
pub const STATUS: &str = "written-partial: worker threads/task pools/timers/ticket-mutex/QoS/progress-bar effects recorded, not executed";

pub const WM_JOB_PRIORITY: u32 = 1 << 0;
pub const WM_JOB_EXCL_RENDER: u32 = 1 << 1;
pub const WM_JOB_PROGRESS: u32 = 1 << 2;
pub const WM_JOB_BACKGROUND: u32 = 1 << 3;
pub const NC_WM: u32 = 1 << 24;
pub const ND_JOB: u32 = 5 << 16;
pub const TIMERJOBS: i32 = 0x0114;
/// `char name[128]`.
pub const JOB_NAME_LEN: usize = 128;
/// Unused task pools are freed after this many seconds.
pub const TASK_POOL_IDLE_FREE_SECS: i64 = 60;

/// `eWM_JobType` values in declaration order (ANY = 0).
pub mod job_type {
    pub const ANY: u8 = 0;
    pub const COMPOSITE: u8 = 1;
    pub const RENDER: u8 = 2;
    pub const RENDER_PREVIEW: u8 = 3;
    pub const LOAD_PREVIEW: u8 = 4;
    pub const OBJECT_SIM_OCEAN: u8 = 5;
    pub const OBJECT_SIM_FLUID: u8 = 6;
    pub const OBJECT_BAKE_TEXTURE: u8 = 7;
    pub const OBJECT_BAKE: u8 = 8;
    pub const FILESEL_READDIR: u8 = 9;
    pub const ASSET_LIBRARY_LOAD: u8 = 10;
    pub const ASSET_LIBRARY_GLOBAL_LISTING_LOAD: u8 = 11;
    pub const CLIP_BUILD_PROXY: u8 = 12;
    pub const CLIP_TRACK_MARKERS: u8 = 13;
    pub const CLIP_SOLVE_CAMERA: u8 = 14;
    pub const CLIP_PREFETCH: u8 = 15;
    pub const SEQ_BUILD_PROXY: u8 = 16;
    pub const SEQ_BUILD_PREVIEW: u8 = 17;
    pub const POINTCACHE: u8 = 18;
    pub const DPAINT_BAKE: u8 = 19;
    pub const ALEMBIC_IMPORT: u8 = 20;
    pub const ALEMBIC_EXPORT: u8 = 21;
    pub const USD_IMPORT: u8 = 22;
    pub const USD_EXPORT: u8 = 23;
    pub const SHADER_COMPILATION: u8 = 24;
    pub const STUDIOLIGHT: u8 = 25;
    pub const LIGHT_BAKE: u8 = 26;
    pub const FSMENU_BOOKMARK_VALIDATE: u8 = 27;
    pub const QUADRIFLOW_REMESH: u8 = 28;
    pub const TRACE_IMAGE: u8 = 29;
    pub const LINEART: u8 = 30;
    pub const SEQ_DRAW_THUMBNAIL: u8 = 31;
    pub const SEQ_DRAG_DROP_PREVIEW: u8 = 32;
    pub const CALCULATE_SIMULATION_NODES: u8 = 33;
    pub const BAKE_GEOMETRY_NODES: u8 = 34;
    pub const UV_PACK: u8 = 35;
    pub const GENERATE_TEXTURE_CACHE: u8 = 36;
    pub const SOUND_MIXDOWN: u8 = 37;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorkerStatus {
    pub progress: f32,
    pub do_update: bool,
    pub stop: bool,
    /// Pending worker reports (moved to the WM list on update/end).
    pub reports: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JobCallbacks {
    pub initjob: bool,
    pub startjob: bool,
    pub update: bool,
    pub timer_step: bool,
    pub endjob: bool,
    pub completed: bool,
    pub canceled: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WmJob {
    pub win: Option<u64>,
    pub owner: Option<u64>,
    pub name: String,
    pub flag: u32,
    pub job_type: u8,
    pub suspended: bool,
    pub running: bool,
    pub ready: bool,
    pub worker_status: WorkerStatus,
    pub time_step: f64,
    pub start_delay_time: f64,
    pub note: u32,
    pub endnote: u32,
    pub start_time: f64,
    pub has_timer: bool,
    pub timer_time_step: f64,
    /// Pending customdata id / running customdata id.
    pub customdata: Option<u64>,
    pub run_customdata: Option<u64>,
    pub callbacks: JobCallbacks,
    pub main_thread_locked: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum JobAction {
    LockAcquire { job: String },
    LockRelease { job: String },
    LockYield { job: String },
    QosHigh,
    QosDefault,
    InitJob { job: String },
    StartJob { job: String },
    UpdateJob { job: String },
    TimerStep { job: String },
    EndJob { job: String },
    Completed { job: String },
    Canceled { job: String },
    FreeCustomData { id: u64 },
    TimerAdd { job: String, event: i32, time_step: f64 },
    TimerRemove { job: String },
    Notifier { win: Option<u64>, note: u32 },
    ProgressSet { win: u64, progress: f32 },
    ProgressClear { win: u64 },
    ReportsMoved { count: usize },
    TaskPoolWait { job_type: u8 },
    TaskPoolFree { job_type: u8 },
    SeqPrefetchStopAll,
    JobNotInitialized { job: String },
    JobFinishedDebug { job: String, seconds: f64 },
}

#[derive(Clone, Debug, Default)]
pub struct JobManager {
    pub jobs: Vec<WmJob>,
    pub windows: Vec<u64>,
    /// job_type -> last used (seconds).
    pub task_pool_last_used: Vec<(u8, i64)>,
    pub actions: Vec<JobAction>,
    pub is_break: bool,
    pub debug_jobs: bool,
    pub windows_platform: bool,
}

fn trunc_name(name: &str) -> String {
    // STRNCPY_UTF8 into char[128]: at most 127 bytes, on a char boundary.
    let mut end = name.len().min(JOB_NAME_LEN - 1);
    while end > 0 && !name.is_char_boundary(end) {
        end -= 1;
    }
    name[..end].to_string()
}

impl JobManager {
    pub fn new() -> Self {
        Self::default()
    }

    fn update_qos(&mut self) {
        if !self.windows_platform {
            return;
        }
        if self.jobs.iter().any(|j| j.flag & WM_JOB_PRIORITY != 0) {
            self.actions.push(JobAction::QosHigh);
        } else {
            self.actions.push(JobAction::QosDefault);
        }
    }

    pub fn find_index(&self, owner: Option<u64>, job_type: u8) -> Option<usize> {
        match (owner, job_type != job_type::ANY) {
            (Some(o), true) => self.jobs.iter().position(|j| j.owner == Some(o) && j.job_type == job_type),
            (Some(o), false) => self.jobs.iter().position(|j| j.owner == Some(o)),
            (None, true) => self.jobs.iter().position(|j| j.job_type == job_type),
            (None, false) => None,
        }
    }

    /// Get or create; a new job starts with the main-thread lock held and
    /// reports initialised (store|print, warning level). Type must not be ANY.
    pub fn jobs_get(
        &mut self,
        win: Option<u64>,
        owner: Option<u64>,
        name: &str,
        flag: u32,
        job_type: u8,
    ) -> usize {
        if let Some(i) = self.find_index(owner, job_type) {
            debug_assert_ne!(self.jobs[i].job_type, job_type::ANY);
            return i;
        }
        debug_assert_ne!(job_type, job_type::ANY);
        self.jobs.push(WmJob {
            win,
            owner,
            name: trunc_name(name),
            flag,
            job_type,
            suspended: false,
            running: false,
            ready: false,
            worker_status: WorkerStatus::default(),
            time_step: 0.0,
            start_delay_time: 0.0,
            note: 0,
            endnote: 0,
            start_time: 0.0,
            has_timer: false,
            timer_time_step: 0.0,
            customdata: None,
            run_customdata: None,
            callbacks: JobCallbacks::default(),
            main_thread_locked: true,
        });
        let i = self.jobs.len() - 1;
        self.actions.push(JobAction::LockAcquire { job: self.jobs[i].name.clone() });
        self.update_qos();
        i
    }

    pub fn progress_test(&self, owner: Option<u64>, job_type: u8) -> bool {
        self.jobs.iter().any(|j| {
            j.owner == owner
                && (job_type == job_type::ANY || job_type == j.job_type)
                && j.flag & WM_JOB_PROGRESS != 0
                && (j.running || j.suspended)
        })
    }
    pub fn progress(&self, owner: Option<u64>) -> f32 {
        match self.find_index(owner, job_type::ANY) {
            Some(i) if self.jobs[i].flag & WM_JOB_PROGRESS != 0 => {
                self.jobs[i].worker_status.progress
            }
            _ => 0.0,
        }
    }
    pub fn starttime(&self, owner: Option<u64>) -> f64 {
        match self.find_index(owner, job_type::ANY) {
            Some(i) if self.jobs[i].flag & WM_JOB_PROGRESS != 0 => self.jobs[i].start_time,
            _ => 0.0,
        }
    }
    pub fn name(&self, owner: Option<u64>) -> Option<&str> {
        self.find_index(owner, job_type::ANY).map(|i| self.jobs[i].name.as_str())
    }
    pub fn is_stopped(&self, owner: Option<u64>) -> bool {
        match self.find_index(owner, job_type::ANY) {
            Some(i) => self.jobs[i].worker_status.stop,
            None => true,
        }
    }
    pub fn has_running(&self, owner: Option<u64>, job_type: u8, exclude_flags: u32) -> bool {
        self.jobs.iter().any(|j| {
            (owner.is_none() || j.owner == owner)
                && (job_type == job_type::ANY || job_type == j.job_type)
                && j.flag & exclude_flags == 0
                && (j.running || j.suspended)
        })
    }

    pub fn customdata_get(&self, i: usize) -> Option<u64> {
        self.jobs[i].customdata.or(self.jobs[i].run_customdata)
    }
    pub fn customdata_from_type(&self, owner: Option<u64>, job_type: u8) -> Option<u64> {
        self.find_index(owner, job_type).and_then(|i| self.customdata_get(i))
    }
    /// Pending data is freed; a running job is signalled to stop.
    pub fn customdata_set(&mut self, i: usize, customdata: Option<u64>) {
        if let Some(old) = self.jobs[i].customdata.take() {
            self.actions.push(JobAction::FreeCustomData { id: old });
        }
        self.jobs[i].customdata = customdata;
        if self.jobs[i].running {
            self.jobs[i].worker_status.stop = true;
        }
    }
    pub fn timer(&mut self, i: usize, time_step: f64, note: u32, endnote: u32, timer_step: bool) {
        let j = &mut self.jobs[i];
        j.time_step = time_step;
        j.note = note;
        j.endnote = endnote;
        j.callbacks.timer_step = timer_step;
    }
    pub fn delay_start(&mut self, i: usize, delay: f64) {
        self.jobs[i].start_delay_time = delay;
    }
    pub fn callbacks(&mut self, i: usize, cb: JobCallbacks) {
        let timer_step = self.jobs[i].callbacks.timer_step;
        self.jobs[i].callbacks = JobCallbacks { timer_step, ..cb };
    }

    fn update_progress_bars(&mut self) {
        let (mut total, mut count) = (0.0f32, 0.0f32);
        for j in &self.jobs {
            if j.running && !j.ready && j.flag & WM_JOB_PROGRESS != 0 {
                count += 1.0;
                total += j.worker_status.progress;
            }
        }
        for win in self.windows.clone() {
            if count > 0.0 {
                self.actions.push(JobAction::ProgressSet { win, progress: total / count });
            } else {
                self.actions.push(JobAction::ProgressClear { win });
            }
        }
    }

    fn reports_update(&mut self, i: usize) {
        let count = self.jobs[i].worker_status.reports.len();
        self.jobs[i].worker_status.reports.clear();
        if count > 0 {
            self.actions.push(JobAction::ReportsMoved { count });
        }
    }

    fn test_suspend_stop(&mut self, test: usize) {
        let mut suspend = false;
        if self.jobs[test].start_delay_time > 0.0 {
            suspend = true;
            self.jobs[test].start_delay_time = 0.0;
        } else {
            let (tflag, ttype) = (self.jobs[test].flag, self.jobs[test].job_type);
            for (idx, j) in self.jobs.iter_mut().enumerate() {
                if idx == test || !j.running {
                    continue;
                }
                if tflag & WM_JOB_EXCL_RENDER == 0 && j.job_type != ttype {
                    continue;
                }
                if tflag & WM_JOB_EXCL_RENDER != 0 && j.flag & WM_JOB_EXCL_RENDER == 0 {
                    continue;
                }
                suspend = true;
                if tflag & WM_JOB_PRIORITY != 0 {
                    j.worker_status.stop = true;
                }
            }
        }
        self.jobs[test].suspended = suspend;
    }

    fn touch_pool(&mut self, job_type: u8, now_i: i64) {
        match self.task_pool_last_used.iter_mut().find(|(t, _)| *t == job_type) {
            Some(e) => e.1 = now_i,
            None => self.task_pool_last_used.push((job_type, now_i)),
        }
    }

    /// Start (or signal a running job to end and restart via pending data).
    pub fn jobs_start(&mut self, i: usize, now: f64) {
        if self.jobs[i].running {
            self.jobs[i].worker_status.stop = true;
            return;
        }
        if self.jobs[i].customdata.is_none() || !self.jobs[i].callbacks.startjob {
            let job = self.jobs[i].name.clone();
            self.actions.push(JobAction::JobNotInitialized { job });
            return;
        }
        let time_step = if self.jobs[i].start_delay_time > 0.0 {
            self.jobs[i].start_delay_time
        } else {
            self.jobs[i].time_step
        };
        self.test_suspend_stop(i);
        if !self.jobs[i].suspended {
            let j = &mut self.jobs[i];
            j.run_customdata = j.customdata.take();
            j.running = true;
            if j.callbacks.initjob {
                let job = j.name.clone();
                self.actions.push(JobAction::InitJob { job });
            }
            let j = &mut self.jobs[i];
            j.worker_status.stop = false;
            j.ready = false;
            j.worker_status.progress = 0.0;
            let (job, jt) = (j.name.clone(), j.job_type);
            self.touch_pool(jt, now as i64);
            self.actions.push(JobAction::StartJob { job });
        }
        if self.jobs[i].has_timer && self.jobs[i].timer_time_step > time_step {
            let job = self.jobs[i].name.clone();
            self.actions.push(JobAction::TimerRemove { job });
            self.jobs[i].has_timer = false;
        }
        if !self.jobs[i].has_timer {
            let job = self.jobs[i].name.clone();
            self.actions.push(JobAction::TimerAdd { job, event: TIMERJOBS, time_step });
            self.jobs[i].has_timer = true;
            self.jobs[i].timer_time_step = time_step;
        }
        self.jobs[i].start_time = now;
    }

    /// Worker-thread completion (`task_pool_run` tail).
    pub fn worker_finished(&mut self, i: usize) {
        self.jobs[i].ready = true;
    }

    fn job_end(&mut self, i: usize) {
        if self.jobs[i].callbacks.endjob {
            let job = self.jobs[i].name.clone();
            self.actions.push(JobAction::EndJob { job });
        }
        let was_canceled = self.jobs[i].worker_status.stop || self.is_break;
        let job = self.jobs[i].name.clone();
        if self.jobs[i].ready && !was_canceled {
            if self.jobs[i].callbacks.completed {
                self.actions.push(JobAction::Completed { job });
            }
        } else if self.jobs[i].callbacks.canceled {
            self.actions.push(JobAction::Canceled { job });
        }
        self.reports_update(i);
    }

    fn job_free(&mut self, i: usize) {
        let j = self.jobs.remove(i);
        self.actions.push(JobAction::LockRelease { job: j.name });
        self.update_qos();
    }

    pub fn kill_job(&mut self, i: usize, now_i: i64) {
        let update_progress = self.jobs[i].flag & WM_JOB_PROGRESS != 0;
        if self.jobs[i].running {
            self.jobs[i].worker_status.stop = true;
            let job = self.jobs[i].name.clone();
            self.actions.push(JobAction::LockRelease { job: job.clone() });
            let jt = self.jobs[i].job_type;
            self.touch_pool(jt, now_i);
            self.actions.push(JobAction::TaskPoolWait { job_type: jt });
            self.actions.push(JobAction::LockAcquire { job });
            self.job_end(i);
        }
        if self.jobs[i].has_timer {
            let job = self.jobs[i].name.clone();
            self.actions.push(JobAction::TimerRemove { job });
        }
        if let Some(id) = self.jobs[i].customdata.take() {
            self.actions.push(JobAction::FreeCustomData { id });
        }
        if let Some(id) = self.jobs[i].run_customdata.take() {
            self.actions.push(JobAction::FreeCustomData { id });
        }
        self.job_free(i);
        if update_progress {
            self.update_progress_bars();
        }
    }

    pub fn kill_all(&mut self, now_i: i64) {
        while !self.jobs.is_empty() {
            self.kill_job(0, now_i);
        }
        self.actions.push(JobAction::SeqPrefetchStopAll);
    }
    pub fn kill_all_except(&mut self, owner: Option<u64>, now_i: i64) {
        let mut i = 0;
        while i < self.jobs.len() {
            if self.jobs[i].owner != owner {
                self.kill_job(i, now_i);
            } else {
                i += 1;
            }
        }
    }
    pub fn kill_type(&mut self, owner: Option<u64>, job_type: u8, now_i: i64) {
        debug_assert_ne!(job_type, job_type::ANY);
        let mut i = 0;
        while i < self.jobs.len() {
            if (owner.is_none() || self.jobs[i].owner == owner) && self.jobs[i].job_type == job_type
            {
                self.kill_job(i, now_i);
            } else {
                i += 1;
            }
        }
    }
    pub fn kill_all_from_owner(&mut self, owner: Option<u64>, now_i: i64) {
        let mut i = 0;
        while i < self.jobs.len() {
            if self.jobs[i].owner == owner {
                self.kill_job(i, now_i);
            } else {
                i += 1;
            }
        }
    }
    pub fn stop_type(&mut self, owner: Option<u64>, job_type: u8) {
        debug_assert_ne!(job_type, job_type::ANY);
        for j in &mut self.jobs {
            if (owner.is_none() || j.owner == owner) && j.job_type == job_type && j.running {
                j.worker_status.stop = true;
            }
        }
    }
    pub fn stop_all_from_owner(&mut self, owner: Option<u64>) {
        for j in &mut self.jobs {
            if j.owner == owner && j.running {
                j.worker_status.stop = true;
            }
        }
    }
    /// Timer removed under a job kills it (`wm_jobs_timer_end` by timer id).
    pub fn timer_end(&mut self, i: usize, now_i: i64) {
        self.kill_job(i, now_i);
    }

    fn job_update(&mut self, i: usize) {
        if self.jobs[i].callbacks.update {
            let job = self.jobs[i].name.clone();
            self.actions.push(JobAction::UpdateJob { job });
        }
        let (win, note, flag) = (self.jobs[i].win, self.jobs[i].note, self.jobs[i].flag);
        if note != 0 {
            self.actions.push(JobAction::Notifier { win, note });
        }
        if flag & WM_JOB_PROGRESS != 0 {
            self.actions.push(JobAction::Notifier { win, note: NC_WM | ND_JOB });
        }
        self.jobs[i].worker_status.do_update = false;
    }

    /// One timer tick for job `i`.
    pub fn jobs_timer(&mut self, i: usize, now: f64) {
        if self.jobs[i].running {
            let job = self.jobs[i].name.clone();
            self.actions.push(JobAction::LockYield { job: job.clone() });
            if self.jobs[i].callbacks.timer_step {
                self.actions.push(JobAction::TimerStep { job });
            }
            if self.jobs[i].worker_status.do_update {
                self.job_update(i);
            }
        } else if self.jobs[i].suspended {
            self.jobs_start(i, now);
        }
        if i < self.jobs.len() {
            self.reports_update(i);
        }
        self.update_progress_bars();
    }

    fn free_unused_task_pools(&mut self, now_i: i64) {
        let mut keep = Vec::new();
        for (jt, last) in std::mem::take(&mut self.task_pool_last_used) {
            if self.has_running(None, jt, 0) || now_i - last < TASK_POOL_IDLE_FREE_SECS {
                keep.push((jt, last));
            } else {
                self.actions.push(JobAction::TaskPoolWait { job_type: jt });
                self.actions.push(JobAction::TaskPoolFree { job_type: jt });
            }
        }
        self.task_pool_last_used = keep;
    }

    /// Main-thread finished-job handling, newest first.
    pub fn handle_finished(&mut self, now: f64) {
        let mut i = self.jobs.len();
        while i > 0 {
            i -= 1;
            if !self.jobs[i].running {
                continue;
            }
            let job = self.jobs[i].name.clone();
            self.actions.push(JobAction::LockYield { job: job.clone() });
            if !self.jobs[i].ready {
                continue;
            }
            self.job_update(i);
            self.job_end(i);
            if let Some(id) = self.jobs[i].run_customdata.take() {
                self.actions.push(JobAction::FreeCustomData { id });
            }
            if self.debug_jobs {
                let seconds = now - self.jobs[i].start_time;
                self.actions.push(JobAction::JobFinishedDebug { job: job.clone(), seconds });
            }
            self.jobs[i].running = false;
            self.actions.push(JobAction::LockRelease { job: job.clone() });
            let jt = self.jobs[i].job_type;
            self.touch_pool(jt, now as i64);
            self.actions.push(JobAction::TaskPoolWait { job_type: jt });
            self.actions.push(JobAction::LockAcquire { job });
            let (win, endnote) = (self.jobs[i].win, self.jobs[i].endnote);
            if endnote != 0 {
                self.actions.push(JobAction::Notifier { win, note: endnote });
            }
            self.actions.push(JobAction::Notifier { win, note: NC_WM | ND_JOB });
            if self.jobs[i].customdata.is_some() {
                self.jobs_start(i, now);
            } else {
                if self.jobs[i].has_timer {
                    let job = self.jobs[i].name.clone();
                    self.actions.push(JobAction::TimerRemove { job });
                    self.jobs[i].has_timer = false;
                }
                self.job_free(i);
            }
        }
        self.update_progress_bars();
        self.free_unused_task_pools(now as i64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mgr() -> JobManager {
        let mut m = JobManager::new();
        m.windows = vec![1];
        m
    }
    fn startable(m: &mut JobManager, owner: u64, flag: u32, jt: u8) -> usize {
        let i = m.jobs_get(Some(1), Some(owner), "job", flag, jt);
        m.callbacks(i, JobCallbacks { startjob: true, completed: true, ..Default::default() });
        m.customdata_set(i, Some(owner));
        m.timer(i, 0.1, 0, 0, false);
        i
    }
    #[test]
    fn lifecycle_and_progress() {
        let mut m = mgr();
        let i = startable(&mut m, 7, WM_JOB_PROGRESS, job_type::RENDER);
        assert_eq!(m.jobs_get(Some(1), Some(7), "again", 0, job_type::RENDER), i);
        m.jobs_start(i, 10.0);
        assert!(m.jobs[i].running);
        assert!(m.progress_test(Some(7), job_type::ANY));
        m.jobs[i].worker_status.progress = 0.5;
        assert_eq!(m.progress(Some(7)), 0.5);
        assert_eq!(m.starttime(Some(7)), 10.0);
        assert!(!m.is_stopped(Some(7)));
        assert!(m.is_stopped(Some(99)));
        m.worker_finished(i);
        m.handle_finished(12.0);
        assert!(m.jobs.is_empty());
        assert!(m.actions.iter().any(|a| matches!(a, JobAction::Completed { .. })));
    }
    #[test]
    fn suspend_same_type_and_priority_stops() {
        let mut m = mgr();
        let a = startable(&mut m, 1, 0, job_type::RENDER);
        m.jobs_start(a, 0.0);
        let b = startable(&mut m, 2, WM_JOB_PRIORITY, job_type::RENDER);
        m.jobs_start(b, 0.0);
        assert!(m.jobs[b].suspended);
        assert!(m.jobs[a].worker_status.stop);
        // Delayed start suspends once, clearing the delay.
        let c = startable(&mut m, 3, 0, job_type::COMPOSITE);
        m.delay_start(c, 2.0);
        m.jobs_start(c, 0.0);
        assert!(m.jobs[c].suspended);
        assert_eq!(m.jobs[c].start_delay_time, 0.0);
    }
    #[test]
    fn kill_variants() {
        let mut m = mgr();
        startable(&mut m, 1, 0, job_type::RENDER);
        startable(&mut m, 2, 0, job_type::COMPOSITE);
        m.kill_type(None, job_type::RENDER, 0);
        assert_eq!(m.jobs.len(), 1);
        m.kill_all(0);
        assert!(m.jobs.is_empty());
        assert!(m.actions.contains(&JobAction::SeqPrefetchStopAll));
    }
}
