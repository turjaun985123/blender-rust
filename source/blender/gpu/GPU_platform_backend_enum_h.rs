//! Rust port of upstream Blender file `source/blender/gpu/GPU_platform_backend_enum.h`.
//! Upstream commit: 7d892b4e. Backend type bitmask shared with C code.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_platform_backend_enum.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 22;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Backend identifiers; values are bit flags except `Any`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum GpuBackendType {
    #[default]
    None = 0,
    OpenGl = 1 << 0,
    Metal = 1 << 1,
    Vulkan = 1 << 3,
    Any = 0xFFFF_FFFF,
}
impl GpuBackendType {
    pub fn bits(self) -> u32 { self as u32 }
    pub fn from_bits(bits: u32) -> Option<Self> {
        match bits {
            0 => Some(Self::None),
            1 => Some(Self::OpenGl),
            2 => Some(Self::Metal),
            8 => Some(Self::Vulkan),
            0xFFFF_FFFF => Some(Self::Any),
            _ => None,
        }
    }
    pub fn is_concrete(self) -> bool {
        matches!(self, Self::OpenGl | Self::Metal | Self::Vulkan)
    }
    /// Mask test used when a feature lists acceptable backends.
    pub fn matches_mask(self, mask: u32) -> bool {
        mask == Self::Any.bits() || (self.bits() & mask) != 0
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::OpenGl => "OpenGL",
            Self::Metal => "Metal",
            Self::Vulkan => "Vulkan",
            Self::Any => "Any",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn values() {
        assert_eq!(GpuBackendType::Vulkan.bits(), 8);
        assert_eq!(GpuBackendType::from_bits(2), Some(GpuBackendType::Metal));
        assert!(GpuBackendType::OpenGl.matches_mask(GpuBackendType::Any.bits()));
        assert!(!GpuBackendType::OpenGl.matches_mask(GpuBackendType::Vulkan.bits()));
    }
}
