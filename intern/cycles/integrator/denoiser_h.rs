//! Rust port of `intern/cycles/integrator/denoiser.h`: denoiser interface,
//! parameters and device-selection declarations.
pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/denoiser.h";
pub const ORIGINAL_LINES: u32 = 138;
pub const STATUS: &str = "written-partial: Device/BufferParams/RenderBuffers/Progress types are stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DenoiserType { None, Optix, OpenImageDenoise, Dlss }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DenoiserQuality { Fast, Balanced, High }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DenoiserPrefilter { None, Fast, Accurate }

pub const PASS_ALBEDO: u32 = 1 << 0;
pub const PASS_NORMAL: u32 = 1 << 1;
pub const PASS_NONE: u32 = 0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DenoiseParams {
    pub use_denoise: bool,
    pub denoiser_type: DenoiserType,
    pub quality: DenoiserQuality,
    pub prefilter: DenoiserPrefilter,
    pub passes: u32,
    pub use_gpu: bool,
    pub temporally_stable: bool,
    pub upscale_factor: f32,
}
impl Default for DenoiseParams {
    fn default() -> Self {
        Self { use_denoise: false, denoiser_type: DenoiserType::None,
               quality: DenoiserQuality::High,
               prefilter: DenoiserPrefilter::Accurate, passes: PASS_ALBEDO | PASS_NORMAL,
               use_gpu: false, temporally_stable: false, upscale_factor: 1.0 }
    }
}
impl DenoiseParams {
    pub fn use_albedo(&self) -> bool { self.passes & PASS_ALBEDO != 0 }
    pub fn use_normal(&self) -> bool { self.passes & PASS_NORMAL != 0 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceType { Cpu, Cuda, Optix, Hip, OneApi, Metal, Multi }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceInfo {
    pub id: String,
    pub description: String,
    pub device_type: DeviceType,
    pub denoisers: u32, // bitmask by DenoiserType discriminant order below
    pub multi_devices: Vec<DeviceInfo>,
    pub num: i32,
}
pub fn denoiser_bit(t: DenoiserType) -> u32 {
    match t {
        DenoiserType::None => 0, DenoiserType::Optix => 1 << 0,
        DenoiserType::OpenImageDenoise => 1 << 1, DenoiserType::Dlss => 1 << 2,
    }
}
impl DeviceInfo {
    pub fn supports(&self, t: DenoiserType) -> bool {
        self.denoisers & denoiser_bit(t) != 0
    }
    pub fn is_cpu(&self) -> bool { self.device_type == DeviceType::Cpu }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BufferParams {
    pub width: i32, pub height: i32,
    pub full_x: i32, pub full_y: i32,
    pub offset: i32, pub stride: i32, pub pass_stride: i32,
}
impl BufferParams {
    pub fn num_pixels(&self) -> i64 {
        (self.width.max(0) as i64) * (self.height.max(0) as i64)
    }
}

/// Base denoiser state shared by all implementations.
#[derive(Clone, Debug)]
pub struct Denoiser {
    pub device: DeviceInfo,
    pub params: DenoiseParams,
    pub kernels_loaded: bool,
    pub cancelled: bool,
    pub error: Option<String>,
}
impl Denoiser {
    pub fn new(device: DeviceInfo, params: DenoiseParams) -> Self {
        debug_assert!(params.use_denoise);
        Self { device, params, kernels_loaded: false, cancelled: false, error: None }
    }
    /// Changing the denoiser type through set_params is an error.
    pub fn set_params(&mut self, params: DenoiseParams) -> Result<(), &'static str> {
        if params.denoiser_type == self.params.denoiser_type {
            self.params = params;
            Ok(())
        } else {
            Err("Attempt to change denoiser type.")
        }
    }
    pub fn get_params(&self) -> &DenoiseParams { &self.params }
    pub fn get_denoiser_device(&self) -> &DeviceInfo { &self.device }
    pub fn is_cancelled(&self) -> bool { self.cancelled }
    pub fn set_error(&mut self, error: impl Into<String>) {
        self.error = Some(error.into());
    }
    /// Kernel loading is once-only; the loader closure stands in for the
    /// device call and returns its error message on failure.
    pub fn load_kernels(&mut self, load: impl FnOnce() -> Result<(), String>) -> bool {
        if self.kernels_loaded { return true; }
        match load() {
            Ok(()) => { self.kernels_loaded = true; true }
            Err(message) => {
                self.set_error(if message.is_empty() {
                    "Failed loading denoising kernel, see console for errors".to_string()
                } else { message });
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn device() -> DeviceInfo {
        DeviceInfo { id: "cuda0".into(), description: "GPU".into(),
                     device_type: DeviceType::Cuda,
                     denoisers: denoiser_bit(DenoiserType::Optix),
                     multi_devices: Vec::new(), num: 0 }
    }
    #[test]
    fn params_and_kernel_loading() {
        let params = DenoiseParams { use_denoise: true,
            denoiser_type: DenoiserType::Optix, ..Default::default() };
        let mut d = Denoiser::new(device(), params);
        assert!(d.device.supports(DenoiserType::Optix));
        let wrong = DenoiseParams { denoiser_type: DenoiserType::Dlss, ..params };
        assert!(d.set_params(wrong).is_err());
        assert!(d.load_kernels(|| Ok(())));
        assert!(d.load_kernels(|| Err("boom".into()))); // already loaded
        assert!(params.use_albedo() && params.use_normal());
    }
}
