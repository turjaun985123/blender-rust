// Rust port of `source/blender/makesdna/DNA_curve_enums.h` (Blender makesdna DNA definitions).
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_curve_enums.h";
pub const ORIGINAL_LINES: usize = 271;
pub const STATUS: &str = "written";


pub const MAXTEXTBOX: i32 = 256;
pub const CU_ACT_NONE: i32 = -1;
pub const CU_CHINFO_STYLE_ALL: i32 = 23;
pub const KEY_CU_EASE: i32 = 3;
pub const SURF_SEEN: i32 = 4;

/// Flag set (originally an enum with bitwise operators); stored as `i8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eCurveTexspaceFlag(pub i8);
impl eCurveTexspaceFlag {
    pub const CU_TEXSPACE_FLAG_AUTO: Self = Self(1);
    pub const CU_TEXSPACE_FLAG_AUTO_EVALUATED: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCurveTexspaceFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCurveTexspaceFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCurveTexspaceFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eCurveTexspaceFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eCurveTexspaceFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eCurveTexspaceFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eCurveFlag(pub i32);
impl eCurveFlag {
    pub const CU_3D: Self = Self(1);
    pub const CU_FRONT: Self = Self(2);
    pub const CU_BACK: Self = Self(4);
    pub const CU_PATH: Self = Self(8);
    pub const CU_FOLLOW: Self = Self(16);
    pub const CU_PATH_CLAMP: Self = Self(32);
    pub const CU_DEFORM_BOUNDS_OFF: Self = Self(64);
    pub const CU_STRETCH: Self = Self(128);
    pub const CU_FAST: Self = Self(512);
    pub const CU_DS_EXPAND: Self = Self(2048);
    pub const CU_PATH_RADIUS: Self = Self(4096);
    pub const CU_FILL_CAPS: Self = Self(16384);
    pub const CU_MAP_TAPER: Self = Self(32768);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCurveFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCurveFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCurveFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eCurveFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eCurveFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eCurveFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eCurveTwistMode {
    CU_TWIST_Z_UP = 0,
    CU_TWIST_MINIMUM = 3,
    CU_TWIST_TANGENT = 4,
}
impl Default for eCurveTwistMode { fn default() -> Self { Self::CU_TWIST_Z_UP } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eCurveBevfacMapping {
    CU_BEVFAC_MAP_RESOLU = 0,
    CU_BEVFAC_MAP_SEGMENT = 1,
    CU_BEVFAC_MAP_SPLINE = 2,
}
impl Default for eCurveBevfacMapping { fn default() -> Self { Self::CU_BEVFAC_MAP_RESOLU } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eCurveSpaceMode {
    CU_ALIGN_X_LEFT = 0,
    CU_ALIGN_X_MIDDLE = 1,
    CU_ALIGN_X_RIGHT = 2,
    CU_ALIGN_X_JUSTIFY = 3,
    CU_ALIGN_X_FLUSH = 4,
}
impl Default for eCurveSpaceMode { fn default() -> Self { Self::CU_ALIGN_X_LEFT } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eCurveAlignY {
    CU_ALIGN_Y_TOP_BASELINE = 0,
    CU_ALIGN_Y_TOP = 1,
    CU_ALIGN_Y_CENTER = 2,
    CU_ALIGN_Y_BOTTOM_BASELINE = 3,
    CU_ALIGN_Y_BOTTOM = 4,
}
impl Default for eCurveAlignY { fn default() -> Self { Self::CU_ALIGN_Y_TOP_BASELINE } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eCurveBevelMode {
    CU_BEV_MODE_ROUND = 0,
    CU_BEV_MODE_OBJECT = 1,
    CU_BEV_MODE_CURVE_PROFILE = 2,
}
impl Default for eCurveBevelMode { fn default() -> Self { Self::CU_BEV_MODE_ROUND } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eCurveTaperRadiusMode {
    CU_TAPER_RADIUS_OVERRIDE = 0,
    CU_TAPER_RADIUS_MULTIPLY = 1,
    CU_TAPER_RADIUS_ADD = 2,
}
impl Default for eCurveTaperRadiusMode { fn default() -> Self { Self::CU_TAPER_RADIUS_OVERRIDE } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum CurveFillSolverType {
    CU_FILL_SOLVER_SWEEP_LINE = 0,
    CU_FILL_SOLVER_CDT = 1,
}
impl Default for CurveFillSolverType { fn default() -> Self { Self::CU_FILL_SOLVER_SWEEP_LINE } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum CurveFillRuleType {
    CU_FILL_RULE_EVEN_ODD = 0,
    CU_FILL_RULE_NONZERO = 1,
}
impl Default for CurveFillRuleType { fn default() -> Self { Self::CU_FILL_RULE_EVEN_ODD } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eCurveOverflow {
    CU_OVERFLOW_NONE = 0,
    CU_OVERFLOW_SCALE = 1,
    CU_OVERFLOW_TRUNCATE = 2,
}
impl Default for eCurveOverflow { fn default() -> Self { Self::CU_OVERFLOW_NONE } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eNurbFlag(pub i16);
impl eNurbFlag {
    pub const CU_SMOOTH: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eNurbFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNurbFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNurbFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eNurbFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNurbFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eNurbFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eNurbType {
    CU_POLY = 0,
    CU_BEZIER = 1,
    CU_NURBS = 4,
    CU_TYPE = 5,
    CU_PRIMITIVE = 6,
    CU_PRIM_CURVE = 7,
    CU_PRIM_CIRCLE = 8,
    CU_PRIM_PATCH = 9,
    CU_PRIM_TUBE = 10,
    CU_PRIM_SPHERE = 11,
    CU_PRIM_DONUT = 12,
    CU_PRIM_PATH = 13,
}
impl Default for eNurbType { fn default() -> Self { Self::CU_POLY } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eNurbKnotFlag(pub i16);
impl eNurbKnotFlag {
    pub const CU_NURB_CYCLIC: Self = Self(1);
    pub const CU_NURB_ENDPOINT: Self = Self(2);
    pub const CU_NURB_BEZIER: Self = Self(4);
    pub const CU_NURB_CUSTOM: Self = Self(8);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eNurbKnotFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eNurbKnotFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eNurbKnotFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eNurbKnotFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eNurbKnotFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eNurbKnotFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `u8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eBezTriple_Flag(pub u8);
impl eBezTriple_Flag {
    pub const BEZT_FLAG_SELECT: Self = Self(1);
    pub const BEZT_FLAG_TEMP_TAG: Self = Self(2);
    pub const BEZT_FLAG_IGNORE_TAG: Self = Self(4);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBezTriple_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBezTriple_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBezTriple_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eBezTriple_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eBezTriple_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eBezTriple_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `u8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum eBezTriple_Handle {
    HD_FREE = 0,
    HD_AUTO = 1,
    HD_VECT = 2,
    HD_ALIGN = 3,
    HD_AUTO_ANIM = 4,
    HD_ALIGN_DOUBLESIDE = 5,
}
impl Default for eBezTriple_Handle { fn default() -> Self { Self::HD_FREE } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBezTriple_Auto_Type {
    HD_AUTOTYPE_NORMAL = 0,
    HD_AUTOTYPE_LOCKED_FINAL = 1,
}
impl Default for eBezTriple_Auto_Type { fn default() -> Self { Self::HD_AUTOTYPE_NORMAL } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBezTriple_Interpolation {
    BEZT_IPO_CONST = 0,
    BEZT_IPO_LIN = 1,
    BEZT_IPO_BEZ = 2,
    BEZT_IPO_BACK = 3,
    BEZT_IPO_BOUNCE = 4,
    BEZT_IPO_CIRC = 5,
    BEZT_IPO_CUBIC = 6,
    BEZT_IPO_ELASTIC = 7,
    BEZT_IPO_EXPO = 8,
    BEZT_IPO_QUAD = 9,
    BEZT_IPO_QUART = 10,
    BEZT_IPO_QUINT = 11,
    BEZT_IPO_SINE = 12,
}
impl Default for eBezTriple_Interpolation { fn default() -> Self { Self::BEZT_IPO_CONST } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBezTriple_Easing {
    BEZT_IPO_EASE_AUTO = 0,
    BEZT_IPO_EASE_IN = 1,
    BEZT_IPO_EASE_OUT = 2,
    BEZT_IPO_EASE_IN_OUT = 3,
}
impl Default for eBezTriple_Easing { fn default() -> Self { Self::BEZT_IPO_EASE_AUTO } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eBezTriple_KeyframeType {
    BEZT_KEYTYPE_KEYFRAME = 0,
    BEZT_KEYTYPE_EXTREME = 1,
    BEZT_KEYTYPE_BREAKDOWN = 2,
    BEZT_KEYTYPE_JITTER = 3,
    BEZT_KEYTYPE_MOVEHOLD = 4,
    BEZT_KEYTYPE_GENERATED = 5,
}
impl Default for eBezTriple_KeyframeType { fn default() -> Self { Self::BEZT_KEYTYPE_KEYFRAME } }

/// Flag set (originally an enum with bitwise operators); stored as `i8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eCharInfoFlag(pub i8);
impl eCharInfoFlag {
    pub const CU_CHINFO_BOLD: Self = Self(1);
    pub const CU_CHINFO_ITALIC: Self = Self(2);
    pub const CU_CHINFO_UNDERLINE: Self = Self(4);
    pub const CU_CHINFO_UNUSED_3: Self = Self(8);
    pub const CU_CHINFO_SMALLCAPS: Self = Self(16);
    pub const CU_CHINFO_UNUSED_5: Self = Self(32);
    pub const CU_CHINFO_UNUSED_6: Self = Self(64);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eCharInfoFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eCharInfoFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eCharInfoFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eCharInfoFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eCharInfoFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eCharInfoFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enum_ecurvetexspaceflag_values() {
        assert_eq!(eCurveTexspaceFlag::CU_TEXSPACE_FLAG_AUTO.bits(), 1);
        assert_eq!(eCurveTexspaceFlag::CU_TEXSPACE_FLAG_AUTO_EVALUATED.bits(), 2);
    }
    #[test] fn enum_ecurveflag_values() {
        assert_eq!(eCurveFlag::CU_3D.bits(), 1);
        assert_eq!(eCurveFlag::CU_FRONT.bits(), 2);
        assert_eq!(eCurveFlag::CU_BACK.bits(), 4);
    }
    #[test] fn enum_ecurvetwistmode_values() {
        assert_eq!(eCurveTwistMode::CU_TWIST_Z_UP as i64, 0);
        assert_eq!(eCurveTwistMode::CU_TWIST_MINIMUM as i64, 3);
        assert_eq!(eCurveTwistMode::CU_TWIST_TANGENT as i64, 4);
    }
    #[test] fn enum_ecurvebevfacmapping_values() {
        assert_eq!(eCurveBevfacMapping::CU_BEVFAC_MAP_RESOLU as i64, 0);
        assert_eq!(eCurveBevfacMapping::CU_BEVFAC_MAP_SEGMENT as i64, 1);
        assert_eq!(eCurveBevfacMapping::CU_BEVFAC_MAP_SPLINE as i64, 2);
    }
    #[test] fn enum_ecurvespacemode_values() {
        assert_eq!(eCurveSpaceMode::CU_ALIGN_X_LEFT as i64, 0);
        assert_eq!(eCurveSpaceMode::CU_ALIGN_X_MIDDLE as i64, 1);
        assert_eq!(eCurveSpaceMode::CU_ALIGN_X_RIGHT as i64, 2);
    }
    #[test] fn enum_ecurvealigny_values() {
        assert_eq!(eCurveAlignY::CU_ALIGN_Y_TOP_BASELINE as i64, 0);
        assert_eq!(eCurveAlignY::CU_ALIGN_Y_TOP as i64, 1);
        assert_eq!(eCurveAlignY::CU_ALIGN_Y_CENTER as i64, 2);
    }
    #[test] fn enum_ecurvebevelmode_values() {
        assert_eq!(eCurveBevelMode::CU_BEV_MODE_ROUND as i64, 0);
        assert_eq!(eCurveBevelMode::CU_BEV_MODE_OBJECT as i64, 1);
        assert_eq!(eCurveBevelMode::CU_BEV_MODE_CURVE_PROFILE as i64, 2);
    }
    #[test] fn enum_ecurvetaperradiusmode_values() {
        assert_eq!(eCurveTaperRadiusMode::CU_TAPER_RADIUS_OVERRIDE as i64, 0);
        assert_eq!(eCurveTaperRadiusMode::CU_TAPER_RADIUS_MULTIPLY as i64, 1);
        assert_eq!(eCurveTaperRadiusMode::CU_TAPER_RADIUS_ADD as i64, 2);
    }
}
