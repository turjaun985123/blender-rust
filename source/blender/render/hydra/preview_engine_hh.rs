//! Conversion of `source/blender/render/hydra/preview_engine.hh`:
//! PreviewEngine — FinalEngine whose status notifications are silenced
//! (material previews must not spam render stats).

pub const ORIGINAL_PATH: &str = "source/blender/render/hydra/preview_engine.hh";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str =
    "written-partial: FinalEngine base is a stand-in";

#[derive(Clone, Debug, Default)]
pub struct PreviewEngineState {
    pub render_delegate_name: String,
    /// Notifications received and deliberately dropped.
    pub suppressed_notifications: u64,
}
impl PreviewEngineState {
    pub fn new(render_delegate_name: &str) -> Self {
        PreviewEngineState { render_delegate_name: render_delegate_name.into(),
                             suppressed_notifications: 0 }
    }
    pub fn notify_status(&mut self, _progress: f32, _title: &str, _info: &str) {
        self.suppressed_notifications += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notifications_are_suppressed() {
        let mut e = PreviewEngineState::new("HdStormRendererPlugin");
        e.notify_status(0.5, "Preview", "Done: 50%");
        assert_eq!(e.suppressed_notifications, 1);
    }
}
