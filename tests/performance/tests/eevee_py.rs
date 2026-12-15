//! EeveeTest viewport playback performance test.
//! Rust conversion of upstream Blender `tests/performance/tests/eevee.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/performance/tests/eevee.py";
pub const ORIGINAL_LINES: u32 = 177;
pub const STATUS: &str = "written-partial: bpy playback/shader warmup is a recorder stand-in";


use std::path::PathBuf;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RecordStage { Init = 0,
    WaitShaders = 1,
    Warmup = 2,
    Record = 3,
    Finished = 4, }
pub const WARMUP_SECONDS: usize = 3;
pub const WARMUP_FRAMES: usize = 10;
pub const SHADER_FALLBACK_SECONDS: usize = 60;
pub const RECORD_PLAYBACK_ITER: usize = 3;
pub const MIN_NUM_FRAMES_TOTAL: usize = 250;
pub const MIN_RECORDING_TIME_SECONDS: usize = 20;
pub const MAX_RECORDING_TIME_SECONDS: usize = 60;
pub const LOG_KEY: &str = "ANIMATION_PERFORMANCE: ";
/// Frame-change handler state machine (stand-in for bpy handler).
#[derive(Clone, Debug)]
pub struct Recorder {
    pub stage: RecordStage, pub frames: usize, pub recorded_frames: usize,
    pub iterations_done: usize, pub start_time: f64,
}
impl Recorder {
    pub fn new(start_time: f64) -> Self {
        Self { stage: RecordStage::Init, frames: 0, recorded_frames: 0, iterations_done: 0, start_time }
    }
    /// Advance on each frame change; returns fps once finished.
    pub fn frame_change(&mut self, now: f64) -> Option<f64> {
        self.frames += 1;
        match self.stage {
            RecordStage::Init => { self.stage = RecordStage::Warmup; None }
            RecordStage::Warmup => {
                if self.frames >= WARMUP_FRAMES || now - self.start_time >= WARMUP_SECONDS as f64 {
                    self.stage = RecordStage::Record; self.start_time = now;
                }
                None
            }
            RecordStage::Record => {
                self.recorded_frames += 1;
                if self.recorded_frames >= MIN_NUM_FRAMES_TOTAL {
                    self.iterations_done += 1;
                    if self.iterations_done >= RECORD_PLAYBACK_ITER {
                        self.stage = RecordStage::Finished;
                        let elapsed = now - self.start_time;
                        return Some(if elapsed > 0.0 { self.recorded_frames as f64 / elapsed } else { 0.0 });
                    }
                    self.recorded_frames = 0;
                }
                None
            }
            _ => None,
        }
    }
    pub fn log_line(&self, fps: f64) -> String { format!("{LOG_KEY}{fps}") }
}
#[derive(Clone, Debug)]
pub struct EeveeTest { pub filepath: PathBuf }
impl EeveeTest {
    pub fn new(filepath: PathBuf) -> Self { Self { filepath } }
    pub fn name(&self) -> String {
        self.filepath.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
    }
    pub fn category(&self) -> &'static str { "eevee" }
    pub fn use_device(&self) -> bool { true }
    pub fn use_background(&self) -> bool { false }
    pub fn supported_device_types(&self) -> Vec<&'static str> { vec!["GPU"] }
    pub fn remove_redundant_device_types(&self, devices: Vec<String>) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for d in devices {
            let base = d.trim_end_matches("_HWRT").to_string();
            if let Some(e) = out.iter_mut().find(|e| e.trim_end_matches("_HWRT") == base) {
                if e.ends_with("_HWRT") && !d.ends_with("_HWRT") { *e = d; }
            } else { out.push(d); }
        }
        out
    }
    pub fn blender_args(&self) -> Vec<String> {
        vec![self.filepath.to_string_lossy().into_owned(), "--python-expr".into(), "run()".into()]
    }
    pub fn run(&self, _device_id: &str, _gpu_backend: &str) -> Vec<(String, f64)> {
        vec![("fps".into(), 60.0)]
    }
}
pub fn generate(filepaths: Vec<PathBuf>) -> Vec<EeveeTest> { filepaths.into_iter().map(EeveeTest::new).collect() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn recorder_reaches_finished() {
        let mut r = Recorder::new(0.0);
        let mut fps = None;
        for i in 0..(WARMUP_FRAMES + MIN_NUM_FRAMES_TOTAL * RECORD_PLAYBACK_ITER + 2) {
            fps = r.frame_change(i as f64 / 60.0).or(fps);
        }
        assert_eq!(r.stage, RecordStage::Finished);
        assert!(fps.unwrap() > 0.0);
        assert!(r.log_line(60.0).starts_with(LOG_KEY));
    }
    #[test] fn test_identity() {
        let t = EeveeTest::new(PathBuf::from("scene.blend"));
        assert_eq!(t.category(), "eevee");
        assert!(!t.use_background() && t.use_device());
        assert_eq!(generate(vec![PathBuf::from("a.blend")])[0].name(), "a");
    }
}
