//! Scene FPS averaging over a ring buffer of frame timestamps.
//!
//! Original: `source/blender/editors/scene/scene_fps.cc` (128 lines, upstream commit 7d892b4e).
//! Self-contained Rust re-implementation over stand-in types; no upstream
//! code copied. Host integration (DNA/RNA/window-manager/GPU) is modelled
//! by the plain data types below so the logic is testable in isolation.

pub const ORIGINAL_PATH: &str = "source/blender/editors/scene/scene_fps.cc";
pub const ORIGINAL_LINES: u32 = 128;
pub const STATUS: &str = "written";

/// Ring buffer of recent frame timestamps. FPS is
/// `(samples - 1) / (newest - oldest)`; timestamps avoid the bias of
/// averaging per-sample rates.
#[derive(Clone, Debug, PartialEq)]
pub struct ScreenFrameRateInfo { pub fps_target_is_fractional: bool, pub fps_target: f32,
    pub fps_average: f32, pub times_index: usize, pub times: Vec<f64>, pub times_num_set: usize }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneFpsState { pub fps_average: f32, pub fps_target: f32,
    pub fps_target_is_fractional: bool }
#[derive(Clone, Debug, Default)]
pub struct FpsScene { pub fps_info: Option<ScreenFrameRateInfo>, pub frames_per_second: f64 }
pub fn ed_scene_fps_average_clear(scene: &mut FpsScene) { scene.fps_info = None; }
/// Record a timestamp, resetting when target FPS or sample count changes.
/// Averaging intervals needs samples+1 timestamps.
pub fn ed_scene_fps_average_accumulate(scene: &mut FpsScene, fps_samples: i16, ltime: f64) {
    let fps_target = scene.frames_per_second as f32;
    let times_num = (if fps_samples > 0 { fps_samples as usize }
                     else { (fps_target.ceil() as usize).max(1) }) + 1;
    if let Some(info) = &scene.fps_info {
        if info.fps_target != fps_target || info.times.len() != times_num { scene.fps_info = None; }
    }
    let info = scene.fps_info.get_or_insert_with(|| {
        let fractional = fps_target.round() != (fps_target * 100.0).round() / 100.0;
        ScreenFrameRateInfo{fps_target_is_fractional:fractional,fps_target,fps_average:-1.0,
            times_index:0,times:vec![0.0;times_num],times_num_set:0}
    });
    let index = info.times_index;
    info.times[index] = ltime;
    info.times_index = (index + 1) % info.times.len();
    if info.times_num_set < info.times.len() { info.times_num_set += 1; }
    info.fps_average = -1.0;
}
/// `None` until at least two timestamps define an interval.
pub fn ed_scene_fps_average_calc(scene: &mut FpsScene) -> Option<SceneFpsState> {
    let info = scene.fps_info.as_mut()?;
    if info.times_num_set < 2 { return None; }
    if info.fps_average == -1.0 {
        let n = info.times.len();
        let newest = (info.times_index + n - 1) % n;
        let oldest = if info.times_num_set < n { 0 } else { info.times_index };
        let delta = info.times[newest] - info.times[oldest];
        debug_assert!(delta >= 0.0);
        info.fps_average = if delta > 0.0 { ((info.times_num_set - 1) as f64 / delta) as f32 } else { 0.0 };
    }
    Some(SceneFpsState{fps_average:info.fps_average,fps_target:info.fps_target,
                       fps_target_is_fractional:info.fps_target_is_fractional})
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ring_average() {
        let mut scene = FpsScene{fps_info:None,frames_per_second:24.0};
        assert!(ed_scene_fps_average_calc(&mut scene).is_none());
        for t in [0.0, 0.5, 1.0, 1.5, 2.0, 2.5] {
            ed_scene_fps_average_accumulate(&mut scene, 4, t);
        }
        let s = ed_scene_fps_average_calc(&mut scene).unwrap();
        assert!((s.fps_average - 2.0).abs() < 1e-6 && !s.fps_target_is_fractional);
    }
    #[test] fn reset_and_clear() {
        let mut scene = FpsScene{fps_info:None,frames_per_second:23.976};
        ed_scene_fps_average_accumulate(&mut scene, 0, 0.0);
        ed_scene_fps_average_accumulate(&mut scene, 0, 1.0);
        assert!(ed_scene_fps_average_calc(&mut scene).unwrap().fps_target_is_fractional);
        scene.frames_per_second = 30.0;
        ed_scene_fps_average_accumulate(&mut scene, 0, 2.0);
        assert!(ed_scene_fps_average_calc(&mut scene).is_none());
        ed_scene_fps_average_clear(&mut scene); assert!(scene.fps_info.is_none());
    }
}
