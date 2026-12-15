//! Rust port of `intern/cycles/integrator/denoiser_gpu.h`: declaration of
//! the GPU denoiser base with its pass/context bookkeeping types.
pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/denoiser_gpu.h";
pub const ORIGINAL_LINES: u32 = 158;
pub const STATUS: &str = "written-partial: DeviceQueue/RenderBuffers/device memory are stand-ins";

pub const PASS_UNUSED: i32 = -1;
pub const PASS_ALBEDO: u32 = 1 << 0;
pub const PASS_NORMAL: u32 = 1 << 1;
pub const PASS_NONE: u32 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassType {
    Combined, ShadowCatcher, ShadowCatcherMatte, DenoisingAlbedo,
    DenoisingNormal, Motion, SampleCount, DenoisingPrevious,
}
impl PassType {
    pub fn num_components(&self) -> i32 {
        match self { PassType::Motion => 2, PassType::SampleCount => 1, _ => 3 }
    }
    /// Combined/matte read real albedo; shadow catcher does not.
    pub fn use_denoising_albedo(&self) -> bool {
        matches!(self, PassType::Combined | PassType::ShadowCatcherMatte)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BufferParams {
    pub width: i32, pub height: i32, pub full_x: i32, pub full_y: i32,
    pub offset: i32, pub stride: i32, pub pass_stride: i32,
    pub combined_noisy: i32, pub combined_denoised: i32,
    pub shadow_noisy: i32, pub shadow_denoised: i32,
    pub matte_noisy: i32, pub matte_denoised: i32,
    pub albedo: i32, pub normal: i32, pub motion: i32,
    pub sample_count: i32, pub previous: i32,
}
impl BufferParams {
    pub fn pass_offset(&self, pass: PassType, denoised: bool) -> i32 {
        match (pass, denoised) {
            (PassType::Combined, false) => self.combined_noisy,
            (PassType::Combined, true) => self.combined_denoised,
            (PassType::ShadowCatcher, false) => self.shadow_noisy,
            (PassType::ShadowCatcher, true) => self.shadow_denoised,
            (PassType::ShadowCatcherMatte, false) => self.matte_noisy,
            (PassType::ShadowCatcherMatte, true) => self.matte_denoised,
            (PassType::DenoisingAlbedo, _) => self.albedo,
            (PassType::DenoisingNormal, _) => self.normal,
            (PassType::Motion, _) => self.motion,
            (PassType::SampleCount, _) => self.sample_count,
            (PassType::DenoisingPrevious, _) => self.previous,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DenoisePass {
    pub pass_type: PassType,
    pub noisy_offset: i32,
    pub denoised_offset: i32,
    pub num_components: i32,
    pub use_denoising_albedo: bool,
}
impl DenoisePass {
    pub fn new(pass_type: PassType, params: &BufferParams) -> Self {
        Self { pass_type,
               noisy_offset: params.pass_offset(pass_type, false),
               denoised_offset: params.pass_offset(pass_type, true),
               num_components: pass_type.num_components(),
               use_denoising_albedo: pass_type.use_denoising_albedo() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DenoiseParams {
    pub passes: u32, pub temporally_stable: bool, pub upscale_factor: f32,
}
impl Default for DenoiseParams {
    fn default() -> Self {
        Self { passes: PASS_ALBEDO | PASS_NORMAL,
               temporally_stable: false, upscale_factor: 1.0 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DenoiseContext {
    pub buffer_params: BufferParams,
    pub denoised_buffer_params: BufferParams,
    pub prev_output_offset: i32,
    pub prev_output_stride: i32,
    pub prev_output_pass_stride: i32,
    pub guiding_allocated: bool,
    pub guiding_pass_albedo: i32,
    pub guiding_pass_normal: i32,
    pub guiding_pass_flow: i32,
    pub guiding_stride: i32,
    pub guiding_pass_stride: i32,
    pub use_guiding_passes: bool,
    pub num_samples: i32,
    pub pass_sample_count: i32,
    pub pass_denoising_albedo: i32,
    pub pass_denoising_normal: i32,
    pub pass_motion: i32,
    pub albedo_replaced_with_fake: bool,
    pub pixel_jitter: (f32, f32),
}
impl DenoiseContext {
    /// Guiding storage layout: in-place aliases the render buffer offsets;
    /// otherwise a packed side buffer (albedo 3, normal 3, flow 2).
    pub fn new(params: &DenoiseParams, buffer_params: BufferParams,
               denoised_buffer_params: BufferParams, num_samples: i32,
               allow_inplace: bool, pixel_jitter: (f32, f32)) -> Self {
        let pass_motion = buffer_params.motion;
        let pass_albedo = if params.passes & PASS_ALBEDO != 0 {
            buffer_params.albedo } else { PASS_UNUSED };
        let pass_normal = if params.passes & PASS_NORMAL != 0 {
            buffer_params.normal } else { PASS_UNUSED };
        let (prev_offset, prev_stride, prev_pass_stride) =
            if params.temporally_stable {
                (buffer_params.previous, buffer_params.stride,
                 buffer_params.pass_stride)
            } else { (PASS_UNUSED, -1, -1) };
        let use_guiding = params.passes != PASS_NONE;
        let (g_albedo, g_normal, g_flow, g_stride, g_pass_stride, allocated) =
            if !use_guiding {
                (PASS_UNUSED, PASS_UNUSED, PASS_UNUSED, -1, -1, false)
            } else if allow_inplace {
                (pass_albedo, pass_normal, pass_motion,
                 buffer_params.stride, buffer_params.pass_stride, true)
            } else {
                let mut stride = 0;
                let mut a = PASS_UNUSED;
                let mut n = PASS_UNUSED;
                let mut f = PASS_UNUSED;
                if params.passes & PASS_ALBEDO != 0 { a = stride; stride += 3; }
                if params.passes & PASS_NORMAL != 0 { n = stride; stride += 3; }
                if pass_motion != PASS_UNUSED { f = stride; stride += 2; }
                (a, n, f, buffer_params.width, stride, false)
            };
        Self {
            buffer_params, denoised_buffer_params,
            prev_output_offset: prev_offset, prev_output_stride: prev_stride,
            prev_output_pass_stride: prev_pass_stride,
            guiding_allocated: allocated,
            guiding_pass_albedo: g_albedo, guiding_pass_normal: g_normal,
            guiding_pass_flow: g_flow, guiding_stride: g_stride,
            guiding_pass_stride: g_pass_stride,
            use_guiding_passes: use_guiding, num_samples,
            pass_sample_count: buffer_params.sample_count,
            pass_denoising_albedo: pass_albedo,
            pass_denoising_normal: pass_normal,
            pass_motion, albedo_replaced_with_fake: false, pixel_jitter,
        }
    }
    pub fn guiding_buffer_floats(&self) -> usize {
        (self.buffer_params.width.max(0) as usize)
            * (self.buffer_params.height.max(0) as usize)
            * (self.guiding_pass_stride.max(0) as usize)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DenoiserGpu { pub has_queue: bool, pub device_id: String }
impl DenoiserGpu {
    pub fn interface() -> &'static [&'static str] {
        &["denoise_buffer", "denoise_ensure", "denoise_create_if_needed",
          "denoise_configure_if_needed", "denoise_color_read",
          "denoise_filter_color_preprocess", "denoise_filter_color_postprocess",
          "denoise_filter_color_flip_y", "denoise_filter_guiding_flip_y",
          "denoise_filter_guiding_set_fake_albedo",
          "denoise_filter_guiding_preprocess", "denoise_pass", "denoise_run"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn params() -> BufferParams {
        BufferParams { width: 8, height: 4, stride: 8, pass_stride: 16,
                       albedo: 4, normal: 7, motion: 10, sample_count: 12,
                       previous: 13, combined_noisy: 0, combined_denoised: 3,
                       ..Default::default() }
    }
    #[test]
    fn packed_guiding_layout() {
        let ctx = DenoiseContext::new(&DenoiseParams::default(), params(),
                                      params(), 16, false, (0.0, 0.0));
        assert_eq!(ctx.guiding_pass_albedo, 0);
        assert_eq!(ctx.guiding_pass_normal, 3);
        assert_eq!(ctx.guiding_pass_flow, 6);
        assert_eq!(ctx.guiding_pass_stride, 8);
        assert_eq!(ctx.guiding_buffer_floats(), 8 * 4 * 8);
        assert!(!ctx.guiding_allocated);
    }
    #[test]
    fn inplace_guiding_aliases_buffer() {
        let ctx = DenoiseContext::new(&DenoiseParams::default(), params(),
                                      params(), 16, true, (0.5, -0.5));
        assert_eq!(ctx.guiding_pass_albedo, 4);
        assert_eq!(ctx.guiding_pass_stride, 16);
        let pass = DenoisePass::new(PassType::Combined, &params());
        assert_eq!(pass.denoised_offset, 3);
        assert!(pass.use_denoising_albedo);
    }
}
