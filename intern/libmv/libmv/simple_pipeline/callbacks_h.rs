//! Rust port of upstream Blender file `intern/libmv/libmv/simple_pipeline/callbacks.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! Self-contained: stand-in types and helpers are reproduced per file,
//! following the libmv batch convention.

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/simple_pipeline/callbacks.h";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";
/// Progress callback interface (upstream abstract ProgressUpdateCallback).
pub trait ProgressUpdateCallback {
    fn invoke(&mut self, progress: f64, message: &str);
}
/// Closure-backed callback.
pub struct FnProgressCallback<F: FnMut(f64, &str)> { pub f: F }
impl<F: FnMut(f64, &str)> ProgressUpdateCallback for FnProgressCallback<F> {
    fn invoke(&mut self, progress: f64, message: &str) {
        (self.f)(progress, message);
    }
}
/// No-op callback.
pub struct NullProgressCallback;
impl ProgressUpdateCallback for NullProgressCallback {
    fn invoke(&mut self, _progress: f64, _message: &str) {}
}
/// Records (progress, message) pairs, useful for tests/UI polling.
#[derive(Default)]
pub struct RecordingProgressCallback {
    pub events: Vec<(f64, String)>,
}
impl ProgressUpdateCallback for RecordingProgressCallback {
    fn invoke(&mut self, progress: f64, message: &str) {
        self.events.push((progress, message.to_string()));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn recording() {
        let mut cb = RecordingProgressCallback::default();
        cb.invoke(0.5, "half");
        cb.invoke(1.0, "done");
        assert_eq!(cb.events.len(), 2);
        assert_eq!(cb.events[1].1, "done");
    }
    #[test] fn closure_callback() {
        let mut seen = Vec::new();
        {
            let mut cb = FnProgressCallback { f: |p: f64, _m: &str| seen.push(p) };
            cb.invoke(0.25, "");
        }
        assert_eq!(seen, vec![0.25]);
    }
}
