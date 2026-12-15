//! Rust port of `intern/cycles/device/metal/device.mm`: Metal device
//! enumeration into device infos (unique ids, denoiser and
//! hardware-raytracing capability flags) and the capabilities report.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/metal/device.mm";
pub const ORIGINAL_LINES: u32 = 148;
pub const STATUS: &str = "written";

use std::collections::HashSet;

pub mod denoiser {
    pub const NONE: u32 = 0;
    pub const OPENIMAGEDENOISE: u32 = 1 << 0;
}

/// One usable Metal device as enumeration sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsableDevice {
    pub name: String,
    pub supports_raytracing: bool,
    pub architecture_at_least_m3: bool,
    pub oidn_supported: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetalDeviceInfo {
    pub device_type: &'static str,
    pub description: String,
    pub num: i32,
    pub display_device: bool,
    pub denoisers: u32,
    pub id: String,
    pub has_nanovdb: bool,
    pub has_mnee: bool,
    pub use_hardware_raytracing: bool,
    pub use_metalrt_by_default: bool,
}

/// Strip trademark markers from a description, as the generic layer
/// does for display names.
pub fn string_remove_trademark(text: &str) -> String {
    text.chars().filter(|c| !matches!(c, '™' | '®' | '©')).collect()
}

/// Build device infos. Ids are `METAL_` plus the device name, with an
/// index suffix when hardware ids collide. Hardware raytracing is
/// exposed only on macOS 14+ builds/OS, and defaults on for M3+.
pub fn device_metal_info(
    usable_devices: &[UsableDevice],
    macos14_available: bool,
    with_openimagedenoise: bool,
) -> Vec<MetalDeviceInfo> {
    let mut unique_ids: HashSet<String> = HashSet::new();
    let mut devices = Vec::new();
    for (index, device) in usable_devices.iter().enumerate() {
        let mut id = format!("METAL_{}", device.name);
        if unique_ids.contains(&id) {
            id = format!("{id}_ID_{index}");
        }
        unique_ids.insert(id.clone());

        let mut denoisers = denoiser::NONE;
        if with_openimagedenoise && device.oidn_supported {
            denoisers |= denoiser::OPENIMAGEDENOISE;
        }

        let use_hardware_raytracing = macos14_available && device.supports_raytracing;
        let use_metalrt_by_default = use_hardware_raytracing && device.architecture_at_least_m3;

        devices.push(MetalDeviceInfo {
            device_type: "DEVICE_METAL",
            description: string_remove_trademark(&device.name),
            num: index as i32,
            display_device: true,
            denoisers,
            id,
            has_nanovdb: true,
            has_mnee: true,
            use_hardware_raytracing,
            use_metalrt_by_default,
        });
    }
    devices
}

pub fn device_metal_create(compiled_in: bool) -> Option<&'static str> {
    compiled_in.then_some("MetalDevice")
}
pub fn device_metal_init(compiled_in: bool) -> bool {
    compiled_in
}
pub fn device_metal_exit(compiled_in: bool) -> Option<&'static str> {
    compiled_in.then_some("MetalDeviceKernels::static_deinitialize")
}

/// Capabilities text over all Metal devices (not just usable ones).
pub fn device_metal_capabilities(compiled_in: bool, all_device_names: &[String]) -> String {
    if !compiled_in {
        return String::new();
    }
    if all_device_names.is_empty() {
        return "No Metal devices found\n".to_string();
    }
    let mut result = format!("Number of devices: {}\n", all_device_names.len());
    for name in all_device_names {
        result += &format!("\t\tDevice: {name}\n");
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    fn device(name: &str, rt: bool, m3: bool, oidn: bool) -> UsableDevice {
        UsableDevice {
            name: name.into(),
            supports_raytracing: rt,
            architecture_at_least_m3: m3,
            oidn_supported: oidn,
        }
    }
    #[test]
    fn enumeration() {
        let infos = device_metal_info(
            &[device("Apple M3 (GPU - 10 cores)", true, true, true),
              device("Apple M3 (GPU - 10 cores)", true, true, false),
              device("Apple M1 (GPU - 8 cores)", false, false, true)],
            true,
            true,
        );
        assert_eq!(infos.len(), 3);
        assert_eq!(infos[0].id, "METAL_Apple M3 (GPU - 10 cores)");
        assert_eq!(infos[1].id, "METAL_Apple M3 (GPU - 10 cores)_ID_1");
        assert!(infos[0].use_metalrt_by_default);
        assert_eq!(infos[0].denoisers, denoiser::OPENIMAGEDENOISE);
        assert_eq!(infos[1].denoisers, denoiser::NONE);
        assert!(!infos[2].use_hardware_raytracing);
        assert!(infos.iter().all(|i| i.has_nanovdb && i.has_mnee && i.display_device));
        // Older OS hides hardware raytracing entirely.
        let old = device_metal_info(&[device("Apple M3", true, true, false)], false, false);
        assert!(!old[0].use_hardware_raytracing);
    }
    #[test]
    fn entry_points() {
        assert_eq!(device_metal_create(false), None);
        assert!(device_metal_init(true));
        assert!(device_metal_exit(true).is_some());
        assert_eq!(string_remove_trademark("Apple™ M2®"), "Apple M2");
        assert!(device_metal_capabilities(true, &["A".into()]).contains("Device: A"));
        assert_eq!(device_metal_capabilities(false, &["A".into()]), "");
    }
}
