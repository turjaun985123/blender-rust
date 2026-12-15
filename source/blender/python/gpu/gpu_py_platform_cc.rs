//! `gpu.platform` module.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_platform.cc";
pub const ORIGINAL_LINES: u32 = 419;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); live GPU backend calls (GPU_platform queries, device enumeration)";

pub const MODULE_NAME: &str = "gpu.platform";
pub const DEVICE_TYPE_NAME: &str = "gpu.platform.GPUDevice";
pub const METHODS: &[&str] = &[
    "vendor_get", "renderer_get", "version_get", "device_type_get",
    "backend_type_get", "devices_get",
];
pub const DEVICE_ATTRS: &[&str] = &["index", "identifier", "name"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceKind { Apple, Nvidia, Ati, Intel, IntelUhd, Software, Qualcomm, Unknown }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OsKind { Any, Windows, Other }
/// `device_type_get()` mapping, in upstream check order. Note ATI reports
/// as "AMD", Intel UHD folds into "INTEL", and Qualcomm only matches on
/// Windows.
pub fn device_type_name(kind: DeviceKind, os: OsKind) -> &'static str {
    match kind {
        DeviceKind::Apple => "APPLE",
        DeviceKind::Nvidia => "NVIDIA",
        DeviceKind::Ati => "AMD",
        DeviceKind::Intel | DeviceKind::IntelUhd => "INTEL",
        DeviceKind::Software => "SOFTWARE",
        DeviceKind::Qualcomm if os == OsKind::Windows => "QUALCOMM",
        _ => "UNKNOWN",
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend { Vulkan, Metal, None, OpenGl, Any }
/// `backend_type_get()` mapping; `ANY`/unmatched report "UNKNOWN".
pub fn backend_type_name(backend: Backend) -> &'static str {
    match backend {
        Backend::Vulkan => "VULKAN",
        Backend::Metal => "METAL",
        Backend::None => "NONE",
        Backend::OpenGl => "OPENGL",
        Backend::Any => "UNKNOWN",
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct GpuDevice { pub index: i32, pub identifier: String, pub name: String }
/// Stand-in platform record backing the module functions.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Platform {
    pub vendor: String, pub renderer: String, pub version: String,
    pub device: DeviceKind, pub os: OsKind, pub backend: Backend,
    pub devices: Vec<GpuDevice>,
}
impl Default for DeviceKind { fn default() -> Self { Self::Unknown } }
impl Default for OsKind { fn default() -> Self { Self::Any } }
impl Default for Backend { fn default() -> Self { Self::Any } }
impl Platform {
    pub fn vendor_get(&self) -> &str { &self.vendor }
    pub fn renderer_get(&self) -> &str { &self.renderer }
    pub fn version_get(&self) -> &str { &self.version }
    pub fn device_type_get(&self) -> &'static str { device_type_name(self.device, self.os) }
    pub fn backend_type_get(&self) -> &'static str { backend_type_name(self.backend) }
    pub fn devices_get(&self) -> &[GpuDevice] { &self.devices }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn mappings() {
        assert_eq!(device_type_name(DeviceKind::Ati, OsKind::Any), "AMD");
        assert_eq!(device_type_name(DeviceKind::IntelUhd, OsKind::Any), "INTEL");
        assert_eq!(device_type_name(DeviceKind::Qualcomm, OsKind::Other), "UNKNOWN");
        assert_eq!(device_type_name(DeviceKind::Qualcomm, OsKind::Windows), "QUALCOMM");
        assert_eq!(backend_type_name(Backend::Any), "UNKNOWN");
        assert_eq!(backend_type_name(Backend::OpenGl), "OPENGL");
    }
}
