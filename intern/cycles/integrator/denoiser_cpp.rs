//! Rust port of `intern/cycles/integrator/denoiser.cpp`: effective
//! denoiser/device selection with CPU OIDN fallback, factory choice,
//! viewport auto type and kernel loading.
pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/denoiser.cpp";
pub const ORIGINAL_LINES: u32 = 314;
pub const STATUS: &str = "written-partial: Device objects and compile-time denoiser availability are stand-ins (feature flags passed in)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DenoiserType { None, Optix, OpenImageDenoise, Dlss }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceType { Cpu, Cuda, Optix, Hip, OneApi, Metal, Multi }
pub fn denoiser_bit(t: DenoiserType) -> u32 {
    match t { DenoiserType::None => 0, DenoiserType::Optix => 1,
              DenoiserType::OpenImageDenoise => 2, DenoiserType::Dlss => 4 }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceInfo {
    pub id: String, pub description: String, pub device_type: DeviceType,
    pub denoisers: u32, pub multi_devices: Vec<DeviceInfo>,
    pub graphics_interop: bool,
}
impl DeviceInfo {
    pub fn is_cpu(&self) -> bool { self.device_type == DeviceType::Cpu }
    pub fn supports(&self, t: DenoiserType) -> bool {
        self.denoisers & denoiser_bit(t) != 0
    }
    fn leaves(&self) -> Vec<&DeviceInfo> {
        if self.multi_devices.is_empty() { vec![self] }
        else { self.multi_devices.iter().flat_map(|d| d.leaves()).collect() }
    }
}

/// Compile-time availability of the denoiser backends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Features { pub optix: bool, pub oidn: bool, pub dlss: bool }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DenoiseParams {
    pub use_denoise: bool, pub denoiser_type: DenoiserType,
    pub use_gpu: bool, pub upscale_factor: f32,
}
impl Default for DenoiseParams {
    fn default() -> Self {
        Self { use_denoise: true, denoiser_type: DenoiserType::OpenImageDenoise,
               use_gpu: false, upscale_factor: 1.0 }
    }
}

/// A device is single when it is not multi and carries no sub-devices.
pub fn is_single_device(device: &DeviceInfo) -> bool {
    device.device_type != DeviceType::Multi && device.multi_devices.is_empty()
}

/// Best sub-device for a denoiser type: first supporter, preferring
/// non-CPU over CPU and graphics-interop-capable over not.
pub fn find_best_device<'a>(device: &'a DeviceInfo, denoiser_type: DenoiserType,
                            interop_wanted: bool) -> Option<&'a DeviceInfo> {
    let mut best: Option<&DeviceInfo> = None;
    for sub in device.leaves() {
        if !sub.supports(denoiser_type) { continue; }
        match best {
            None => best = Some(sub),
            Some(current) => {
                let mut replace = false;
                if !sub.is_cpu() && current.is_cpu() { replace = true; }
                if interop_wanted && sub.graphics_interop && !current.graphics_interop {
                    replace = true;
                }
                if replace { best = Some(sub); }
            }
        }
    }
    best
}

pub fn use_optix_denoiser(device: &DeviceInfo, params: &DenoiseParams,
                          features: Features) -> bool {
    features.optix && params.denoiser_type == DenoiserType::Optix
        && device.device_type == DeviceType::Optix
        && device.supports(DenoiserType::Optix)
}
pub fn use_gpu_oidn_denoiser(device: &DeviceInfo, params: &DenoiseParams,
                             features: Features) -> bool {
    features.oidn && params.denoiser_type == DenoiserType::OpenImageDenoise
        && params.use_gpu && device.supports(DenoiserType::OpenImageDenoise)
        && !device.is_cpu()
}
pub fn use_dlss_denoiser(device: &DeviceInfo, params: &DenoiseParams,
                         features: Features) -> bool {
    features.dlss && params.denoiser_type == DenoiserType::Dlss
        && matches!(device.device_type, DeviceType::Cuda | DeviceType::Optix)
        && device.supports(DenoiserType::Dlss)
}

/// Resolve effective params + the single device to denoise on. Anything
/// not runnable on a GPU backend falls back to CPU OIDN at factor 1.
pub fn get_effective_denoise_params<'a>(
    denoiser_device: &'a DeviceInfo, cpu_fallback: &'a DeviceInfo,
    params: &DenoiseParams, interop_wanted: bool, features: Features)
    -> (DenoiseParams, &'a DeviceInfo) {
    debug_assert!(params.use_denoise);
    let single = if is_single_device(denoiser_device) {
        Some(denoiser_device)
    } else {
        find_best_device(denoiser_device, params.denoiser_type, interop_wanted)
    }.unwrap_or(cpu_fallback);
    if !single.is_cpu()
        && (use_optix_denoiser(single, params, features)
            || use_gpu_oidn_denoiser(single, params, features)
            || use_dlss_denoiser(single, params, features)) {
        return (*params, single);
    }
    let mut effective = *params;
    effective.denoiser_type = DenoiserType::OpenImageDenoise;
    effective.use_gpu = false;
    effective.upscale_factor = 1.0;
    (effective, single)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DenoiserKind { Optix, OidnGpu, Dlss, OidnCpu }
/// Factory choice; None when OIDN is unavailable for the CPU fallback.
pub fn create_denoiser(denoiser_device: &DeviceInfo, cpu_fallback: &DeviceInfo,
                       params: &DenoiseParams, interop_wanted: bool,
                       features: Features) -> Option<(DenoiserKind, String)> {
    let (effective, single) = get_effective_denoise_params(
        denoiser_device, cpu_fallback, params, interop_wanted, features);
    if !single.is_cpu() {
        if use_optix_denoiser(single, &effective, features) {
            return Some((DenoiserKind::Optix, single.id.clone()));
        }
        if use_gpu_oidn_denoiser(single, &effective, features) {
            return Some((DenoiserKind::OidnGpu, single.id.clone()));
        }
        if use_dlss_denoiser(single, &effective, features) {
            return Some((DenoiserKind::Dlss, single.id.clone()));
        }
    }
    if !features.oidn { return None; }
    let device = if single.is_cpu() { single } else { cpu_fallback };
    Some((DenoiserKind::OidnCpu, device.id.clone()))
}

pub fn is_device_supported(denoiser_type: DenoiserType, device: &DeviceInfo,
                           features: Features) -> bool {
    match denoiser_type {
        DenoiserType::Optix => features.optix
            && device.device_type == DeviceType::Optix
            && device.supports(DenoiserType::Optix),
        DenoiserType::OpenImageDenoise => features.oidn
            && device.supports(DenoiserType::OpenImageDenoise),
        DenoiserType::Dlss => features.dlss
            && matches!(device.device_type, DeviceType::Cuda | DeviceType::Optix)
            && device.supports(DenoiserType::Dlss),
        DenoiserType::None => false,
    }
}

/// Viewport auto choice: GPU OIDN first, then OptiX, then CPU OIDN.
pub fn automatic_viewport_denoiser_type(device: &DeviceInfo, features: Features)
                                        -> DenoiserType {
    if features.oidn && !device.is_cpu()
        && device.supports(DenoiserType::OpenImageDenoise) {
        return DenoiserType::OpenImageDenoise;
    }
    if features.optix && device.device_type == DeviceType::Optix
        && device.supports(DenoiserType::Optix) {
        return DenoiserType::Optix;
    }
    if features.oidn { return DenoiserType::OpenImageDenoise; }
    DenoiserType::None
}

#[derive(Clone, Debug)]
pub struct Denoiser {
    pub device: DeviceInfo,
    pub params: DenoiseParams,
    pub kernels_loaded: bool,
    pub error: Option<String>,
    pub status: Option<String>,
}
impl Denoiser {
    pub fn new(device: DeviceInfo, params: DenoiseParams) -> Self {
        Self { device, params, kernels_loaded: false, error: None, status: None }
    }
    pub fn set_params(&mut self, params: DenoiseParams) {
        if params.denoiser_type == self.params.denoiser_type {
            self.params = params;
        } else {
            self.error = Some("Attempt to change denoiser type.".to_string());
        }
    }
    pub fn load_kernels(&mut self, progress: bool,
                        load: impl FnOnce() -> Result<(), String>) -> bool {
        if self.kernels_loaded { return true; }
        if progress {
            self.status = Some(
                "Loading denoising kernels (may take a few minutes the first time)"
                    .to_string());
        }
        match load() {
            Ok(()) => { self.kernels_loaded = true; true }
            Err(message) => {
                self.error = Some(if message.is_empty() {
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
    fn dev(id: &str, t: DeviceType, denoisers: u32) -> DeviceInfo {
        DeviceInfo { id: id.into(), description: id.into(), device_type: t,
                     denoisers, multi_devices: Vec::new(), graphics_interop: false }
    }
    #[test]
    fn gpu_backend_kept_cpu_fallback_otherwise() {
        let features = Features { optix: true, oidn: true, dlss: true };
        let gpu = dev("optix0", DeviceType::Optix, denoiser_bit(DenoiserType::Optix));
        let cpu = dev("cpu", DeviceType::Cpu, denoiser_bit(DenoiserType::OpenImageDenoise));
        let params = DenoiseParams { denoiser_type: DenoiserType::Optix,
                                     upscale_factor: 2.0, ..Default::default() };
        let (eff, single) = get_effective_denoise_params(&gpu, &cpu, &params, false, features);
        assert_eq!(eff.denoiser_type, DenoiserType::Optix);
        assert_eq!(single.id, "optix0");
        assert_eq!(create_denoiser(&gpu, &cpu, &params, false, features),
                   Some((DenoiserKind::Optix, "optix0".to_string())));
        // DLSS requested on CPU: falls back to CPU OIDN, factor reset.
        let params = DenoiseParams { denoiser_type: DenoiserType::Dlss,
                                     upscale_factor: 2.0, ..Default::default() };
        let (eff, _) = get_effective_denoise_params(&cpu, &cpu, &params, false, features);
        assert_eq!(eff.denoiser_type, DenoiserType::OpenImageDenoise);
        assert_eq!(eff.upscale_factor, 1.0);
        assert!(!eff.use_gpu);
    }
    #[test]
    fn best_device_and_viewport_choice() {
        let features = Features { optix: true, oidn: true, dlss: false };
        let mut multi = dev("multi", DeviceType::Multi, 0);
        multi.multi_devices = vec![
            dev("cpu", DeviceType::Cpu, denoiser_bit(DenoiserType::OpenImageDenoise)),
            dev("cuda", DeviceType::Cuda, denoiser_bit(DenoiserType::OpenImageDenoise)),
        ];
        assert!(!is_single_device(&multi));
        let best = find_best_device(&multi, DenoiserType::OpenImageDenoise, false).unwrap();
        assert_eq!(best.id, "cuda"); // non-CPU preferred
        assert_eq!(automatic_viewport_denoiser_type(&multi.multi_devices[1], features),
                   DenoiserType::OpenImageDenoise);
        assert_eq!(automatic_viewport_denoiser_type(&multi.multi_devices[0],
                   Features::default()), DenoiserType::None);
    }
}
