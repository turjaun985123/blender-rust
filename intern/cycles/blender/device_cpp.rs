//! Device selection: preferences + scene setting + command-line override
//! resolved to a Cycles `DeviceInfo`, with peer-memory / hardware-raytracing
//! / kernel-optimization adjustments applied.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/device.cpp";
pub const ORIGINAL_LINES: u32 = 204;
pub const STATUS: &str = "written-partial: RNA preferences and Device enumeration are stand-ins";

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
}

/// Values match the RNA enum order upstream (note the gap at 2: OpenCL).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ComputeDevice {
    Cpu = 0,
    Cuda = 1,
    Optix = 3,
    Hip = 4,
    Metal = 5,
    OneApi = 6,
}

impl ComputeDevice {
    pub fn from_enum(value: i32) -> Self {
        match value {
            1 => Self::Cuda,
            3 => Self::Optix,
            4 => Self::Hip,
            5 => Self::Metal,
            6 => Self::OneApi,
            _ => Self::Cpu,
        }
    }
    pub fn device_type(self) -> Option<DeviceType> {
        match self {
            Self::Cpu => None,
            Self::Cuda => Some(DeviceType::Cuda),
            Self::Optix => Some(DeviceType::Optix),
            Self::Hip => Some(DeviceType::Hip),
            Self::Metal => Some(DeviceType::Metal),
            Self::OneApi => Some(DeviceType::OneApi),
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SceneThreads {
    pub fixed_threads: bool,
    pub render_threads: i32,
    pub threads_override: i32,
}

/// 0 means "Cycles decides" unless fixed threads / an override applies.
pub fn blender_device_threads(scene: &SceneThreads) -> i32 {
    if scene.threads_override > 0 || scene.fixed_threads {
        scene.render_threads
    } else {
        0
    }
}

#[derive(Clone, Debug)]
pub struct CyclesPreferences {
    pub compute_device_type: i32,
    pub peer_memory: bool,
    pub metalrt: MetalRtSetting,
    pub use_oneapirt: bool,
    pub use_hiprt: bool,
    pub kernel_optimization_level: KernelOptimizationLevel,
    pub devices: Vec<(String, bool)>,
}

impl Default for CyclesPreferences {
    fn default() -> Self {
        Self { compute_device_type: 0, peer_memory: true, metalrt: MetalRtSetting::Auto,
            use_oneapirt: true, use_hiprt: true,
            kernel_optimization_level: KernelOptimizationLevel::Full, devices: Vec::new() }
    }
}

fn adjust_from_preferences(info: &mut DeviceInfo, prefs: &CyclesPreferences) {
    if !prefs.peer_memory {
        info.has_peer_memory = false;
    }
    match info.device_type {
        DeviceType::Metal => {
            info.use_hardware_raytracing = info.use_metalrt_by_default;
            match prefs.metalrt {
                MetalRtSetting::Off => info.use_hardware_raytracing = false,
                MetalRtSetting::On => info.use_hardware_raytracing = true,
                MetalRtSetting::Auto => {}
            }
        }
        DeviceType::OneApi if !prefs.use_oneapirt => {
            info.use_hardware_raytracing = false;
        }
        DeviceType::Hip if !prefs.use_hiprt => {
            info.use_hardware_raytracing = false;
        }
        _ => {}
    }
}

fn adjust_device_info(device: &mut DeviceInfo, prefs: &CyclesPreferences, preview: bool) {
    adjust_from_preferences(device, prefs);
    for info in &mut device.multi_devices {
        adjust_from_preferences(info, prefs);
    }
    // Preview disables kernel specialization.
    device.kernel_optimization_level = if preview {
        KernelOptimizationLevel::Off
    } else {
        prefs.kernel_optimization_level
    };
}

fn get_multi_device(devices: Vec<DeviceInfo>, _threads: i32, _background: bool) -> DeviceInfo {
    if devices.len() == 1 {
        return devices.into_iter().next().unwrap();
    }
    let mut multi = DeviceInfo::new("MULTI", DeviceType::Multi);
    multi.multi_devices = devices;
    multi
}

pub struct DeviceSelection {
    pub device: DeviceInfo,
    pub preferences_device: DeviceInfo,
}

/// `available` stands in for `Device::available_devices(mask)`;
/// `scene_device_gpu` is scene enum value 1 ("GPU compute");
/// `device_override` is the command-line mask type, if set.
pub fn blender_device_info(
    prefs: &CyclesPreferences,
    scene: &SceneThreads,
    background: bool,
    preview: bool,
    scene_device_gpu: bool,
    available: &[DeviceInfo],
    device_override: Option<DeviceType>,
) -> DeviceSelection {
    let mut cpu_device = available
        .iter()
        .find(|d| d.device_type == DeviceType::Cpu)
        .cloned()
        .unwrap_or_else(DeviceInfo::cpu);
    let mut preferences_device = cpu_device.clone();

    let compute = ComputeDevice::from_enum(prefs.compute_device_type);
    if let Some(wanted) = compute.device_type() {
        let mut used = Vec::new();
        for (id, enabled) in &prefs.devices {
            if !enabled {
                continue;
            }
            if let Some(info) = available
                .iter()
                .find(|d| &d.id == id && (d.device_type == wanted || d.device_type == DeviceType::Cpu))
            {
                // Driver-failing devices are enumerated for UI but never used.
                if info.meets_driver_requirement {
                    used.push(info.clone());
                }
            }
        }
        if !used.is_empty() {
            preferences_device =
                get_multi_device(used, blender_device_threads(scene), background);
        }
    }

    adjust_device_info(&mut preferences_device, prefs, preview);
    adjust_device_info(&mut cpu_device, prefs, preview);

    let device = if let Some(override_type) = device_override {
        let devices: Vec<DeviceInfo> = available
            .iter()
            .filter(|d| d.device_type == override_type && d.meets_driver_requirement)
            .cloned()
            .collect();
        let mut device = if devices.is_empty() {
            DeviceInfo::dummy("Found no Cycles device of the specified type")
        } else {
            get_multi_device(devices, blender_device_threads(scene), background)
        };
        adjust_device_info(&mut device, prefs, preview);
        device
    } else if scene_device_gpu {
        preferences_device.clone()
    } else {
        cpu_device
    };

    DeviceSelection { device, preferences_device }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn threads_and_selection() {
        assert_eq!(blender_device_threads(&SceneThreads::default()), 0);
        let fixed = SceneThreads { fixed_threads: true, render_threads: 4, threads_override: 0 };
        assert_eq!(blender_device_threads(&fixed), 4);

        let mut prefs = CyclesPreferences::default();
        prefs.compute_device_type = 1; // CUDA
        prefs.devices = vec![("CUDA_0".into(), true), ("CUDA_1".into(), true)];
        let mut bad = DeviceInfo::new("CUDA_1", DeviceType::Cuda);
        bad.meets_driver_requirement = false;
        let available = vec![DeviceInfo::cpu(), DeviceInfo::new("CUDA_0", DeviceType::Cuda), bad];
        let sel = blender_device_info(&prefs, &SceneThreads::default(), false, true, true, &available, None);
        assert_eq!(sel.device.id, "CUDA_0");
        assert_eq!(sel.device.kernel_optimization_level, KernelOptimizationLevel::Off);
        // Scene set to CPU ignores the GPU preference for rendering.
        let sel = blender_device_info(&prefs, &SceneThreads::default(), false, false, false, &available, None);
        assert_eq!(sel.device.device_type, DeviceType::Cpu);
        assert_eq!(sel.preferences_device.id, "CUDA_0");
        // Override with nothing available yields the dummy device.
        let sel = blender_device_info(&prefs, &SceneThreads::default(), false, false, true, &available, Some(DeviceType::Metal));
        assert_eq!(sel.device.device_type, DeviceType::Dummy);
    }
    #[test]
    fn metalrt_adjustment() {
        let mut prefs = CyclesPreferences::default();
        prefs.metalrt = MetalRtSetting::On;
        prefs.peer_memory = false;
        let mut info = DeviceInfo::new("METAL_0", DeviceType::Metal);
        adjust_device_info(&mut info, &prefs, false);
        assert!(info.use_hardware_raytracing);
        assert!(!info.has_peer_memory);
    }
}
