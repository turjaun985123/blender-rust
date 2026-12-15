//! Rust mirror of upstream `intern/cycles/scene/pass.h`.
//! Render pass mode/info/node declaration. PassType values mirror
//! `kernel/types.h` (verified against that enum).

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/pass.h";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str = "written";

/// `PASS_UNUSED` upstream: `~0` as int.
pub const PASS_UNUSED: i32 = -1;
pub const PASS_ANY: i32 = -1;

macro_rules! pass_types {
    ($($name:ident = $value:expr),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[repr(i32)]
        pub enum PassType { $($name = $value),+ }
        impl PassType {
            pub fn from_i32(v: i32) -> Option<Self> {
                match v { $($value => Some(Self::$name),)+ _ => None }
            }
            pub fn as_i32(self) -> i32 { self as i32 }
        }
    };
}
pass_types! {
    None = 0, Combined = 1, Emission = 2, Background = 3, Ao = 4,
    Diffuse = 5, DiffuseDirect = 6, DiffuseIndirect = 7,
    Glossy = 8, GlossyDirect = 9, GlossyIndirect = 10,
    Transmission = 11, TransmissionDirect = 12, TransmissionIndirect = 13,
    Volume = 14, VolumeDirect = 15, VolumeIndirect = 16,
    VolumeScatter = 17, VolumeTransmit = 18, CategoryLightEnd = 31,
    Depth = 32, Position = 33, Normal = 34, Roughness = 35, Uv = 36,
    ObjectId = 37, MaterialId = 38, Motion = 39, MotionWeight = 40,
    Cryptomatte = 41, AovColor = 42, AovValue = 43,
    AdaptiveAuxBuffer = 44, SampleCount = 45, DiffuseColor = 46,
    GlossyColor = 47, TransmissionColor = 48, Mist = 49, RenderTime = 50,
    ShadowCatcher = 51, ShadowCatcherSampleCount = 52, ShadowCatcherMatte = 53,
    GuidingColor = 54, GuidingProbability = 55, GuidingAvgRoughness = 56,
    VolumeMajorant = 57, VolumeMajorantSampleCount = 58, CategoryDataEnd = 63,
    DenoisingAlbedo = 64, DenoisingSpecularAlbedo = 65, DenoisingNormal = 66,
    DenoisingRoughness = 67, DenoisingDepth = 68,
    DenoisingBackwardMotion = 69, DenoisingSpecularMotion = 70,
    CategoryDenoisingEnd = 95, BakePrimitive = 96, BakeSeed = 97,
    BakeDifferential = 98, CategoryBakeEnd = 127, DenoisingPrevious = 128,
    Num = 129
}
impl Default for PassType {
    fn default() -> Self { Self::None }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PassMode { Noisy = 0, Denoised = 1 }
impl Default for PassMode {
    fn default() -> Self { Self::Denoised }
}

/// Per-pass layout/behaviour descriptor; defaults match upstream struct.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PassInfo {
    pub num_components: i32,
    pub use_filter: bool,
    pub use_exposure: bool,
    pub is_written: bool,
    pub scale: f32,
    pub divide_type: PassType,
    pub direct_type: PassType,
    pub indirect_type: PassType,
    pub use_compositing: bool,
    pub use_denoising_albedo: bool,
    pub support_denoise: bool,
}
impl Default for PassInfo {
    fn default() -> Self {
        Self {
            num_components: -1, use_filter: false, use_exposure: false,
            is_written: true, scale: 1.0,
            divide_type: PassType::None, direct_type: PassType::None,
            indirect_type: PassType::None, use_compositing: false,
            use_denoising_albedo: true, support_denoise: false,
        }
    }
}

/// Socket table: (name, UI name, default description).
pub const SOCKETS: &[(&str, &str, &str)] = &[
    ("type", "Type", "PASS_COMBINED"),
    ("mode", "Mode", "DENOISED"),
    ("name", "Name", ""),
    ("include_albedo", "Include Albedo", "false"),
    ("lightgroup", "Light Group", ""),
];
pub const NODE_TYPE_NAME: &str = "pass";

#[derive(Clone, Debug, PartialEq)]
pub struct Pass {
    pub pass_type: PassType,
    pub mode: PassMode,
    pub name: String,
    pub include_albedo: bool,
    pub lightgroup: String,
    /// Created automatically (e.g. adaptive sampling requirement).
    pub is_auto: bool,
}
impl Default for Pass {
    fn default() -> Self {
        Self {
            pass_type: PassType::Combined, mode: PassMode::Denoised,
            name: String::new(), include_albedo: false,
            lightgroup: String::new(), is_auto: false,
        }
    }
}
impl Pass {
    pub fn new() -> Self { Self::default() }
    pub fn is_lightgroup(&self) -> bool { !self.lightgroup.is_empty() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pass_type_values() {
        assert_eq!(PassType::Combined.as_i32(), 1);
        assert_eq!(PassType::Depth.as_i32(), 32);
        assert_eq!(PassType::DenoisingAlbedo.as_i32(), 64);
        assert_eq!(PassType::BakePrimitive.as_i32(), 96);
        assert_eq!(PassType::DenoisingPrevious.as_i32(), 128);
        assert_eq!(PassType::Num.as_i32(), 129);
        assert_eq!(PassType::from_i32(53), Some(PassType::ShadowCatcherMatte));
        assert_eq!(PassType::from_i32(999), None);
    }
    #[test]
    fn defaults() {
        let info = PassInfo::default();
        assert_eq!(info.num_components, -1);
        assert!(info.is_written && info.use_denoising_albedo);
        let pass = Pass::new();
        assert_eq!(pass.pass_type, PassType::Combined);
        assert_eq!(pass.mode, PassMode::Denoised);
        assert!(!pass.is_auto);
    }
}
