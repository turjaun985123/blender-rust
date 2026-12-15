//! Rust mirror of upstream `intern/cycles/scene/pass.cpp`.
//!
//! Pass type/mode enum tables, per-type `PassInfo` construction and
//! pass-list lookup/offset logic. Render-time scale needs the fast
//! timer frequency, supplied by the caller as a parameter.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/pass.cpp";
pub const ORIGINAL_LINES: u32 = 483;
pub const STATUS: &str = "written";
pub const PASS_UNUSED: i32 = -1;
pub const NODE_TYPE_NAME: &str = "pass";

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
use PassType as P;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PassMode { Noisy = 0, Denoised = 1 }

/// Type enum table in upstream insertion order (guiding passes are
/// debug-only upstream; included here and flagged by `is_debug_only`).
pub const TYPE_ENUM: &[(&str, PassType)] = &[
    ("combined", P::Combined), ("emission", P::Emission),
    ("background", P::Background), ("ao", P::Ao), ("diffuse", P::Diffuse),
    ("diffuse_direct", P::DiffuseDirect), ("diffuse_indirect", P::DiffuseIndirect),
    ("glossy", P::Glossy), ("glossy_direct", P::GlossyDirect),
    ("glossy_indirect", P::GlossyIndirect), ("transmission", P::Transmission),
    ("transmission_direct", P::TransmissionDirect),
    ("transmission_indirect", P::TransmissionIndirect), ("volume", P::Volume),
    ("volume_direct", P::VolumeDirect), ("volume_indirect", P::VolumeIndirect),
    ("volume_scatter", P::VolumeScatter), ("volume_transmit", P::VolumeTransmit),
    ("depth", P::Depth), ("position", P::Position), ("normal", P::Normal),
    ("roughness", P::Roughness), ("uv", P::Uv), ("object_id", P::ObjectId),
    ("material_id", P::MaterialId), ("motion", P::Motion),
    ("motion_weight", P::MotionWeight), ("cryptomatte", P::Cryptomatte),
    ("aov_color", P::AovColor), ("aov_value", P::AovValue),
    ("adaptive_aux_buffer", P::AdaptiveAuxBuffer), ("sample_count", P::SampleCount),
    ("diffuse_color", P::DiffuseColor), ("glossy_color", P::GlossyColor),
    ("transmission_color", P::TransmissionColor), ("mist", P::Mist),
    ("denoising_albedo", P::DenoisingAlbedo),
    ("denoising_specular_albedo", P::DenoisingSpecularAlbedo),
    ("denoising_normal", P::DenoisingNormal),
    ("denoising_roughness", P::DenoisingRoughness),
    ("denoising_depth", P::DenoisingDepth),
    ("denoising_backward_motion", P::DenoisingBackwardMotion),
    ("denoising_specular_motion", P::DenoisingSpecularMotion),
    ("denoising_previous", P::DenoisingPrevious),
    ("volume_majorant", P::VolumeMajorant),
    ("volume_majorant_sample_count", P::VolumeMajorantSampleCount),
    ("render_time", P::RenderTime), ("shadow_catcher", P::ShadowCatcher),
    ("shadow_catcher_sample_count", P::ShadowCatcherSampleCount),
    ("shadow_catcher_matte", P::ShadowCatcherMatte),
    ("bake_primitive", P::BakePrimitive), ("bake_seed", P::BakeSeed),
    ("bake_differential", P::BakeDifferential),
    ("guiding_color", P::GuidingColor),
    ("guiding_probability", P::GuidingProbability),
    ("guiding_avg_roughness", P::GuidingAvgRoughness),
];
pub const MODE_ENUM: &[(&str, PassMode)] =
    &[("noisy", PassMode::Noisy), ("denoised", PassMode::Denoised)];

pub fn is_debug_only(t: PassType) -> bool {
    matches!(t, P::GuidingColor | P::GuidingProbability | P::GuidingAvgRoughness)
}
pub fn pass_type_as_string(t: PassType) -> &'static str {
    TYPE_ENUM.iter().find(|(_, v)| *v == t).map(|(n, _)| *n).unwrap_or("UNKNOWN")
}
pub fn pass_mode_as_string(mode: PassMode) -> &'static str {
    match mode { PassMode::Noisy => "NOISY", PassMode::Denoised => "DENOISED" }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PassInfo {
    pub num_components: i32, pub use_filter: bool, pub use_exposure: bool,
    pub is_written: bool, pub scale: f32, pub divide_type: PassType,
    pub direct_type: PassType, pub indirect_type: PassType,
    pub use_compositing: bool, pub use_denoising_albedo: bool,
    pub support_denoise: bool,
}
impl Default for PassInfo {
    fn default() -> Self {
        Self { num_components: -1, use_filter: false, use_exposure: false,
            is_written: true, scale: 1.0, divide_type: P::None,
            direct_type: P::None, indirect_type: P::None,
            use_compositing: false, use_denoising_albedo: true,
            support_denoise: false }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pass {
    pub pass_type: PassType, pub mode: PassMode, pub name: String,
    pub include_albedo: bool, pub lightgroup: String, pub is_auto: bool,
}
impl Default for Pass {
    fn default() -> Self {
        Self { pass_type: P::Combined, mode: PassMode::Denoised,
            name: String::new(), include_albedo: false,
            lightgroup: String::new(), is_auto: false }
    }
}
impl Pass {
    pub fn new() -> Self { Self::default() }
    pub fn get_info(&self) -> PassInfo {
        get_info(self.pass_type, self.mode, self.include_albedo,
                 !self.lightgroup.is_empty(), 1.0)
    }
    pub fn is_written(&self) -> bool { self.get_info().is_written }
    pub fn display(&self) -> String {
        format!("type: {}, name: \"{}\", mode: {}, is_written: {}",
            pass_type_as_string(self.pass_type), self.name,
            pass_mode_as_string(self.mode), self.is_written())
    }
}

/// `time_fast_frequency` only affects the render-time pass scale
/// (`1000 / frequency` upstream); pass 1.0 when irrelevant.
pub fn get_info(t: PassType, mode: PassMode, include_albedo: bool,
                is_lightgroup: bool, time_fast_frequency: f64) -> PassInfo {
    let mut info = PassInfo { use_filter: true, ..Default::default() };
    // Light-family helper values shared by diffuse/glossy/transmission.
    let light = |info: &mut PassInfo, direct: PassType, indirect: PassType,
                 color: PassType, combined: bool| {
        info.num_components = 3;
        info.use_exposure = true;
        if combined {
            info.direct_type = direct;
            info.indirect_type = indirect;
            info.is_written = false;
        }
        info.divide_type = if include_albedo { P::None } else { color };
        info.use_compositing = true;
    };
    match t {
        P::None => info.num_components = 0,
        P::Combined => {
            info.num_components = if is_lightgroup { 3 } else { 4 };
            info.use_exposure = true;
            info.support_denoise = !is_lightgroup;
        }
        P::Depth => { info.num_components = 1; info.use_filter = false; }
        P::Mist | P::Roughness | P::MotionWeight | P::ShadowCatcherSampleCount
        | P::DenoisingRoughness | P::DenoisingDepth | P::GuidingProbability
        | P::GuidingAvgRoughness | P::AovValue => info.num_components = 1,
        P::Position => { info.num_components = 3; info.use_filter = false; }
        P::Normal | P::Uv | P::Ao | P::DiffuseColor | P::GlossyColor
        | P::TransmissionColor | P::DenoisingAlbedo | P::DenoisingSpecularAlbedo
        | P::DenoisingNormal | P::DenoisingBackwardMotion
        | P::DenoisingSpecularMotion | P::GuidingColor => info.num_components = 3,
        P::Motion => { info.num_components = 4; info.divide_type = P::MotionWeight; }
        P::ObjectId | P::MaterialId => {
            info.num_components = 1; info.use_filter = false;
        }
        P::Emission | P::Background => {
            info.num_components = 3; info.use_exposure = true;
        }
        P::Diffuse => light(&mut info, P::DiffuseDirect, P::DiffuseIndirect,
                             P::DiffuseColor, true),
        P::DiffuseDirect | P::DiffuseIndirect => light(
            &mut info, P::None, P::None, P::DiffuseColor, false),
        P::Glossy => light(&mut info, P::GlossyDirect, P::GlossyIndirect,
                            P::GlossyColor, true),
        P::GlossyDirect | P::GlossyIndirect => light(
            &mut info, P::None, P::None, P::GlossyColor, false),
        P::Transmission => light(&mut info, P::TransmissionDirect,
                                  P::TransmissionIndirect, P::TransmissionColor, true),
        P::TransmissionDirect | P::TransmissionIndirect => light(
            &mut info, P::None, P::None, P::TransmissionColor, false),
        P::Volume => {
            info.num_components = 3; info.use_exposure = true;
            info.direct_type = P::VolumeDirect;
            info.indirect_type = P::VolumeIndirect;
            info.use_compositing = true; info.is_written = false;
        }
        P::VolumeDirect | P::VolumeIndirect => {
            info.num_components = 3; info.use_exposure = true;
        }
        P::VolumeScatter | P::VolumeTransmit => {
            info.num_components = if mode == PassMode::Noisy { 3 } else { 1 };
            info.use_exposure = true; info.use_filter = false;
            info.support_denoise = true;
        }
        P::VolumeMajorant => {
            info.num_components = 1; info.use_filter = false;
            info.divide_type = P::VolumeMajorantSampleCount;
        }
        P::VolumeMajorantSampleCount => {
            info.num_components = 1; info.use_filter = false;
        }
        P::Cryptomatte | P::AdaptiveAuxBuffer | P::AovColor => {
            info.num_components = 4;
        }
        P::DenoisingPrevious => {
            info.num_components = 3; info.use_exposure = true;
        }
        P::ShadowCatcher => {
            info.num_components = 3; info.use_compositing = true;
            info.use_denoising_albedo = false; info.support_denoise = true;
        }
        P::ShadowCatcherMatte => {
            info.num_components = 4; info.use_exposure = true;
            info.support_denoise = true;
        }
        P::SampleCount => info.num_components = 1,
        P::RenderTime => {
            info.num_components = 1; info.use_filter = false;
            info.scale = (1000.0 / time_fast_frequency) as f32;
        }
        P::BakePrimitive => {
            info.num_components = 3; info.use_filter = false;
        }
        P::BakeSeed => { info.num_components = 1; info.use_filter = false; }
        P::BakeDifferential => {
            info.num_components = 4; info.use_filter = false;
        }
        _ => info.num_components = 0,
    }
    info
}

pub fn contains(passes: &[Pass], t: PassType) -> bool {
    passes.iter().any(|p| p.pass_type == t)
}
pub fn find_by_name<'a>(passes: &'a [Pass], name: &str) -> Option<&'a Pass> {
    passes.iter().find(|p| p.name == name)
}
pub fn find<'a>(passes: &'a [Pass], t: PassType, mode: PassMode,
                lightgroup: &str) -> Option<&'a Pass> {
    passes.iter().find(|p| p.pass_type == t && p.mode == mode
        && p.lightgroup == lightgroup)
}
/// Component offset of `pass` in the written-pass buffer, or PASS_UNUSED.
/// Matching is by type+mode+name (name may be empty) as upstream.
pub fn get_offset(passes: &[Pass], pass: &Pass) -> i32 {
    let mut offset = 0i32;
    for current in passes {
        if current.pass_type == pass.pass_type && current.mode == pass.mode
            && current.name == pass.name {
            return if current.is_written() { offset } else { PASS_UNUSED };
        }
        if current.is_written() {
            offset += current.get_info().num_components;
        }
    }
    PASS_UNUSED
}
pub fn is_volume_guiding_pass(t: PassType) -> bool {
    matches!(t, P::VolumeScatter | P::VolumeTransmit)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enum_tables_and_strings() {
        assert_eq!(TYPE_ENUM.len(), 56);
        assert_eq!(pass_type_as_string(P::Combined), "combined");
        assert_eq!(pass_type_as_string(P::None), "UNKNOWN");
        assert_eq!(pass_mode_as_string(PassMode::Noisy), "NOISY");
        assert!(is_debug_only(P::GuidingColor));
    }
    #[test]
    fn info_cases() {
        let c = get_info(P::Combined, PassMode::Denoised, false, false, 1.0);
        assert_eq!((c.num_components, c.use_exposure, c.support_denoise), (4, true, true));
        let lg = get_info(P::Combined, PassMode::Denoised, false, true, 1.0);
        assert_eq!((lg.num_components, lg.support_denoise), (3, false));
        let d = get_info(P::Diffuse, PassMode::Noisy, false, false, 1.0);
        assert!(!d.is_written && d.use_compositing);
        assert_eq!(d.divide_type, P::DiffuseColor);
        assert_eq!(d.direct_type, P::DiffuseDirect);
        let d2 = get_info(P::Diffuse, PassMode::Noisy, true, false, 1.0);
        assert_eq!(d2.divide_type, P::None);
        let v = get_info(P::VolumeScatter, PassMode::Noisy, false, false, 1.0);
        assert_eq!(v.num_components, 3);
        let v2 = get_info(P::VolumeScatter, PassMode::Denoised, false, false, 1.0);
        assert_eq!(v2.num_components, 1);
        let rt = get_info(P::RenderTime, PassMode::Noisy, false, false, 1000.0);
        assert_eq!(rt.scale, 1.0);
        assert!(!rt.use_filter);
        let sc = get_info(P::ShadowCatcher, PassMode::Noisy, false, false, 1.0);
        assert!(!sc.use_denoising_albedo && sc.support_denoise);
        assert_eq!(get_info(P::Num, PassMode::Noisy, false, false, 1.0).num_components, 0);
    }
    #[test]
    fn lookup_and_offset() {
        let passes = vec![
            Pass { pass_type: P::Combined, name: "Combined".into(), ..Default::default() },
            Pass { pass_type: P::Diffuse, name: "Diff".into(), ..Default::default() },
            Pass { pass_type: P::Depth, name: "Depth".into(), ..Default::default() },
        ];
        assert!(contains(&passes, P::Depth));
        assert!(!contains(&passes, P::Normal));
        assert_eq!(find_by_name(&passes, "Depth").unwrap().pass_type, P::Depth);
        assert!(find(&passes, P::Depth, PassMode::Denoised, "").is_some());
        assert!(find(&passes, P::Depth, PassMode::Noisy, "").is_none());
        // Combined writes 4, Diffuse is not written, Depth at offset 4.
        assert_eq!(get_offset(&passes, &passes[2]), 4);
        assert_eq!(get_offset(&passes, &passes[1]), PASS_UNUSED);
        assert!(is_volume_guiding_pass(P::VolumeTransmit));
        assert!(!is_volume_guiding_pass(P::Volume));
    }
}
