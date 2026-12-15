//! Rust port of `intern/cycles/integrator/denoiser_gpu.cpp`: GPU denoiser
//! orchestration — buffer staging, guiding preprocess, pass ordering with
//! the fake-albedo rule, and colour flip/pre/postprocess kernels.
pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/denoiser_gpu.cpp";
pub const ORIGINAL_LINES: u32 = 472;
pub const STATUS: &str = "written-partial: device queue kernels and RenderBuffers device memory are stand-ins recording kernel launches";

pub const PASS_UNUSED: i32 = -1;
pub const PASS_ALBEDO: u32 = 1 << 0;
pub const PASS_NORMAL: u32 = 1 << 1;
pub const PASS_NONE: u32 = 0;
pub const FAKE_ALBEDO: f32 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DenoiserType { Optix, OpenImageDenoise, Dlss, None }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassType { Combined, ShadowCatcherMatte, ShadowCatcher }
impl PassType {
    pub fn use_denoising_albedo(&self) -> bool {
        matches!(self, PassType::Combined | PassType::ShadowCatcherMatte)
    }
    pub fn num_components(&self) -> i32 { 3 }
}
/// Pass order: real-albedo passes first, fake-albedo pass last.
pub const PASS_ORDER: &[PassType] = &[
    PassType::Combined, PassType::ShadowCatcherMatte, PassType::ShadowCatcher,
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BufferParams {
    pub width: i32, pub height: i32, pub full_x: i32, pub full_y: i32,
    pub offset: i32, pub stride: i32, pub pass_stride: i32,
    pub combined_noisy: i32, pub combined_denoised: i32,
    pub matte_noisy: i32, pub matte_denoised: i32,
    pub shadow_noisy: i32, pub shadow_denoised: i32,
    pub albedo: i32, pub normal: i32, pub motion: i32,
    pub sample_count: i32, pub previous: i32,
}
impl BufferParams {
    pub fn noisy_offset(&self, p: PassType) -> i32 {
        match p { PassType::Combined => self.combined_noisy,
                  PassType::ShadowCatcherMatte => self.matte_noisy,
                  PassType::ShadowCatcher => self.shadow_noisy }
    }
    pub fn denoised_offset(&self, p: PassType) -> i32 {
        match p { PassType::Combined => self.combined_denoised,
                  PassType::ShadowCatcherMatte => self.matte_denoised,
                  PassType::ShadowCatcher => self.shadow_denoised }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DenoiseParams {
    pub denoiser_type: DenoiserType, pub passes: u32,
    pub temporally_stable: bool, pub upscale_factor: f32,
}
impl Default for DenoiseParams {
    fn default() -> Self {
        Self { denoiser_type: DenoiserType::OpenImageDenoise,
               passes: PASS_ALBEDO | PASS_NORMAL,
               temporally_stable: false, upscale_factor: 1.0 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DenoiseContext {
    pub params: DenoiseParams,
    pub buffer_params: BufferParams,
    pub denoised_buffer_params: BufferParams,
    pub use_guiding_passes: bool,
    pub guiding_allocated: bool,
    pub guiding_pass_albedo: i32,
    pub guiding_pass_normal: i32,
    pub guiding_pass_flow: i32,
    pub guiding_stride: i32,
    pub guiding_pass_stride: i32,
    pub prev_output_offset: i32,
    pub num_samples: i32,
    pub pass_sample_count: i32,
    pub pass_denoising_albedo: i32,
    pub pass_denoising_normal: i32,
    pub pass_motion: i32,
    pub albedo_replaced_with_fake: bool,
    pub pixel_jitter: (f32, f32),
}
impl DenoiseContext {
    pub fn new(params: DenoiseParams, buffer_params: BufferParams,
               denoised_buffer_params: BufferParams, num_samples: i32,
               allow_inplace: bool, pixel_jitter: (f32, f32)) -> Self {
        let pass_albedo = if params.passes & PASS_ALBEDO != 0 {
            buffer_params.albedo } else { PASS_UNUSED };
        let pass_normal = if params.passes & PASS_NORMAL != 0 {
            buffer_params.normal } else { PASS_UNUSED };
        let use_guiding = params.passes != PASS_NONE;
        let (g_a, g_n, g_f, g_stride, g_pass_stride, allocated) =
            if !use_guiding {
                (PASS_UNUSED, PASS_UNUSED, PASS_UNUSED, -1, -1, false)
            } else if allow_inplace {
                (pass_albedo, pass_normal, buffer_params.motion,
                 buffer_params.stride, buffer_params.pass_stride, true)
            } else {
                let mut s = 0;
                let mut a = PASS_UNUSED;
                let mut n = PASS_UNUSED;
                let mut f = PASS_UNUSED;
                if params.passes & PASS_ALBEDO != 0 { a = s; s += 3; }
                if params.passes & PASS_NORMAL != 0 { n = s; s += 3; }
                if buffer_params.motion != PASS_UNUSED { f = s; s += 2; }
                (a, n, f, buffer_params.width, s, false)
            };
        Self {
            params, buffer_params, denoised_buffer_params,
            use_guiding_passes: use_guiding, guiding_allocated: allocated,
            guiding_pass_albedo: g_a, guiding_pass_normal: g_n,
            guiding_pass_flow: g_f, guiding_stride: g_stride,
            guiding_pass_stride: g_pass_stride,
            prev_output_offset: if params.temporally_stable {
                buffer_params.previous } else { PASS_UNUSED },
            num_samples, pass_sample_count: buffer_params.sample_count,
            pass_denoising_albedo: pass_albedo,
            pass_denoising_normal: pass_normal,
            pass_motion: buffer_params.motion,
            albedo_replaced_with_fake: false, pixel_jitter,
        }
    }
    pub fn work_size(&self) -> i64 {
        (self.buffer_params.width.max(0) as i64)
            * (self.buffer_params.height.max(0) as i64)
    }
}

/// Kernel launch record standing in for the device queue.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KernelLog { pub launches: Vec<String>, pub synchronized: u32 }
impl KernelLog {
    pub fn enqueue(&mut self, name: &str, ok: bool) -> bool {
        self.launches.push(name.to_string());
        ok
    }
}

/// Flip-Y improves OptiX quality but is skipped for temporal stability.
pub fn need_flip_y(params: &DenoiseParams) -> bool {
    params.denoiser_type == DenoiserType::Optix && !params.temporally_stable
}

#[derive(Clone, Debug, Default)]
pub struct DenoiserGpu {
    pub device_id: String,
    pub params: DenoiseParams,
    pub log: KernelLog,
    pub errors: Vec<String>,
}
impl DenoiserGpu {
    pub fn new(device_id: impl Into<String>, params: DenoiseParams) -> Self {
        Self { device_id: device_id.into(), params, ..Default::default() }
    }

    /// Full buffer flow. `hooks` supplies create/configure/run results and
    /// whether the render buffer already lives on the denoiser device.
    pub fn denoise_buffer(&mut self, buffer_params: BufferParams,
                          denoised_params: BufferParams,
                          buffer_on_denoiser_device: bool,
                          num_samples: i32, allow_inplace: bool,
                          pixel_jitter: (f32, f32),
                          hooks: &mut dyn FnMut(&str, PassType) -> bool) -> bool {
        if self.device_id.is_empty() { return false; }
        let local_buffer_used = !buffer_on_denoiser_device;
        if local_buffer_used {
            // Copy to a temporary buffer on the denoiser device, copy the
            // denoised result back afterwards.
            self.log.launches.push("copy_from_device".into());
            self.log.launches.push("copy_to_device(local)".into());
        }
        let mut ctx = DenoiseContext::new(
            self.params, buffer_params, denoised_params, num_samples,
            local_buffer_used || allow_inplace, pixel_jitter);
        if !self.denoise_ensure(&mut ctx, hooks) { return false; }
        if !self.guiding_preprocess(&mut ctx) {
            self.errors.push("Error preprocessing guiding passes.".into());
            return false;
        }
        for &pass in PASS_ORDER {
            if !self.denoise_pass(&mut ctx, pass, hooks) { return false; }
        }
        if local_buffer_used {
            self.log.launches.push("copy_from_device(local)".into());
            self.log.launches.push("copy_denoised_to_render_buffers".into());
            self.log.launches.push("copy_to_device".into());
        }
        true
    }

    pub fn denoise_ensure(&mut self, _ctx: &mut DenoiseContext,
                          hooks: &mut dyn FnMut(&str, PassType) -> bool) -> bool {
        if !hooks("create", PassType::Combined) {
            self.errors.push("GPU denoiser creation has failed.".into());
            return false;
        }
        if !hooks("configure", PassType::Combined) {
            self.errors.push("GPU denoiser configuration has failed.".into());
            return false;
        }
        true
    }

    pub fn guiding_preprocess(&mut self, ctx: &mut DenoiseContext) -> bool {
        // Guiding buffer allocation is delayed to first use.
        if ctx.use_guiding_passes && !ctx.guiding_allocated {
            ctx.guiding_allocated = true;
            self.log.launches.push("alloc_guiding_buffer".into());
        }
        self.log.enqueue("filter_guiding_preprocess", true)
            && self.guiding_flip_y(ctx)
    }
    pub fn guiding_flip_y(&mut self, ctx: &DenoiseContext) -> bool {
        if !need_flip_y(&ctx.params) { return true; }
        for pass in [ctx.guiding_pass_albedo, ctx.guiding_pass_normal] {
            if pass == PASS_UNUSED { continue; }
            if !self.log.enqueue("filter_color_flip_y(guiding)", true) {
                return false;
            }
        }
        true
    }
    pub fn set_fake_albedo(&mut self, ctx: &mut DenoiseContext) -> bool {
        if ctx.use_guiding_passes && !ctx.guiding_allocated {
            ctx.guiding_allocated = true;
            self.log.launches.push("alloc_guiding_buffer".into());
        }
        self.log.enqueue("filter_guiding_set_fake_albedo", true)
    }
    pub fn color_preprocess(&mut self, ctx: &DenoiseContext,
                            _pass: PassType) -> bool {
        // Only OptiX needs colour preprocessing (flip + scale).
        if ctx.params.denoiser_type != DenoiserType::Optix { return true; }
        if !self.color_flip_y(ctx, false) { return false; }
        self.log.enqueue("filter_color_preprocess", true)
    }
    pub fn color_postprocess(&mut self, ctx: &DenoiseContext,
                             _pass: PassType) -> bool {
        if !self.color_flip_y(ctx, true) { return false; }
        self.log.enqueue("filter_color_postprocess", true)
    }
    pub fn color_flip_y(&mut self, ctx: &DenoiseContext, _denoised: bool) -> bool {
        if !need_flip_y(&ctx.params) { return true; }
        self.log.enqueue("filter_color_flip_y", true)
    }
    /// Read noisy colour into the denoised slot via the pass accessor.
    pub fn color_read(&mut self, _ctx: &DenoiseContext, pass: PassType) {
        self.log.launches.push(format!("pass_accessor_read({pass:?},noisy)"));
    }

    pub fn denoise_pass(&mut self, ctx: &mut DenoiseContext, pass: PassType,
                        hooks: &mut dyn FnMut(&str, PassType) -> bool) -> bool {
        if ctx.buffer_params.noisy_offset(pass) == PASS_UNUSED {
            return true; // pass not present: nothing to do
        }
        if ctx.buffer_params.denoised_offset(pass) == PASS_UNUSED {
            return false; // present but nowhere to write
        }
        if pass.use_denoising_albedo() {
            if ctx.albedo_replaced_with_fake {
                self.errors.push(
                    "Pass which requires albedo is denoised after fake albedo \
                     has been set.".into());
                return false;
            }
        } else if ctx.use_guiding_passes && !ctx.albedo_replaced_with_fake {
            ctx.albedo_replaced_with_fake = true;
            if !self.set_fake_albedo(ctx) {
                self.errors.push("Error replacing real albedo with the fake one.".into());
                return false;
            }
        }
        if !self.color_preprocess(ctx, pass) { return false; }
        if !hooks("run", pass) { return false; }
        if !self.color_postprocess(ctx, pass) { return false; }
        self.log.synchronized += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bp() -> BufferParams {
        BufferParams { width: 4, height: 4, stride: 4, pass_stride: 20,
            combined_noisy: 0, combined_denoised: 3,
            matte_noisy: 6, matte_denoised: 9,
            shadow_noisy: 12, shadow_denoised: 15,
            albedo: 18, normal: 21, motion: PASS_UNUSED,
            sample_count: PASS_UNUSED, previous: PASS_UNUSED,
            ..Default::default() }
    }
    #[test]
    fn pass_order_and_fake_albedo() {
        let mut d = DenoiserGpu::new("cuda0", DenoiseParams::default());
        let mut runs = Vec::new();
        let ok = d.denoise_buffer(bp(), bp(), true, 16, false, (0.0, 0.0),
            &mut |what, pass| {
                if what == "run" { runs.push(pass); }
                true
            });
        assert!(ok);
        assert_eq!(runs, PASS_ORDER.to_vec());
        assert!(d.log.launches.iter()
            .any(|l| l == "filter_guiding_set_fake_albedo"));
        assert_eq!(d.log.synchronized, 3);
    }
    #[test]
    fn missing_passes_and_optix_flip() {
        let mut params = bp();
        params.matte_noisy = PASS_UNUSED; // skipped silently
        let mut d = DenoiserGpu::new("optix0", DenoiseParams {
            denoiser_type: DenoiserType::Optix, ..Default::default() });
        let ok = d.denoise_buffer(params, params, false, 16, false, (0.0, 0.0),
            &mut |_, _| true);
        assert!(ok);
        assert!(d.log.launches.iter().any(|l| l == "copy_from_device"));
        assert!(d.log.launches.iter().any(|l| l.contains("flip_y")));
        // Denoised slot missing for a present pass: hard failure.
        let mut bad = bp();
        bad.combined_denoised = PASS_UNUSED;
        let mut d = DenoiserGpu::new("cuda0", DenoiseParams::default());
        assert!(!d.denoise_buffer(bad, bad, true, 16, false, (0.0, 0.0),
                                  &mut |_, _| true));
    }
}
