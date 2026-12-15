//! Rust port of upstream Blender file `source/blender/compositor/utilities/intern/oidn.cc`.
//! Upstream commit: 7d892b4e. Written, unverified (no build run).
//! OpenImageDenoise device selection (preference routing, LUID then
//! UUID matching against the active GPU context) and buffer
//! creation. Omission: OIDN/GPU-platform FFI is replaced by
//! caller-supplied device enumeration data.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/utilities/intern/oidn.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 113;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: OIDN/GPU-platform FFI replaced by caller-supplied device data";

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

/// GPU identity of the active GPU context, as reported by the GPU
/// platform layer (`GPU_platform_luid` / `GPU_platform_uuid`).
#[derive(Clone, Copy, Debug, Default)]
pub struct PlatformGpuIdentity {
    pub luid: [u8; 8],
    pub luid_node_mask: u32,
    pub uuid: [u8; 16],
}

fn new_device(kind: OidnDeviceType) -> OidnDevice {
    OidnDevice { kind, system_memory_supported: kind == OidnDeviceType::Cpu }
}

/// Pick the OIDN GPU device matching the active GPU context. With no
/// GPU context OIDN chooses the best device itself. Otherwise match
/// by LUID first (plus node mask), then by UUID; LUID is preferred
/// because UUIDs are not always unique per physical device.
pub fn create_oidn_gpu_device(
    context: &Context,
    platform: &PlatformGpuIdentity,
    physical_devices: &[PhysicalDevice],
) -> OidnDevice {
    if !context.use_gpu {
        return new_device(OidnDeviceType::Default);
    }
    for (index, device) in physical_devices.iter().enumerate() {
        if device.luid_supported
            && device.luid == platform.luid
            && device.luid_node_mask == platform.luid_node_mask
        {
            return new_device(OidnDeviceType::PhysicalGpu(index));
        }
    }
    for (index, device) in physical_devices.iter().enumerate() {
        if device.uuid_supported && device.uuid == platform.uuid {
            return new_device(OidnDeviceType::PhysicalGpu(index));
        }
    }
    new_device(OidnDeviceType::Default)
}

/// Create a device from the context's denoise-device preference:
/// CPU forces a CPU device, GPU matches the active GPU context, and
/// Auto uses the CPU unless the compositor runs on the GPU.
pub fn create_oidn_device(
    context: &Context,
    platform: &PlatformGpuIdentity,
    physical_devices: &[PhysicalDevice],
) -> OidnDevice {
    match context.preferred_device {
        DenoiseDevice::Cpu => new_device(OidnDeviceType::Cpu),
        DenoiseDevice::Gpu => create_oidn_gpu_device(context, platform, physical_devices),
        DenoiseDevice::Auto => {
            if context.use_gpu {
                create_oidn_gpu_device(context, platform, physical_devices)
            } else {
                new_device(OidnDeviceType::Cpu)
            }
        }
    }
}

/// Create a buffer representing `image` on `device`: a shared
/// wrapper when the device can access host memory (the image data
/// must outlive the buffer), otherwise a device-only copy.
pub fn create_oidn_buffer(device: &OidnDevice, image: &[u8]) -> OidnBuffer {
    if device.system_memory_supported {
        OidnBuffer::Shared { byte_len: image.len() }
    } else {
        OidnBuffer::DeviceCopy(image.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(use_gpu: bool, pref: DenoiseDevice) -> Context {
        Context { use_gpu, preferred_device: pref }
    }

    #[test]
    fn preference_routing() {
        let platform = PlatformGpuIdentity::default();
        assert_eq!(
            create_oidn_device(&ctx(true, DenoiseDevice::Cpu), &platform, &[]).kind,
            OidnDeviceType::Cpu
        );
        assert_eq!(
            create_oidn_device(&ctx(false, DenoiseDevice::Auto), &platform, &[]).kind,
            OidnDeviceType::Cpu
        );
        // GPU requested but no GPU context: OIDN picks the best device.
        assert_eq!(
            create_oidn_device(&ctx(false, DenoiseDevice::Gpu), &platform, &[]).kind,
            OidnDeviceType::Default
        );
    }

    #[test]
    fn luid_match_beats_uuid_match() {
        let platform = PlatformGpuIdentity { luid: [1; 8], luid_node_mask: 3, uuid: [2; 16] };
        let devices = [
            PhysicalDevice { uuid_supported: true, uuid: [2; 16], ..Default::default() },
            PhysicalDevice {
                luid_supported: true,
                luid: [1; 8],
                luid_node_mask: 3,
                ..Default::default()
            },
        ];
        let device = create_oidn_gpu_device(&ctx(true, DenoiseDevice::Gpu), &platform, &devices);
        assert_eq!(device.kind, OidnDeviceType::PhysicalGpu(1));
    }

    #[test]
    fn buffer_shared_or_copied() {
        let host = OidnDevice { kind: OidnDeviceType::Cpu, system_memory_supported: true };
        assert_eq!(create_oidn_buffer(&host, &[1, 2, 3]), OidnBuffer::Shared { byte_len: 3 });
        let dev = OidnDevice { kind: OidnDeviceType::Default, system_memory_supported: false };
        assert_eq!(create_oidn_buffer(&dev, &[1, 2, 3]), OidnBuffer::DeviceCopy(vec![1, 2, 3]));
    }
}
