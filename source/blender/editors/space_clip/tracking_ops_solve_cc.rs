//! Rust port of `source/blender/editors/space_clip/tracking_ops_solve.cc` (write-only program; stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_clip/tracking_ops_solve.cc";
pub const ORIGINAL_LINES: u32 = 330;
pub const STATUS: &str = "written-partial: libmv bundle-adjustment solver is external; job lifecycle, keyframe validation and solution clearing ported";

pub const OPERATORS: &[(&str, &str)] = &[("CLIP_OT_solve_camera", "Solve Camera"),
    ("CLIP_OT_clear_solution", "Clear Solution")];
#[derive(Clone, Debug, Default)]
pub struct Reconstruction { pub is_valid: bool, pub error: f32, pub cameras: usize, pub points: usize }
#[derive(Clone, Debug)]
pub struct TrackingObject { pub name: String, pub reconstruction: Reconstruction,
    pub keyframe_a: i32, pub keyframe_b: i32, pub bundles: usize }
/// Job state mirroring init/start/update/free + modal progress reporting.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JobState { Initialized, Running, Finished, Cancelled, Freed }
#[derive(Debug)]
pub struct SolveCameraJob { pub state: JobState, pub progress: f32,
    pub object_index: usize, pub stop_requested: bool }
impl SolveCameraJob {
    pub fn solve_camera_initjob(object_index: usize) -> Self {
        Self { state: JobState::Initialized, progress: 0.0, object_index, stop_requested: false } }
    pub fn solve_camera_startjob(&mut self) { if self.state == JobState::Initialized { self.state = JobState::Running; } }
    /// Returns true while the modal operator should keep running.
    pub fn solve_camera_updatejob(&mut self, fraction: f32) -> bool {
        if self.stop_requested { self.state = JobState::Cancelled; return false; }
        self.progress = fraction.clamp(0.0, 1.0);
        if self.progress >= 1.0 { self.state = JobState::Finished; false } else { true }
    }
    pub fn solve_camera_freejob(&mut self) { self.state = JobState::Freed; }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SolveError { KeyframesEqual, TooFewBundles, NoObject }
/// Preconditions upstream checks before launching the solver job.
pub fn solve_camera_validate(obj: &TrackingObject) -> Result<(), SolveError> {
    if obj.keyframe_a == obj.keyframe_b { return Err(SolveError::KeyframesEqual); }
    if obj.bundles < 8 { return Err(SolveError::TooFewBundles); }
    Ok(())
}
/// Exec path: validate, run job to completion with the externally computed
/// reconstruction, and store it on the object. Cancel leaves it untouched.
pub fn solve_camera_exec(obj: &mut TrackingObject, result: Reconstruction, cancel: bool)
    -> Result<JobState, SolveError> {
    solve_camera_validate(obj)?;
    let mut job = SolveCameraJob::solve_camera_initjob(0);
    job.solve_camera_startjob();
    if cancel { job.stop_requested = true; }
    while job.solve_camera_updatejob(1.0) {}
    let state = job.state;
    if state == JobState::Finished { obj.reconstruction = result; }
    job.solve_camera_freejob();
    Ok(state)
}
pub fn clear_solution_exec(obj: &mut TrackingObject) -> bool {
    let had = obj.reconstruction.is_valid;
    obj.reconstruction = Reconstruction::default();
    had
}
#[cfg(test)]
mod tests { use super::*;
    fn obj() -> TrackingObject { TrackingObject { name: "Camera".into(),
        reconstruction: Reconstruction::default(), keyframe_a: 1, keyframe_b: 50, bundles: 20 } }
    #[test] fn solve_and_clear() {
        let mut o = obj();
        let r = Reconstruction { is_valid: true, error: 0.4, cameras: 50, points: 20 };
        assert_eq!(solve_camera_exec(&mut o, r, false), Ok(JobState::Finished));
        assert!(o.reconstruction.is_valid);
        assert!(clear_solution_exec(&mut o)); assert!(!o.reconstruction.is_valid);
    }
    #[test] fn validation_and_cancel() {
        let mut o = obj(); o.keyframe_b = 1;
        assert_eq!(solve_camera_validate(&o), Err(SolveError::KeyframesEqual));
        let mut o = obj();
        let r = Reconstruction { is_valid: true, ..Default::default() };
        assert_eq!(solve_camera_exec(&mut o, r, true), Ok(JobState::Cancelled));
        assert!(!o.reconstruction.is_valid);
    }
}
