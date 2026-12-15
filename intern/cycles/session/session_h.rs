//! Rust equivalent of upstream `intern/cycles/session/session.h`.
//! Session parameters and session declarations (implementation in session_cpp).
pub const ORIGINAL_PATH: &str = "intern/cycles/session/session.h";
pub const ORIGINAL_LINES: u32 = 259;
pub const STATUS: &str = "written-partial: device/scene/path-trace types are stand-ins";

use std::time::Duration;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShadingSystem { #[default] Svm, Osl }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceInfo { pub name: String, pub kind: String }
impl Default for DeviceInfo {
    fn default() -> Self { Self { name: "CPU".into(), kind: "CPU".into() } }
}
#[derive(Clone, Debug, PartialEq)]
pub struct SessionParams {
    pub device: DeviceInfo, pub denoise_device: DeviceInfo,
    pub headless: bool, pub background: bool,
    pub samples: i32, pub use_sample_subset: bool,
    pub sample_subset_offset: i32, pub sample_subset_length: i32,
    pub pixel_size: i32, pub threads: i32, pub time_limit: f64,
    pub use_profiling: bool, pub use_auto_tile: bool, pub tile_size: i32,
    pub use_resolution_divider: bool, pub shading_system: ShadingSystem,
    pub temp_dir: String,
}
impl Default for SessionParams {
    fn default() -> Self { Self {
        device: DeviceInfo::default(), denoise_device: DeviceInfo::default(),
        headless: false, background: false, samples: 1024,
        use_sample_subset: false, sample_subset_offset: 0, sample_subset_length: 1024,
        pixel_size: 1, threads: 0, time_limit: 0.0, use_profiling: false,
        use_auto_tile: true, tile_size: 2048, use_resolution_divider: true,
        shading_system: ShadingSystem::Svm, temp_dir: String::new() } }
}
impl SessionParams {
    /// Changes that require recreating the session.
    pub fn modified(&self, o: &SessionParams) -> bool {
        !(self.device == o.device && self.headless == o.headless
            && self.background == o.background && self.pixel_size == o.pixel_size
            && self.threads == o.threads && self.use_profiling == o.use_profiling
            && self.use_auto_tile == o.use_auto_tile && self.tile_size == o.tile_size
            && self.use_resolution_divider == o.use_resolution_divider
            && self.shading_system == o.shading_system)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Int2 { pub x: i32, pub y: i32 }
impl Int2 { pub fn new(x: i32, y: i32) -> Self { Self { x, y } } }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BufferParams {
    pub width: i32, pub height: i32, pub full_x: i32, pub full_y: i32,
    pub full_width: i32, pub full_height: i32, pub pass_stride: i32,
}
#[derive(Clone, Debug, Default)]
pub struct Progress {
    pub status: String, pub substatus: String,
    pub cancel: bool, pub cancel_message: String, pub error: String,
    pub rendered_samples: i32, pub total_samples: i32,
    pub start_time: Option<std::time::Instant>,
    pub finished_tiles: i32, pub total_tiles: i32,
}
impl Progress {
    pub fn set_status(&mut self, s: &str) { self.status = s.into(); }
    pub fn set_cancel(&mut self, msg: &str) {
        self.cancel = true; self.cancel_message = msg.into();
    }
    pub fn get_cancel(&self) -> bool { self.cancel }
    pub fn set_error(&mut self, e: &str) { self.error = e.into(); }
    pub fn reset_sample(&mut self) { self.rendered_samples = 0; }
    pub fn add_finished_tile(&mut self) { self.finished_tiles += 1; }
    pub fn elapsed(&self) -> f64 {
        self.start_time.map(|t| t.elapsed().as_secs_f64()).unwrap_or(0.0)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RenderWork {
    pub has_work: bool, pub resolution_divider: f32,
    pub sample_range: (i32, i32), pub denoise: bool,
}
impl RenderWork {
    pub fn none() -> Self { Self { resolution_divider: 1.0, ..Default::default() } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SessionThreadState { #[default] Wait, Render, End }

#[derive(Debug, Default)]
pub struct Session {
    pub params: SessionParams,
    pub progress: Progress,
    pub buffer_params: BufferParams,
    pub pause: bool, pub navigating: bool,
    pub thread_state: SessionThreadState,
    pub new_work_added: bool,
    pub delayed_reset: Option<(SessionParams, BufferParams)>,
    pub full_buffer_written: Vec<String>,
    pub device_freed: bool,
}
impl Session {
    pub fn new(params: SessionParams) -> Self {
        Self { params, ..Default::default() }
    }
    pub fn denoise_device_name(&self) -> &str {
        if self.params.denoise_device.name.is_empty() { &self.params.device.name }
        else { &self.params.denoise_device.name }
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn param_defaults_and_modified() {
        let p = SessionParams::default();
        assert_eq!(p.samples, 1024);
        assert_eq!(p.tile_size, 2048);
        assert!(p.use_auto_tile && p.use_resolution_divider);
        let mut q = p.clone(); q.samples = 16;
        assert!(!p.modified(&q), "samples handled without recreation");
        q.tile_size = 512;
        assert!(p.modified(&q));
    }
}
