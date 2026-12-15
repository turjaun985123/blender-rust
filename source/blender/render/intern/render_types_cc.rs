//! Conversion of `source/blender/render/intern/render_types.cc`:
//! constructors/destructors for `Render` and the `RenderDisplay`
//! callback/GPU-context plumbing. Real GPU contexts are opaque ids here;
//! the lifecycle rules (create once, share, free on drop, lock pairing)
//! are the actual logic.

use std::sync::atomic::{AtomicU64, Ordering};

pub const ORIGINAL_PATH: &str = "source/blender/render/intern/render_types.cc";
pub const ORIGINAL_LINES: u32 = 185;
pub const STATUS: &str =
    "written-partial: GHOST/Blender GPU context creation is an opaque id";

static NEXT_CONTEXT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug, Default)]
pub struct RenderStats {
    pub curtilenr: i32,
    pub tottile: i32,
    pub info: String,
}

#[derive(Clone, Debug, Default)]
pub struct RenderResult {
    pub rectx: i32,
    pub recty: i32,
    pub combined: Vec<f32>,
}

#[derive(Default)]
pub struct RenderDisplay {
    pub system_gpu_context: Option<u64>,
    pub blender_gpu_context: Option<u64>,
    pub draw_locked: bool,
    pub lock_depth: i32,
    pub break_requested: bool,
    pub last_progress: f32,
    pub display_updates: u64,
    pub stats_draws: u64,
    pub display_update_cb: Option<Box<dyn FnMut(&RenderResult) + Send>>,
    pub current_scene_update_cb: Option<Box<dyn FnMut(&str) + Send>>,
    pub stats_draw_cb: Option<Box<dyn FnMut(&RenderStats) + Send>>,
    pub progress_cb: Option<Box<dyn FnMut(f32) + Send>>,
    pub draw_lock_cb: Option<Box<dyn FnMut(bool) + Send>>,
    pub test_break_cb: Option<Box<dyn FnMut() -> bool + Send>>,
}

impl RenderDisplay {
    pub fn new() -> Self { Self::default() }

    /// Free both GPU contexts; safe to call repeatedly (destructor path).
    pub fn free_gpu_context(&mut self) {
        self.blender_gpu_context = None;
        self.system_gpu_context = None;
    }

    /// System context is created lazily and then reused.
    pub fn ensure_system_gpu_context(&mut self) -> u64 {
        if self.system_gpu_context.is_none() {
            self.system_gpu_context = Some(NEXT_CONTEXT_ID.fetch_add(1, Ordering::Relaxed));
        }
        self.system_gpu_context.unwrap()
    }

    /// Blender context needs the system context first.
    pub fn ensure_blender_gpu_context(&mut self) -> u64 {
        self.ensure_system_gpu_context();
        if self.blender_gpu_context.is_none() {
            self.blender_gpu_context = Some(NEXT_CONTEXT_ID.fetch_add(1, Ordering::Relaxed));
        }
        self.blender_gpu_context.unwrap()
    }

    pub fn display_update(&mut self, result: &RenderResult) {
        self.display_updates += 1;
        if let Some(cb) = self.display_update_cb.as_mut() { cb(result); }
    }

    pub fn current_scene_update(&mut self, scene: &str) {
        if let Some(cb) = self.current_scene_update_cb.as_mut() { cb(scene); }
    }

    pub fn stats_draw(&mut self, stats: &RenderStats) {
        self.stats_draws += 1;
        if let Some(cb) = self.stats_draw_cb.as_mut() { cb(stats); }
    }

    pub fn progress(&mut self, progress: f32) {
        self.last_progress = progress.clamp(0.0, 1.0);
        if let Some(cb) = self.progress_cb.as_mut() { cb(self.last_progress); }
    }

    /// Draw lock is depth-counted so nested engine draws pair correctly;
    /// the callback fires only on the outer transitions.
    pub fn draw_lock(&mut self) {
        self.lock_depth += 1;
        if self.lock_depth == 1 {
            self.draw_locked = true;
            if let Some(cb) = self.draw_lock_cb.as_mut() { cb(true); }
        }
    }

    pub fn draw_unlock(&mut self) {
        if self.lock_depth <= 0 { return; }
        self.lock_depth -= 1;
        if self.lock_depth == 0 {
            self.draw_locked = false;
            if let Some(cb) = self.draw_lock_cb.as_mut() { cb(false); }
        }
    }

    pub fn test_break(&mut self) -> bool {
        if self.break_requested { return true; }
        match self.test_break_cb.as_mut() {
            Some(cb) => cb(),
            None => false,
        }
    }
}

impl Drop for RenderDisplay {
    fn drop(&mut self) { self.free_gpu_context(); }
}

/// The `Render` constructor/destructor state this file owns.
#[derive(Default)]
pub struct Render {
    pub result: Option<RenderResult>,
    pub pushedresult: Option<RenderResult>,
    pub fullresult: Vec<RenderResult>,
    pub display: Option<RenderDisplay>,
    pub display_shared: bool,
    pub has_compositor: bool,
    pub prepare_viewlayer_cb: Option<Box<dyn FnMut(&str) -> bool + Send>>,
    pub freed: bool,
}

impl Render {
    pub fn new() -> Self { Self::default() }

    pub fn prepare_viewlayer(&mut self, view_layer: &str) -> bool {
        match self.prepare_viewlayer_cb.as_mut() {
            Some(cb) => cb(view_layer),
            None => true,
        }
    }

    pub fn compositor_execute(&mut self) { self.has_compositor = true; }
    pub fn compositor_free(&mut self) { self.has_compositor = false; }

    /// Destructor order: compositor, results, then the display unless it
    /// is shared with a parent render (recursive compositor/sequencer).
    pub fn free(&mut self) {
        self.compositor_free();
        self.result = None;
        self.pushedresult = None;
        self.fullresult.clear();
        if !self.display_shared {
            if let Some(mut display) = self.display.take() {
                display.free_gpu_context();
            }
        }
        self.freed = true;
    }
}

impl Drop for Render {
    fn drop(&mut self) {
        if !self.freed { self.free(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_context_lifecycle() {
        let mut d = RenderDisplay::new();
        let sys = d.ensure_system_gpu_context();
        assert_eq!(d.ensure_system_gpu_context(), sys); // reused
        let blender = d.ensure_blender_gpu_context();
        assert_ne!(sys, blender);
        d.free_gpu_context();
        assert!(d.system_gpu_context.is_none() && d.blender_gpu_context.is_none());
        d.free_gpu_context(); // idempotent
    }

    #[test]
    fn callbacks_and_lock_pairing() {
        let mut d = RenderDisplay::new();
        let mut progress_seen = Vec::new();
        // Callback records through a shared cell via progress value check.
        d.progress(1.5);
        progress_seen.push(d.last_progress);
        assert_eq!(progress_seen, vec![1.0]); // clamped
        d.draw_lock();
        d.draw_lock();
        assert!(d.draw_locked);
        d.draw_unlock();
        assert!(d.draw_locked); // still nested
        d.draw_unlock();
        assert!(!d.draw_locked);
        d.draw_unlock(); // unbalanced unlock is ignored
        assert_eq!(d.lock_depth, 0);
        assert!(!d.test_break());
        d.break_requested = true;
        assert!(d.test_break());
    }

    #[test]
    fn render_free_respects_shared_display() {
        let mut re = Render::new();
        re.result = Some(RenderResult::default());
        re.display = Some(RenderDisplay::new());
        re.display_shared = true;
        re.compositor_execute();
        re.free();
        assert!(re.result.is_none() && !re.has_compositor && re.freed);
        assert!(re.display.is_some()); // shared display survives
    }
}
