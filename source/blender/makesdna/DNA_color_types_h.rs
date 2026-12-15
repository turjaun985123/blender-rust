// Rust port of `source/blender/makesdna/DNA_color_types.h` (Blender makesdna DNA definitions).
//
// Data definitions only: struct field order, names, types, padding fields,
// default values and enum/flag values follow the original so layouts stay
// .blend-compatible on 64-bit. Pointers become owning `Option<Box<T>>`
// handles (raw pointers for `void *` / `char *`); flag enums with bitwise
// operators become transparent wrapper structs so combinations are valid
// values. Neighbour types used by value are duplicated locally; pointer-only
// neighbours are opaque handles. C++ defaulted copy/constructors from
// DNA_DEFINE_CXX_METHODS are covered by `Default`/`Clone` derives/impls.
// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_color_types.h";
pub const ORIGINAL_LINES: usize = 256;
pub const STATUS: &str = "written";


pub const CM_RESOL: i32 = 32;
pub const CM_TABLE: i32 = 256;
pub const CM_TABLEDIV: f32 = (1.0 / 256.0);
pub const CM_TOT: i32 = 4;
pub const GPU_SKY_WIDTH: i32 = 512;
pub const GPU_SKY_HEIGHT: i32 = 256;

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eCurveMapPoint_Flag(pub i16);
impl eCurveMapPoint_Flag {
    pub const CUMA_SELECT: Self = Self(1);
    pub const CUMA_HANDLE_VECTOR: Self = Self(2);
    pub const CUMA_HANDLE_AUTO_ANIM: Self = Self(4);
    pub const CUMA_REMOVE: Self = Self(8);
    pub const CUMA_ACTIVE: Self = Self(16);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCurveMapPoint_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCurveMapPoint_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCurveMapPoint_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eCurveMapPoint_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eCurveMapPoint_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eCurveMapPoint_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eCurveMappingFlags(pub i32);
impl eCurveMappingFlags {
    pub const CUMA_DO_CLIP: Self = Self(1);
    pub const CUMA_PREMULLED: Self = Self(2);
    pub const CUMA_DRAW_CFRA: Self = Self(4);
    pub const CUMA_DRAW_SAMPLE: Self = Self(8);
    pub const CUMA_EXTEND_EXTRAPOLATE: Self = Self(16);
    pub const CUMA_USE_WRAPPING: Self = Self(32);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCurveMappingFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCurveMappingFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCurveMappingFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eCurveMappingFlags { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eCurveMappingFlags { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eCurveMappingFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eCurveMappingPreset {
    CURVE_PRESET_LINE = 0,
    CURVE_PRESET_SHARP = 1,
    CURVE_PRESET_SMOOTH = 2,
    CURVE_PRESET_MAX = 3,
    CURVE_PRESET_MID8 = 4,
    CURVE_PRESET_ROUND = 5,
    CURVE_PRESET_ROOT = 6,
    CURVE_PRESET_GAUSS = 7,
    CURVE_PRESET_BELL = 8,
    CURVE_PRESET_CONSTANT_MEDIAN = 9,
}
impl Default for eCurveMappingPreset { fn default() -> Self { Self::CURVE_PRESET_LINE } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eCurveMappingTone {
    CURVE_TONE_STANDARD = 0,
    CURVE_TONE_FILMLIKE = 2,
}
impl Default for eCurveMappingTone { fn default() -> Self { Self::CURVE_TONE_STANDARD } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eHistogram_Mode {
    HISTO_MODE_LUMA = 0,
    HISTO_MODE_RGB = 1,
    HISTO_MODE_R = 2,
    HISTO_MODE_G = 3,
    HISTO_MODE_B = 4,
    HISTO_MODE_ALPHA = 5,
}
impl Default for eHistogram_Mode { fn default() -> Self { Self::HISTO_MODE_LUMA } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eHistogram_Flag(pub i16);
impl eHistogram_Flag {
    pub const HISTO_FLAG_LINE: Self = Self(1);
    pub const HISTO_FLAG_SAMPLELINE: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eHistogram_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eHistogram_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eHistogram_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eHistogram_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eHistogram_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eHistogram_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eScopes_WaveformMode {
    SCOPES_WAVEFRM_LUMA = 0,
    SCOPES_WAVEFRM_RGB_PARADE = 1,
    SCOPES_WAVEFRM_YCC_601 = 2,
    SCOPES_WAVEFRM_YCC_709 = 3,
    SCOPES_WAVEFRM_YCC_JPEG = 4,
    SCOPES_WAVEFRM_RGB = 5,
}
impl Default for eScopes_WaveformMode { fn default() -> Self { Self::SCOPES_WAVEFRM_LUMA } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eScopes_VecscopeMode {
    SCOPES_VECSCOPE_RGB = 0,
    SCOPES_VECSCOPE_LUMA = 1,
}
impl Default for eScopes_VecscopeMode { fn default() -> Self { Self::SCOPES_VECSCOPE_RGB } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eColorManageDisplay_Emulation {
    COLORMANAGE_DISPLAY_EMULATION_AUTO = 0,
    COLORMANAGE_DISPLAY_EMULATION_OFF = 1,
}
impl Default for eColorManageDisplay_Emulation { fn default() -> Self { Self::COLORMANAGE_DISPLAY_EMULATION_AUTO } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eColorManageView_Flag(pub i32);
impl eColorManageView_Flag {
    pub const COLORMANAGE_VIEW_USE_CURVES: Self = Self(1);
    pub const COLORMANAGE_VIEW_USE_DEPRECATED: Self = Self(2);
    pub const COLORMANAGE_VIEW_USE_WHITE_BALANCE: Self = Self(4);
    pub const COLORMANAGE_VIEW_ONLY_VIEW_LOOK: Self = Self(8);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eColorManageView_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eColorManageView_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eColorManageView_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eColorManageView_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eColorManageView_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eColorManageView_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct CurveMapPoint {
    pub x: f32,
    pub y: f32,
    pub flag: eCurveMapPoint_Flag,
    pub shorty: i16,
}
impl Default for CurveMapPoint {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            flag: eCurveMapPoint_Flag(0),
            shorty: 0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct CurveMap {
    pub flag: i16,
    pub range: f32,
    pub mintable: f32,
    pub maxtable: f32,
    pub ext_in: [f32; 2],
    pub ext_out: [f32; 2],
    pub curve: Option<Box<CurveMapPoint>>,
    pub table: Option<Box<CurveMapPoint>>,
    pub premultable: Option<Box<CurveMapPoint>>,
    pub premul_ext_in: [f32; 2],
    pub premul_ext_out: [f32; 2],
    pub default_handle_type: eCurveMapPoint_Flag,
    pub _pad: [u8; 6],
}
impl Default for CurveMap {
    fn default() -> Self {
        Self {
            flag: 0,
            range: 0.0,
            mintable: 0.0,
            maxtable: 0.0,
            ext_in: core::array::from_fn(|_| 0.0),
            ext_out: core::array::from_fn(|_| 0.0),
            curve: None,
            table: None,
            premultable: None,
            premul_ext_in: core::array::from_fn(|_| 0.0),
            premul_ext_out: core::array::from_fn(|_| 0.0),
            default_handle_type: eCurveMapPoint_Flag(0),
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct CurveMapping {
    pub cur: i32,
    pub preset: eCurveMappingPreset,
    pub changed_timestamp: i32,
    pub curr: rctf,
    pub clipr: rctf,
    pub cm: [CurveMap; 4],
    pub black: [f32; 3],
    pub white: [f32; 3],
    pub bwmul: [f32; 3],
    pub sample: [f32; 3],
    pub tone: eCurveMappingTone,
    pub _pad: [u8; 6],
}
impl Default for CurveMapping {
    fn default() -> Self {
        Self {
            cur: 0,
            preset: eCurveMappingPreset::CURVE_PRESET_LINE,
            changed_timestamp: 0,
            curr: Default::default(),
            clipr: Default::default(),
            cm: core::array::from_fn(|_| Default::default()),
            black: core::array::from_fn(|_| 0.0),
            white: core::array::from_fn(|_| 0.0),
            bwmul: core::array::from_fn(|_| 0.0),
            sample: core::array::from_fn(|_| 0.0),
            tone: eCurveMappingTone::CURVE_TONE_STANDARD,
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct Histogram {
    pub channels: i32,
    pub x_resolution: i32,
    pub data_luma: [f32; 256],
    pub data_r: [f32; 256],
    pub data_g: [f32; 256],
    pub data_b: [f32; 256],
    pub data_a: [f32; 256],
    pub xmax: f32,
    pub ymax: f32,
    pub mode: eHistogram_Mode,
    pub flag: eHistogram_Flag,
    pub height: i32,
    pub co: [[f32; 2]; 2],
}
impl Default for Histogram {
    fn default() -> Self {
        Self {
            channels: 0,
            x_resolution: 0,
            data_luma: core::array::from_fn(|_| 0.0),
            data_r: core::array::from_fn(|_| 0.0),
            data_g: core::array::from_fn(|_| 0.0),
            data_b: core::array::from_fn(|_| 0.0),
            data_a: core::array::from_fn(|_| 0.0),
            xmax: 0.0,
            ymax: 0.0,
            mode: eHistogram_Mode::HISTO_MODE_LUMA,
            flag: eHistogram_Flag(0),
            height: 0,
            co: core::array::from_fn(|_| core::array::from_fn(|_| 0.0)),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct Scopes {
    pub ok: i32,
    pub sample_full: i32,
    pub sample_lines: i32,
    pub wavefrm_mode: eScopes_WaveformMode,
    pub vecscope_mode: eScopes_VecscopeMode,
    pub wavefrm_height: i32,
    pub vecscope_height: i32,
    pub waveform_tot: i32,
    pub accuracy: f32,
    pub wavefrm_alpha: f32,
    pub wavefrm_yfac: f32,
    pub vecscope_alpha: f32,
    pub minmax: [[f32; 2]; 3],
    pub hist: Histogram,
    pub waveform_1: Option<Box<f32>>,
    pub waveform_2: Option<Box<f32>>,
    pub waveform_3: Option<Box<f32>>,
    pub vecscope: Option<Box<f32>>,
    pub vecscope_rgb: Option<Box<f32>>,
}
impl Default for Scopes {
    fn default() -> Self {
        Self {
            ok: 0,
            sample_full: 0,
            sample_lines: 0,
            wavefrm_mode: eScopes_WaveformMode::SCOPES_WAVEFRM_LUMA,
            vecscope_mode: eScopes_VecscopeMode::SCOPES_VECSCOPE_RGB,
            wavefrm_height: 0,
            vecscope_height: 0,
            waveform_tot: 0,
            accuracy: 0.0,
            wavefrm_alpha: 0.0,
            wavefrm_yfac: 0.0,
            vecscope_alpha: 0.0,
            minmax: core::array::from_fn(|_| core::array::from_fn(|_| 0.0)),
            hist: Default::default(),
            waveform_1: None,
            waveform_2: None,
            waveform_3: None,
            vecscope: None,
            vecscope_rgb: None,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug)]
#[repr(C)]
pub struct ColorManagedViewSettings {
    pub flag: eColorManageView_Flag,
    pub _pad: [u8; 4],
    pub look: [u8; 64],
    pub view_transform: [u8; 64],
    pub exposure: f32,
    pub gamma: f32,
    pub temperature: f32,
    pub tint: f32,
    pub curve_mapping: Option<Box<CurveMapping>>,
    pub _pad2: *mut core::ffi::c_void,
}
impl Default for ColorManagedViewSettings {
    fn default() -> Self {
        Self {
            flag: eColorManageView_Flag(0),
            _pad: core::array::from_fn(|_| 0),
            look: core::array::from_fn(|_| Default::default()),
            view_transform: core::array::from_fn(|_| Default::default()),
            exposure: 0.0,
            gamma: 0.0,
            temperature: 0.0,
            tint: 0.0,
            curve_mapping: None,
            _pad2: core::ptr::null_mut(),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct ColorManagedDisplaySettings {
    pub display_device: [u8; 64],
    pub emulation: eColorManageDisplay_Emulation,
    pub _pad: [u8; 7],
}
impl Default for ColorManagedDisplaySettings {
    fn default() -> Self {
        Self {
            display_device: core::array::from_fn(|_| Default::default()),
            emulation: eColorManageDisplay_Emulation::COLORMANAGE_DISPLAY_EMULATION_AUTO,
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct ColorManagedColorspaceSettings {
    pub name: [u8; 64],
    pub interop_id: [u8; 64],
}
impl Default for ColorManagedColorspaceSettings {
    fn default() -> Self {
        Self {
            name: core::array::from_fn(|_| Default::default()),
            interop_id: core::array::from_fn(|_| Default::default()),
        }
    }
}

// ---- Duplicated neighbour types (used by value in this file) ----

// From DNA_vec_types.h:
/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct rctf {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}
impl Default for rctf {
    fn default() -> Self {
        Self {
            xmin: 0.0,
            xmax: 0.0,
            ymin: 0.0,
            ymax: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enum_ecurvemappoint_flag_values() {
        assert_eq!(eCurveMapPoint_Flag::CUMA_SELECT.bits(), 1);
        assert_eq!(eCurveMapPoint_Flag::CUMA_HANDLE_VECTOR.bits(), 2);
        assert_eq!(eCurveMapPoint_Flag::CUMA_HANDLE_AUTO_ANIM.bits(), 4);
    }
    #[test] fn enum_ecurvemappingflags_values() {
        assert_eq!(eCurveMappingFlags::CUMA_DO_CLIP.bits(), 1);
        assert_eq!(eCurveMappingFlags::CUMA_PREMULLED.bits(), 2);
        assert_eq!(eCurveMappingFlags::CUMA_DRAW_CFRA.bits(), 4);
    }
    #[test] fn enum_ecurvemappingpreset_values() {
        assert_eq!(eCurveMappingPreset::CURVE_PRESET_LINE as i64, 0);
        assert_eq!(eCurveMappingPreset::CURVE_PRESET_SHARP as i64, 1);
        assert_eq!(eCurveMappingPreset::CURVE_PRESET_SMOOTH as i64, 2);
    }
    #[test] fn enum_ecurvemappingtone_values() {
        assert_eq!(eCurveMappingTone::CURVE_TONE_STANDARD as i64, 0);
        assert_eq!(eCurveMappingTone::CURVE_TONE_FILMLIKE as i64, 2);
    }
    #[test] fn enum_ehistogram_mode_values() {
        assert_eq!(eHistogram_Mode::HISTO_MODE_LUMA as i64, 0);
        assert_eq!(eHistogram_Mode::HISTO_MODE_RGB as i64, 1);
        assert_eq!(eHistogram_Mode::HISTO_MODE_R as i64, 2);
    }
    #[test] fn enum_ehistogram_flag_values() {
        assert_eq!(eHistogram_Flag::HISTO_FLAG_LINE.bits(), 1);
        assert_eq!(eHistogram_Flag::HISTO_FLAG_SAMPLELINE.bits(), 2);
    }
    #[test] fn enum_escopes_waveformmode_values() {
        assert_eq!(eScopes_WaveformMode::SCOPES_WAVEFRM_LUMA as i64, 0);
        assert_eq!(eScopes_WaveformMode::SCOPES_WAVEFRM_RGB_PARADE as i64, 1);
        assert_eq!(eScopes_WaveformMode::SCOPES_WAVEFRM_YCC_601 as i64, 2);
    }
    #[test] fn enum_escopes_vecscopemode_values() {
        assert_eq!(eScopes_VecscopeMode::SCOPES_VECSCOPE_RGB as i64, 0);
        assert_eq!(eScopes_VecscopeMode::SCOPES_VECSCOPE_LUMA as i64, 1);
    }
    #[test] fn struct_layout_sizes() {
        assert_eq!(core::mem::size_of::<CurveMapPoint>(), 12, "CurveMapPoint");
        assert_eq!(core::mem::size_of::<CurveMap>(), 80, "CurveMap");
        assert_eq!(core::mem::size_of::<CurveMapping>(), 424, "CurveMapping");
        assert_eq!(core::mem::size_of::<Histogram>(), 5160, "Histogram");
        assert_eq!(core::mem::size_of::<Scopes>(), 5272, "Scopes");
        assert_eq!(core::mem::size_of::<ColorManagedViewSettings>(), 168, "ColorManagedViewSettings");
        assert_eq!(core::mem::size_of::<ColorManagedDisplaySettings>(), 72, "ColorManagedDisplaySettings");
        assert_eq!(core::mem::size_of::<ColorManagedColorspaceSettings>(), 128, "ColorManagedColorspaceSettings");
    }
    #[test] fn struct_defaults() {
        assert_eq!(CurveMapPoint::default().shorty, 0);
        assert_eq!(CurveMap::default().flag, 0);
        assert_eq!(CurveMapping::default().cur, 0);
        assert_eq!(Histogram::default().channels, 0);
        assert_eq!(Scopes::default().ok, 0);
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for ColorManagedViewSettings {
    fn clone(&self) -> Self {
        Self { flag: self.flag.clone(), _pad: self._pad.clone(), look: self.look.clone(), view_transform: self.view_transform.clone(), exposure: self.exposure.clone(), gamma: self.gamma.clone(), temperature: self.temperature.clone(), tint: self.tint.clone(), curve_mapping: self.curve_mapping.clone(), _pad2: self._pad2 }
    }
}
impl PartialEq for ColorManagedViewSettings {
    fn eq(&self, other: &Self) -> bool {
        self.flag == other.flag && self._pad == other._pad && self.look == other.look && self.view_transform == other.view_transform && self.exposure == other.exposure && self.gamma == other.gamma && self.temperature == other.temperature && self.tint == other.tint && self.curve_mapping == other.curve_mapping && self._pad2 == other._pad2
    }
}
