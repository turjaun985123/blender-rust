//! Rust port of `source/blender/makesdna/DNA_colorband_types.h` (Blender makesdna DNA definitions).
//!
//! Data definitions only: struct field order, names, types, padding fields,
//! default values and enum/flag values follow the original so layouts stay
//! .blend-compatible on 64-bit. Pointers become owning `Option<Box<T>>`
//! handles (raw pointers for `void *` / `char *`); flag enums with bitwise
//! operators become transparent wrapper structs so combinations are valid
//! values. Neighbour types used by value are duplicated locally; pointer-only
//! neighbours are opaque handles. C++ defaulted copy/constructors from
//! DNA_DEFINE_CXX_METHODS are covered by `Default`/`Clone` derives/impls.
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_colorband_types.h";
pub const ORIGINAL_LINES: usize = 80;
pub const STATUS: &str = "written";


pub type dna_ushort_fix = u16;

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eColorBand_ColorMode {
    COLBAND_BLEND_RGB = 0,
    COLBAND_BLEND_HSV = 1,
    COLBAND_BLEND_HSL = 2,
}
impl Default for eColorBand_ColorMode { fn default() -> Self { Self::COLBAND_BLEND_RGB } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eColorBand_Interp {
    COLBAND_INTERP_LINEAR = 0,
    COLBAND_INTERP_EASE = 1,
    COLBAND_INTERP_B_SPLINE = 2,
    COLBAND_INTERP_CARDINAL = 3,
    COLBAND_INTERP_CONSTANT = 4,
}
impl Default for eColorBand_Interp { fn default() -> Self { Self::COLBAND_INTERP_LINEAR } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eColorBand_HueInterp {
    COLBAND_HUE_NEAR = 0,
    COLBAND_HUE_FAR = 1,
    COLBAND_HUE_CW = 2,
    COLBAND_HUE_CCW = 3,
}
impl Default for eColorBand_HueInterp { fn default() -> Self { Self::COLBAND_HUE_NEAR } }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct CBData {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
    pub pos: f32,
    pub cur: i32,
}
impl Default for CBData {
    fn default() -> Self {
        Self {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
            pos: 0.0,
            cur: 0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct ColorBand {
    pub tot: i16,
    pub cur: i16,
    pub ipotype: eColorBand_Interp,
    pub ipotype_hue: eColorBand_HueInterp,
    pub color_mode: eColorBand_ColorMode,
    pub _pad: [u8; 1],
    pub data: [CBData; 32],
}
impl Default for ColorBand {
    fn default() -> Self {
        Self {
            tot: 0,
            cur: 0,
            ipotype: eColorBand_Interp::COLBAND_INTERP_LINEAR,
            ipotype_hue: eColorBand_HueInterp::COLBAND_HUE_NEAR,
            color_mode: eColorBand_ColorMode::COLBAND_BLEND_RGB,
            _pad: core::array::from_fn(|_| 0),
            data: core::array::from_fn(|_| Default::default()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enum_ecolorband_colormode_values() {
        assert_eq!(eColorBand_ColorMode::COLBAND_BLEND_RGB as i64, 0);
        assert_eq!(eColorBand_ColorMode::COLBAND_BLEND_HSV as i64, 1);
        assert_eq!(eColorBand_ColorMode::COLBAND_BLEND_HSL as i64, 2);
    }
    #[test] fn enum_ecolorband_interp_values() {
        assert_eq!(eColorBand_Interp::COLBAND_INTERP_LINEAR as i64, 0);
        assert_eq!(eColorBand_Interp::COLBAND_INTERP_EASE as i64, 1);
        assert_eq!(eColorBand_Interp::COLBAND_INTERP_B_SPLINE as i64, 2);
    }
    #[test] fn enum_ecolorband_hueinterp_values() {
        assert_eq!(eColorBand_HueInterp::COLBAND_HUE_NEAR as i64, 0);
        assert_eq!(eColorBand_HueInterp::COLBAND_HUE_FAR as i64, 1);
        assert_eq!(eColorBand_HueInterp::COLBAND_HUE_CW as i64, 2);
    }
    #[test] fn struct_layout_sizes() {
        assert_eq!(core::mem::size_of::<CBData>(), 24, "CBData");
        assert_eq!(core::mem::size_of::<ColorBand>(), 776, "ColorBand");
    }
    #[test] fn struct_defaults() {
        assert_eq!(CBData::default().cur, 0);
        assert_eq!(ColorBand::default().tot, 0);
    }
}
