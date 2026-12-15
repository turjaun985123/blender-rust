//! Rust port of `intern/cycles/hydra/render_pass.cpp`: per-frame execute
//! logic — AOV binding sync, camera/framing, session reset decisions.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/render_pass.cpp";
pub const ORIGINAL_LINES: u32 = 170;
pub const STATUS: &str = "written-partial: session/scene/camera objects and Hydra render-pass state are stand-ins";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AovBinding { pub name: String, pub buffer: Option<String> }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect { pub min_x: i32, pub min_y: i32, pub width: i32, pub height: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Framing { pub valid: bool, pub data_window: Rect, pub display_window: Rect }

/// BufferParams derived from framing on reset.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BufferParams {
    pub full_x: i32, pub full_y: i32, pub full_width: i32, pub full_height: i32,
    pub window_x: i32, pub window_y: i32, pub window_width: i32, pub window_height: i32,
    pub width: i32, pub height: i32,
}
pub fn buffer_params_from_framing(f: &Framing) -> BufferParams {
    BufferParams {
        full_x: f.display_window.min_x, full_y: f.display_window.min_y,
        full_width: f.display_window.width, full_height: f.display_window.height,
        window_x: f.data_window.min_x - f.display_window.min_x,
        window_y: f.data_window.min_y - f.display_window.min_y,
        window_width: f.data_window.width, window_height: f.data_window.height,
        width: f.data_window.width, height: f.data_window.height,
    }
}
/// Invalid framing falls back to the viewport rectangle at origin.
pub fn resolve_framing(framing: Framing, viewport: (f32, f32, f32, f32)) -> Framing {
    if framing.valid { return framing; }
    let rect = Rect { min_x: 0, min_y: 0,
                      width: viewport.2 as i32, height: viewport.3 as i32 };
    Framing { valid: true, data_window: rect, display_window: rect }
}

#[derive(Clone, Debug, Default)]
pub struct HdCyclesRenderPass {
    pub aov_bindings: Vec<AovBinding>,
    pub display_aov: Option<AovBinding>,
    pub display_supported: bool,
    pub last_settings_version: u32,
    pub progress_reset: bool,
    pub output_driver_set: bool,
    pub display_driver_set: bool,
    pub cancelled: bool,
    pub converged: Vec<(String, bool)>,
    pub camera_full_size: (i32, i32),
    pub camera_source: Option<&'static str>, // "prim" or "matrices"
    pub resets: Vec<BufferParams>,
    pub started: bool,
    pub draws: u32,
    pub aov_syncs: u32,
}
impl HdCyclesRenderPass {
    /// Construction resets cancel state and installs output (and, when
    /// supported, display) drivers.
    pub fn new(display_supported: bool) -> Self {
        Self { display_supported, progress_reset: true, output_driver_set: true,
               display_driver_set: display_supported, ..Default::default() }
    }
    pub fn drop_pass(&mut self) { self.cancelled = true; }
    pub fn is_converged(&self) -> bool {
        self.aov_bindings.iter().all(|b| match &b.buffer {
            None => true,
            Some(buf) => self.converged.iter()
                .find(|(n, _)| n == buf).map(|(_, c)| *c).unwrap_or(false),
        })
    }
    fn reset_converged(&mut self) {
        for (_, c) in &mut self.converged { *c = false; }
    }
    pub fn mark_collection_dirty(&mut self) {}

    #[allow(clippy::too_many_arguments)]
    pub fn execute(&mut self, cancelled: bool, scene_lock_available: bool,
                   settings_version: u32, denoise_modified: bool,
                   bindings: Vec<AovBinding>, framing: Framing,
                   viewport: (f32, f32, f32, f32), has_camera_prim: bool,
                   scene_need_reset: bool) {
        if cancelled { return; } // session cannot continue
        if scene_lock_available {
            let bindings_changed = self.aov_bindings != bindings;
            if bindings_changed
                || (settings_version != self.last_settings_version && denoise_modified) {
                self.aov_bindings = bindings.clone();
                self.aov_syncs += 1;
                if self.display_supported {
                    // Display pass follows the first requested color AOV.
                    self.display_aov = match bindings.first() {
                        Some(b) if b.name == "color" && b.buffer.is_some() =>
                            Some(b.clone()),
                        _ => None,
                    };
                }
            }
            let framing = resolve_framing(framing, viewport);
            self.camera_full_size =
                (framing.data_window.width, framing.data_window.height);
            self.camera_source = Some(if has_camera_prim { "prim" } else { "matrices" });
            if scene_need_reset || settings_version != self.last_settings_version {
                self.last_settings_version = settings_version;
                self.reset_converged();
                self.resets.push(buffer_params_from_framing(&framing));
            }
            self.started = true;
        }
        self.draws += 1; // session draw happens even without the lock
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn binding(name: &str) -> AovBinding {
        AovBinding { name: name.into(), buffer: Some(format!("/{name}")) }
    }
    #[test]
    fn execute_syncs_bindings_and_resets_on_settings_change() {
        let mut p = HdCyclesRenderPass::new(true);
        let framing = Framing { valid: true,
            data_window: Rect { min_x: 10, min_y: 5, width: 100, height: 50 },
            display_window: Rect { min_x: 0, min_y: 0, width: 120, height: 60 } };
        p.execute(false, true, 1, false, vec![binding("color")], framing,
                  (0.0, 0.0, 0.0, 0.0), true, false);
        assert_eq!(p.aov_syncs, 1);
        assert!(p.display_aov.is_some());
        assert_eq!(p.resets.len(), 1); // settings version 0 -> 1
        assert_eq!(p.resets[0].window_x, 10);
        assert_eq!(p.camera_full_size, (100, 50));
        // Same bindings/settings: no resync, no reset, still draws.
        p.execute(false, true, 1, false, vec![binding("color")], framing,
                  (0.0, 0.0, 0.0, 0.0), true, false);
        assert_eq!(p.aov_syncs, 1);
        assert_eq!(p.resets.len(), 1);
        assert_eq!(p.draws, 2);
    }
    #[test]
    fn cancelled_and_locked_paths() {
        let mut p = HdCyclesRenderPass::new(false);
        p.execute(true, true, 1, false, vec![], Framing::default(),
                  (0.0, 0.0, 10.0, 10.0), false, false);
        assert_eq!(p.draws, 0);
        p.execute(false, false, 1, false, vec![], Framing::default(),
                  (0.0, 0.0, 10.0, 10.0), false, false);
        assert_eq!(p.draws, 1); // draw without lock
        assert!(!p.started);
        let f = resolve_framing(Framing::default(), (0.0, 0.0, 640.0, 480.0));
        assert_eq!(f.data_window.width, 640);
    }
}
