//! Motion-blur enablement, shutter-step scheduling, post-fx pass wiring and viewport motion scaling. GPU pass submission is described, not executed.
//!
//! Own-word Rust mirror: descriptors/tables plus CPU-side logic over
//! plain stand-in types. No GPU calls are made here; a backend consumes
//! these descriptions later. Written, not verified (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_motion_blur.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 271;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live GPU pass construction/submission and velocity step sync omitted (described as descriptors/decisions)";

pub const MOTION_BLUR_TILE_SIZE: u32 = 32;
pub const MOTION_BLUR_GROUP_SIZE: u32 = 32;

/// Inputs deciding whether motion blur runs at all. Viewport editing
/// (outside playback) disables it as distracting.
#[derive(Clone, Copy, Debug, Default)]
pub struct MotionBlurEnableInputs {
    pub render_mode_motion_blur: bool,
    pub view_layer_motion_blur: bool,
    pub is_image_render: bool,
    pub is_playback: bool,
    pub is_viewport: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MotionBlurEnablement {
    /// Accumulation over shutter steps (render only).
    pub enabled: bool,
    /// Post-fx gather blur.
    pub fx_enabled: bool,
}
pub fn motion_blur_enablement(input: &MotionBlurEnableInputs)
    -> MotionBlurEnablement {
    let mut enabled = input.render_mode_motion_blur
        && (input.is_image_render || input.is_playback);
    if enabled { enabled = input.view_layer_motion_blur; }
    if !enabled { return MotionBlurEnablement::default(); }
    // Viewport keeps only the post-fx blur.
    MotionBlurEnablement { enabled: !input.is_viewport, fx_enabled: true }
}

/// Convert inverted-CDF shutter samples to scene times.
pub fn scene_time_steps(inverted_cdf: &[f32], shutter_position: i32,
                        shutter_time: f32, frame_time: f32) -> Vec<f32> {
    inverted_cdf.iter().map(|t| {
        let offset = match shutter_position { 1 => -0.5, 2 => -1.0, _ => 0.0 };
        (t + offset) * shutter_time + frame_time
    }).collect()
}

/// What `step()` does after a rendered sample.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionBlurStepAction {
    None,
    /// Sampling finished: restore the original frame for the pipeline.
    RestoreFrame,
    /// Advance two time steps (odd steps render), sync next velocity.
    Advance { new_step_id: usize, sync_next_velocity: bool },
}
pub fn step_action(enabled: bool, sampling_finished: bool,
                   do_render_sync: bool, step_id: usize,
                   fx_enabled: bool) -> MotionBlurStepAction {
    if !enabled { return MotionBlurStepAction::None; }
    if sampling_finished { return MotionBlurStepAction::RestoreFrame; }
    if do_render_sync {
        return MotionBlurStepAction::Advance {
            new_step_id: step_id + 2, sync_next_velocity: fx_enabled };
    }
    MotionBlurStepAction::None
}

/// Post-fx is disabled when the camera projection changed, or in the
/// viewport when overscan/camera changed (velocities would explode).
pub fn fx_disabled_by_camera(camera_changed_projection: bool, is_viewport: bool,
                             overscan_changed: bool, camera_changed: bool) -> bool {
    camera_changed_projection
        || (is_viewport && (overscan_changed || camera_changed))
}

/// One wired sub-pass of the post-fx blur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MotionBlurPassDesc {
    pub name: &'static str,
    pub shader: &'static str,
    pub bindings: &'static [&'static str],
    pub barrier: &'static str,
}
pub fn motion_blur_passes(vector_is_rg16: bool) -> [MotionBlurPassDesc; 3] {
    [
        MotionBlurPassDesc { name: "TilesFlatten",
            shader: if vector_is_rg16 { "motion_blur_tile_flatten_rg" }
                    else { "motion_blur_tile_flatten_rgba" },
            bindings: &["motion_blur_buf", "depth_tx", "velocity_img",
                        "out_tiles_img"],
            barrier: "shader_image_access|texture_fetch" },
        MotionBlurPassDesc { name: "TilesDilate",
            shader: "motion_blur_tile_dilate",
            bindings: &["tile_indirection_buf", "in_tiles_img"],
            barrier: "shader_storage" },
        MotionBlurPassDesc { name: "ConvolveGather",
            shader: "motion_blur_gather",
            bindings: &["motion_blur_buf", "tile_indirection_buf", "depth_tx",
                        "velocity_tx", "in_color_tx", "in_tiles_img",
                        "out_color_img"],
            barrier: "texture_fetch" },
    ]
}

/// Viewport motion scaling. Returns `None` to skip this frame: a
/// navigation state change needs one frame before blur enables.
pub fn viewport_motion_scale(
    frame_delta_between_steps: f32, is_navigating: bool,
    was_navigating: bool, shutter_time: f32,
) -> Option<[f32; 2]> {
    if frame_delta_between_steps > 0.0 && !is_navigating {
        // Shutter-relative, immune to frame skipping; center-on-frame.
        let s = 0.5 * shutter_time / frame_delta_between_steps;
        Some([s, s])
    } else {
        // Navigation/object motion only: blur towards the last frame.
        if was_navigating != is_navigating { return None; }
        Some([1.0, 0.0])
    }
}

/// Final uniform values for one render of the post-fx blur. The second
/// motion vector is stored inverted, hence the negated y scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionBlurRenderData {
    pub motion_scale: [f32; 2],
    pub target_size_inv: [f32; 2],
    pub motion_max_offset_px: f32,
    pub tiles_extent: [u32; 2],
    pub dispatch_flatten: [u32; 3],
    pub dispatch_dilate: [u32; 3],
    pub dispatch_gather: [u32; 3],
    pub swap_input_output: bool,
}
pub fn motion_blur_render_data(
    extent: [u32; 2], mut motion_scale: [f32; 2],
    panoramic_overscan: Option<f32>,
) -> MotionBlurRenderData {
    motion_scale[1] = -motion_scale[1];
    let tiles = [extent[0].div_ceil(MOTION_BLUR_TILE_SIZE),
                 extent[1].div_ceil(MOTION_BLUR_TILE_SIZE)];
    let groups = |s: [u32; 2]| [s[0].div_ceil(MOTION_BLUR_GROUP_SIZE),
                                 s[1].div_ceil(MOTION_BLUR_GROUP_SIZE), 1];
    MotionBlurRenderData {
        motion_scale,
        target_size_inv: [1.0 / extent[0].max(1) as f32,
                          1.0 / extent[1].max(1) as f32],
        motion_max_offset_px: match panoramic_overscan {
            Some(overscan) =>
                (1.0 - 1.0 / overscan) * 0.5 * extent[0] as f32 * 0.7,
            None => ((extent[0] as f32).powi(2)
                     + (extent[1] as f32).powi(2)).sqrt(),
        },
        tiles_extent: tiles,
        dispatch_flatten: [tiles[0], tiles[1], 1],
        dispatch_dilate: groups(tiles),
        dispatch_gather: groups(extent),
        swap_input_output: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enablement_and_steps() {
        let viewport = MotionBlurEnableInputs {
            render_mode_motion_blur: true, view_layer_motion_blur: true,
            is_playback: true, is_viewport: true, ..Default::default() };
        assert_eq!(motion_blur_enablement(&viewport),
                   MotionBlurEnablement { enabled: false, fx_enabled: true });
        assert_eq!(scene_time_steps(&[0.0, 0.5, 1.0], 1, 2.0, 10.0),
                   vec![9.0, 10.0, 11.0]);
        assert_eq!(step_action(true, false, true, 1, true),
                   MotionBlurStepAction::Advance {
                       new_step_id: 3, sync_next_velocity: true });
        assert_eq!(viewport_motion_scale(0.0, true, false, 1.0), None);
        assert_eq!(viewport_motion_scale(2.0, false, false, 1.0),
                   Some([0.25, 0.25]));
        let d = motion_blur_render_data([1920, 1080], [1.0, 1.0], None);
        assert_eq!(d.motion_scale, [1.0, -1.0]);
        assert_eq!(d.tiles_extent, [60, 34]);
    }
}
