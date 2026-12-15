//! Rust port of `intern/cycles/integrator/denoiser_optix.cpp`: OptiX
//! denoiser creation (model selection), tiled setup and layer wiring.
pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/denoiser_optix.cpp";
pub const ORIGINAL_LINES: u32 = 292;
pub const STATUS: &str = "written-partial: OptiX/CUDA calls and device buffers are stand-ins recording layer descriptors";

pub const PASS_UNUSED: i32 = -1;
pub const PASS_ALBEDO: u32 = 1 << 0;
pub const PASS_NORMAL: u32 = 1 << 1;
pub const MAX_TILE: i32 = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceType { Cpu, Cuda, Optix, Hip, Metal }
pub fn is_device_supported(device_type: DeviceType, denoisers_optix: bool) -> bool {
    device_type == DeviceType::Optix && denoisers_optix
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelKind { Aov, Temporal, Upscale2x, TemporalUpscale2x }
pub fn model_kind(use_motion: bool, use_upscale: bool) -> ModelKind {
    match (use_motion, use_upscale) {
        (true, true) => ModelKind::TemporalUpscale2x,
        (true, false) => ModelKind::Temporal,
        (false, true) => ModelKind::Upscale2x,
        (false, false) => ModelKind::Aov,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sizes {
    pub state_bytes: usize, pub scratch_bytes: usize, pub overlap_pixels: i32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BufferParams {
    pub width: i32, pub height: i32, pub stride: i32, pub pass_stride: i32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Context {
    pub buffer: BufferParams, pub denoised: BufferParams,
    pub passes: u32, pub temporally_stable: bool, pub upscale_factor: f32,
    pub guiding_flow: i32, pub guiding_albedo: i32, pub guiding_normal: i32,
    pub guiding_stride: i32, pub guiding_pass_stride: i32,
    pub prev_output_offset: i32, pub prev_stride: i32, pub prev_pass_stride: i32,
    pub denoised_offset: i32, pub num_components: i32,
}
impl Default for Context {
    fn default() -> Self {
        Self { buffer: BufferParams::default(), denoised: BufferParams::default(),
               passes: PASS_ALBEDO | PASS_NORMAL, temporally_stable: false,
               upscale_factor: 1.0, guiding_flow: PASS_UNUSED,
               guiding_albedo: 0, guiding_normal: 3, guiding_stride: 0,
               guiding_pass_stride: 6, prev_output_offset: PASS_UNUSED,
               prev_stride: 0, prev_pass_stride: 0, denoised_offset: 3,
               num_components: 4 }
    }
}

/// OptiX image layer descriptor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageLayer {
    pub name: String, pub offset_floats: i32,
    pub width: i32, pub height: i32,
    pub row_stride_bytes: i64, pub pixel_stride_bytes: i64,
    pub format: &'static str, // FLOAT3 / FLOAT4 / FLOAT2
}
fn layer(name: &str, offset: i32, width: i32, height: i32,
         pass_stride: i32, stride: i32, format: &'static str) -> ImageLayer {
    ImageLayer { name: name.to_string(), offset_floats: offset, width, height,
                 row_stride_bytes: (pass_stride as i64) * 4 * (stride as i64),
                 pixel_stride_bytes: (pass_stride as i64) * 4, format }
}

#[derive(Clone, Debug, Default)]
pub struct OptixDenoiser {
    pub has_handle: bool,
    pub model: Option<ModelKind>,
    pub guide_albedo: bool,
    pub guide_normal: bool,
    pub alpha_mode: &'static str,
    pub is_configured: bool,
    pub configured_size: (i32, i32),
    pub state_bytes: usize,
    pub sizes: Sizes,
    pub use_pass_albedo: bool,
    pub use_pass_normal: bool,
    pub use_pass_motion: bool,
    pub use_upscale_model: bool,
    pub error: Option<String>,
    pub log: Vec<String>,
}
impl OptixDenoiser {
    pub fn new() -> Self {
        Self { alpha_mode: "COPY", ..Default::default() }
    }
    pub fn destroy(&mut self) {
        if self.has_handle {
            self.has_handle = false;
            self.log.push("optixDenoiserDestroy".into());
        }
    }
    /// Buffer entry wraps the GPU base flow in a CUDA context scope.
    pub fn denoise_buffer_scope(&mut self) -> &'static str { "CUDAContextScope" }

    pub fn denoise_create_if_needed(&mut self, ctx: &Context,
                                    create_ok: bool) -> bool {
        let use_albedo = ctx.passes & PASS_ALBEDO != 0;
        let use_normal = ctx.passes & PASS_NORMAL != 0;
        let use_motion = ctx.temporally_stable && ctx.guiding_flow != PASS_UNUSED;
        let use_upscale = ctx.upscale_factor == 2.0;
        let recreate = !self.has_handle
            || self.use_pass_albedo != use_albedo
            || self.use_pass_normal != use_normal
            || self.use_pass_motion != use_motion
            || self.use_upscale_model != use_upscale;
        if !recreate { return true; }
        self.destroy();
        self.model = Some(model_kind(use_motion, use_upscale));
        self.guide_albedo = use_albedo;
        self.guide_normal = use_normal;
        self.alpha_mode = "COPY";
        if !create_ok {
            self.error = Some("Failed to create OptiX denoiser".into());
            return false;
        }
        self.has_handle = true;
        self.use_pass_albedo = use_albedo;
        self.use_pass_normal = use_normal;
        self.use_pass_motion = use_motion;
        self.use_upscale_model = use_upscale;
        self.is_configured = false;
        true
    }

    pub fn denoise_configure_if_needed(&mut self, ctx: &Context,
                                       sizes: Sizes, setup_ok: bool) -> bool {
        let tile = (ctx.buffer.width.min(MAX_TILE), ctx.buffer.height.min(MAX_TILE));
        if self.is_configured && self.configured_size == tile { return true; }
        self.sizes = sizes;
        let tiled = tile.0 < ctx.buffer.width || tile.1 < ctx.buffer.height;
        // [state][scratch] in one allocation.
        self.state_bytes = sizes.state_bytes + sizes.scratch_bytes;
        let setup_size = if tiled {
            (tile.0 + sizes.overlap_pixels * 2, tile.1 + sizes.overlap_pixels * 2)
        } else { tile };
        self.log.push(format!("optixDenoiserSetup({},{})", setup_size.0, setup_size.1));
        if !setup_ok {
            self.error = Some("Failed to set up OptiX denoiser".into());
            return false;
        }
        self.is_configured = true;
        self.configured_size = tile;
        true
    }

    /// Build guide/image layers and invoke tiled denoising. Returns the
    /// layers plus whether previous layers are valid for temporal mode.
    pub fn denoise_run(&mut self, ctx: &Context) -> (Vec<ImageLayer>, bool) {
        let mut layers = Vec::new();
        let color_format = if ctx.num_components > 3 && self.use_upscale_model {
            "FLOAT4" } else { "FLOAT3" };
        layers.push(layer("color", ctx.denoised_offset,
                          ctx.buffer.width, ctx.buffer.height,
                          ctx.buffer.pass_stride, ctx.buffer.stride, color_format));
        let mut prev_valid = false;
        if self.use_pass_motion && ctx.prev_output_offset != PASS_UNUSED {
            layers.push(layer("previous_output", ctx.prev_output_offset,
                              ctx.denoised.width, ctx.denoised.height,
                              ctx.prev_pass_stride, ctx.prev_stride, "FLOAT3"));
            prev_valid = true;
        }
        if self.use_pass_albedo {
            layers.push(layer("albedo", ctx.guiding_albedo,
                              ctx.buffer.width, ctx.buffer.height,
                              ctx.guiding_pass_stride, ctx.guiding_stride, "FLOAT3"));
        }
        if self.use_pass_normal {
            layers.push(layer("normal", ctx.guiding_normal,
                              ctx.buffer.width, ctx.buffer.height,
                              ctx.guiding_pass_stride, ctx.guiding_stride, "FLOAT3"));
        }
        if self.use_pass_motion {
            layers.push(layer("flow", ctx.guiding_flow,
                              ctx.buffer.width, ctx.buffer.height,
                              ctx.guiding_pass_stride, ctx.guiding_stride, "FLOAT2"));
        }
        // Output aliases the colour layer at denoised resolution.
        layers.push(layer("output", ctx.denoised_offset,
                          ctx.denoised.width, ctx.denoised.height,
                          ctx.buffer.pass_stride, ctx.denoised.stride, color_format));
        let temporal_use_previous = self.use_pass_motion && prev_valid;
        self.log.push(format!(
            "optixUtilDenoiserInvokeTiled(tile={:?},overlap={})",
            self.configured_size, self.sizes.overlap_pixels));
        (layers, temporal_use_previous)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ctx() -> Context {
        Context { buffer: BufferParams { width: 8000, height: 100,
                                         stride: 8000, pass_stride: 16 },
                  denoised: BufferParams { width: 8000, height: 100,
                                           stride: 8000, pass_stride: 16 },
                  guiding_stride: 8000, ..Default::default() }
    }
    #[test]
    fn create_configure_run() {
        assert!(is_device_supported(DeviceType::Optix, true));
        assert!(!is_device_supported(DeviceType::Cuda, true));
        let mut d = OptixDenoiser::new();
        assert!(d.denoise_create_if_needed(&ctx(), true));
        assert_eq!(d.model, Some(ModelKind::Aov));
        let sizes = Sizes { state_bytes: 100, scratch_bytes: 50, overlap_pixels: 16 };
        assert!(d.denoise_configure_if_needed(&ctx(), sizes, true));
        assert_eq!(d.configured_size, (4096, 100)); // capped tile
        assert_eq!(d.state_bytes, 150);
        assert!(d.log.iter().any(|l| l.contains("4128"))); // +2*overlap
        let (layers, temporal) = d.denoise_run(&ctx());
        assert!(!temporal);
        assert!(layers.iter().any(|l| l.name == "albedo" && l.format == "FLOAT3"));
        assert!(layers.iter().any(|l| l.name == "output"));
    }
    #[test]
    fn temporal_upscale_model() {
        let mut c = ctx();
        c.temporally_stable = true;
        c.guiding_flow = 6;
        c.upscale_factor = 2.0;
        c.prev_output_offset = 0;
        let mut d = OptixDenoiser::new();
        assert!(d.denoise_create_if_needed(&c, true));
        assert_eq!(d.model, Some(ModelKind::TemporalUpscale2x));
        let (layers, temporal) = d.denoise_run(&c);
        assert!(temporal);
        assert!(layers.iter().any(|l| l.name == "flow" && l.format == "FLOAT2"));
        assert!(layers.iter().any(|l| l.name == "color" && l.format == "FLOAT4"));
    }
}
