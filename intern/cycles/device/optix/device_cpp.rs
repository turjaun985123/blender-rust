//! Rust port of `intern/cycles/device/optix/device.cpp`: OptiX loading,
//! deriving OptiX device infos from CUDA infos, and device creation.
//! CUDA/OptiX runtime calls are stand-in descriptors.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/optix/device.cpp";
pub const ORIGINAL_LINES: u32 = 132;
pub const STATUS: &str = "written";

/// Compute capability of a CUDA device, as (major, minor).
pub type ComputeCapability = (u32, u32);

/// Minimum compute capability with RT cores usable by OptiX in Cycles.
pub const MIN_COMPUTE_CAPABILITY: ComputeCapability = (7, 5);
/// Minimum driver version (major) for the OptiX ABI Cycles targets.
pub const MIN_DRIVER_MAJOR: u32 = 470;

/// CUDA device description OptiX infos are derived from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CudaDeviceInfo {
    pub id: String,
    pub description: String,
    pub compute_capability: ComputeCapability,
    pub total_memory: usize,
    pub multi_processor_count: u32,
}

/// Derived OptiX device description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptixDeviceInfo {
    pub id: String,
    pub description: String,
    pub cuda_id: String,
    pub total_memory: usize,
    pub multi_processor_count: u32,
}

/// Whether a CUDA device can serve as an OptiX device: Turing or newer
/// (RT cores) — older parts stay plain CUDA devices.
pub fn cuda_device_supports_optix(info: &CudaDeviceInfo) -> bool {
    info.compute_capability >= MIN_COMPUTE_CAPABILITY
}

/// Derive OptiX infos from CUDA infos. Pure transformation: needs no
/// OptiX API calls, only the CUDA enumeration, as in the original.
pub fn device_optix_info(cuda_devices: &[CudaDeviceInfo]) -> Vec<OptixDeviceInfo> {
    let mut out = Vec::new();
    for cuda in cuda_devices {
        if !cuda_device_supports_optix(cuda) {
            continue;
        }
        let index = out.len();
        out.push(OptixDeviceInfo {
            id: format!("OPTIX_{}", index),
            description: format!("{} (OptiX)", cuda.description),
            cuda_id: cuda.id.clone(),
            total_memory: cuda.total_memory,
            multi_processor_count: cuda.multi_processor_count,
        });
    }
    out
}

/// Initialisation outcome: library loaded, plus driver requirement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OptixRuntime {
    pub initialised: bool,
    pub loaded: bool,
    pub meets_driver_requirement: bool,
}

impl OptixRuntime {
    /// Load once; the driver check compares against the minimum and is
    /// reported separately from load success.
    pub fn device_optix_init(&mut self, load: impl FnOnce() -> bool, driver_major: u32) -> bool {
        if !self.initialised {
            self.initialised = true;
            self.loaded = load();
            self.meets_driver_requirement = driver_major >= MIN_DRIVER_MAJOR;
        }
        self.loaded
    }
    pub fn usable(&self) -> bool {
        self.loaded && self.meets_driver_requirement
    }
}

/// Created device handle descriptor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreatedDevice {
    pub info: OptixDeviceInfo,
    pub headless: bool,
}

pub fn device_optix_create(
    runtime: &OptixRuntime,
    info: &OptixDeviceInfo,
    headless: bool,
) -> Option<CreatedDevice> {
    if !runtime.usable() || !info.id.starts_with("OPTIX_") {
        return None;
    }
    Some(CreatedDevice { info: info.clone(), headless })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cuda(id: &str, cc: ComputeCapability) -> CudaDeviceInfo {
        CudaDeviceInfo {
            id: id.into(),
            description: format!("GPU {}", id),
            compute_capability: cc,
            total_memory: 12 << 30,
            multi_processor_count: 84,
        }
    }
    #[test]
    fn derivation_filters_old_parts() {
        let infos = device_optix_info(&[cuda("CUDA_0", (6, 1)), cuda("CUDA_1", (8, 9))]);
        assert_eq!(infos.len(), 1);
        assert_eq!(infos[0].id, "OPTIX_0");
        assert_eq!(infos[0].cuda_id, "CUDA_1");
    }
    #[test]
    fn init_and_create() {
        let mut rt = OptixRuntime::default();
        assert!(rt.device_optix_init(|| true, 535));
        assert!(rt.usable());
        let infos = device_optix_info(&[cuda("CUDA_0", (8, 6))]);
        assert!(device_optix_create(&rt, &infos[0], false).is_some());
        let mut old = OptixRuntime::default();
        assert!(old.device_optix_init(|| true, 460));
        assert!(!old.usable());
        assert!(device_optix_create(&old, &infos[0], false).is_none());
    }
}
