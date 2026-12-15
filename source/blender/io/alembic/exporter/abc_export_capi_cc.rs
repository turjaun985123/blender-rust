//! Rust equivalent of upstream Blender file `source/blender/io/alembic/exporter/abc_export_capi.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/exporter/abc_export_capi.cc";
pub const ORIGINAL_LINES: u32 = 268;
pub const STATUS: &str = "written-partial: depsgraph, window-manager job and archive creation behind AbcExportProvider trait; job flow, frame loop and cancellation preserved";

pub const WM_JOB_TIMER_SECONDS: f64 = 0.1;
#[derive(Clone, Debug, Default)]
pub struct AlembicExportParams {
    pub frame_start: f64,
    pub frame_end: f64,
    pub apply_subdiv: bool,
    pub collection: String,
    pub evaluation_mode: i32,
}
#[derive(Clone, Debug, Default)]
pub struct ExportJobData {
    pub bmain: u64,
    pub depsgraph: u64,
    pub filepath: String,
    pub params: AlembicExportParams,
    pub was_canceled: bool,
    pub export_ok: bool,
}
#[derive(Clone, Debug, Default)]
pub struct WorkerStatus {
    pub progress: f32,
    pub do_update: bool,
    pub stop: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct ExportSubset {
    pub transforms: bool,
    pub shapes: bool,
}
pub trait AbcExportProvider {
    fn find_collection(&self, name: &str) -> bool;
    fn build_depsgraph_from_collection(&mut self, name: &str);
    fn build_depsgraph_from_view_layer(&mut self);
    fn report_error(&mut self, message: &str);
    fn set_rendering(&mut self, rendering: bool);
    fn set_locked_interface(&mut self, locked: bool);
    fn scene_graph_update_tagged(&mut self);
    fn disable_subdiv_modifiers(&mut self);
    fn current_frame(&self) -> i32;
    fn set_current_frame(&mut self, frame: i32, subframe: f32);
    fn scene_graph_update_for_newframe(&mut self);
    /// Create the archive; Err carries the exception message for logging.
    fn create_archive(&mut self, filepath: &str, params: &AlembicExportParams) -> Result<Vec<f64>, String>;
    fn export_subset_for_frame(&self, frame: f64) -> ExportSubset;
    fn iterate_and_write(&mut self, subset: Option<ExportSubset>);
    fn release_writers(&mut self);
    fn is_break(&self) -> bool;
    fn free_depsgraph(&mut self);
    fn file_exists(&self, filepath: &str) -> bool;
    fn delete_file(&mut self, filepath: &str);
    fn report_job_duration(&mut self, filepath: &str);
    fn flush_editors(&mut self);
    fn start_background_job(&mut self, job: ExportJobData);
}
pub fn build_depsgraph<P: AbcExportProvider>(provider: &mut P, job: &ExportJobData) -> bool {
    if !job.params.collection.is_empty() {
        if !provider.find_collection(&job.params.collection) {
            provider.report_error(&format!(
                "Alembic Export: Unable to find collection '{}'",
                job.params.collection
            ));
            return false;
        }
        provider.build_depsgraph_from_collection(&job.params.collection.clone());
    } else {
        provider.build_depsgraph_from_view_layer();
    }
    true
}
pub fn export_startjob<P: AbcExportProvider>(provider: &mut P, data: &mut ExportJobData, worker: &mut WorkerStatus) {
    data.was_canceled = false;
    provider.set_rendering(true);
    provider.set_locked_interface(true);
    worker.progress = 0.0;
    worker.do_update = true;
    provider.scene_graph_update_tagged();
    if !data.params.apply_subdiv {
        provider.disable_subdiv_modifiers();
        provider.scene_graph_update_tagged();
    }
    let orig_frame = provider.current_frame();
    let export_animation = data.params.frame_start != data.params.frame_end;
    let frames = match provider.create_archive(&data.filepath.clone(), &data.params.clone()) {
        Ok(frames) => frames,
        Err(_message) => {
            provider.report_error(&format!("Error writing to {}", data.filepath));
            data.export_ok = false;
            return;
        }
    };
    if export_animation {
        let progress_per_frame = 1.0f32 / frames.len().max(1) as f32;
        for frame in &frames {
            if provider.is_break() || worker.stop {
                break;
            }
            let whole = *frame as i32;
            provider.set_current_frame(whole, (frame - whole as f64) as f32);
            provider.scene_graph_update_for_newframe();
            let subset = provider.export_subset_for_frame(*frame);
            provider.iterate_and_write(Some(subset));
            worker.progress += progress_per_frame;
            worker.do_update = true;
        }
    } else {
        provider.iterate_and_write(None);
    }
    provider.release_writers();
    if provider.current_frame() != orig_frame {
        provider.set_current_frame(orig_frame, 0.0);
        provider.scene_graph_update_for_newframe();
    }
    data.export_ok = !data.was_canceled;
    worker.progress = 1.0;
    worker.do_update = true;
}
pub fn export_endjob<P: AbcExportProvider>(provider: &mut P, data: &ExportJobData) {
    provider.free_depsgraph();
    if data.was_canceled && provider.file_exists(&data.filepath) {
        provider.delete_file(&data.filepath.clone());
    }
    provider.set_rendering(false);
    provider.set_locked_interface(false);
    provider.report_job_duration(&data.filepath.clone());
}
/// Synchronous export returns success; background export returns false
/// immediately after scheduling (upstream contract).
pub fn abc_export<P: AbcExportProvider>(
    provider: &mut P,
    filepath: &str,
    params: AlembicExportParams,
    as_background_job: bool,
) -> bool {
    let mut job = ExportJobData {
        filepath: filepath.to_string(),
        params,
        export_ok: false,
        ..Default::default()
    };
    provider.flush_editors();
    if !build_depsgraph(provider, &job) {
        return false;
    }
    if as_background_job {
        provider.start_background_job(job);
        return false;
    }
    let mut worker = WorkerStatus::default();
    export_startjob(provider, &mut job, &mut worker);
    export_endjob(provider, &job);
    job.export_ok
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake {
        collection_found: bool,
        archive_error: bool,
        frames_written: u32,
        current: i32,
        deleted: bool,
        background: bool,
    }
    impl AbcExportProvider for Fake {
        fn find_collection(&self, _n: &str) -> bool { self.collection_found }
        fn build_depsgraph_from_collection(&mut self, _n: &str) {}
        fn build_depsgraph_from_view_layer(&mut self) {}
        fn report_error(&mut self, _m: &str) {}
        fn set_rendering(&mut self, _r: bool) {}
        fn set_locked_interface(&mut self, _l: bool) {}
        fn scene_graph_update_tagged(&mut self) {}
        fn disable_subdiv_modifiers(&mut self) {}
        fn current_frame(&self) -> i32 { self.current }
        fn set_current_frame(&mut self, frame: i32, _s: f32) { self.current = frame; }
        fn scene_graph_update_for_newframe(&mut self) {}
        fn create_archive(&mut self, _f: &str, _p: &AlembicExportParams) -> Result<Vec<f64>, String> {
            if self.archive_error { Err("iostream error".into()) } else { Ok(vec![1.0, 1.5, 2.0]) }
        }
        fn export_subset_for_frame(&self, _f: f64) -> ExportSubset { ExportSubset::default() }
        fn iterate_and_write(&mut self, _s: Option<ExportSubset>) { self.frames_written += 1; }
        fn release_writers(&mut self) {}
        fn is_break(&self) -> bool { false }
        fn free_depsgraph(&mut self) {}
        fn file_exists(&self, _f: &str) -> bool { true }
        fn delete_file(&mut self, _f: &str) { self.deleted = true; }
        fn report_job_duration(&mut self, _f: &str) {}
        fn flush_editors(&mut self) {}
        fn start_background_job(&mut self, _job: ExportJobData) { self.background = true; }
    }
    #[test]
    fn animated_export_restores_frame() {
        let mut provider = Fake { current: 7, ..Default::default() };
        let params = AlembicExportParams { frame_start: 1.0, frame_end: 2.0, ..Default::default() };
        assert!(abc_export(&mut provider, "/tmp/x.abc", params, false));
        assert_eq!(provider.frames_written, 3);
        assert_eq!(provider.current, 7);
    }
    #[test]
    fn missing_collection_and_archive_error() {
        let mut provider = Fake::default();
        let params = AlembicExportParams { collection: "Nope".into(), ..Default::default() };
        assert!(!abc_export(&mut provider, "/tmp/x.abc", params, false));
        provider.archive_error = true;
        assert!(!abc_export(&mut provider, "/tmp/x.abc", AlembicExportParams::default(), false));
    }
    #[test]
    fn background_returns_false() {
        let mut provider = Fake::default();
        assert!(!abc_export(&mut provider, "/tmp/x.abc", AlembicExportParams::default(), true));
        assert!(provider.background);
        assert_eq!(WM_JOB_TIMER_SECONDS, 0.1);
    }
}
