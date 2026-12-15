//! Video Sequencer playback and render performance tests.
//! Rust conversion of upstream Blender `tests/performance/tests/vse.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/performance/tests/vse.py";
pub const ORIGINAL_LINES: u32 = 160;
pub const STATUS: &str = "written-partial: bpy VSE playback/render execution is a stand-in";


use std::path::PathBuf;
pub const LOG_KEY: &str = "VSE_PLAYBACK_PERFORMANCE: ";
#[derive(Clone, Debug, Default)]
pub struct PlaybackRecorder { pub frames: usize, pub started: bool, pub finished: bool }
impl PlaybackRecorder {
    pub fn start(&mut self) { self.started = true; }
    pub fn frame_change_handler(&mut self) { if self.started && !self.finished { self.frames += 1; } }
    pub fn finish(&mut self) { self.finished = true; }
    pub fn watchdog(&self, elapsed: f64, timeout: f64) -> bool { elapsed > timeout }
    pub fn fps(&self, elapsed: f64) -> f64 { if elapsed > 0.0 { self.frames as f64 / elapsed } else { 1.0 } }
    pub fn log_line(&self, elapsed: f64) -> String { format!("{LOG_KEY}{}", self.fps(elapsed)) }
}
pub fn run_playback(frames: usize, elapsed: f64) -> Vec<(String,f64)> {
    let mut r = PlaybackRecorder::default(); r.start();
    for _ in 0..frames { r.frame_change_handler(); }
    r.finish();
    vec![("fps".into(), r.fps(elapsed))]
}
pub fn run_render(elapsed: f64) -> Vec<(String,f64)> { vec![("time".into(), elapsed)] }
#[derive(Clone, Debug)]
pub struct VseTest { pub filepath: PathBuf, pub playback: bool }
impl VseTest {
    pub fn new(filepath: PathBuf, playback: bool) -> Self { Self { filepath, playback } }
    pub fn name(&self) -> String {
        let stem = self.filepath.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        format!("{stem}_{}", if self.playback { "playback" } else { "render" })
    }
    pub fn category(&self) -> &'static str { "vse" }
    pub fn use_device(&self) -> bool { true }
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
    pub fn use_background(&self) -> bool { !self.playback }
    pub fn run(&self, _d: &str, _g: &str) -> Vec<(String,f64)> {
        if self.playback { run_playback(250, 10.0) } else { run_render(1.0) }
    }
}
pub fn generate(filepaths: Vec<PathBuf>) -> Vec<VseTest> {
    filepaths.into_iter().flat_map(|p| [VseTest::new(p.clone(), true), VseTest::new(p, false)]).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn generate_playback_and_render() {
        let tests = generate(vec![PathBuf::from("edit.blend")]);
        assert_eq!(tests.len(), 2);
        assert_eq!(tests[0].name(), "edit_playback"); assert!(!tests[0].use_background());
        assert_eq!(tests[1].name(), "edit_render"); assert!(tests[1].use_background());
        assert_eq!(tests[0].category(), "vse");
    }
    #[test] fn recorder() {
        let mut r = PlaybackRecorder::default(); r.start();
        for _ in 0..120 { r.frame_change_handler(); }
        assert_eq!(r.fps(2.0), 60.0);
        assert!(r.log_line(2.0).starts_with(LOG_KEY));
    }
}
