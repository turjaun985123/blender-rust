//! Rust port of `intern/cycles/device/oneapi/device.cpp`: SYCL platform
//! enumeration, filtering to usable GPU devices, device creation, and
//! the capability summary string. Platform entries are stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/device/oneapi/device.cpp";
pub const ORIGINAL_LINES: u32 = 173;
pub const STATUS: &str = "written";

/// Kind of SYCL device as reported by the runtime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyclDeviceKind {
    Gpu,
    Cpu,
    Accelerator,
    Other,
}

/// One enumerated SYCL device before Cycles filtering.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyclDeviceEntry {
    pub platform_name: String,
    pub device_name: String,
    pub kind: SyclDeviceKind,
    pub vendor: String,
    pub driver_version: String,
    pub total_memory: usize,
    pub max_compute_units: u32,
    pub supports_usm: bool,
    pub supports_hardware_raytracing: bool,
    pub is_sub_device: bool,
}

/// Cycles-facing device description produced by enumeration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OneapiDeviceInfo {
    pub id: String,
    pub description: String,
    pub total_memory: usize,
    pub max_compute_units: u32,
    pub hardware_raytracing: bool,
}

/// Whether an enumerated entry is usable by Cycles: a GPU with unified
/// shared memory, not a partition slice of a larger device (partitions
/// are exposed through the parent instead).
pub fn entry_is_usable(entry: &SyclDeviceEntry) -> bool {
    entry.kind == SyclDeviceKind::Gpu && entry.supports_usm && !entry.is_sub_device
}

/// Enumeration callback mirror: visit each entry, keep usable ones,
/// numbering them in discovery order for stable ids.
pub fn device_iterator_cb(entries: &[SyclDeviceEntry]) -> Vec<OneapiDeviceInfo> {
    let mut out = Vec::new();
    for entry in entries {
        if !entry_is_usable(entry) {
            continue;
        }
        let index = out.len();
        out.push(OneapiDeviceInfo {
            id: format!("ONEAPI_{}", index),
            description: format!("{} ({})", entry.device_name, entry.platform_name),
            total_memory: entry.total_memory,
            max_compute_units: entry.max_compute_units,
            hardware_raytracing: entry.supports_hardware_raytracing,
        });
    }
    out
}

/// Initialisation state: the SYCL runtime is loaded once; repeated init
/// is a no-op success, matching the original's guard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OneapiRuntime {
    pub initialised: bool,
    pub load_succeeded: bool,
}

impl OneapiRuntime {
    pub fn device_oneapi_init(&mut self, load: impl FnOnce() -> bool) -> bool {
        if self.initialised {
            return self.load_succeeded;
        }
        self.initialised = true;
        self.load_succeeded = load();
        self.load_succeeded
    }
}

/// Append enumerated devices to an existing list (the info entry point
/// accumulates rather than replacing, like other backends).
pub fn device_oneapi_info(
    runtime: &OneapiRuntime,
    entries: &[SyclDeviceEntry],
    devices: &mut Vec<OneapiDeviceInfo>,
) {
    if !runtime.load_succeeded {
        return;
    }
    devices.extend(device_iterator_cb(entries));
}

/// Created device handle descriptor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreatedDevice {
    pub info: OneapiDeviceInfo,
    pub headless: bool,
}

/// Create a device for `info`; fails when the runtime never loaded or
/// the info does not come from oneAPI enumeration.
pub fn device_oneapi_create(
    runtime: &OneapiRuntime,
    info: &OneapiDeviceInfo,
    headless: bool,
) -> Option<CreatedDevice> {
    if !runtime.load_succeeded || !info.id.starts_with("ONEAPI_") {
        return None;
    }
    Some(CreatedDevice { info: info.clone(), headless })
}

/// Human-readable capability summary: one line per feature, present
/// only when compiled in / supported by at least one device.
pub fn device_oneapi_capabilities(
    compiled_in: bool,
    devices: &[OneapiDeviceInfo],
) -> String {
    if !compiled_in {
        return "oneAPI device not compiled in".to_string();
    }
    let mut lines = vec![format!("oneAPI devices: {}", devices.len())];
    if devices.iter().any(|d| d.hardware_raytracing) {
        lines.push("hardware ray tracing: supported".to_string());
    } else {
        lines.push("hardware ray tracing: not supported".to_string());
    }
    lines.push("unified shared memory: required".to_string());
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn entry(kind: SyclDeviceKind, usm: bool, sub: bool) -> SyclDeviceEntry {
        SyclDeviceEntry {
            platform_name: "Intel oneAPI".into(),
            device_name: "Arc A770".into(),
            kind,
            vendor: "Intel".into(),
            driver_version: "1.0".into(),
            total_memory: 16 << 30,
            max_compute_units: 512,
            supports_usm: usm,
            supports_hardware_raytracing: true,
            is_sub_device: sub,
        }
    }
    #[test]
    fn enumeration_filters() {
        let entries = vec![
            entry(SyclDeviceKind::Gpu, true, false),
            entry(SyclDeviceKind::Cpu, true, false),
            entry(SyclDeviceKind::Gpu, false, false),
            entry(SyclDeviceKind::Gpu, true, true),
        ];
        let infos = device_iterator_cb(&entries);
        assert_eq!(infos.len(), 1);
        assert_eq!(infos[0].id, "ONEAPI_0");
        assert!(infos[0].hardware_raytracing);
    }
    #[test]
    fn init_create_capabilities() {
        let mut rt = OneapiRuntime::default();
        assert!(rt.device_oneapi_init(|| true));
        assert!(rt.device_oneapi_init(|| false));
        let infos = device_iterator_cb(&[entry(SyclDeviceKind::Gpu, true, false)]);
        assert!(device_oneapi_create(&rt, &infos[0], true).is_some());
        let caps = device_oneapi_capabilities(true, &infos);
        assert!(caps.contains("hardware ray tracing: supported"));
        assert_eq!(device_oneapi_capabilities(false, &[]), "oneAPI device not compiled in");
    }
}
