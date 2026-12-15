//! Rust port of `intern/cycles/integrator/denoiser_oidn_gpu.cpp`: GPU OIDN
//! device matching/creation, filter execution with OOM retry, and run
//! wiring of colour/albedo/normal passes.
pub const ORIGINAL_PATH: &str = "intern/cycles/integrator/denoiser_oidn_gpu.cpp";
pub const ORIGINAL_LINES: u32 = 424;
pub const STATUS: &str = "written-partial: OIDN GPU device creation (SYCL/Metal/CUDA/HIP) and shared-buffer binding are stand-ins";

pub const PASS_ALBEDO: u32 = 1 << 0;
pub const PASS_NORMAL: u32 = 1 << 1;
pub const INITIAL_MAX_MEM_MB: i32 = 768;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceType { Cpu, Cuda, Optix, Hip, OneApi, Metal, Multi }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OidnDeviceType { Default, Cpu, Sycl, Cuda, Hip, Metal, Unknown }
pub fn oidn_device_type_to_string(t: OidnDeviceType) -> &'static str {
    match t {
        OidnDeviceType::Default => "DEFAULT", OidnDeviceType::Cpu => "CPU",
        OidnDeviceType::Sycl => "SYCL", OidnDeviceType::Cuda => "CUDA",
        OidnDeviceType::Hip => "HIP", OidnDeviceType::Metal => "METAL",
        OidnDeviceType::Unknown => "UNKNOWN",
    }
}
pub fn oidn_type_for_device(t: DeviceType) -> Option<OidnDeviceType> {
    match t {
        DeviceType::OneApi => Some(OidnDeviceType::Sycl),
        DeviceType::Hip => Some(OidnDeviceType::Hip),
        DeviceType::Cuda | DeviceType::Optix => Some(OidnDeviceType::Cuda),
        DeviceType::Metal => Some(OidnDeviceType::Metal),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceInfo {
    pub id: String, pub device_type: DeviceType, pub denoisers_oidn: bool,
    pub multi_devices: Vec<DeviceInfo>, pub num: i32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhysicalDevice {
    pub device_type: OidnDeviceType, pub name: String,
    pub pci_supported: bool, pub pci_domain: u32, pub pci_bus: u32,
    pub pci_device: u32,
}
impl PhysicalDevice {
    pub fn pci_id(&self) -> String {
        format!("{:04x}:{:02x}:{:02x}", self.pci_domain, self.pci_bus, self.pci_device)
    }
}

/// Support check. OIDN >= 2.3 trusts the device denoiser mask; older
/// versions match physical devices by name (Metal) or PCI id (others).
pub fn is_device_supported(device: &DeviceInfo, oidn_version: u32,
                           physical: &[PhysicalDevice]) -> bool {
    if device.device_type == DeviceType::Multi {
        return device.multi_devices.iter().any(|d|
            d.device_type != DeviceType::Cpu && is_device_supported(d, oidn_version, physical));
    }
    if oidn_version >= 20300 {
        return device.denoisers_oidn;
    }
    let Some(want) = oidn_type_for_device(device.device_type) else {
        return false;
    };
    if want == OidnDeviceType::Metal {
        return physical.iter().any(|p|
            p.device_type == OidnDeviceType::Metal && device.id.contains(&p.name));
    }
    physical.iter().any(|p|
        p.device_type == want && p.pci_supported
            && device.id.contains(&p.pci_id()))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExecMode { Sync, Async }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality { Fast, Balanced, High }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prefilter { None, Fast, Accurate }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilterBinding {
    pub filter: String, pub name: String, pub format: String,
    pub width: i32, pub height: i32,
    pub offset_bytes: usize, pub pixel_stride_bytes: usize,
    pub row_stride_bytes: usize, pub metal_shared: bool,
}

#[derive(Clone, Debug, Default)]
pub struct OidnDenoiserGpu {
    pub device_type: DeviceType,
    pub has_device: bool,
    pub has_filter: bool,
    pub has_albedo_filter: bool,
    pub has_normal_filter: bool,
    pub quality: Quality,
    pub use_pass_albedo: bool,
    pub use_pass_normal: bool,
    pub configured_size: (i32, i32),
    pub is_configured: bool,
    pub max_mem_mb: i32,
    pub error: Option<String>,
    pub log: Vec<String>,
    pub bindings: Vec<FilterBinding>,
}
impl Default for DeviceType { fn default() -> Self { DeviceType::Cuda } }
impl Default for Quality { fn default() -> Self { Quality::High } }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunContext {
    pub width: i32, pub height: i32,
    pub buffer_offset: i32, pub stride: i32, pub pass_stride: i32,
    pub guiding_stride: i32, pub guiding_pass_stride: i32,
    pub guiding_albedo: i32, pub guiding_normal: i32,
    pub noisy_offset: i32, pub denoised_offset: i32,
    pub passes: u32, pub prefilter: Prefilter,
}
impl Default for Prefilter { fn default() -> Self { Prefilter::Accurate } }

impl OidnDenoiserGpu {
    pub fn new(device_type: DeviceType) -> Self {
        Self { device_type, max_mem_mb: INITIAL_MAX_MEM_MB, ..Default::default() }
    }

    /// Commit+execute with OOM retry: halve maxMemoryMB and try again
    /// while the limit stays at or above 200.
    pub fn commit_and_execute_filter(&mut self, filter: &str, mode: ExecMode,
                                     results: &mut dyn Iterator<Item = &str>) -> bool {
        loop {
            self.log.push(format!("commit({filter})"));
            self.log.push(match mode {
                ExecMode::Async => format!("execute_async({filter})"),
                ExecMode::Sync => format!("execute({filter})"),
            });
            match results.next().unwrap_or("ok") {
                "ok" => return true,
                "out_of_memory" => {
                    if self.max_mem_mb < 200 {
                        self.error = Some("OIDN out of memory".into());
                        return false;
                    }
                    self.max_mem_mb /= 2;
                    self.log.push(format!("maxMemoryMB={}", self.max_mem_mb));
                }
                other => {
                    self.error = Some(other.to_string());
                    return false;
                }
            }
        }
    }

    pub fn denoise_create_if_needed(&mut self, passes: u32, quality: Quality,
                                    create_ok: bool) -> bool {
        let use_albedo = passes & PASS_ALBEDO != 0;
        let use_normal = passes & PASS_NORMAL != 0;
        let recreate = !self.has_device || !self.has_filter
            || self.use_pass_albedo != use_albedo
            || self.use_pass_normal != use_normal
            || self.quality != quality;
        if !recreate { return true; }
        // Release everything before recreating.
        self.has_device = false;
        self.has_filter = false;
        self.has_albedo_filter = false;
        self.has_normal_filter = false;
        let creation = match self.device_type {
            DeviceType::OneApi => "oidnNewSYCLDevice",
            DeviceType::Metal => "oidnNewMetalDevice",
            DeviceType::Cuda | DeviceType::Optix => "oidnNewCUDADevice",
            DeviceType::Hip => "oidnNewHIPDevice",
            _ => "",
        };
        if creation.is_empty() || !create_ok {
            self.error = Some("Failed to create OIDN device".into());
            return false;
        }
        self.log.push(creation.to_string());
        self.has_device = true;
        self.log.push("init_execution+commit_device+load_custom_weights".into());
        self.has_filter = true;
        self.has_albedo_filter = use_albedo;
        self.has_normal_filter = use_normal;
        self.use_pass_albedo = use_albedo;
        self.use_pass_normal = use_normal;
        self.quality = quality;
        self.is_configured = false;
        true
    }
    pub fn denoise_configure_if_needed(&mut self, width: i32, height: i32) -> bool {
        if self.is_configured && self.configured_size == (width, height) {
            return true;
        }
        self.configured_size = (width, height);
        self.is_configured = true;
        true
    }

    pub fn set_filter_pass(&mut self, filter: &str, name: &str,
                           width: i32, height: i32, offset_floats: i32,
                           pixel_stride_floats: i32, row_stride_floats: i32) {
        self.bindings.push(FilterBinding {
            filter: filter.to_string(), name: name.to_string(),
            format: "float3".to_string(), width, height,
            offset_bytes: (offset_floats.max(0) as usize) * 4,
            pixel_stride_bytes: (pixel_stride_floats.max(0) as usize) * 4,
            row_stride_bytes: (row_stride_floats.max(0) as usize) * 4,
            metal_shared: self.device_type == DeviceType::Metal,
        });
    }

    /// Wire colour in/out plus guiding passes; accurate prefilter runs
    /// albedo/normal filters async first; cleanAux unless fast prefilter.
    pub fn denoise_run(&mut self, ctx: &RunContext,
                       results: &mut dyn Iterator<Item = &str>) -> bool {
        self.set_filter_pass("filter", "color", ctx.width, ctx.height,
                             ctx.denoised_offset, ctx.pass_stride,
                             ctx.stride * ctx.pass_stride);
        self.set_filter_pass("filter", "output", ctx.width, ctx.height,
                             ctx.denoised_offset, ctx.pass_stride,
                             ctx.stride * ctx.pass_stride);
        if self.use_pass_albedo {
            self.set_filter_pass("filter", "albedo", ctx.width, ctx.height,
                                 ctx.guiding_albedo, ctx.guiding_pass_stride,
                                 ctx.guiding_stride * ctx.guiding_pass_stride);
            if ctx.prefilter == Prefilter::Accurate {
                self.set_filter_pass("albedo_filter", "color", ctx.width, ctx.height,
                                     ctx.guiding_albedo, ctx.guiding_pass_stride,
                                     ctx.guiding_stride * ctx.guiding_pass_stride);
                self.set_filter_pass("albedo_filter", "output", ctx.width, ctx.height,
                                     ctx.guiding_albedo, ctx.guiding_pass_stride,
                                     ctx.guiding_stride * ctx.guiding_pass_stride);
                if !self.commit_and_execute_filter("albedo_filter", ExecMode::Async, results) {
                    return false;
                }
            }
        }
        if self.use_pass_normal {
            self.set_filter_pass("filter", "normal", ctx.width, ctx.height,
                                 ctx.guiding_normal, ctx.guiding_pass_stride,
                                 ctx.guiding_stride * ctx.guiding_pass_stride);
            if ctx.prefilter == Prefilter::Accurate {
                self.set_filter_pass("normal_filter", "color", ctx.width, ctx.height,
                                     ctx.guiding_normal, ctx.guiding_pass_stride,
                                     ctx.guiding_stride * ctx.guiding_pass_stride);
                self.set_filter_pass("normal_filter", "output", ctx.width, ctx.height,
                                     ctx.guiding_normal, ctx.guiding_pass_stride,
                                     ctx.guiding_stride * ctx.guiding_pass_stride);
                if !self.commit_and_execute_filter("normal_filter", ExecMode::Async, results) {
                    return false;
                }
            }
        }
        let clean_aux = ctx.prefilter != Prefilter::Fast;
        self.log.push(format!("cleanAux={clean_aux}"));
        self.commit_and_execute_filter("filter", ExecMode::Sync, results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn dev(id: &str, t: DeviceType, oidn: bool) -> DeviceInfo {
        DeviceInfo { id: id.into(), device_type: t, denoisers_oidn: oidn,
                     multi_devices: Vec::new(), num: 0 }
    }
    #[test]
    fn support_matching() {
        let gpu = dev("CUDA_0000:01:00", DeviceType::Cuda, true);
        assert!(is_device_supported(&gpu, 20300, &[]));
        let physical = vec![PhysicalDevice {
            device_type: OidnDeviceType::Cuda, name: "RTX".into(),
            pci_supported: true, pci_domain: 0, pci_bus: 1, pci_device: 0 }];
        assert!(is_device_supported(&gpu, 20200, &physical));
        let other = dev("CUDA_0000:02:00", DeviceType::Cuda, true);
        assert!(!is_device_supported(&other, 20200, &physical));
        let metal = dev("Apple M3", DeviceType::Metal, false);
        let physical = vec![PhysicalDevice {
            device_type: OidnDeviceType::Metal, name: "Apple M3".into(),
            pci_supported: false, pci_domain: 0, pci_bus: 0, pci_device: 0 }];
        assert!(is_device_supported(&metal, 20200, &physical));
        assert_eq!(oidn_device_type_to_string(OidnDeviceType::Sycl), "SYCL");
    }
    #[test]
    fn oom_retry_halves_memory() {
        let mut d = OidnDenoiserGpu::new(DeviceType::Cuda);
        let mut results = vec!["out_of_memory", "out_of_memory", "ok"].into_iter();
        assert!(d.commit_and_execute_filter("filter", ExecMode::Sync, &mut results));
        assert_eq!(d.max_mem_mb, 192);
        let mut results = vec!["out_of_memory"].into_iter();
        assert!(!d.commit_and_execute_filter("filter", ExecMode::Sync, &mut results));
    }
    #[test]
    fn run_wiring() {
        let mut d = OidnDenoiserGpu::new(DeviceType::Cuda);
        assert!(d.denoise_create_if_needed(PASS_ALBEDO | PASS_NORMAL,
                                           Quality::High, true));
        let ctx = RunContext { width: 8, height: 8, stride: 8, pass_stride: 16,
                               guiding_stride: 8, guiding_pass_stride: 6,
                               guiding_albedo: 0, guiding_normal: 3,
                               denoised_offset: 3,
                               passes: PASS_ALBEDO | PASS_NORMAL,
                               ..Default::default() };
        let mut results = vec!["ok", "ok", "ok"].into_iter();
        assert!(d.denoise_run(&ctx, &mut results));
        assert!(d.bindings.iter().any(|b| b.name == "albedo"));
        assert!(d.log.iter().any(|l| l == "cleanAux=true"));
        assert!(d.log.iter().any(|l| l.contains("execute_async")));
    }
}
