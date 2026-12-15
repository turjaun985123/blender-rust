//! Ray-tracing module state: per-closure denoise history buffers, result-texture ownership, pass inventory and options.
//!
//! Own-word Rust mirror: descriptors/tables plus CPU-side logic over
//! plain stand-in types. No GPU calls are made here; a backend consumes
//! these descriptions later. Written, not verified (write-only program).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_raytrace.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 310;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Closures traced per deferred layer.
pub const RAYTRACE_CLOSURE_COUNT: usize = 3;
/// Tile-coordinate storage buffer capacity (elements).
pub const RAYTRACE_TILE_BUF_CAPACITY: usize = 1024;
/// Radiance format for feedback/history textures.
pub const FEEDBACK_FORMAT: &str = "SFLOAT_16_16_16_16";

/// Persistent per-closure denoise buffers (one set per ray type).
#[derive(Clone, Debug, PartialEq)]
pub struct DenoiseBuffer {
    pub radiance_history_tx: &'static str,
    pub variance_history_tx: &'static str,
    pub tilemask_history_tx: &'static str,
    pub history_persmat: [[f32; 4]; 4],
    /// History was used last frame and can be re-projected.
    pub valid_history: bool,
    pub denoised_spatial_tx: &'static str,
    pub denoised_temporal_tx: &'static str,
    pub denoised_bilateral_tx: &'static str,
}
impl Default for DenoiseBuffer {
    fn default() -> Self {
        Self {
            radiance_history_tx: "radiance_tx",
            variance_history_tx: "variance_tx",
            tilemask_history_tx: "tilemask_tx",
            history_persmat: [[0.0; 4]; 4],
            valid_history: false,
            denoised_spatial_tx: "denoised_spatial_tx",
            denoised_temporal_tx: "denoised_temporal_tx",
            denoised_bilateral_tx: "denoised_bilateral_tx",
        }
    }
}

/// Per-view, per-deferred-layer persistent ray-trace storage.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RayTraceBuffer {
    pub closures: [DenoiseBuffer; RAYTRACE_CLOSURE_COUNT],
    /// Radiance feedback for the next sample/layer.
    pub radiance_feedback_tx: &'static str,
    pub history_persmat: [[f32; 4]; 4],
}
impl RayTraceBuffer {
    pub fn new() -> Self {
        Self { radiance_feedback_tx: "radiance_feedback_tx",
               ..Self::default() }
    }
    /// Feedback texture extent: 1x1 dummy when unused; cleared on
    /// (re)allocation.
    pub fn feedback_extent(is_dummy: bool, extent: [i32; 2]) -> [i32; 2] {
        if is_dummy { [1, 1] } else { extent }
    }
}

/// Result texture ownership: a pooled temporary, optionally swapped
/// with the history texture on release so history survives the cycle.
/// Handles are stand-in ids (0 = none).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RayTraceResultTexture {
    pub result: u64,
    pub tx: u64,
    pub history: u64,
}
impl RayTraceResultTexture {
    pub fn new(result: u64) -> Self {
        Self { result, tx: result, history: 0 }
    }
    pub fn with_history(result: u64, history: u64) -> Self {
        Self { result, tx: result, history }
    }
    /// Release plan: swap result/history and retain history when a
    /// history texture is attached, then release the old history.
    pub fn release_plan(&self) -> ReleasePlan {
        ReleasePlan {
            swap_with_history: self.history != 0,
            retain_history: self.history != 0,
            release_result: self.result != 0,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReleasePlan {
    pub swap_with_history: bool,
    pub retain_history: bool,
    pub release_result: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RayTraceResult {
    pub closures: [RayTraceResultTexture; RAYTRACE_CLOSURE_COUNT],
}
impl RayTraceResult {
    pub fn release_plans(&self) -> [ReleasePlan; RAYTRACE_CLOSURE_COUNT] {
        self.closures.map(|c| c.release_plan())
    }
}

/// Tracing method (scene stand-ins).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum RaytraceMethod { Probe = 0, Screen = 1 }

/// Every pass the module owns, in declaration order.
pub const RAYTRACE_PASSES: &[&str] = &[
    "TileClassify", "TileCompact", "RayGenerate",
    "Trace.Planar", "Trace.Screen", "Trace.Fallback",
    "DenoiseSpatial", "DenoiseTemporal", "DenoiseBilateral",
    "FastGI.Schedule", "FastGI.Setup", "FastGI.Trace",
    "FastGI.Denoise", "FastGI.Resolve",
];
/// Indirect-dispatch buffers (avoid workgroups that trace nothing).
pub const RAYTRACE_DISPATCH_BUFFERS: &[&str] = &[
    "raytrace_tracing_dispatch_buf_", "raytrace_denoise_dispatch_buf_",
    "fast_gi_tracing_dispatch_buf_", "fast_gi_denoise_dispatch_buf_",
];
/// Tile-coordinate buffers paired with the dispatch buffers.
pub const RAYTRACE_TILE_BUFFERS: &[&str] = &[
    "raytrace_tracing_tiles_buf_", "raytrace_denoise_tiles_buf_",
    "fast_gi_tracing_tiles_buf_", "fast_gi_denoise_tiles_buf_",
];
/// Tile-mask textures.
pub const RAYTRACE_TILE_MASK_TEXTURES: &[&str] = &[
    "tile_raytrace_denoise_tx_", "tile_raytrace_tracing_tx_",
    "tile_fast_gi_denoise_tx_", "tile_fast_gi_tracing_tx_",
];
/// Fast-GI spherical-harmonic radiance channels.
pub const FAST_GI_CHANNELS: usize = 4;

/// Scene ray-tracing options copied at init (immune to motion-blur
/// parameter changes mid-render).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RaytraceOptions {
    pub trace_max_roughness: f32,
    pub screen_trace_thickness: f32,
    pub screen_trace_quality: f32,
    pub resolution_scale: i32,
    pub backface_radiance_scale: f32,
    pub use_denoise: bool,
    pub denoise_spatial: bool,
    pub denoise_temporal: bool,
    pub denoise_bilateral: bool,
    pub use_backface_hit: bool,
}
impl Default for RaytraceOptions {
    fn default() -> Self {
        Self { trace_max_roughness: 1.0, screen_trace_thickness: 0.0,
               screen_trace_quality: 0.0, resolution_scale: 1,
               backface_radiance_scale: 0.0, use_denoise: false,
               denoise_spatial: false, denoise_temporal: false,
               denoise_bilateral: false, use_backface_hit: false }
    }
}
impl RaytraceOptions {
    /// Denoise stages chain: temporal needs spatial, bilateral needs
    /// temporal, all need the master denoise flag.
    pub fn denoise_stages(&self) -> (bool, bool, bool) {
        let spatial = self.denoise_spatial && self.use_denoise;
        let temporal = self.denoise_temporal && spatial;
        let bilateral = self.denoise_bilateral && temporal;
        (spatial, temporal, bilateral)
    }
}

/// Module state summary.
#[derive(Clone, Debug, PartialEq)]
pub struct RayTraceModule {
    pub tile_classify_dispatch_size: [i32; 3],
    pub tile_compact_dispatch_size: [i32; 3],
    pub fast_gi_schedule_dispatch_size: [i32; 3],
    pub tracing_dispatch_size: [i32; 3],
    pub fast_gi_tracing_dispatch_size: [i32; 3],
    pub options: RaytraceOptions,
    pub fast_gi_ray_count: i32,
    pub fast_gi_step_count: i32,
    pub fast_gi_ao_only: bool,
    pub use_raytracing: bool,
    pub tracing_method: RaytraceMethod,
}
impl Default for RayTraceModule {
    fn default() -> Self {
        Self {
            tile_classify_dispatch_size: [1; 3],
            tile_compact_dispatch_size: [1; 3],
            fast_gi_schedule_dispatch_size: [1; 3],
            tracing_dispatch_size: [1; 3],
            fast_gi_tracing_dispatch_size: [1; 3],
            options: RaytraceOptions::default(),
            fast_gi_ray_count: 0, fast_gi_step_count: 0,
            fast_gi_ao_only: false, use_raytracing: false,
            tracing_method: RaytraceMethod::Probe,
        }
    }
}
impl RayTraceModule {
    /// Fast GI runs when some roughness range is left to it.
    pub fn use_fast_gi(&self) -> bool {
        self.use_raytracing && self.options.trace_max_roughness < 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn state_and_stages() {
        assert_eq!(RAYTRACE_PASSES.len(), 14);
        assert_eq!(RayTraceBuffer::feedback_extent(true, [800, 600]), [1, 1]);
        let opts = RaytraceOptions { use_denoise: true,
            denoise_temporal: true, denoise_bilateral: true,
            ..Default::default() };
        // No spatial stage: the whole chain stays off.
        assert_eq!(opts.denoise_stages(), (false, false, false));
        let tex = RayTraceResultTexture::with_history(5, 6);
        assert!(tex.release_plan().swap_with_history);
        let mut module = RayTraceModule::default();
        module.use_raytracing = true;
        module.options.trace_max_roughness = 0.5;
        assert!(module.use_fast_gi());
    }
}
