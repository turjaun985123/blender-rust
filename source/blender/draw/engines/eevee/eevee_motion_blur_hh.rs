//! Motion-blur module state: shutter time-steps, post-fx tile passes and dispatch sizes. Scene samples accumulate over shutter time, coupled with a feature-aware post filter.
//!
//! Own-word Rust mirror: descriptors/tables plus CPU-side logic over
//! plain stand-in types. No GPU calls are made here; a backend consumes
//! these descriptions later. Written, not verified (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_motion_blur.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 136;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Tile edge / max tiles (shared-header constants, mirrored locally).
pub const MOTION_BLUR_TILE_SIZE: u32 = 32;
pub const MOTION_BLUR_MAX_TILE: usize = 512;

/// Uniform block (mirror of the shared struct).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct MotionBlurData {
    pub target_size_inv: [f32; 2],
    pub motion_scale: [f32; 2],
    pub depth_scale: f32,
    pub motion_max_offset_px: f32,
    pub _pad: [f32; 2],
}

/// The three sub-passes of the post-fx motion blur, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionBlurSubPass { TilesFlatten, TilesDilate, ConvolveGather }
impl MotionBlurSubPass {
    pub const ALL: [Self; 3] = [Self::TilesFlatten, Self::TilesDilate,
        Self::ConvolveGather];
    pub fn name(self) -> &'static str {
        match self {
            Self::TilesFlatten => "TilesFlatten",
            Self::TilesDilate => "TilesDilate",
            Self::ConvolveGather => "ConvolveGather",
        }
    }
    pub fn shader(self, vector_is_rg16: bool) -> &'static str {
        match self {
            // Flatten shader variant follows the velocity texture format.
            Self::TilesFlatten => if vector_is_rg16 {
                "motion_blur_tile_flatten_rg" } else {
                "motion_blur_tile_flatten_rgba" },
            Self::TilesDilate => "motion_blur_tile_dilate",
            Self::ConvolveGather => "motion_blur_gather",
        }
    }
}

/// Shutter position enum (scene stand-ins).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ShutterPosition { Start = 0, Center = 1, End = 2 }
impl ShutterPosition {
    pub fn offset(self) -> f32 {
        match self { Self::Start => 0.0, Self::Center => -0.5, Self::End => -1.0 }
    }
}

/// Module state. Only odd time steps render; even steps are evaluated
/// for the post-fx blur, and neighbouring steps share an evaluation.
#[derive(Clone, Debug, Default)]
pub struct MotionBlurModule {
    pub time_steps: Vec<f32>,
    pub initial_frame: i32,
    pub initial_subframe: f32,
    pub frame_time: f32,
    pub shutter_position: i32,
    pub shutter_time: f32,
    pub enabled: bool,
    pub motion_blur_fx_enabled: bool,
    pub was_navigating: bool,
    pub step_id: usize,
    pub data: MotionBlurData,
    pub dispatch_flatten_size: [i32; 3],
    pub dispatch_dilate_size: [i32; 3],
    pub dispatch_gather_size: [i32; 3],
    pub pass_name: &'static str,
}
impl MotionBlurModule {
    pub fn new() -> Self {
        Self { pass_name: "MotionBlur", ..Self::default() }
    }
    pub fn postfx_enabled(&self) -> bool { self.motion_blur_fx_enabled }
    /// Steps to evaluate for `steps` rendered motion steps.
    pub fn evaluated_step_count(steps: i32) -> usize {
        (steps.max(1) as usize) * 2 + 1
    }
    /// Map a normalised shutter time to scene time.
    pub fn shutter_time_to_scene_time(&self, mut time: f32) -> f32 {
        time += match self.shutter_position {
            0 => 0.0,   // start: no offset
            1 => -0.5,  // center
            2 => -1.0,  // end
            _ => 0.0,   // invalid enum upstream asserts
        };
        time * self.shutter_time + self.frame_time
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shutter_mapping() {
        assert_eq!(MotionBlurModule::evaluated_step_count(3), 7);
        assert_eq!(MotionBlurModule::evaluated_step_count(0), 3);
        let mut m = MotionBlurModule::new();
        m.frame_time = 10.0; m.shutter_time = 2.0; m.shutter_position = 1;
        assert_eq!(m.shutter_time_to_scene_time(0.5), 10.0);
        m.shutter_position = 2;
        assert_eq!(m.shutter_time_to_scene_time(1.0), 10.0);
        assert_eq!(MotionBlurSubPass::TilesFlatten.shader(true),
                   "motion_blur_tile_flatten_rg");
    }
}
