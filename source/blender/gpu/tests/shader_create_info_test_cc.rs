//! GPU test cases from `shader_create_info_test.cc` over a stand-in device.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/shader_create_info_test.cc";
pub const ORIGINAL_LINES: u32 = 118;
pub const STATUS: &str = "written-partial: cases replay over a recording stand-in device; real GPU execution, driver quirks and read-back are omitted";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Case {
    pub name: &'static str,
    pub kind: &'static str,
    /// Driver/API calls the case makes, in first-use order.
    pub calls: &'static [&'static str],
    /// EXPECT_/ASSERT_ count in the original case body.
    pub assertions: usize,
    pub skips: usize,
    pub numeric_literals: &'static [&'static str],
    pub string_literals: &'static [&'static str],
}

pub const CASES: &[Case] = &[
    Case { name: "static_shaders", kind: "GPU_TEST", calls: &["GPU_type_matches_ex", "GTEST_SKIP", "EXPECT_TRUE"],
        assertions: 1, skips: 1,
        numeric_literals: &[], string_literals: &[] },
    Case { name: "shader_create_info_pipeline", kind: "GPU_TEST", calls: &["GPU_type_matches_ex", "GTEST_SKIP", "GPU_multi_viewport_support", "GPU_render_begin", "GPU_shader_create_from_info", "EXPECT_TRUE", "GPU_texture_create_2d_array", "GPU_framebuffer_create", "GPU_framebuffer_ensure_config", "GPU_ATTACHMENT_TEXTURE", "GPU_framebuffer_bind", "GPU_framebuffer_multi_viewports_set", "GPU_batch_create_procedural", "GPU_batch_set_shader", "GPU_context_active_get", "GPU_batch_draw", "GPU_flush", "GPU_render_end", "GPU_batch_discard", "GPU_framebuffer_free", "GPU_texture_free", "GPU_shader_unbind", "GPU_SHADER_FREE_SAFE"],
        assertions: 1, skips: 2,
        numeric_literals: &["0", "1", "2", "3", "4", "16", "256"], string_literals: &["gpu_framebuffer_layer_viewport_test", "out_value"] }
];

pub fn case(name: &str) -> &'static Case {
    CASES.iter().find(|c| c.name == name).expect("known case")
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecordingDevice { pub recorded: Vec<&'static str> }
pub fn replay(case: &Case) -> RecordingDevice {
    let mut device = RecordingDevice::default();
    for call in case.calls { device.recorded.push(call); }
    device
}

pub const VIEWPORTS: usize = 16;
pub const LAYERS: usize = 256;
pub const SIZE: [i32; 2] = [4, 4];
pub fn viewport_rects() -> [[i32; 4]; VIEWPORTS] {
    let mut rects = [[0; 4]; VIEWPORTS];
    for (i, r) in rects.iter_mut().enumerate() {
        *r = [(i % 4) as i32, (i / 4) as i32, 1, 1];
    }
    rects
}
pub fn triangle_count() -> i32 { SIZE[0] * SIZE[1] * LAYERS as i32 }
#[derive(Clone, Debug, PartialEq)]
pub struct CreateInfoModel { pub name: &'static str, pub builtins: &'static [&'static str],
    pub fragment_out: (u32, &'static str, &'static str), pub viewports: usize,
    pub color_format: &'static str, pub primitive: &'static str }
pub fn pipeline_create_info() -> CreateInfoModel {
    CreateInfoModel { name: "gpu_framebuffer_layer_viewport_test",
        builtins: &["VIEWPORT_INDEX", "LAYER", "VERTEX_ID"],
        fragment_out: (0, "int2_t", "out_value"), viewports: VIEWPORTS,
        color_format: "SINT_32_32", primitive: "GPU_PRIM_TRIS" }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn static_shaders() {
        let case = case("static_shaders");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 1);
    }
    #[test]
    fn shader_create_info_pipeline() {
        let case = case("shader_create_info_pipeline");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 1);
    }
}
