//! Rust port of `intern/cycles/device/metal/util.mm`: device naming
//! with GPU core count, architecture detection from the device name,
//! sort partition sizing, and usable-device filtering.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/metal/util.mm";
pub const ORIGINAL_LINES: u32 = 115;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AppleGpuArchitecture {
    M1,
    M2,
    M2Big,
    M3,
    Unknown,
}

/// Device name with the GPU core count appended so variants can be
/// told apart in benchmarks; unknown count omits the number.
pub fn get_device_name(device_name: &str, gpu_core_count: i32) -> String {
    if gpu_core_count != 0 {
        format!("{device_name} (GPU - {gpu_core_count} cores)")
    } else {
        format!("{device_name} (GPU)")
    }
}

/// Core count from the IORegistry `gpu-core-count` property; absent
/// or non-numeric values read as zero.
pub fn get_apple_gpu_core_count(registry_value: Option<i32>) -> i32 {
    registry_value.unwrap_or(0)
}

/// Architecture from the marketing name. M2 parts with more than ten
/// GPU cores are the big variant; anything unrecognised is unknown
/// (and so gets newest defaults).
pub fn get_apple_gpu_architecture(device_name: &str, gpu_core_count: i32) -> AppleGpuArchitecture {
    if device_name.contains("M1") {
        AppleGpuArchitecture::M1
    } else if device_name.contains("M2") {
        if gpu_core_count <= 10 {
            AppleGpuArchitecture::M2
        } else {
            AppleGpuArchitecture::M2Big
        }
    } else if device_name.contains("M3") {
        AppleGpuArchitecture::M3
    } else {
        AppleGpuArchitecture::Unknown
    }
}

pub const SORT_PARTITION_ENV: &str = "CYCLES_METAL_SORT_PARTITION_ELEMENTS";
pub const DEFAULT_SORT_PARTITION_ELEMENTS: i32 = 65536;

/// Sort partition size: environment override when set, else 65536
/// elements (better cache use on M1/M2 when partitioning before the
/// per-material sort).
pub fn optimal_sort_partition_elements(env_value: Option<&str>) -> i32 {
    match env_value {
        Some(text) => text.trim().parse().unwrap_or(0),
        None => DEFAULT_SORT_PARTITION_ELEMENTS,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CandidateDevice {
    pub name: String,
    pub gpu_core_count: i32,
    pub has_unified_memory: bool,
}

/// Usable devices: Apple Silicon only (name contains "Apple", not
/// Intel/AMD), unified memory required, macOS 13 floor. Enumeration
/// happens once; the caller caches the result.
pub fn get_usable_devices(
    candidates: &[CandidateDevice],
    macos_at_least_13: bool,
) -> Vec<String> {
    let mut usable = Vec::new();
    for device in candidates {
        let is_apple_silicon = macos_at_least_13
            && !device.name.contains("Intel")
            && !device.name.contains("AMD")
            && device.name.contains("Apple")
            && device.has_unified_memory;
        if is_apple_silicon {
            usable.push(get_device_name(&device.name, device.gpu_core_count));
        }
    }
    usable
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn naming_and_architecture() {
        assert_eq!(get_device_name("Apple M2 Pro", 19), "Apple M2 Pro (GPU - 19 cores)");
        assert_eq!(get_device_name("Apple M1", 0), "Apple M1 (GPU)");
        assert_eq!(get_apple_gpu_core_count(None), 0);
        assert_eq!(get_apple_gpu_architecture("Apple M1 Max", 32), AppleGpuArchitecture::M1);
        assert_eq!(get_apple_gpu_architecture("Apple M2", 10), AppleGpuArchitecture::M2);
        assert_eq!(get_apple_gpu_architecture("Apple M2 Pro", 19), AppleGpuArchitecture::M2Big);
        assert_eq!(get_apple_gpu_architecture("Apple M3", 10), AppleGpuArchitecture::M3);
        assert_eq!(get_apple_gpu_architecture("Apple M4", 10), AppleGpuArchitecture::Unknown);
    }
    #[test]
    fn partition_and_filtering() {
        assert_eq!(optimal_sort_partition_elements(None), 65536);
        assert_eq!(optimal_sort_partition_elements(Some("32768")), 32768);
        let candidates = vec![
            CandidateDevice { name: "Apple M2".into(), gpu_core_count: 10, has_unified_memory: true },
            CandidateDevice {
                name: "AMD Radeon Pro".into(),
                gpu_core_count: 0,
                has_unified_memory: false,
            },
            CandidateDevice {
                name: "Intel Iris".into(),
                gpu_core_count: 0,
                has_unified_memory: true,
            },
            CandidateDevice {
                name: "Apple M1".into(),
                gpu_core_count: 8,
                has_unified_memory: false,
            },
        ];
        assert_eq!(get_usable_devices(&candidates, true), ["Apple M2 (GPU - 10 cores)"]);
        assert!(get_usable_devices(&candidates, false).is_empty());
    }
}
