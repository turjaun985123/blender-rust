//! Interface template: `interface_template_running_jobs.cc` (upstream Blender, commit 7d892b4e).
//! Rust conversion over self-contained stand-ins; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/templates/interface_template_running_jobs.cc";
pub const ORIGINAL_LINES: u32 = 385;
pub const STATUS: &str = "written-partial: WM job registry access and progress-bar drawing omitted; job-type/icon/cancel table, progress and remaining-time logic implemented over stand-ins";

//! Running-jobs (progress) template for headers/status bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobType { Any, SeqBuildProxy, SeqBuildPreview, SeqDrawThumbnail, ClipBuildProxy,
    ClipPrefetch, ClipTrackMarkers, ClipSolveCamera, Render, Composite, ObjectBakeTexture,
    ObjectBake, DynamicPaintBake, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CancelKind { GlobalBreak, CancelSceneJobs, None }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JobDisplay { pub icon: &'static str, pub cancel: CancelKind }
/// Priority table from template_running_jobs: first running type wins.
/// Render/any/bake set the global break; sequence/clip/composite jobs are
/// cancelled per scene. Bake is skipped in the compositor header.
pub const JOB_TABLE: &[(JobType, JobDisplay)] = &[
    (JobType::SeqBuildProxy, JobDisplay { icon: "SEQUENCE", cancel: CancelKind::CancelSceneJobs }),
    (JobType::SeqBuildPreview, JobDisplay { icon: "SEQUENCE", cancel: CancelKind::CancelSceneJobs }),
    (JobType::SeqDrawThumbnail, JobDisplay { icon: "SEQUENCE", cancel: CancelKind::CancelSceneJobs }),
    (JobType::ClipBuildProxy, JobDisplay { icon: "TRACKER", cancel: CancelKind::CancelSceneJobs }),
    (JobType::ClipPrefetch, JobDisplay { icon: "TRACKER", cancel: CancelKind::CancelSceneJobs }),
    (JobType::ClipTrackMarkers, JobDisplay { icon: "TRACKER", cancel: CancelKind::CancelSceneJobs }),
    (JobType::ClipSolveCamera, JobDisplay { icon: "TRACKER", cancel: CancelKind::CancelSceneJobs }),
    (JobType::Render, JobDisplay { icon: "SCENE", cancel: CancelKind::GlobalBreak }),
    (JobType::Composite, JobDisplay { icon: "RENDERLAYERS", cancel: CancelKind::CancelSceneJobs }),
    (JobType::ObjectBakeTexture, JobDisplay { icon: "IMAGE", cancel: CancelKind::GlobalBreak }),
    (JobType::ObjectBake, JobDisplay { icon: "IMAGE", cancel: CancelKind::GlobalBreak }),
    (JobType::DynamicPaintBake, JobDisplay { icon: "PHYSICS", cancel: CancelKind::GlobalBreak }),
];
pub fn pick_job(running: &[JobType], in_compositor: bool) -> Option<(JobType, JobDisplay)> {
    for (job, display) in JOB_TABLE {
        if !running.contains(job) { continue; }
        if in_compositor && matches!(job, JobType::ObjectBakeTexture | JobType::ObjectBake) { continue; }
        return Some((*job, *display)); }
    if running.contains(&JobType::Any) || !running.is_empty() {
        return Some((JobType::Any, JobDisplay { icon: "NONE", cancel: CancelKind::GlobalBreak })); }
    None
}
#[derive(Clone, Debug, PartialEq)]
pub struct RunningJob { pub job_type: JobType, pub progress: f32, pub start_time: f64, pub name: String }
impl RunningJob {
    pub fn percent(&self) -> i32 { (self.progress.clamp(0.0, 1.0) * 100.0).round() as i32 }
    /// Remaining estimate: elapsed/progress - elapsed; unknown at 0 progress.
    pub fn remaining_seconds(&self, now: f64) -> Option<f64> {
        if self.progress <= 0.0 { None }
        else { Some(((now - self.start_time) / self.progress as f64) - (now - self.start_time)) } }
}
pub fn format_duration(seconds: f64) -> String {
    let s = seconds.max(0.0).round() as u64;
    if s >= 3600 { format!("{}h {:02}m", s / 3600, (s % 3600) / 60) }
    else if s >= 60 { format!("{}m {:02}s", s / 60, s % 60) }
    else { format!("{s}s") } }
/// progress_tooltip_func text.
pub fn progress_tooltip(job: &RunningJob, now: f64) -> String {
    let remaining = job.remaining_seconds(now).map(format_duration)
        .unwrap_or_else(|| "Unknown".into());
    format!("{}\nProgress: {}%\nElapsed: {}\nRemaining: {}", job.name, job.percent(),
        format_duration(now - job.start_time), remaining) }
#[derive(Clone, Debug, PartialEq)]
pub struct JobsTemplate { pub icon: &'static str, pub cancel: CancelKind,
    pub progress: f32, pub tooltip: String }
pub fn template_running_jobs(jobs: &[RunningJob], in_compositor: bool, now: f64) -> Option<JobsTemplate> {
    let types: Vec<JobType> = jobs.iter().map(|j| j.job_type).collect();
    let (picked, display) = pick_job(&types, in_compositor)?;
    let job = jobs.iter().find(|j| j.job_type == picked).or_else(|| jobs.first())?;
    Some(JobsTemplate { icon: display.icon, cancel: display.cancel,
        progress: job.progress, tooltip: progress_tooltip(job, now) })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn priority_and_compositor_bake_skip() {
        let running = vec![JobType::Render, JobType::SeqBuildProxy];
        assert_eq!(pick_job(&running, false).unwrap().0, JobType::SeqBuildProxy);
        assert!(pick_job(&[JobType::ObjectBake], true).is_some()); // falls back to Any
        assert_eq!(pick_job(&[JobType::ObjectBake], true).unwrap().0, JobType::Any);
        assert!(pick_job(&[], false).is_none());
    }
    #[test] fn remaining_estimate() {
        let job = RunningJob { job_type: JobType::Render, progress: 0.5, start_time: 100.0, name: "Render".into() };
        assert_eq!(job.remaining_seconds(160.0), Some(60.0));
        assert!(progress_tooltip(&job, 160.0).contains("50%"));
        let zero = RunningJob { progress: 0.0, ..job };
        assert!(progress_tooltip(&zero, 160.0).contains("Unknown"));
    }
}
