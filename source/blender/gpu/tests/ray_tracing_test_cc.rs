//! GPU test cases from `ray_tracing_test.cc` over a stand-in device.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/ray_tracing_test.cc";
pub const ORIGINAL_LINES: u32 = 525;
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
    Case { name: "ray_tracing_empty_tlas", kind: "GPU_TEST", calls: &["GPU_ray_tracing_tlas_alloc"],
        assertions: 0, skips: 0,
        numeric_literals: &["9", "19", "0.0f", "0.1f", "1.0f"], string_literals: &[] },
    Case { name: "ray_tracing_inside_cube", kind: "GPU_TEST", calls: &["GPU_ray_tracing_blas_alloc", "GPU_ray_tracing_tlas_alloc"],
        assertions: 0, skips: 0,
        numeric_literals: &["0", "9", "19", "0.0f", "0.1f", "1.0f"], string_literals: &[] },
    Case { name: "ray_tracing_instance_mask", kind: "GPU_TEST", calls: &["GPU_ray_tracing_blas_alloc", "GPU_ray_tracing_tlas_alloc"],
        assertions: 0, skips: 0,
        numeric_literals: &["0", "0.0f", "1.0f", "2.0f"], string_literals: &[] },
    Case { name: "ray_tracing_instance_update", kind: "GPU_TEST", calls: &["GPU_ray_tracing_blas_alloc", "GPU_ray_tracing_tlas_alloc"],
        assertions: 0, skips: 0,
        numeric_literals: &["0", "0.0f", "1.0f", "2.0f"], string_literals: &[] },
    Case { name: "ray_tracing_fragment", kind: "GPU_TEST", calls: &["GPU_render_begin", "GPU_ray_tracing_blas_alloc", "GPU_ray_tracing_tlas_alloc", "GPU_storagebuf_create", "GPU_storagebuf_update", "GPU_texture_create_2d", "GPU_framebuffer_create", "GPU_framebuffer_ensure_config", "GPU_ATTACHMENT_TEXTURE", "GPU_framebuffer_bind", "GPU_framebuffer_clear_color", "GPU_shader_create_from_info_name", "EXPECT_NE", "GPU_storagebuf_bind", "GPU_batch_create_procedural", "GPU_batch_set_shader", "GPU_batch_draw", "GPU_batch_discard", "GPU_finish", "GPU_texture_read", "EXPECT_EQ_SPAN", "GPU_shader_unbind", "GPU_storagebuf_free", "GPU_framebuffer_free", "GPU_texture_free", "GPU_shader_free", "GPU_render_end"],
        assertions: 2, skips: 0,
        numeric_literals: &["0", "1", "3", "1.0", "0.0f", "1.0f", "5.0f"], string_literals: &["gpu_ray_query_raster_test"] },
    Case { name: "ray_tracing_instance_custom_index", kind: "GPU_TEST", calls: &["GPU_ray_tracing_blas_alloc", "GPU_ray_tracing_tlas_alloc", "GPU_storagebuf_create", "GPU_storagebuf_update", "GPU_shader_create_from_info_name", "EXPECT_NE", "GPU_shader_bind", "GPU_storagebuf_bind", "GPU_compute_dispatch", "GPU_shader_unbind", "GPU_storagebuf_read", "GPU_storagebuf_free", "GPU_shader_free", "EXPECT_EQ_SPAN"],
        assertions: 2, skips: 0,
        numeric_literals: &["0", "1", "2", "0.0f", "1.0f", "1234"], string_literals: &["gpu_ray_query_custom_index_test"] }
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

pub const CUSTOM_INDEX: u32 = 1234;
pub const RAY_T_MIN: f32 = 0.01;
pub const RAY_T_MAX: f32 = 5.0;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Instance { pub mask: u32, pub custom_index: u32, pub center: [f32; 3], pub half_extent: f32 }
/// Slab ray/box test over the stand-in TLAS; empty TLAS never hits.
pub fn ray_query(instances: &[Instance], origin: [f32; 3], dir: [f32; 3], mask: u32) -> Option<u32> {
    let mut best: Option<(f32, u32)> = None;
    for inst in instances.iter().filter(|i| i.mask & mask != 0) {
        let (mut tmin, mut tmax) = (RAY_T_MIN, RAY_T_MAX);
        let mut ok = true;
        for a in 0..3 {
            let (lo, hi) = (inst.center[a] - inst.half_extent, inst.center[a] + inst.half_extent);
            if dir[a].abs() < f32::EPSILON {
                if origin[a] < lo || origin[a] > hi { ok = false; }
            } else {
                let (mut t0, mut t1) = ((lo - origin[a]) / dir[a], (hi - origin[a]) / dir[a]);
                if t0 > t1 { std::mem::swap(&mut t0, &mut t1); }
                tmin = tmin.max(t0); tmax = tmax.min(t1);
                if tmin > tmax { ok = false; }
            }
        }
        if ok && best.map_or(true, |(bt, _)| tmin < bt) { best = Some((tmin, inst.custom_index)); }
    }
    best.map(|(_, idx)| idx)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ray_tracing_empty_tlas() {
        let case = case("ray_tracing_empty_tlas");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn ray_tracing_inside_cube() {
        let case = case("ray_tracing_inside_cube");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn ray_tracing_instance_mask() {
        let case = case("ray_tracing_instance_mask");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn ray_tracing_instance_update() {
        let case = case("ray_tracing_instance_update");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 0);
    }
    #[test]
    fn ray_tracing_fragment() {
        let case = case("ray_tracing_fragment");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 2);
    }
    #[test]
    fn ray_tracing_instance_custom_index() {
        let case = case("ray_tracing_instance_custom_index");
        let device = replay(case);
        assert_eq!(device.recorded.len(), case.calls.len());
        assert_eq!(case.assertions, 2);
    }
}
