//! Conversion of `source/blender/render/hydra/final_engine.cc`: final
//! rendering loop — border/resolution computation, AOV registration
//! from render passes, execute-until-converged with progress reporting
//! and periodic render-result updates. The Hydra execute and result
//! buffers are stand-in callbacks; loop and geometry logic are real.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/render/hydra/final_engine.cc";
pub const ORIGINAL_LINES: u32 = 147;
pub const STATUS: &str =
    "written-partial: pxr execute, GfCamera and RenderResult buffers are stand-ins";

pub const RE_USE_GPU_CONTEXT: u32 = 1 << 7;

#[derive(Clone, Copy, Debug)]
pub struct RenderSettings {
    pub xsch: i32,
    pub ysch: i32,
    pub size_percent: i32,
    pub use_border: bool,
    pub border: [f32; 4], // xmin, ymin, xmax, ymax
}
impl Default for RenderSettings {
    fn default() -> Self {
        RenderSettings { xsch: 1920, ysch: 1080, size_percent: 100,
                         use_border: false, border: [0.0, 0.0, 1.0, 1.0] }
    }
}
impl RenderSettings {
    /// Border as (x, y, width, height) fractions; full frame without
    /// the border flag.
    pub fn border_xywh(&self) -> [f32; 4] {
        if self.use_border {
            [self.border[0], self.border[1],
             self.border[2] - self.border[0], self.border[3] - self.border[1]]
        } else {
            [0.0, 0.0, 1.0, 1.0]
        }
    }
    pub fn image_res(&self) -> [i32; 2] {
        [self.xsch * self.size_percent / 100,
         self.ysch * self.size_percent / 100]
    }
    pub fn output_size(&self) -> [i32; 2] {
        let res = self.image_res();
        let border = self.border_xywh();
        [(res[0] as f32 * border[2]) as i32,
         (res[1] as f32 * border[3]) as i32]
    }
}

pub fn format_elapsed(seconds: f64) -> String {
    let total = seconds.max(0.0) as u64;
    format!("{:02}:{:02}:{:02}", total / 3600, (total / 60) % 60, total % 60)
}

#[derive(Clone, Debug, Default)]
pub struct FinalEngine {
    pub aov_tokens: HashMap<String, String>,
    pub added_aovs: Vec<String>,
    pub warnings: Vec<String>,
    pub progress: f32,
    pub stats_title: String,
    pub stats_info: String,
    pub result_updates: u64,
    pub bound: bool,
}
impl FinalEngine {
    pub fn set_render_setting(&mut self, key: &str, string_value: Option<&str>) -> bool {
        if let Some(pass) = key.strip_prefix("aovToken:") {
            if let Some(token) = string_value {
                self.aov_tokens.insert(pass.into(), token.into());
            }
            return true;
        }
        false
    }
    pub fn camera_object(&self, override_id: Option<i64>,
                         scene_camera_id: Option<i64>) -> Option<i64> {
        override_id.or(scene_camera_id)
    }
    pub fn notify_status(&mut self, progress: f32, title: &str, info: &str) {
        self.progress = progress.clamp(0.0, 1.0);
        self.stats_title = title.into();
        self.stats_info = info.into();
    }
    fn add_aov(&mut self, token: &str) {
        if !self.added_aovs.iter().any(|a| a == token) {
            self.added_aovs.push(token.into());
        }
    }
    /// Register AOVs for the layer's passes; unknown passes warn and are
    /// skipped. GPU-context engines always get color + depth.
    pub fn register_pass_aovs(&mut self, pass_names: &[&str], engine_type_flag: u32) {
        for name in pass_names {
            match self.aov_tokens.get(*name).cloned() {
                Some(token) => self.add_aov(&token),
                None => self.warnings.push(format!(
                    "Couldn't find AOV token for render pass: {name}")),
            }
        }
        if engine_type_flag & RE_USE_GPU_CONTEXT != 0 {
            self.add_aov("color");
            self.add_aov("depth");
        }
    }
    /// Copy each mapped pass's AOV into its result buffer.
    pub fn update_render_result(&mut self, pass_names: &[&str],
                                mut read_aov: impl FnMut(&str) -> Option<Vec<f32>>)
                                -> HashMap<String, Vec<f32>> {
        let mut out = HashMap::new();
        for name in pass_names {
            if let Some(token) = self.aov_tokens.get(*name).cloned() {
                if let Some(data) = read_aov(&token) {
                    out.insert(name.to_string(), data);
                }
            }
        }
        self.result_updates += 1;
        out
    }
    /// Execute until converged or broken, updating the result and
    /// reporting status each iteration, with one final update.
    /// `step` returns (percent_done, converged, break_requested).
    pub fn render_loop(&mut self, scene_name: &str, layer_name: &str,
                       pass_names: &[&str],
                       mut step: impl FnMut(&mut Self) -> (f32, bool, bool),
                       mut read_aov: impl FnMut(&str) -> Option<Vec<f32>>)
                       -> HashMap<String, Vec<f32>> {
        self.bound = true;
        let mut iterations = 0u64;
        loop {
            let (percent_done, converged, break_requested) = step(self);
            iterations += 1;
            if break_requested { break; }
            self.notify_status(percent_done / 100.0,
                &format!("{scene_name}: {layer_name}"),
                &format!("Render Time: {} | Done: {}%",
                         format_elapsed(iterations as f64),
                         percent_done as i32));
            if converged { break; }
            self.update_render_result(pass_names, &mut read_aov);
        }
        let result = self.update_render_result(pass_names, &mut read_aov);
        self.bound = false;
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn border_and_resolution() {
        let s = RenderSettings { xsch: 2000, ysch: 1000, size_percent: 50,
            use_border: true, border: [0.25, 0.0, 0.75, 1.0] };
        assert_eq!(s.image_res(), [1000, 500]);
        assert_eq!(s.output_size(), [500, 500]);
        assert_eq!(RenderSettings::default().border_xywh(), [0.0, 0.0, 1.0, 1.0]);
    }
    #[test]
    fn aov_registration_warns_and_forces_gpu_aovs() {
        let mut e = FinalEngine::default();
        e.set_render_setting("aovToken:Combined", Some("color"));
        e.register_pass_aovs(&["Combined", "Depth"], RE_USE_GPU_CONTEXT);
        assert_eq!(e.added_aovs, ["color", "depth"]);
        assert_eq!(e.warnings.len(), 1);
    }
    #[test]
    fn loop_until_converged_updates_result() {
        let mut e = FinalEngine::default();
        e.set_render_setting("aovToken:Combined", Some("color"));
        let mut n = 0;
        let out = e.render_loop("Scene", "ViewLayer", &["Combined"],
            |_| { n += 1; (n as f32 * 50.0, n >= 2, false) },
            |token| if token == "color" { Some(vec![1.0; 4]) } else { None });
        assert_eq!(out["Combined"].len(), 4);
        assert_eq!(e.result_updates, 2); // one in-loop, one final
        assert!(!e.bound);
        assert!(e.stats_info.contains("Done: 100%"));
    }
    #[test]
    fn break_stops_immediately() {
        let mut e = FinalEngine::default();
        e.render_loop("S", "L", &[], |_| (0.0, false, true), |_| None);
        assert_eq!(e.result_updates, 1); // final update only
    }
}
