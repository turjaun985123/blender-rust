//! Rust port of `intern/cycles/integrator/denoiser_dlss.cpp`: DLSS ray
//! reconstruction setup, texture conversion passes and evaluation.
//! NGX/CUDA calls are recorded as parameter descriptors over stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/denoiser_dlss.cpp";
pub const ORIGINAL_LINES: u32 = 490;
pub const STATUS: &str = "written-partial: NGX SDK, CUDA textures/surfaces and device kernels are stand-ins recording parameters";

use std::collections::HashMap;

pub const NGX_APPLICATION_ID: i32 = 100334311;
pub const MIN_DIMENSION: i32 = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceType { Cpu, Cuda, Optix, Hip, Metal }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality { Fast, Balanced, High }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PerfQuality { Dlaa, MaxQuality, Balanced, MaxPerf, UltraPerformance }

/// Quality mode derived backwards from the already-chosen upscale factor.
pub fn perf_quality(upscale_factor: f32, quality: Quality) -> PerfQuality {
    if upscale_factor <= 1.0 { return PerfQuality::Dlaa; }
    match quality {
        Quality::High => PerfQuality::MaxQuality,
        Quality::Balanced => PerfQuality::Balanced,
        Quality::Fast => {
            if upscale_factor >= 3.0 { PerfQuality::UltraPerformance }
            else { PerfQuality::MaxPerf }
        }
    }
}

/// The pass DLSS actually denoises: the display pass behind Combined.
pub fn actual_display_pass_type(display_pass: &str) -> &str { display_pass }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CudaTexture {
    pub width: i32, pub height: i32, pub components: i32, pub allocated: bool,
}
impl CudaTexture {
    pub fn init(&mut self, width: i32, height: i32, components: i32,
                fail: bool) -> Result<(), String> {
        if fail || width <= 0 || height <= 0 {
            return Err("Failed to allocate CUDA texture for DLSS".to_string());
        }
        self.width = width; self.height = height;
        self.components = components; self.allocated = true;
        Ok(())
    }
    pub fn destroy(&mut self) { self.allocated = false; }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BufferParams { pub width: i32, pub height: i32 }
#[derive(Clone, Debug, PartialEq)]
pub struct Context {
    pub buffer: BufferParams, pub denoised: BufferParams,
    pub upscale_factor: f32, pub quality: Quality,
    pub pixel_jitter: (f32, f32), pub num_samples: i32,
    pub pass_sample_count: i32,
    pub offsets: HashMap<String, i32>,
}
impl Context {
    pub fn offset(&self, name: &str) -> i32 {
        self.offsets.get(name).copied().unwrap_or(-1)
    }
}

/// Feature-creation parameters recorded in upstream order.
pub fn create_parameters(ctx: &Context) -> Vec<(String, String)> {
    let pq = format!("{:?}", perf_quality(ctx.upscale_factor, ctx.quality));
    vec![
        ("Width".into(), ctx.buffer.width.to_string()),
        ("Height".into(), ctx.buffer.height.to_string()),
        ("OutWidth".into(), ctx.denoised.width.to_string()),
        ("OutHeight".into(), ctx.denoised.height.to_string()),
        ("PerfQualityValue".into(), pq),
        ("DLSS_Denoise_Mode".into(), "DLUnified".into()),
        ("DLSS_Feature_Create_Flags".into(),
         "IsHDR|MVLowRes|AlphaUpscaling".into()),
        ("DLSS_Enable_Output_Subrects".into(), "0".into()),
        ("Use_HW_Depth".into(), "Linear".into()),
        ("DLSS_Roughness_Mode".into(), "Packed".into()),
        ("FreeMemOnReleaseFeature".into(), "1".into()),
    ]
}
/// Evaluation parameters: jitter, texture bindings, subrect, Y inversion.
pub fn evaluate_parameters(ctx: &Context) -> Vec<(String, String)> {
    vec![
        ("Reset".into(), "0".into()),
        ("Jitter_Offset_X".into(), ctx.pixel_jitter.0.to_string()),
        ("Jitter_Offset_Y".into(), ctx.pixel_jitter.1.to_string()),
        ("Color".into(), "tex_color".into()),
        ("Depth".into(), "tex_depth".into()),
        ("DiffuseAlbedo".into(), "tex_diffuse_albedo".into()),
        ("SpecularAlbedo".into(), "tex_specular_albedo".into()),
        ("GBuffer_Normals".into(), "tex_normal_roughness".into()),
        ("GBuffer_Roughness".into(), "tex_normal_roughness".into()),
        ("MotionVectors".into(), "tex_motion".into()),
        ("GBuffer_SpecularMvec".into(), "tex_specular_motion".into()),
        ("Output".into(), "tex_output".into()),
        ("DLSS_Render_Subrect_Dimensions_Width".into(),
         ctx.buffer.width.to_string()),
        ("DLSS_Render_Subrect_Dimensions_Height".into(),
         ctx.buffer.height.to_string()),
        ("DLSS_Indicator_Invert_Y_Axis".into(), "1".into()),
    ]
}

/// Guiding-pass offsets read by the surface preprocess kernel.
pub const GUIDING_PASSES: &[&str] = &[
    "denoising_depth", "denoising_albedo", "denoising_specular_albedo",
    "denoising_normal", "denoising_roughness", "denoising_backward_motion",
    "denoising_specular_motion",
];

#[derive(Clone, Debug, Default)]
pub struct DlssDenoiser {
    pub has_handle: bool,
    pub ngx_initialized: bool,
    pub textures: HashMap<String, CudaTexture>,
    pub last_width: i32,
    pub last_height: i32,
    pub last_upscale_factor: f32,
    pub error: Option<String>,
    pub log: Vec<String>,
    pub support_cache: HashMap<i32, bool>,
}
impl DlssDenoiser {
    /// Construction initialises NGX for the CUDA context/queue pair.
    pub fn new(ngx_result: &str) -> Self {
        let mut d = Self::default();
        match ngx_result {
            "ok" => { d.ngx_initialized = true; }
            "not_supported" => d.error = Some("Failed to load NGX driver".into()),
            _ => d.error = Some("Failed to initialize NGX driver".into()),
        }
        d.log.push(format!("NGX_Init app={NGX_APPLICATION_ID}"));
        d
    }
    pub fn destroy(&mut self) {
        for t in self.textures.values_mut() { t.destroy(); }
        if self.has_handle {
            self.has_handle = false;
            self.log.push("NGX_ReleaseFeature".into());
        }
        if self.ngx_initialized {
            self.ngx_initialized = false;
            self.log.push("NGX_Shutdown".into());
        }
    }
    /// Support query: CUDA/OptiX only, expensive driver call cached by
    /// device number.
    pub fn is_device_supported(&mut self, device_type: DeviceType, device_num: i32,
                               query: impl FnOnce() -> bool) -> bool {
        if !matches!(device_type, DeviceType::Cuda | DeviceType::Optix) {
            return false;
        }
        if let Some(&cached) = self.support_cache.get(&device_num) {
            return cached;
        }
        let supported = query();
        self.support_cache.insert(device_num, supported);
        supported
    }

    pub fn denoise_create_if_needed(&mut self, ctx: &Context,
                                    create_ok: bool, texture_fail: bool) -> bool {
        let recreate = self.last_width != ctx.denoised.width
            || self.last_height != ctx.denoised.height
            || self.last_upscale_factor != ctx.upscale_factor;
        if self.has_handle && !recreate { return true; }
        if self.has_handle {
            self.log.push("synchronize+NGX_ReleaseFeature".into());
            self.has_handle = false;
        }
        for t in self.textures.values_mut() { t.destroy(); }
        // Below 32px feature creation fails; disable quietly instead of
        // stopping the render.
        if ctx.denoised.width < MIN_DIMENSION || ctx.denoised.height < MIN_DIMENSION {
            self.last_width = 0;
            self.last_height = 0;
            return false;
        }
        let _params = create_parameters(ctx);
        if !create_ok {
            self.error = Some("Failed to create DLSS instance".into());
            return false;
        }
        self.has_handle = true;
        // Separate CUDA textures: Cycles' interleaved buffer cannot feed
        // DLSS directly.
        let slots: [(&str, i32, bool); 8] = [
            ("color", 4, false), ("depth", 1, false),
            ("diffuse_albedo", 4, false), ("specular_albedo", 4, false),
            ("normal_roughness", 4, false), ("motion", 2, false),
            ("specular_motion", 2, false), ("output", 4, true),
        ];
        for (name, components, is_output) in slots {
            let (w, h) = if is_output {
                (ctx.denoised.width, ctx.denoised.height)
            } else {
                (ctx.buffer.width, ctx.buffer.height)
            };
            let mut tex = CudaTexture::default();
            if tex.init(w, h, components, texture_fail).is_err() {
                self.has_handle = false;
                for t in self.textures.values_mut() { t.destroy(); }
                self.error = Some("Failed to allocate CUDA texture for DLSS".into());
                return false;
            }
            self.textures.insert(name.to_string(), tex);
        }
        self.last_width = ctx.denoised.width;
        self.last_height = ctx.denoised.height;
        self.last_upscale_factor = ctx.upscale_factor;
        true
    }
    pub fn denoise_configure_if_needed(&mut self, _ctx: &Context) -> bool { true }

    /// Colour pre/postprocess only special-case the display pass; other
    /// passes fall through to the GPU base implementation.
    pub fn color_preprocess_kernel(&self, pass_type: &str, display_pass: &str)
                                   -> &'static str {
        if pass_type != actual_display_pass_type(display_pass) {
            "base_filter_color_preprocess"
        } else {
            "filter_color_preprocess_to_surface"
        }
    }
    pub fn color_postprocess_kernel(&self, pass_type: &str, display_pass: &str)
                                    -> &'static str {
        if pass_type != actual_display_pass_type(display_pass) {
            "base_filter_color_postprocess"
        } else {
            "filter_color_postprocess_from_surface"
        }
    }
    pub fn guiding_preprocess_kernel(&self) -> &'static str {
        "filter_guiding_preprocess_to_surface"
    }
    /// Non-display passes are already handled by pre/postprocess; run is a
    /// no-op success for them.
    pub fn denoise_run(&mut self, ctx: &Context, pass_type: &str,
                       display_pass: &str, evaluate_ok: bool) -> bool {
        if pass_type != actual_display_pass_type(display_pass) { return true; }
        let _params = evaluate_parameters(ctx);
        self.log.push("NGX_EvaluateFeature".into());
        evaluate_ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ctx() -> Context {
        Context { buffer: BufferParams { width: 64, height: 64 },
                  denoised: BufferParams { width: 128, height: 128 },
                  upscale_factor: 2.0, quality: Quality::High,
                  pixel_jitter: (0.25, -0.25), num_samples: 16,
                  pass_sample_count: 12, offsets: HashMap::new() }
    }
    #[test]
    fn perf_quality_mapping() {
        assert_eq!(perf_quality(1.0, Quality::Fast), PerfQuality::Dlaa);
        assert_eq!(perf_quality(2.0, Quality::High), PerfQuality::MaxQuality);
        assert_eq!(perf_quality(2.0, Quality::Balanced), PerfQuality::Balanced);
        assert_eq!(perf_quality(2.0, Quality::Fast), PerfQuality::MaxPerf);
        assert_eq!(perf_quality(3.0, Quality::Fast), PerfQuality::UltraPerformance);
    }
    #[test]
    fn create_recreate_and_small_viewport() {
        let mut d = DlssDenoiser::new("ok");
        assert!(d.denoise_create_if_needed(&ctx(), true, false));
        assert_eq!(d.textures.len(), 8);
        assert_eq!(d.textures["depth"].components, 1);
        assert_eq!(d.textures["output"].width, 128);
        assert!(d.denoise_create_if_needed(&ctx(), true, false)); // cached
        let mut small = ctx();
        small.denoised = BufferParams { width: 16, height: 16 };
        assert!(!d.denoise_create_if_needed(&small, true, false));
        assert_eq!(d.last_width, 0);
        assert!(d.error.is_none()); // quiet disable
    }
    #[test]
    fn support_cache_and_pass_routing() {
        let mut d = DlssDenoiser::new("ok");
        let mut calls = 0;
        assert!(d.is_device_supported(DeviceType::Cuda, 0, || { calls += 1; true }));
        assert!(d.is_device_supported(DeviceType::Cuda, 0, || { calls += 1; false }));
        assert_eq!(calls, 1);
        assert!(!d.is_device_supported(DeviceType::Cpu, 1, || true));
        assert_eq!(d.color_preprocess_kernel("combined", "combined"),
                   "filter_color_preprocess_to_surface");
        assert_eq!(d.color_preprocess_kernel("shadow", "combined"),
                   "base_filter_color_preprocess");
        assert!(d.denoise_run(&ctx(), "shadow", "combined", false));
    }
}
