//! Rust equivalent of upstream `intern/cycles/session/session.cpp`.
//! Session control loop: delayed reset, tile advance, cache eviction,
//! pause/cancel, progress/status and time-limit handling.
pub const ORIGINAL_PATH: &str = "intern/cycles/session/session.cpp";
pub const ORIGINAL_LINES: u32 = 815;
pub const STATUS: &str = "written-partial: render thread/device/path-tracer replaced by synchronous work callback; render scheduler simplified to sample-range work";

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
pub struct CacheEviction {
    pub background: bool, pub navigating: bool,
    pub tile_count: i32, pub last_activity: f64, pub was_navigating: bool,
}
impl CacheEviction {
    pub fn new(background: bool) -> Self {
        Self { background, ..Default::default() }
    }
    pub fn need_eviction(&mut self, idle: bool, switched: bool, now: f64) -> bool {
        if self.background {
            if idle || !switched { return false; }
            self.tile_count += 1;
            return self.tile_count >= 2;
        }
        if self.navigating { self.last_activity = 0.0; }
        else if self.was_navigating { self.last_activity = now; }
        self.was_navigating = self.navigating;
        if !idle { self.last_activity = now; return false; }
        if self.wait_time(idle, now) != Duration::ZERO { return false; }
        self.last_activity = 0.0;
        true
    }
    pub fn wait_time(&self, idle: bool, now: f64) -> Duration {
        if !idle || self.background || self.last_activity == 0.0 || self.was_navigating {
            return Duration::MAX;
        }
        let remaining = 2.0 - (now - self.last_activity);
        Duration::from_millis((remaining.max(0.0) * 1000.0) as u64)
    }
}
/// Tile scheduling subset used by the session loop.
#[derive(Debug, Default)]
pub struct TileScheduler {
    pub num_tiles: i32, pub next_index: i32, pub tile_size: Int2,
    pub width: i32, pub height: i32,
}
impl TileScheduler {
    pub fn reset(&mut self, width: i32, height: i32, tile_size: Int2) {
        self.width = width; self.height = height; self.tile_size = tile_size;
        let nx = if tile_size.x > 0 { (width + tile_size.x - 1) / tile_size.x } else { 0 };
        let ny = if tile_size.y > 0 { (height + tile_size.y - 1) / tile_size.y } else { 0 };
        self.num_tiles = nx * ny;
        self.next_index = 0;
    }
    pub fn next(&mut self) -> bool {
        if self.next_index >= self.num_tiles { return false; }
        self.next_index += 1;
        true
    }
    pub fn done(&self) -> bool { self.next_index >= self.num_tiles }
}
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
    pub tiles: TileScheduler,
    pub eviction: CacheEviction,
    pub scene_updates: i32,
    pub draws: i32,
    pub quick_cancel: bool,
}
impl Session {
    pub fn new(params: SessionParams) -> Self {
        let eviction = CacheEviction::new(params.background);
        Self { params, eviction, ..Default::default() }
    }
    pub fn start(&mut self) {
        self.thread_state = SessionThreadState::Render;
        self.progress.start_time = Some(std::time::Instant::now());
        self.progress.set_status("Waiting for render to start");
    }
    pub fn cancel(&mut self, quick: bool) {
        self.quick_cancel = quick;
        self.progress.set_cancel("Exiting");
        self.pause = false;
        self.thread_state = SessionThreadState::End;
    }
    pub fn draw(&mut self) { self.draws += 1; }
    pub fn wait(&mut self) {
        if self.thread_state == SessionThreadState::Render {
            self.thread_state = SessionThreadState::Wait;
        }
    }
    pub fn ready_to_reset(&self) -> bool {
        self.thread_state != SessionThreadState::Render || self.pause
    }
    pub fn reset(&mut self, session_params: SessionParams, buffer_params: BufferParams) {
        self.delayed_reset = Some((session_params, buffer_params));
        self.new_work_added = true;
    }
    pub fn set_pause(&mut self, pause: bool) { self.pause = pause; }
    pub fn set_navigating(&mut self, navigating: bool) {
        self.navigating = navigating;
        self.eviction.navigating = navigating;
    }
    pub fn set_samples(&mut self, samples: i32) {
        self.params.samples = samples;
        self.progress.total_samples = samples;
    }
    pub fn set_time_limit(&mut self, limit: f64) { self.params.time_limit = limit; }
    pub fn get_effective_tile_size(&self) -> Int2 {
        if !self.params.use_auto_tile || self.params.background {
            let size = self.params.tile_size;
            return Int2::new(size, size);
        }
        // Auto tile: whole frame for viewport-sized buffers.
        Int2::new(self.buffer_params.width.max(1), self.buffer_params.height.max(1))
    }
    pub fn delayed_reset_buffer_params(&mut self) -> bool {
        if let Some((session_params, buffer_params)) = self.delayed_reset.take() {
            self.params = session_params;
            self.buffer_params = buffer_params;
            self.update_buffers_for_params();
            self.progress.reset_sample();
            self.progress.finished_tiles = 0;
            true
        } else { false }
    }
    pub fn update_buffers_for_params(&mut self) {
        let tile_size = self.get_effective_tile_size();
        self.tiles.reset(self.buffer_params.width, self.buffer_params.height, tile_size);
        self.progress.total_tiles = self.tiles.num_tiles;
    }
    pub fn update_scene(&mut self, _reset_samples: bool) -> bool {
        self.scene_updates += 1;
        true
    }
    pub fn get_progress(&self) -> f32 {
        if self.params.samples <= 0 { return 0.0; }
        let tile_fraction = if self.progress.total_tiles > 0 {
            self.progress.finished_tiles as f32 / self.progress.total_tiles as f32
        } else { 0.0 };
        let sample_fraction =
            self.progress.rendered_samples as f32 / self.params.samples as f32;
        (tile_fraction + sample_fraction / self.progress.total_tiles.max(1) as f32)
            .clamp(0.0, 1.0)
    }
    pub fn get_estimated_remaining_time(&self) -> f64 {
        let progress = self.get_progress() as f64;
        if progress <= 0.0 || progress >= 1.0 { return 0.0; }
        self.progress.elapsed() * (1.0 - progress) / progress
    }
    pub fn update_status_time(&mut self, show_pause: bool, show_done: bool) {
        let status = if self.progress.get_cancel() {
            self.progress.cancel_message.clone()
        } else if show_done {
            "Finished".to_string()
        } else if show_pause || self.pause {
            "Paused".to_string()
        } else if self.progress.total_samples > 0 {
            format!("Rendered {}/{} samples",
                    self.progress.rendered_samples, self.progress.total_samples)
        } else {
            "Rendering".to_string()
        };
        self.progress.set_status(&status);
    }
    pub fn device_free(&mut self) { self.device_freed = true; }
    pub fn collect_statistics(&self) -> Vec<(String, f64)> {
        vec![
            ("render_time".into(), self.progress.elapsed()),
            ("samples".into(), self.progress.rendered_samples as f64),
            ("tiles".into(), self.progress.finished_tiles as f64),
            ("scene_updates".into(), self.scene_updates as f64),
        ]
    }
    pub fn process_full_buffer_from_disk(&mut self, filename: &str) {
        self.full_buffer_written.push(filename.to_string());
    }
    pub fn is_session_thread_rendering(&self) -> bool {
        self.thread_state == SessionThreadState::Render
    }
    /// One iteration of update-for-next-work: delayed reset, tile advance,
    /// eviction check, scene update. Returns work for the path tracer.
    pub fn run_update_for_next_iteration(&mut self, now: f64) -> RenderWork {
        let reset = self.delayed_reset_buffer_params();
        let mut switched = false;
        if reset {
            switched = self.tiles.next();
        }
        if self.tiles.done() && self.progress.finished_tiles >= self.tiles.num_tiles {
            let _ = self.eviction.need_eviction(true, switched, now);
            return RenderWork::none();
        }
        let _ = self.eviction.need_eviction(false, switched, now);
        self.update_scene(reset);
        let remaining = self.params.samples - self.progress.rendered_samples;
        if remaining <= 0 && !self.tiles.done() {
            self.progress.add_finished_tile();
            self.progress.reset_sample();
            if self.tiles.next() {
                return self.run_update_for_next_iteration(now);
            }
            return RenderWork::none();
        }
        if remaining <= 0 { return RenderWork::none(); }
        RenderWork { has_work: true, resolution_divider: 1.0,
            sample_range: (self.progress.rendered_samples,
                           self.progress.rendered_samples + remaining),
            denoise: false }
    }
    /// Synchronous main loop: `render` executes one work chunk and returns
    /// samples rendered. Honors pause/cancel between chunks.
    pub fn run_main_render_loop(&mut self, render: &mut dyn FnMut(&RenderWork) -> i32) {
        self.start();
        loop {
            if self.progress.get_cancel() { break; }
            if self.pause {
                self.update_status_time(true, false);
                break;
            }
            let work = self.run_update_for_next_iteration(now_seconds());
            if !work.has_work { break; }
            let rendered = render(&work);
            self.progress.rendered_samples += rendered.max(0);
            self.update_status_time(false, false);
            if self.params.time_limit > 0.0
                && self.progress.elapsed() > self.params.time_limit {
                break;
            }
        }
        if self.progress.get_cancel() {
            self.progress.set_status(&self.progress.cancel_message.clone());
        } else if !self.pause {
            self.update_status_time(false, true);
        }
        self.thread_state = SessionThreadState::Wait;
    }
    pub fn thread_run(&mut self, render: &mut dyn FnMut(&RenderWork) -> i32) {
        self.run_main_render_loop(render);
    }
}
pub fn now_seconds() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64()).unwrap_or(0.0)
}
pub fn status_append(status: &str, suffix: &str) -> String {
    if status.is_empty() { suffix.to_string() }
    else { format!("{} | {}", status, suffix) }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn render_loop_completes_tiles() {
        let mut params = SessionParams::default();
        params.samples = 4; params.background = true;
        params.use_auto_tile = false; params.tile_size = 64;
        let mut session = Session::new(params);
        session.reset(session.params.clone(), BufferParams {
            width: 128, height: 64, full_width: 128, full_height: 64,
            pass_stride: 4, ..Default::default() });
        let mut chunks = 0;
        session.run_main_render_loop(&mut |work| {
            chunks += 1;
            work.sample_range.1 - work.sample_range.0
        });
        assert_eq!(chunks, 2); // two tiles
        assert_eq!(session.progress.status, "Finished");
        assert_eq!(session.progress.finished_tiles, 2);
    }
    #[test] fn cancel_and_pause() {
        let mut session = Session::new(SessionParams::default());
        session.set_pause(true);
        session.run_main_render_loop(&mut |_| 1);
        assert_eq!(session.progress.status, "Paused");
        session.cancel(true);
        assert!(session.progress.get_cancel());
        assert!(session.quick_cancel);
    }
    #[test] fn effective_tile_size() {
        let mut session = Session::new(SessionParams::default());
        session.buffer_params.width = 800;
        session.buffer_params.height = 600;
        assert_eq!(session.get_effective_tile_size(), Int2::new(800, 600));
        session.params.background = true;
        assert_eq!(session.get_effective_tile_size(), Int2::new(2048, 2048));
    }
}
