//! Cycles device selection declarations (Blender integration).
//! Stand-ins replace DNA/RNA; selection logic lives in `device_cpp`.
//! `preferences_device` also reports the globally chosen device, which
//! denoiser device selection needs.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/device.h";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written-partial: bpy/RNA and DNA Scene/UserDef are stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DeviceType { Cpu, Cuda, Optix, Hip, Metal, OneApi, Multi, Dummy }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KernelOptimizationLevel { Off, Full }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetalRtSetting { Auto, Off, On }

#[derive(Clone, Debug, PartialEq)]
pub struct DeviceInfo {
    pub id: String,
    pub device_type: DeviceType,
    pub has_peer_memory: bool,
    pub use_hardware_raytracing: bool,
    pub use_metalrt_by_default: bool,
    pub meets_driver_requirement: bool,
    pub kernel_optimization_level: KernelOptimizationLevel,
    pub multi_devices: Vec<DeviceInfo>,
    pub dummy_reason: Option<String>,
}

impl DeviceInfo {
    pub fn new(id: impl Into<String>, device_type: DeviceType) -> Self {
        Self { id: id.into(), device_type, has_peer_memory: true,
            use_hardware_raytracing: true, use_metalrt_by_default: false,
            meets_driver_requirement: true,
            kernel_optimization_level: KernelOptimizationLevel::Full,
            multi_devices: Vec::new(), dummy_reason: None }
    }
    pub fn cpu() -> Self { Self::new("CPU", DeviceType::Cpu) }
    pub fn dummy(reason: impl Into<String>) -> Self {
        let mut d = Self::new("DUMMY", DeviceType::Dummy);
        d.dummy_reason = Some(reason.into());
        d.meets_driver_requirement = false;
        d
    }
    pub fn is_gpu(&self) -> bool {
        let gpu = |t: DeviceType| !matches!(t, DeviceType::Cpu | DeviceType::Dummy);
        gpu(self.device_type) || self.multi_devices.iter().any(|d| gpu(d.device_type))
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SceneThreads {
    pub fixed_threads: bool,
    pub render_threads: i32,
    pub threads_override: i32,
}

/// Cycles add-on preferences as read through RNA upstream.
#[derive(Clone, Debug)]
pub struct CyclesPreferences {
    pub compute_device_type: i32,
    pub peer_memory: bool,
    pub metalrt: MetalRtSetting,
    pub use_oneapirt: bool,
    pub use_hiprt: bool,
    pub kernel_optimization_level: KernelOptimizationLevel,
    pub devices: Vec<(String, bool)>, // (id, enabled)
}

impl Default for CyclesPreferences {
    fn default() -> Self {
        Self { compute_device_type: 0, peer_memory: true, metalrt: MetalRtSetting::Auto,
            use_oneapirt: true, use_hiprt: true,
            kernel_optimization_level: KernelOptimizationLevel::Full, devices: Vec::new() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dummy_is_not_gpu() {
        assert!(!DeviceInfo::dummy("none").is_gpu());
        assert!(DeviceInfo::new("CUDA_0", DeviceType::Cuda).is_gpu());
    }
}
