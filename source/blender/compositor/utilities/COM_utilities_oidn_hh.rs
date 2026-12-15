//! Rust port of upstream Blender file `source/blender/compositor/utilities/COM_utilities_oidn.hh`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! OpenImageDenoise device/buffer creation interface. Omission:
//! OIDN handles are local stand-ins; no OIDN FFI. Guarded upstream
//! by `WITH_OPENIMAGEDENOISE`.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/utilities/COM_utilities_oidn.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 30;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: OIDN device/buffer handles are local stand-ins; no OIDN FFI";

/// Denoise device preference, mirroring `eCompositorDenoiseDevice`
/// in DNA_scene_types.h (values verified against that header).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DenoiseDevice {
    Auto = 0,
    Cpu = 1,
    Gpu = 2,
}

impl DenoiseDevice {
    pub fn from_raw(value: i32) -> Option<Self> {
        match value {
            0 => Some(Self::Auto),
            1 => Some(Self::Cpu),
            2 => Some(Self::Gpu),
            _ => None,
        }
    }
}

/// OIDN device kinds the upstream code can request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OidnDeviceType {
    Default,
    Cpu,
    /// A specific physical GPU, identified by enumeration index.
    PhysicalGpu(usize),
}

/// One physical device as reported by OIDN enumeration.
#[derive(Clone, Debug, Default)]
pub struct PhysicalDevice {
    pub luid_supported: bool,
    pub luid: [u8; 8],
    pub luid_node_mask: u32,
    pub uuid_supported: bool,
    pub uuid: [u8; 16],
}

/// Local stand-in for the compositor `Context` fields used here.
#[derive(Clone, Copy, Debug)]
pub struct Context {
    pub use_gpu: bool,
    pub preferred_device: DenoiseDevice,
}

/// Stand-in for `oidn::DeviceRef`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OidnDevice {
    pub kind: OidnDeviceType,
    /// Whether the device can access host memory directly
    /// (`systemMemorySupported` upstream).
    pub system_memory_supported: bool,
}

/// Stand-in for `oidn::BufferRef`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OidnBuffer {
    /// Wraps host data in place; the image data must outlive it.
    Shared { byte_len: usize },
    /// Device-only storage holding a copy of the image bytes.
    DeviceCopy(Vec<u8>),
}

impl OidnBuffer {
    pub fn byte_len(&self) -> usize {
        match self {
            Self::Shared { byte_len } => *byte_len,
            Self::DeviceCopy(data) => data.len(),
        }
    }
    pub fn is_shared(&self) -> bool {
        matches!(self, Self::Shared { .. })
    }
}

/// Create an appropriate device based on the device preferences in
/// the context. The selection logic itself lives in the `.cc` port;
/// this header only declares the interface.
pub trait OidnDeviceFactory {
    fn create_oidn_device(&self, context: &Context) -> OidnDevice;
    fn create_oidn_buffer(&self, device: &OidnDevice, image: &[u8]) -> OidnBuffer;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_enum_values_match_dna() {
        assert_eq!(DenoiseDevice::Auto as i32, 0);
        assert_eq!(DenoiseDevice::Cpu as i32, 1);
        assert_eq!(DenoiseDevice::Gpu as i32, 2);
        assert_eq!(DenoiseDevice::from_raw(2), Some(DenoiseDevice::Gpu));
        assert_eq!(DenoiseDevice::from_raw(3), None);
    }

    #[test]
    fn buffer_kinds_report_length() {
        assert_eq!(OidnBuffer::Shared { byte_len: 16 }.byte_len(), 16);
        assert!(OidnBuffer::Shared { byte_len: 16 }.is_shared());
        assert_eq!(OidnBuffer::DeviceCopy(vec![0; 4]).byte_len(), 4);
    }
}
