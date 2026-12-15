// Rust port of `source/blender/makesdna/DNA_ID_enums.h` (Blender makesdna DNA definitions).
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_ID_enums.h";
pub const ORIGINAL_LINES: usize = 212;
pub const STATUS: &str = "written";


pub const IDP_STRUCT_BASE: i32 = 64;
pub const IDP_NUM_BASIC_TYPES: i32 = 11;
pub const IDP_NUM_STRUCT_TYPES: i32 = 3;
/// Upstream `IDP_ANY_STRUCT_TYPE_CASE` is a switch-case-label macro
/// (`case IDP_CURVE_MAPPING: case IDP_COLOR_BAND: case IDP_CURVE_PROFILE`);
/// represented here as the set of case values it expands to.
pub const IDP_ANY_STRUCT_TYPE_CASE: [eIDPropertyType; 3] = [eIDPropertyType::IDP_CURVE_MAPPING, eIDPropertyType::IDP_COLOR_BAND, eIDPropertyType::IDP_CURVE_PROFILE];
/// Packs a two-character ID code the way the original macro does.
pub const fn make_id2(c: u8, d: u8) -> i32 { ((d as i32) << 8) | c as i32 }
pub const ID_LINK_PLACEHOLDER: i32 = 17481;
pub const ID_SCRN: i32 = 20051;
pub const ID_SEQ: i32 = 20819;
pub const ID_CO: i32 = 20291;
pub const ID_PO: i32 = 17217;
pub const ID_NLA: i32 = 19534;
pub const ID_FLUIDSIM: i32 = 21318;

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eIconSizes {
    ICON_SIZE_ICON = 0,
    ICON_SIZE_PREVIEW = 1,
    NUM_ICON_SIZES = 2,
}
impl Default for eIconSizes { fn default() -> Self { Self::ICON_SIZE_ICON } }

/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eIDPropertyType {
    IDP_STRING = 0,
    IDP_INT = 1,
    IDP_FLOAT = 2,
    IDP_ARRAY = 5,
    IDP_GROUP = 6,
    IDP_ID = 7,
    IDP_DOUBLE = 8,
    IDP_IDPARRAY = 9,
    IDP_BOOLEAN = 10,
    IDP_CURVE_MAPPING = 64,
    IDP_COLOR_BAND = 65,
    IDP_CURVE_PROFILE = 66,
}
impl Default for eIDPropertyType { fn default() -> Self { Self::IDP_STRING } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eIDPropertyTypeFilter(pub i32);
impl eIDPropertyTypeFilter {
    pub const IDP_TYPE_FILTER_STRING: Self = Self(1);
    pub const IDP_TYPE_FILTER_INT: Self = Self(2);
    pub const IDP_TYPE_FILTER_FLOAT: Self = Self(4);
    pub const IDP_TYPE_FILTER_ARRAY: Self = Self(32);
    pub const IDP_TYPE_FILTER_GROUP: Self = Self(64);
    pub const IDP_TYPE_FILTER_ID: Self = Self(128);
    pub const IDP_TYPE_FILTER_DOUBLE: Self = Self(256);
    pub const IDP_TYPE_FILTER_IDPARRAY: Self = Self(512);
    pub const IDP_TYPE_FILTER_BOOLEAN: Self = Self(1024);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eIDPropertyTypeFilter { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eIDPropertyTypeFilter { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eIDPropertyTypeFilter { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eIDPropertyTypeFilter { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eIDPropertyTypeFilter { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eIDPropertyTypeFilter { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eIDPropertySubType {
    IDP_STRING_SUB_UTF8 = 0,
    IDP_STRING_SUB_BYTE = 1,
}
impl Default for eIDPropertySubType { fn default() -> Self { Self::IDP_STRING_SUB_UTF8 } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eIDPropertyFlag(pub i16);
impl eIDPropertyFlag {
    pub const IDP_FLAG_OVERRIDABLE_LIBRARY: Self = Self(1);
    pub const IDP_FLAG_OVERRIDELIBRARY_LOCAL: Self = Self(2);
    pub const IDP_FLAG_STATIC_TYPE: Self = Self(16);
    pub const IDP_FLAG_GHOST: Self = Self(128);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eIDPropertyFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eIDPropertyFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eIDPropertyFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eIDPropertyFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eIDPropertyFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eIDPropertyFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum LibraryFlag {
    LIBRARY_FLAG_IS_ARCHIVE = 1,
    LIBRARY_FLAG_IS_EXTERNAL = 2,
}
impl Default for LibraryFlag { fn default() -> Self { Self::LIBRARY_FLAG_IS_ARCHIVE } }

/// Enumeration stored as `u16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum ID_Type {
    ID_SCE = 17235,
    ID_LI = 18764,
    ID_OB = 16975,
    ID_ME = 17741,
    ID_CU_LEGACY = 21827,
    ID_MB = 16973,
    ID_MA = 16717,
    ID_TE = 17748,
    ID_IM = 19785,
    ID_LT = 21580,
    ID_LA = 16716,
    ID_CA = 16707,
    ID_KE = 17739,
    ID_WO = 20311,
    ID_SCR = 21075,
    ID_VF = 18006,
    ID_TXT = 22612,
    ID_SPK = 19283,
    ID_SO = 20307,
    ID_GR = 21063,
    ID_AR = 21057,
    ID_AC = 17217,
    ID_NT = 21582,
    ID_BR = 21058,
    ID_PA = 16720,
    ID_GD_LEGACY = 17479,
    ID_WM = 19799,
    ID_MC = 17229,
    ID_MSK = 21325,
    ID_LS = 21324,
    ID_PAL = 19536,
    ID_PC = 17232,
    ID_CF = 17987,
    ID_WS = 21335,
    ID_LP = 20556,
    ID_CV = 22083,
    ID_PT = 21584,
    ID_VO = 20310,
    ID_GP = 20551,
    ID_OV = 22095,
}
impl Default for ID_Type { fn default() -> Self { Self::ID_SCE } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enum_eiconsizes_values() {
        assert_eq!(eIconSizes::ICON_SIZE_ICON as i64, 0);
        assert_eq!(eIconSizes::ICON_SIZE_PREVIEW as i64, 1);
        assert_eq!(eIconSizes::NUM_ICON_SIZES as i64, 2);
    }
    #[test] fn enum_eidpropertytype_values() {
        assert_eq!(eIDPropertyType::IDP_STRING as i64, 0);
        assert_eq!(eIDPropertyType::IDP_INT as i64, 1);
        assert_eq!(eIDPropertyType::IDP_FLOAT as i64, 2);
    }
    #[test] fn enum_eidpropertytypefilter_values() {
        assert_eq!(eIDPropertyTypeFilter::IDP_TYPE_FILTER_STRING.bits(), 1);
        assert_eq!(eIDPropertyTypeFilter::IDP_TYPE_FILTER_INT.bits(), 2);
        assert_eq!(eIDPropertyTypeFilter::IDP_TYPE_FILTER_FLOAT.bits(), 4);
    }
    #[test] fn enum_eidpropertysubtype_values() {
        assert_eq!(eIDPropertySubType::IDP_STRING_SUB_UTF8 as i64, 0);
        assert_eq!(eIDPropertySubType::IDP_STRING_SUB_BYTE as i64, 1);
    }
    #[test] fn enum_eidpropertyflag_values() {
        assert_eq!(eIDPropertyFlag::IDP_FLAG_OVERRIDABLE_LIBRARY.bits(), 1);
        assert_eq!(eIDPropertyFlag::IDP_FLAG_OVERRIDELIBRARY_LOCAL.bits(), 2);
        assert_eq!(eIDPropertyFlag::IDP_FLAG_STATIC_TYPE.bits(), 16);
    }
    #[test] fn enum_libraryflag_values() {
        assert_eq!(LibraryFlag::LIBRARY_FLAG_IS_ARCHIVE as i64, 1);
        assert_eq!(LibraryFlag::LIBRARY_FLAG_IS_EXTERNAL as i64, 2);
    }
    #[test] fn enum_id_type_values() {
        assert_eq!(ID_Type::ID_SCE as i64, 17235);
        assert_eq!(ID_Type::ID_LI as i64, 18764);
        assert_eq!(ID_Type::ID_OB as i64, 16975);
    }
}
