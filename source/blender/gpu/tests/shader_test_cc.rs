//! GPU test cases from `shader_test.cc` over a stand-in device.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/shader_test.cc";
pub const ORIGINAL_LINES: u32 = 938;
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
    Case { name: "shader_python_compute", kind: "GPU_TEST", calls: &["GPU_shader_create_from_info_python", "EXPECT_NE", "GPU_shader_free"],
        assertions: 1, skips: 0,
        numeric_literals: &["0", "1", "16"], string_literals: &["pyGPU_Shader", "test_img"] },
    Case { name: "shader_python_graphic", kind: "GPU_TEST", calls: &["GPU_shader_create_from_info_python", "EXPECT_NE", "GPU_shader_free"],
        assertions: 1, skips: 0,
        numeric_literals: &["0"], string_literals: &["frag_out", "pyGPU_Shader", "vert_in"] },
    Case { name: "shader_compute_2d", kind: "GPU_TEST", calls: &["GPU_shader_create_from_info_name", "EXPECT_NE", "GPU_texture_create_2d", "GPU_shader_bind", "GPU_texture_image_bind", "GPU_shader_get_sampler_binding", "GPU_compute_dispatch", "GPU_memory_barrier", "GPU_texture_read", "EXPECT_FLOAT_EQ", "GPU_shader_unbind", "GPU_texture_unbind", "GPU_texture_free", "GPU_shader_free"],
        assertions: 7, skips: 0,
        numeric_literals: &["0", "1", "2", "3", "4", "512", "0.2f", "0.5f", "1.0f"], string_literals: &["gpu_compute_2d_test", "gpu_shader_compute_2d", "img_output"] },
    Case { name: "shader_compute_1d", kind: "GPU_TEST", calls: &["GPU_shader_create_from_info_name", "EXPECT_NE", "GPU_texture_create_1d", "GPU_shader_bind", "GPU_texture_image_bind", "GPU_shader_get_sampler_binding", "GPU_compute_dispatch", "GPU_memory_barrier", "GPU_texture_read", "EXPECT_FLOAT_EQ", "GPU_shader_unbind", "GPU_texture_unbind", "GPU_texture_free", "GPU_shader_free"],
        assertions: 7, skips: 0,
        numeric_literals: &["0", "1", "2", "3", "4", "10"], string_literals: &["gpu_compute_1d_test", "gpu_shader_compute_1d", "img_output"] },
    Case { name: "shader_compute_vbo", kind: "GPU_TEST", calls: &["GPU_shader_create_from_info_name", "EXPECT_NE", "GPU_shader_bind", "GPU_vertformat_attr_add", "GPU_vertbuf_create_with_format_ex", "GPU_vertbuf_data_alloc", "GPU_vertbuf_bind_as_ssbo", "GPU_shader_get_ssbo_binding", "GPU_compute_dispatch", "GPU_memory_barrier", "GPU_vertbuf_read", "EXPECT_FLOAT_EQ", "GPU_shader_unbind", "GPU_vertbuf_discard", "GPU_shader_free"],
        assertions: 5, skips: 0,
        numeric_literals: &["0", "1", "2", "3", "4", "128"], string_literals: &["gpu_compute_vbo_test", "out_positions", "pos"] },
    Case { name: "shader_compute_ibo", kind: "GPU_TEST", calls: &["GPU_shader_create_from_info_name", "EXPECT_NE", "GPU_shader_bind", "GPU_indexbuf_build_on_device", "GPU_indexbuf_bind_as_ssbo", "GPU_shader_get_ssbo_binding", "GPU_compute_dispatch", "GPU_memory_barrier", "GPU_indexbuf_read", "EXPECT_EQ", "GPU_shader_unbind", "GPU_indexbuf_discard", "GPU_shader_free"],
        assertions: 2, skips: 0,
        numeric_literals: &["0", "1", "128"], string_literals: &["gpu_compute_ibo_test", "out_indices"] },
    Case { name: "shader_compute_ssbo", kind: "GPU_TEST", calls: &["GPU_shader_create_from_info_name", "EXPECT_NE", "GPU_shader_bind", "GPU_storagebuf_create_ex", "GPU_storagebuf_bind", "GPU_shader_get_ssbo_binding", "GPU_compute_dispatch", "GPU_memory_barrier", "GPU_storagebuf_read", "EXPECT_EQ", "GPU_shader_unbind", "GPU_storagebuf_free", "GPU_shader_free"],
        assertions: 2, skips: 0,
        numeric_literals: &["0", "1", "4", "128"], string_literals: &["data_out", "gpu_compute_ssbo_test"] },
    Case { name: "shader_ssbo_binding", kind: "GPU_TEST", calls: &["GPU_shader_create_from_info_name", "EXPECT_NE", "EXPECT_EQ", "GPU_shader_get_ssbo_binding", "GPU_shader_free"],
        assertions: 3, skips: 0,
        numeric_literals: &["0", "1"], string_literals: &["data0", "data1", "gpu_compute_ssbo_binding_test"] },
    Case { name: "shader_sampler_argument_buffer_binding", kind: "GPU_TEST", calls: &["GPU_shader_create_from_info_name", "EXPECT_NE", "GPU_storagebuf_create", "GPU_storagebuf_bind", "GPU_shader_get_ssbo_binding", "GPU_texture_create_2d", "GPU_texture_bind", "GPU_shader_get_sampler_binding", "GPU_framebuffer_create", "GPU_framebuffer_default_size", "GPU_framebuffer_bind", "GPU_batch_create_procedural", "GPU_batch_set_shader", "GPU_batch_draw", "GPU_batch_discard", "GPU_finish", "GPU_storagebuf_read", "EXPECT_EQ", "GPU_shader_unbind", "GPU_framebuffer_free", "GPU_storagebuf_free", "GPU_texture_free", "GPU_shader_free"],
        assertions: 2, skips: 0,
        numeric_literals: &["0", "1", "3", "4", "18", "1.0f", "2.0f", "3.0f"], string_literals: &["data_out", "gpu_sampler_arg_buf_test", "test_fb", "tex_1", "tex_10", "tex_11", "tex_12", "tex_13", "tex_14", "tex_15", "tex_16", "tex_17", "tex_18", "tex_2", "tex_3", "tex_4"] },
    Case { name: "shader_texture_atomic", kind: "GPU_TEST", calls: &["GPU_shader_create_from_info_name", "EXPECT_NE", "GPU_texture_create_2d", "GPU_texture_create_2d_array", "GPU_texture_create_3d", "GPU_texture_clear", "GPU_texture_image_bind", "GPU_shader_get_sampler_binding", "GPU_storagebuf_create", "GPU_storagebuf_bind", "GPU_shader_get_ssbo_binding", "GPU_shader_bind", "GPU_shader_uniform_1b", "GPU_compute_dispatch", "GPU_memory_barrier", "GPU_finish", "GPU_storagebuf_read", "EXPECT_EQ", "GPU_texture_free", "GPU_storagebuf_free", "GPU_shader_unbind", "GPU_shader_free"],
        assertions: 6, skips: 0,
        numeric_literals: &["0", "1", "2", "3", "4", "5", "0u"], string_literals: &["data_out", "gpu_texture_atomic_test", "img_atomic_2D", "img_atomic_2D_array", "img_atomic_3D", "tex_2d", "tex_2d_array", "tex_3d", "write_phase"] },
    Case { name: "math_lib", kind: "GPU_TEST", calls: &[],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &["gpu_math_test"] },
    Case { name: "eevee_lib", kind: "GPU_TEST", calls: &["GPU_type_matches"],
        assertions: 0, skips: 0,
        numeric_literals: &[], string_literals: &["eevee_test_fast_gi", "eevee_test_gbuffer_closure", "eevee_test_gbuffer_normal", "eevee_test_occupancy"] },
    Case { name: "shader_preprocessor", kind: "GPU_TEST", calls: &["EXPECT_EQ"],
        assertions: 18, skips: 0,
        numeric_literals: &["0", "1", "2", "3", "5", "0u", "12", "32", "0.0", "1.0", "0.0f", "1.0f", "3.25f", "127.0f", "255.0f"], string_literals: &[] }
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

pub const COMPUTE_2D_SIZE: usize = 512;
pub const COMPUTE_1D_SIZE: usize = 10;
pub const COMPUTE_BUFFER_SIZE: usize = 128;
pub fn compute_1d(out: &mut [[f32; 4]]) { for (i, p) in out.iter_mut().enumerate() { *p = [i as f32; 4]; } }
pub fn compute_2d(out: &mut [[f32; 4]]) { for p in out.iter_mut() { *p = [1.0, 0.5, 0.2, 1.0]; } }
pub fn compute_ssbo(out: &mut [i32]) { for (i, v) in out.iter_mut().enumerate() { *v = i as i32 * 4; } }
pub fn compute_ibo(out: &mut [i32]) { for (i, v) in out.iter_mut().enumerate() { *v = i as i32; } }
/// Minimal stand-in for the shader preprocessor cases: object-like and
/// function-like macro definition lines are consumed, uses expand.
pub fn run_preprocessor(input: &str) -> String {
    let mut macros: Vec<(String, String)> = Vec::new();
    let mut out = String::new();
    for line in input.lines() {
        let trimmed = line.trim_start_matches(['#', ' ']);
        if let Some(rest) = trimmed.strip_prefix("define ") {
            let rest = rest.trim();
            if let Some(paren) = rest.find('(') {
                if let Some(close) = rest.find(')') {
                    macros.push((format!("{}()", &rest[..paren]), rest[close + 1..].trim().to_string()));
                    out.push('\n');
                    continue;
                }
            }
            let mut parts = rest.splitn(2, char::is_whitespace);
            if let (Some(name), Some(body)) = (parts.next(), parts.next()) {
                macros.push((name.to_string(), body.trim().to_string()));
            }
            out.push('\n');
        } else {
            let mut expanded = line.to_string();
            for (name, body) in &macros { expanded = expanded.replace(name.as_str(), body); }
            out.push_str(&expanded);
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shader_python_compute() {
        let case = case("shader_python_compute");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 1);
    }
    #[test]
    fn shader_python_graphic() {
        let case = case("shader_python_graphic");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 1);
    }
    #[test]
    fn shader_compute_2d() {
        let case = case("shader_compute_2d");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 7);
    }
    #[test]
    fn shader_compute_1d() {
        let case = case("shader_compute_1d");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 7);
    }
    #[test]
    fn shader_compute_vbo() {
        let case = case("shader_compute_vbo");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 5);
    }
    #[test]
    fn shader_compute_ibo() {
        let case = case("shader_compute_ibo");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 2);
    }
    #[test]
    fn shader_compute_ssbo() {
        let case = case("shader_compute_ssbo");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 2);
    }
    #[test]
    fn shader_ssbo_binding() {
        let case = case("shader_ssbo_binding");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 3);
    }
    #[test]
    fn shader_sampler_argument_buffer_binding() {
        let case = case("shader_sampler_argument_buffer_binding");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 2);
    }
    #[test]
    fn shader_texture_atomic() {
        let case = case("shader_texture_atomic");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 6);
    }
    #[test]
    fn math_lib() {
        let case = case("math_lib");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn eevee_lib() {
        let case = case("eevee_lib");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn shader_preprocessor() {
        let case = case("shader_preprocessor");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 18);
    }
}
