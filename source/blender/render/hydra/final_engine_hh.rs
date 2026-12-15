//! Conversion of `source/blender/render/hydra/final_engine.hh`: the
//! FinalEngine class — Engine specialised for final rendering, with its
//! render-pass-name -> AOV-token map.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/render/hydra/final_engine.hh";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str =
    "written-partial: Engine base and pxr tokens are stand-ins";

/// AOV token names the final engine always knows.
pub const AOV_COLOR: &str = "color";
pub const AOV_DEPTH: &str = "depth";

#[derive(Clone, Debug, Default)]
pub struct FinalEngineState {
    pub render_delegate_name: String,
    /// Render pass name -> Hydra AOV token, filled via
    /// `aovToken:<pass>` render settings.
    pub aov_tokens: HashMap<String, String>,
    pub progress: f32,
    pub stats_title: String,
    pub stats_info: String,
}
impl FinalEngineState {
    pub fn new(render_delegate_name: &str) -> Self {
        FinalEngineState { render_delegate_name: render_delegate_name.into(),
                           ..Default::default() }
    }
    /// Returns true when the setting was an AOV-token mapping (consumed
    /// here rather than forwarded to the render delegate).
    pub fn set_render_setting(&mut self, key: &str, string_value: Option<&str>) -> bool {
        if let Some(pass) = key.strip_prefix("aovToken:") {
            if let Some(token) = string_value {
                self.aov_tokens.insert(pass.into(), token.into());
            }
            return true;
        }
        false
    }
    pub fn aov_token_for_pass(&self, pass_name: &str) -> Option<&str> {
        self.aov_tokens.get(pass_name).map(|s| s.as_str())
    }
    pub fn notify_status(&mut self, progress: f32, title: &str, info: &str) {
        self.progress = progress.clamp(0.0, 1.0);
        self.stats_title = title.into();
        self.stats_info = info.into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aov_token_settings_are_consumed() {
        let mut e = FinalEngineState::new("HdStormRendererPlugin");
        assert!(e.set_render_setting("aovToken:Combined", Some("color")));
        assert_eq!(e.aov_token_for_pass("Combined"), Some("color"));
        assert!(!e.set_render_setting("samples", None));
        e.notify_status(1.4, "Scene: ViewLayer", "Done: 100%");
        assert_eq!(e.progress, 1.0);
    }
}
