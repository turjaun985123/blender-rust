//! Ray-trace scheduling: Morton tile jitter, option init, pass wiring, thickness setup, tile/dispatch sizing and per-closure trace/denoise decisions. GPU submission is described, not executed.
//!
//! Own-word Rust mirror: descriptors/tables plus CPU-side logic over
//! plain stand-in types. No GPU calls are made here; a backend consumes
//! these descriptions later. Written, not verified (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_raytrace.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 846;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live GPU pass construction/submission, texture allocation and indirect dispatch omitted (described as descriptors/decisions)";

/// Workgroup/tile edge for classification and tracing dispatch.
pub const RAYTRACE_GROUP_SIZE: i32 = 8;
/// Tile buffers are sized in multiples of this many entries.
pub const TILE_BUFFER_MULTIPLE: u32 = 512;
/// Closures traced per layer (fixed upstream for now).
pub const CLOSURE_COUNT: usize = 3;

/// Spread the low 16 bits of `x` to even bit positions (Morton code).
pub fn compact_bits(mut x: u32) -> u32 {
    x &= 0x5555_5555;
    x = (x | (x >> 1)) & 0x3333_3333;
    x = (x | (x >> 2)) & 0x0F0F_0F0F;
    x = (x | (x >> 4)) & 0x00FF_00FF;
    x = (x | (x >> 8)) & 0x0000_FFFF;
    x
}
pub fn morton2d_to_coordinate(code: u32) -> [u32; 2] {
    [compact_bits(code), compact_bits(code >> 1)]
}
/// Pseudo-random sequence visiting every pixel of a tile (power-of-two
/// edge) before wrapping; used as the trace pixel offset.
pub fn random_in_tile(sample_id: u32, tile_size: u32) -> [u32; 2] {
    if tile_size == 1 { return [0, 0]; }
    // Integer hash of the sample id (stand-in for the upstream hash).
    let mut hash = sample_id.wrapping_mul(0x9E37_79B1);
    hash ^= hash >> 16;
    morton2d_to_coordinate(hash % (tile_size * tile_size))
}

/// Option initialisation from scene settings.
#[derive(Clone, Copy, Debug, Default)]
pub struct RaytraceInitInputs {
    pub fast_gi_enabled: bool,
    pub ssr_enabled: bool,
    pub camera_panoramic: bool,
    pub trace_max_roughness: f32,
    pub screen_trace_thickness: f32,
    pub fast_gi_ray_count: i32,
    pub fast_gi_step_count: i32,
    pub fast_gi_ao_only: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RaytraceInit {
    pub trace_max_roughness: f32,
    pub thickness: f32,
    pub fast_gi_ray_count: i32,
    pub fast_gi_step_count: i32,
    pub fast_gi_ao_only: bool,
    pub use_raytracing: bool,
}
pub fn raytrace_init(input: &RaytraceInitInputs) -> RaytraceInit {
    // Without fast GI the whole roughness range is ray-traced.
    let trace_max_roughness = if input.fast_gi_enabled {
        input.trace_max_roughness } else { 1.0 };
    // Panoramic cameras cannot screen-trace.
    let use_raytracing = input.ssr_enabled && !input.camera_panoramic;
    RaytraceInit {
        trace_max_roughness,
        // Thickness always initialised: the ray-cast node needs it.
        thickness: input.screen_trace_thickness,
        fast_gi_ray_count: input.fast_gi_ray_count,
        fast_gi_step_count: input.fast_gi_step_count,
        fast_gi_ao_only: input.fast_gi_ao_only,
        use_raytracing,
    }
}

/// One wired pass: shader, specialization constants and dispatch kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RaytracePassDesc {
    pub pass: &'static str,
    pub shader: &'static str,
    pub specialize: &'static [&'static str],
    pub indirect_dispatch: bool,
}
/// Pass wiring built by `sync` when ray tracing is enabled.
pub const RAYTRACE_SYNC_PASSES: &[RaytracePassDesc] = &[
    RaytracePassDesc { pass: "TileClassify", shader: "ray_tile_classify",
        specialize: &[], indirect_dispatch: false },
    RaytracePassDesc { pass: "TileCompact", shader: "ray_tile_compact",
        specialize: &["closure_index"], indirect_dispatch: false },
    RaytracePassDesc { pass: "RayGenerate", shader: "ray_generate",
        specialize: &["closure_index"], indirect_dispatch: true },
    RaytracePassDesc { pass: "Trace.Planar", shader: "ray_trace_planar",
        specialize: &["closure_index"], indirect_dispatch: true },
    RaytracePassDesc { pass: "Trace.Screen", shader: "ray_trace_screen",
        specialize: &["closure_index"], indirect_dispatch: true },
    RaytracePassDesc { pass: "Trace.Fallback", shader: "ray_trace_fallback",
        specialize: &["closure_index"], indirect_dispatch: true },
    RaytracePassDesc { pass: "DenoiseSpatial", shader: "ray_denoise_spatial",
        specialize: &["closure_index"], indirect_dispatch: true },
    RaytracePassDesc { pass: "DenoiseTemporal", shader: "ray_denoise_temporal",
        specialize: &["closure_index"], indirect_dispatch: true },
    RaytracePassDesc { pass: "DenoiseBilateral",
        shader: "ray_denoise_bilateral",
        specialize: &["closure_index"], indirect_dispatch: true },
    RaytracePassDesc { pass: "FastGI.Schedule", shader: "ray_tile_compact",
        specialize: &["closure_index=0", "resolution_scale"],
        indirect_dispatch: false },
    RaytracePassDesc { pass: "FastGI.Setup", shader: "fast_gi_setup",
        specialize: &[], indirect_dispatch: false },
    RaytracePassDesc { pass: "FastGI.Trace", shader: "fast_gi_scan",
        specialize: &["slice_count", "step_count", "ao_only"],
        indirect_dispatch: true },
    RaytracePassDesc { pass: "FastGI.Denoise", shader: "fast_gi_denoise",
        specialize: &[], indirect_dispatch: true },
    RaytracePassDesc { pass: "FastGI.Resolve", shader: "fast_gi_resolve",
        specialize: &[], indirect_dispatch: true },
];

/// Screen-thickness setup parameters (see shared header for the math).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThicknessSetup {
    pub avg_pixel_radius_unit: f32,
    pub ray_min_pixel_thickness: f32,
    pub ray_min_constant_thickness: f32,
    pub fast_gi_min_pixel_thickness: f32,
    pub fast_gi_min_constant_thickness: f32,
}
pub fn thickness_setup(extent: [i32; 2], thickness: f32,
                       fast_gi_step_count: i32, ao_thickness_near: f32)
    -> ThicknessSetup {
    // Average pixel radius in view-space units at unit depth is derived
    // from the projection upstream; the extent-based stand-in keeps the
    // relative scaling between the two parameter sets.
    let avg_pixel_radius_unit = 1.0 / extent[1].max(1) as f32;
    ThicknessSetup {
        avg_pixel_radius_unit,
        ray_min_pixel_thickness: 3.0,
        ray_min_constant_thickness: thickness,
        fast_gi_min_pixel_thickness:
            4.0 * (64.0 / fast_gi_step_count.max(1) as f32).sqrt(),
        fast_gi_min_constant_thickness: ao_thickness_near,
    }
}

/// Largest power of two not exceeding `v` (at least 1 after clamping
/// by callers).
pub fn power_of_2_max(v: i32) -> i32 {
    if v <= 1 { return v.max(0); }
    1 << (31 - (v as u32).leading_zeros())
}
pub fn resolution_scale_clamped(scale: i32) -> i32 {
    power_of_2_max(scale).max(1)
}
fn divide_ceil(a: i32, b: i32) -> i32 { (a + b - 1) / b }
fn ceil_to_multiple(a: i32, b: i32) -> i32 { divide_ceil(a, b) * b }

/// All sizes derived for one `render` call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RaytraceRenderSizes {
    pub resolution_scale: i32,
    pub fast_gi_resolution_scale: i32,
    pub tracing_res: [i32; 2],
    pub tracing_res_fast_gi: [i32; 2],
    pub denoise_tiles: [i32; 2],
    pub raytrace_tiles: [i32; 2],
    pub raytrace_tiles_fast_gi: [i32; 2],
    pub tile_classify_dispatch: [i32; 3],
    pub tile_compact_dispatch: [i32; 3],
    pub fast_gi_schedule_dispatch: [i32; 3],
    pub tracing_dispatch: [i32; 3],
    pub fast_gi_tracing_dispatch: [i32; 3],
    pub tile_buffer_sizes: [u32; 4],
}
pub fn raytrace_render_sizes(extent: [i32; 2], resolution_scale: i32,
                             fast_gi_resolution: i32) -> RaytraceRenderSizes {
    let scale = resolution_scale_clamped(resolution_scale);
    let fast_scale = resolution_scale_clamped(fast_gi_resolution);
    let g = RAYTRACE_GROUP_SIZE;
    let tracing_res = [divide_ceil(extent[0], scale),
                       divide_ceil(extent[1], scale)];
    // Fast GI needs a multiple of its dispatch size for mipmaps.
    let tracing_fast = [
        ceil_to_multiple(divide_ceil(extent[0], fast_scale), g),
        ceil_to_multiple(divide_ceil(extent[1], fast_scale), g)];
    let denoise_tiles = [divide_ceil(extent[0], g), divide_ceil(extent[1], g)];
    let ray_tiles = [divide_ceil(tracing_res[0], g),
                     divide_ceil(tracing_res[1], g)];
    let fast_tiles = [divide_ceil(tracing_fast[0], g),
                      divide_ceil(tracing_fast[1], g)];
    let buf = |tiles: [i32; 2]| {
        let n = (tiles[0] * tiles[1]).max(0) as u32;
        n.div_ceil(TILE_BUFFER_MULTIPLE) * TILE_BUFFER_MULTIPLE
    };
    RaytraceRenderSizes {
        resolution_scale: scale,
        fast_gi_resolution_scale: fast_scale,
        tracing_res,
        tracing_res_fast_gi: tracing_fast,
        denoise_tiles,
        raytrace_tiles: ray_tiles,
        raytrace_tiles_fast_gi: fast_tiles,
        tile_classify_dispatch: [denoise_tiles[0], denoise_tiles[1], 1],
        tile_compact_dispatch: [divide_ceil(ray_tiles[0], g),
                                divide_ceil(ray_tiles[1], g), 1],
        fast_gi_schedule_dispatch: [divide_ceil(fast_tiles[0], g),
                                    divide_ceil(fast_tiles[1], g), 1],
        tracing_dispatch: [ray_tiles[0], ray_tiles[1], 1],
        fast_gi_tracing_dispatch: [fast_tiles[0], fast_tiles[1], 1],
        // fast-gi tracing, fast-gi denoise, raytrace tracing, denoise.
        tile_buffer_sizes: [buf(fast_tiles), buf(denoise_tiles),
                            buf(ray_tiles), buf(denoise_tiles)],
    }
}

/// Uniform values set per render/trace call.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RaytraceUniforms {
    pub use_backface_hit: bool,
    pub backface_hit_scale: f32,
    pub roughness_mask_scale: f32,
    pub roughness_mask_bias: f32,
    pub quality: f32,
    pub fast_gi_lod_bias: f32,
    pub fast_gi_uv_scale: [f32; 2],
}
pub fn raytrace_uniforms(
    trace_max_roughness: f32, screen_trace_quality: f32,
    use_backface_hit: bool, backface_radiance_scale: f32,
    extent: [i32; 2], sizes: &RaytraceRenderSizes,
) -> RaytraceUniforms {
    let fade = 0.2f32;
    RaytraceUniforms {
        use_backface_hit,
        backface_hit_scale: if use_backface_hit {
            backface_radiance_scale } else { 0.0 },
        roughness_mask_scale: 1.0 / fade,
        roughness_mask_bias: trace_max_roughness / fade,
        quality: 1.0 - 0.95 * screen_trace_quality,
        fast_gi_lod_bias: (sizes.resolution_scale as f32).log2().floor(),
        fast_gi_uv_scale: [
            extent[0] as f32
                / (sizes.tracing_res_fast_gi[0]
                   * sizes.fast_gi_resolution_scale) as f32,
            extent[1] as f32
                / (sizes.tracing_res_fast_gi[1]
                   * sizes.fast_gi_resolution_scale) as f32,
        ],
    }
}

/// Which passes one closure trace submits, in order.
pub fn trace_pass_sequence(
    active_layer: bool, screen_method: bool, planar_probes_enabled: bool,
    spatial: bool, temporal: bool, bilateral: bool,
) -> Vec<&'static str> {
    if !active_layer {
        // Dummy allocation only, persistent buffers released.
        return vec!["AllocDummy"];
    }
    let mut seq = vec!["TileCompact", "RayGenerate"];
    if screen_method {
        if planar_probes_enabled { seq.push("Trace.Planar"); }
        seq.push("Trace.Screen");
    }
    seq.push("Trace.Fallback");
    if spatial { seq.push("DenoiseSpatial"); }
    if temporal { seq.push("DenoiseTemporal"); }
    if bilateral { seq.push("DenoiseBilateral"); }
    seq
}

/// Result-texture choice after denoising stages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DenoiseResult { Spatial, Temporal, Bilateral }
pub fn denoise_result(spatial: bool, temporal: bool, bilateral: bool)
    -> DenoiseResult {
    if bilateral { DenoiseResult::Bilateral }
    else if temporal { DenoiseResult::Temporal }
    else { let _ = spatial; DenoiseResult::Spatial }
}

/// Fast-GI channel formats: first SH channel half-float RGBA, the
/// rest unsigned byte RGBA.
pub fn fast_gi_channel_format(channel: usize) -> &'static str {
    if channel == 0 { "SFLOAT_16_16_16_16" } else { "UNORM_8_8_8_8" }
}

/// `alloc_only` / `alloc_dummy` both allocate bilateral result
/// textures; dummy uses 1x1 so bindings stay valid.
pub fn alloc_extent(dummy: bool, extent: [i32; 2]) -> [i32; 2] {
    if dummy { [1, 1] } else { extent }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn morton_and_sizes() {
        assert_eq!(morton2d_to_coordinate(0b1010), [0, 3]);
        assert_eq!(random_in_tile(7, 1), [0, 0]);
        let p = random_in_tile(7, 4);
        assert!(p[0] < 4 && p[1] < 4);
        assert_eq!(resolution_scale_clamped(3), 2);
        assert_eq!(resolution_scale_clamped(0), 1);
        let sizes = raytrace_render_sizes([1920, 1080], 2, 4);
        assert_eq!(sizes.tracing_res, [960, 540]);
        assert_eq!(sizes.denoise_tiles, [240, 135]);
        assert!(sizes.tile_buffer_sizes.iter().all(|n| n % 512 == 0));
        let init = raytrace_init(&RaytraceInitInputs {
            ssr_enabled: true, camera_panoramic: true,
            trace_max_roughness: 0.5, ..Default::default() });
        assert!(!init.use_raytracing);
        assert_eq!(init.trace_max_roughness, 1.0);
        assert_eq!(trace_pass_sequence(true, true, true, true, true, false),
            vec!["TileCompact", "RayGenerate", "Trace.Planar",
                 "Trace.Screen", "Trace.Fallback", "DenoiseSpatial",
                 "DenoiseTemporal"]);
    }
}
