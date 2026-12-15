// Rust port of the DNA definitions in `source/blender/makesdna/DNA_lightprobe_types.h`.
//
// Field order, field names, fixed array sizes, explicit padding
// members and enumeration values follow the original header, since
// DNA layout is part of the .blend file format. Pointers stay raw
// pointers (null by default) so member sizes match the C layout;
// ownership/lifetime rules live in the code that uses these types,
// exactly as in the original. Types defined in other headers are
// duplicated locally where they are enumerations, and represented
// by opaque stand-ins where they are structs (see STATUS).

// #![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_lightprobe_types.h";
pub const ORIGINAL_LINES: usize = 377;
pub const STATUS: &str = "written-partial: embedded types defined in other headers represented as opaque zero-size stand-ins (layout of those members not reproduced): ID";

// Constants from preprocessor definitions in the original header.
pub const LIGHTCACHE_STATIC_VERSION: i64 = (2) as i64;

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct AnimData { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Collection { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ID { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Texture { pub _opaque: [usize; 0] }

/// DNA enumeration `eLightProbeType` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLightProbeType(pub i8);
impl eLightProbeType {
    pub const LIGHTPROBE_TYPE_SPHERE: Self = Self((0) as i8);
    pub const LIGHTPROBE_TYPE_PLANE: Self = Self((1) as i8);
    pub const LIGHTPROBE_TYPE_VOLUME: Self = Self((2) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLightProbeType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLightProbeType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLightProbeType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLightProbeType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LIGHTPROBE_TYPE_SPHERE: eLightProbeType = eLightProbeType::LIGHTPROBE_TYPE_SPHERE;
pub const LIGHTPROBE_TYPE_PLANE: eLightProbeType = eLightProbeType::LIGHTPROBE_TYPE_PLANE;
pub const LIGHTPROBE_TYPE_VOLUME: eLightProbeType = eLightProbeType::LIGHTPROBE_TYPE_VOLUME;

/// DNA enumeration `eLightProbe_Flag` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLightProbe_Flag(pub i8);
impl eLightProbe_Flag {
    pub const LIGHTPROBE_FLAG_CUSTOM_PARALLAX: Self = Self(((1 << 0)) as i8);
    pub const LIGHTPROBE_FLAG_SHOW_INFLUENCE: Self = Self(((1 << 1)) as i8);
    pub const LIGHTPROBE_FLAG_SHOW_PARALLAX: Self = Self(((1 << 2)) as i8);
    pub const LIGHTPROBE_FLAG_SHOW_CLIP_DIST: Self = Self(((1 << 3)) as i8);
    pub const LIGHTPROBE_FLAG_SHOW_DATA: Self = Self(((1 << 4)) as i8);
    pub const LIGHTPROBE_FLAG_INVERT_GROUP: Self = Self(((1 << 5)) as i8);
    pub const LIGHTPROBE_DS_EXPAND: Self = Self(((1 << 6)) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLightProbe_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLightProbe_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLightProbe_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLightProbe_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LIGHTPROBE_FLAG_CUSTOM_PARALLAX: eLightProbe_Flag = eLightProbe_Flag::LIGHTPROBE_FLAG_CUSTOM_PARALLAX;
pub const LIGHTPROBE_FLAG_SHOW_INFLUENCE: eLightProbe_Flag = eLightProbe_Flag::LIGHTPROBE_FLAG_SHOW_INFLUENCE;
pub const LIGHTPROBE_FLAG_SHOW_PARALLAX: eLightProbe_Flag = eLightProbe_Flag::LIGHTPROBE_FLAG_SHOW_PARALLAX;
pub const LIGHTPROBE_FLAG_SHOW_CLIP_DIST: eLightProbe_Flag = eLightProbe_Flag::LIGHTPROBE_FLAG_SHOW_CLIP_DIST;
pub const LIGHTPROBE_FLAG_SHOW_DATA: eLightProbe_Flag = eLightProbe_Flag::LIGHTPROBE_FLAG_SHOW_DATA;
pub const LIGHTPROBE_FLAG_INVERT_GROUP: eLightProbe_Flag = eLightProbe_Flag::LIGHTPROBE_FLAG_INVERT_GROUP;
pub const LIGHTPROBE_DS_EXPAND: eLightProbe_Flag = eLightProbe_Flag::LIGHTPROBE_DS_EXPAND;

/// DNA enumeration `eLightProbe_GridFlag` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLightProbe_GridFlag(pub i8);
impl eLightProbe_GridFlag {
    pub const LIGHTPROBE_GRID_CAPTURE_WORLD: Self = Self(((1 << 0)) as i8);
    pub const LIGHTPROBE_GRID_CAPTURE_INDIRECT: Self = Self(((1 << 1)) as i8);
    pub const LIGHTPROBE_GRID_CAPTURE_EMISSION: Self = Self(((1 << 2)) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLightProbe_GridFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLightProbe_GridFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLightProbe_GridFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLightProbe_GridFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LIGHTPROBE_GRID_CAPTURE_WORLD: eLightProbe_GridFlag = eLightProbe_GridFlag::LIGHTPROBE_GRID_CAPTURE_WORLD;
pub const LIGHTPROBE_GRID_CAPTURE_INDIRECT: eLightProbe_GridFlag = eLightProbe_GridFlag::LIGHTPROBE_GRID_CAPTURE_INDIRECT;
pub const LIGHTPROBE_GRID_CAPTURE_EMISSION: eLightProbe_GridFlag = eLightProbe_GridFlag::LIGHTPROBE_GRID_CAPTURE_EMISSION;

/// DNA enumeration `eLightProbeDisplay` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLightProbeDisplay(pub i8);
impl eLightProbeDisplay {
    pub const LIGHTPROBE_DISP_WIRE: Self = Self((0) as i8);
    pub const LIGHTPROBE_DISP_SHADED: Self = Self((1) as i8);
    pub const LIGHTPROBE_DISP_DIFFUSE: Self = Self((2) as i8);
    pub const LIGHTPROBE_DISP_REFLECTIVE: Self = Self((3) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLightProbeDisplay { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLightProbeDisplay { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLightProbeDisplay { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLightProbeDisplay { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LIGHTPROBE_DISP_WIRE: eLightProbeDisplay = eLightProbeDisplay::LIGHTPROBE_DISP_WIRE;
pub const LIGHTPROBE_DISP_SHADED: eLightProbeDisplay = eLightProbeDisplay::LIGHTPROBE_DISP_SHADED;
pub const LIGHTPROBE_DISP_DIFFUSE: eLightProbeDisplay = eLightProbeDisplay::LIGHTPROBE_DISP_DIFFUSE;
pub const LIGHTPROBE_DISP_REFLECTIVE: eLightProbeDisplay = eLightProbeDisplay::LIGHTPROBE_DISP_REFLECTIVE;

/// DNA enumeration `eLightProbeShape` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLightProbeShape(pub i8);
impl eLightProbeShape {
    pub const LIGHTPROBE_SHAPE_ELLIPSOID: Self = Self((0) as i8);
    pub const LIGHTPROBE_SHAPE_BOX: Self = Self((1) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLightProbeShape { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLightProbeShape { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLightProbeShape { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLightProbeShape { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LIGHTPROBE_SHAPE_ELLIPSOID: eLightProbeShape = eLightProbeShape::LIGHTPROBE_SHAPE_ELLIPSOID;
pub const LIGHTPROBE_SHAPE_BOX: eLightProbeShape = eLightProbeShape::LIGHTPROBE_SHAPE_BOX;

/// DNA enumeration `eLightCacheType` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLightCacheType(pub i32);
impl eLightCacheType {
    pub const LIGHTCACHE_TYPE_STATIC: Self = Self((0) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLightCacheType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLightCacheType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLightCacheType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLightCacheType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LIGHTCACHE_TYPE_STATIC: eLightCacheType = eLightCacheType::LIGHTCACHE_TYPE_STATIC;

/// DNA enumeration `eLightCache_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLightCache_Flag(pub i32);
impl eLightCache_Flag {
    pub const LIGHTCACHE_BAKED: Self = Self(((1 << 0)) as i32);
    pub const LIGHTCACHE_BAKING: Self = Self(((1 << 1)) as i32);
    pub const LIGHTCACHE_CUBE_READY: Self = Self(((1 << 2)) as i32);
    pub const LIGHTCACHE_GRID_READY: Self = Self(((1 << 3)) as i32);
    pub const LIGHTCACHE_UPDATE_CUBE: Self = Self(((1 << 4)) as i32);
    pub const LIGHTCACHE_UPDATE_GRID: Self = Self(((1 << 5)) as i32);
    pub const LIGHTCACHE_UPDATE_WORLD: Self = Self(((1 << 6)) as i32);
    pub const LIGHTCACHE_UPDATE_AUTO: Self = Self(((1 << 7)) as i32);
    pub const LIGHTCACHE_INVALID: Self = Self(((1 << 8)) as i32);
    pub const LIGHTCACHE_NOT_USABLE: Self = Self(((1 << 9)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLightCache_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLightCache_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLightCache_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLightCache_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LIGHTCACHE_BAKED: eLightCache_Flag = eLightCache_Flag::LIGHTCACHE_BAKED;
pub const LIGHTCACHE_BAKING: eLightCache_Flag = eLightCache_Flag::LIGHTCACHE_BAKING;
pub const LIGHTCACHE_CUBE_READY: eLightCache_Flag = eLightCache_Flag::LIGHTCACHE_CUBE_READY;
pub const LIGHTCACHE_GRID_READY: eLightCache_Flag = eLightCache_Flag::LIGHTCACHE_GRID_READY;
pub const LIGHTCACHE_UPDATE_CUBE: eLightCache_Flag = eLightCache_Flag::LIGHTCACHE_UPDATE_CUBE;
pub const LIGHTCACHE_UPDATE_GRID: eLightCache_Flag = eLightCache_Flag::LIGHTCACHE_UPDATE_GRID;
pub const LIGHTCACHE_UPDATE_WORLD: eLightCache_Flag = eLightCache_Flag::LIGHTCACHE_UPDATE_WORLD;
pub const LIGHTCACHE_UPDATE_AUTO: eLightCache_Flag = eLightCache_Flag::LIGHTCACHE_UPDATE_AUTO;
pub const LIGHTCACHE_INVALID: eLightCache_Flag = eLightCache_Flag::LIGHTCACHE_INVALID;
pub const LIGHTCACHE_NOT_USABLE: eLightCache_Flag = eLightCache_Flag::LIGHTCACHE_NOT_USABLE;

/// DNA enumeration `eLightCacheTexture_DataType` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLightCacheTexture_DataType(pub i8);
impl eLightCacheTexture_DataType {
    pub const LIGHTCACHETEX_BYTE: Self = Self(((1 << 0)) as i8);
    pub const LIGHTCACHETEX_FLOAT: Self = Self(((1 << 1)) as i8);
    pub const LIGHTCACHETEX_UINT: Self = Self(((1 << 2)) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLightCacheTexture_DataType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLightCacheTexture_DataType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLightCacheTexture_DataType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLightCacheTexture_DataType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LIGHTCACHETEX_BYTE: eLightCacheTexture_DataType = eLightCacheTexture_DataType::LIGHTCACHETEX_BYTE;
pub const LIGHTCACHETEX_FLOAT: eLightCacheTexture_DataType = eLightCacheTexture_DataType::LIGHTCACHETEX_FLOAT;
pub const LIGHTCACHETEX_UINT: eLightCacheTexture_DataType = eLightCacheTexture_DataType::LIGHTCACHETEX_UINT;

/// DNA enumeration `eLightProbeGridCacheLayout` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLightProbeGridCacheLayout(pub i32);
impl eLightProbeGridCacheLayout {
    pub const LIGHTPROBE_CACHE_UNIFORM_GRID: Self = Self((0) as i32);
    pub const LIGHTPROBE_CACHE_ADAPTIVE_RESOLUTION: Self = Self((1) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLightProbeGridCacheLayout { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLightProbeGridCacheLayout { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLightProbeGridCacheLayout { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLightProbeGridCacheLayout { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LIGHTPROBE_CACHE_UNIFORM_GRID: eLightProbeGridCacheLayout = eLightProbeGridCacheLayout::LIGHTPROBE_CACHE_UNIFORM_GRID;
pub const LIGHTPROBE_CACHE_ADAPTIVE_RESOLUTION: eLightProbeGridCacheLayout = eLightProbeGridCacheLayout::LIGHTPROBE_CACHE_ADAPTIVE_RESOLUTION;

/// DNA enumeration `eLightProbeObjectCacheType` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLightProbeObjectCacheType(pub i32);
impl eLightProbeObjectCacheType {
    pub const LIGHTPROBE_CACHE_TYPE_NONE: Self = Self((0) as i32);
    pub const LIGHTPROBE_CACHE_TYPE_STATIC: Self = Self((1) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLightProbeObjectCacheType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLightProbeObjectCacheType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLightProbeObjectCacheType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLightProbeObjectCacheType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LIGHTPROBE_CACHE_TYPE_NONE: eLightProbeObjectCacheType = eLightProbeObjectCacheType::LIGHTPROBE_CACHE_TYPE_NONE;
pub const LIGHTPROBE_CACHE_TYPE_STATIC: eLightProbeObjectCacheType = eLightProbeObjectCacheType::LIGHTPROBE_CACHE_TYPE_STATIC;

/// DNA enumeration `ID_Type` (underlying `u16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ID_Type(pub u16);
impl ID_Type {
    pub const ID_SCE: Self = Self((0) as u16);
    pub const ID_LI: Self = Self((0) as u16);
    pub const ID_OB: Self = Self((0) as u16);
    pub const ID_ME: Self = Self((0) as u16);
    pub const ID_CU_LEGACY: Self = Self((0) as u16);
    pub const ID_MB: Self = Self((0) as u16);
    pub const ID_MA: Self = Self((0) as u16);
    pub const ID_TE: Self = Self((0) as u16);
    pub const ID_IM: Self = Self((0) as u16);
    pub const ID_LT: Self = Self((0) as u16);
    pub const ID_LA: Self = Self((0) as u16);
    pub const ID_CA: Self = Self((0) as u16);
    pub const ID_KE: Self = Self((0) as u16);
    pub const ID_WO: Self = Self((0) as u16);
    pub const ID_SCR: Self = Self((0) as u16);
    pub const ID_VF: Self = Self((0) as u16);
    pub const ID_TXT: Self = Self((0) as u16);
    pub const ID_SPK: Self = Self((0) as u16);
    pub const ID_SO: Self = Self((0) as u16);
    pub const ID_GR: Self = Self((0) as u16);
    pub const ID_AR: Self = Self((0) as u16);
    pub const ID_AC: Self = Self((0) as u16);
    pub const ID_NT: Self = Self((0) as u16);
    pub const ID_BR: Self = Self((0) as u16);
    pub const ID_PA: Self = Self((0) as u16);
    pub const ID_GD_LEGACY: Self = Self((0) as u16);
    pub const ID_WM: Self = Self((0) as u16);
    pub const ID_MC: Self = Self((0) as u16);
    pub const ID_MSK: Self = Self((0) as u16);
    pub const ID_LS: Self = Self((0) as u16);
    pub const ID_PAL: Self = Self((0) as u16);
    pub const ID_PC: Self = Self((0) as u16);
    pub const ID_CF: Self = Self((0) as u16);
    pub const ID_WS: Self = Self((0) as u16);
    pub const ID_LP: Self = Self((0) as u16);
    pub const ID_CV: Self = Self((0) as u16);
    pub const ID_PT: Self = Self((0) as u16);
    pub const ID_VO: Self = Self((0) as u16);
    pub const ID_GP: Self = Self((0) as u16);
    pub const ID_OV: Self = Self((0) as u16);
    pub const fn from_raw(raw: u16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> u16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ID_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ID_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ID_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ID_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const ID_SCE: ID_Type = ID_Type::ID_SCE;
pub const ID_LI: ID_Type = ID_Type::ID_LI;
pub const ID_OB: ID_Type = ID_Type::ID_OB;
pub const ID_ME: ID_Type = ID_Type::ID_ME;
pub const ID_CU_LEGACY: ID_Type = ID_Type::ID_CU_LEGACY;
pub const ID_MB: ID_Type = ID_Type::ID_MB;
pub const ID_MA: ID_Type = ID_Type::ID_MA;
pub const ID_TE: ID_Type = ID_Type::ID_TE;
pub const ID_IM: ID_Type = ID_Type::ID_IM;
pub const ID_LT: ID_Type = ID_Type::ID_LT;
pub const ID_LA: ID_Type = ID_Type::ID_LA;
pub const ID_CA: ID_Type = ID_Type::ID_CA;
pub const ID_KE: ID_Type = ID_Type::ID_KE;
pub const ID_WO: ID_Type = ID_Type::ID_WO;
pub const ID_SCR: ID_Type = ID_Type::ID_SCR;
pub const ID_VF: ID_Type = ID_Type::ID_VF;
pub const ID_TXT: ID_Type = ID_Type::ID_TXT;
pub const ID_SPK: ID_Type = ID_Type::ID_SPK;
pub const ID_SO: ID_Type = ID_Type::ID_SO;
pub const ID_GR: ID_Type = ID_Type::ID_GR;
pub const ID_AR: ID_Type = ID_Type::ID_AR;
pub const ID_AC: ID_Type = ID_Type::ID_AC;
pub const ID_NT: ID_Type = ID_Type::ID_NT;
pub const ID_BR: ID_Type = ID_Type::ID_BR;
pub const ID_PA: ID_Type = ID_Type::ID_PA;
pub const ID_GD_LEGACY: ID_Type = ID_Type::ID_GD_LEGACY;
pub const ID_WM: ID_Type = ID_Type::ID_WM;
pub const ID_MC: ID_Type = ID_Type::ID_MC;
pub const ID_MSK: ID_Type = ID_Type::ID_MSK;
pub const ID_LS: ID_Type = ID_Type::ID_LS;
pub const ID_PAL: ID_Type = ID_Type::ID_PAL;
pub const ID_PC: ID_Type = ID_Type::ID_PC;
pub const ID_CF: ID_Type = ID_Type::ID_CF;
pub const ID_WS: ID_Type = ID_Type::ID_WS;
pub const ID_LP: ID_Type = ID_Type::ID_LP;
pub const ID_CV: ID_Type = ID_Type::ID_CV;
pub const ID_PT: ID_Type = ID_Type::ID_PT;
pub const ID_VO: ID_Type = ID_Type::ID_VO;
pub const ID_GP: ID_Type = ID_Type::ID_GP;
pub const ID_OV: ID_Type = ID_Type::ID_OV;

/// DNA struct `LightProbe`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightProbe {
    pub id: ID,
    pub adt: *mut AnimData,
    pub r#type: eLightProbeType,
    pub flag: eLightProbe_Flag,
    pub attenuation_type: eLightProbeShape,
    pub parallax_type: eLightProbeShape,
    pub grid_flag: eLightProbe_GridFlag,
    pub _pad0: [i8; 3],
    pub distinf: f32,
    pub distpar: f32,
    pub falloff: f32,
    pub clipsta: f32,
    pub clipend: f32,
    pub vis_bias: f32,
    pub vis_bleedbias: f32,
    pub vis_blur: f32,
    pub intensity: f32,
    pub grid_resolution_x: i32,
    pub grid_resolution_y: i32,
    pub grid_resolution_z: i32,
    pub grid_bake_samples: i32,
    pub grid_surface_bias: f32,
    pub grid_escape_bias: f32,
    pub grid_normal_bias: f32,
    pub grid_view_bias: f32,
    pub grid_facing_bias: f32,
    pub grid_validity_threshold: f32,
    pub grid_dilation_threshold: f32,
    pub grid_dilation_radius: f32,
    pub grid_clamp_direct: f32,
    pub grid_clamp_indirect: f32,
    pub grid_surfel_density: i32,
    pub visibility_grp: *mut Collection,
    pub data_display_size: f32,
    pub _pad1: [i8; 4],
}
impl LightProbe {
    pub const id_type: ID_Type = ID_Type::ID_LP;
}
impl Default for LightProbe {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: core::ptr::null_mut(),
            r#type: eLightProbeType::LIGHTPROBE_TYPE_SPHERE,
            flag: eLightProbe_Flag::LIGHTPROBE_FLAG_SHOW_INFLUENCE,
            attenuation_type: eLightProbeShape::LIGHTPROBE_SHAPE_ELLIPSOID,
            parallax_type: eLightProbeShape::LIGHTPROBE_SHAPE_ELLIPSOID,
            grid_flag: eLightProbe_GridFlag((LIGHTPROBE_GRID_CAPTURE_INDIRECT.0 | LIGHTPROBE_GRID_CAPTURE_EMISSION.0) as i8),
            _pad0: [0; 3],
            distinf: 2.5f32,
            distpar: 2.5f32,
            falloff: 0.2f32,
            clipsta: 0.8f32,
            clipend: 20.0f32,
            vis_bias: 1.0f32,
            vis_bleedbias: 0.0,
            vis_blur: 0.2f32,
            intensity: 1.0f32,
            grid_resolution_x: 4,
            grid_resolution_y: 4,
            grid_resolution_z: 4,
            grid_bake_samples: 2048,
            grid_surface_bias: 0.05,
            grid_escape_bias: 0.1,
            grid_normal_bias: 0.3f32,
            grid_view_bias: 0.0f32,
            grid_facing_bias: 0.5f32,
            grid_validity_threshold: 0.40f32,
            grid_dilation_threshold: 0.5f32,
            grid_dilation_radius: 1.0f32,
            grid_clamp_direct: 0.0f32,
            grid_clamp_indirect: 10.0f32,
            grid_surfel_density: 20,
            visibility_grp: core::ptr::null_mut(),
            data_display_size: 0.1f32,
            _pad1: [0; 4],
        }
    }
}

/// DNA struct `LightProbeCache`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightProbeCache {
    pub position: [f32; 3],
    pub parallax_type: f32,
    pub attenuation_fac: f32,
    pub attenuation_type: f32,
    pub _pad3: [f32; 2],
    pub attenuationmat: [[f32; 4]; 4],
    pub parallaxmat: [[f32; 4]; 4],
}
impl Default for LightProbeCache {
    fn default() -> Self {
        Self {
            position: [0.0; 3],
            parallax_type: 0.0,
            attenuation_fac: 0.0,
            attenuation_type: 0.0,
            _pad3: [0.0; 2],
            attenuationmat: [[0.0; 4]; 4],
            parallaxmat: [[0.0; 4]; 4],
        }
    }
}

/// DNA struct `LightGridCache`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightGridCache {
    pub mat: [[f32; 4]; 4],
    pub resolution: [i32; 3],
    pub offset: i32,
    pub corner: [f32; 3],
    pub attenuation_scale: f32,
    pub increment_x: [f32; 3],
    pub attenuation_bias: f32,
    pub increment_y: [f32; 3],
    pub level_bias: f32,
    pub increment_z: [f32; 3],
    pub _pad4: f32,
    pub visibility_bias: f32,
    pub visibility_bleed: f32,
    pub visibility_range: f32,
    pub _pad5: f32,
}
impl Default for LightGridCache {
    fn default() -> Self {
        Self {
            mat: [[0.0; 4]; 4],
            resolution: [0; 3],
            offset: 0,
            corner: [0.0; 3],
            attenuation_scale: 0.0,
            increment_x: [0.0; 3],
            attenuation_bias: 0.0,
            increment_y: [0.0; 3],
            level_bias: 0.0,
            increment_z: [0.0; 3],
            _pad4: 0.0,
            visibility_bias: 0.0,
            visibility_bleed: 0.0,
            visibility_range: 0.0,
            _pad5: 0.0,
        }
    }
}

/// DNA struct `LightCacheTexture`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightCacheTexture {
    pub tex: *mut Texture,
    pub data: *mut i8,
    pub tex_size: [i32; 3],
    pub data_type: eLightCacheTexture_DataType,
    pub components: i8,
    pub _pad: [i8; 2],
}
impl Default for LightCacheTexture {
    fn default() -> Self {
        Self {
            tex: core::ptr::null_mut(),
            data: core::ptr::null_mut(),
            tex_size: [0; 3],
            data_type: Default::default(),
            components: 0,
            _pad: [0; 2],
        }
    }
}

/// DNA struct `LightCache`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightCache {
    pub flag: eLightCache_Flag,
    pub version: i32,
    pub r#type: eLightCacheType,
    pub cube_len: i32,
    pub grid_len: i32,
    pub mips_len: i32,
    pub vis_res: i32,
    pub ref_res: i32,
    pub _pad: [[i8; 2]; 4],
    pub grid_tx: LightCacheTexture,
    pub cube_tx: LightCacheTexture,
    pub cube_mips: *mut LightCacheTexture,
    pub cube_data: *mut LightProbeCache,
    pub grid_data: *mut LightGridCache,
}
impl Default for LightCache {
    fn default() -> Self {
        Self {
            flag: Default::default(),
            version: 0,
            r#type: eLightCacheType::LIGHTCACHE_TYPE_STATIC,
            cube_len: 0,
            grid_len: 0,
            mips_len: 0,
            vis_res: 0,
            ref_res: 0,
            _pad: [[0; 2]; 4],
            grid_tx: Default::default(),
            cube_tx: Default::default(),
            cube_mips: core::ptr::null_mut(),
            cube_data: core::ptr::null_mut(),
            grid_data: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `LightProbeBakingData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightProbeBakingData {
    pub L0: *mut [f32; 4],
    pub L1_a: *mut [f32; 4],
    pub L1_b: *mut [f32; 4],
    pub L1_c: *mut [f32; 4],
    pub validity: *mut f32,
    pub virtual_offset: *mut [f32; 4],
}
impl Default for LightProbeBakingData {
    fn default() -> Self {
        Self {
            L0: core::ptr::null_mut(),
            L1_a: core::ptr::null_mut(),
            L1_b: core::ptr::null_mut(),
            L1_c: core::ptr::null_mut(),
            validity: core::ptr::null_mut(),
            virtual_offset: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `LightProbeIrradianceData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightProbeIrradianceData {
    pub L0: *mut [f32; 3],
    pub L1_a: *mut [f32; 3],
    pub L1_b: *mut [f32; 3],
    pub L1_c: *mut [f32; 3],
}
impl Default for LightProbeIrradianceData {
    fn default() -> Self {
        Self {
            L0: core::ptr::null_mut(),
            L1_a: core::ptr::null_mut(),
            L1_b: core::ptr::null_mut(),
            L1_c: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `LightProbeVisibilityData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightProbeVisibilityData {
    pub L0: *mut f32,
    pub L1_a: *mut f32,
    pub L1_b: *mut f32,
    pub L1_c: *mut f32,
}
impl Default for LightProbeVisibilityData {
    fn default() -> Self {
        Self {
            L0: core::ptr::null_mut(),
            L1_a: core::ptr::null_mut(),
            L1_b: core::ptr::null_mut(),
            L1_c: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `LightProbeConnectivityData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightProbeConnectivityData {
    pub validity: *mut u8,
}
impl Default for LightProbeConnectivityData {
    fn default() -> Self {
        Self {
            validity: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `LightProbeBlockData`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightProbeBlockData {
    pub offset: [i32; 3],
    pub level: i32,
}
impl Default for LightProbeBlockData {
    fn default() -> Self {
        Self {
            offset: [0; 3],
            level: 0,
        }
    }
}

/// DNA struct `LightProbeGridCacheFrame`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Copy)]
pub struct LightProbeGridCacheFrame {
    pub size: [i32; 3],
    pub data_layout: eLightProbeGridCacheLayout,
    pub block_len: i32,
    pub block_size: i32,
    pub block_infos: *mut LightProbeBlockData,
    pub baking: LightProbeBakingData,
    pub irradiance: LightProbeIrradianceData,
    pub visibility: LightProbeVisibilityData,
    pub connectivity: LightProbeConnectivityData,
    pub _pad: [i8; 4],
    pub surfels_len: i32,
    pub surfels: *mut core::ffi::c_void,
}
impl Default for LightProbeGridCacheFrame {
    fn default() -> Self {
        Self {
            size: [0; 3],
            data_layout: eLightProbeGridCacheLayout::LIGHTPROBE_CACHE_UNIFORM_GRID,
            block_len: 0,
            block_size: 0,
            block_infos: core::ptr::null_mut(),
            baking: Default::default(),
            irradiance: Default::default(),
            visibility: Default::default(),
            connectivity: Default::default(),
            _pad: [0; 4],
            surfels_len: 0,
            surfels: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `LightProbeObjectCache`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightProbeObjectCache {
    pub cache_type: eLightProbeObjectCacheType,
    pub shared: i8,
    pub dirty: i8,
    pub _pad0: [i8; 2],
    pub grid_static_cache: *mut LightProbeGridCacheFrame,
}
impl Default for LightProbeObjectCache {
    fn default() -> Self {
        Self {
            cache_type: eLightProbeObjectCacheType::LIGHTPROBE_CACHE_TYPE_NONE,
            shared: 0,
            dirty: 0,
            _pad0: [0; 2],
            grid_static_cache: core::ptr::null_mut(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = LightProbe::default();
        let _ = LightProbeCache::default();
        let _ = LightGridCache::default();
        let _ = LightCacheTexture::default();
        let _ = LightCache::default();
        let _ = LightProbeBakingData::default();
        let _ = LightProbeIrradianceData::default();
        let _ = LightProbeVisibilityData::default();
        let _ = LightProbeConnectivityData::default();
        let _ = LightProbeBlockData::default();
        let _ = LightProbeGridCacheFrame::default();
        let _ = LightProbeObjectCache::default();
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(eLightProbeDisplay::LIGHTPROBE_DISP_WIRE.to_raw() as i64, 0);
        assert_eq!(eLightProbeDisplay::LIGHTPROBE_DISP_SHADED.to_raw() as i64, 1);
        assert_eq!(eLightProbeDisplay::LIGHTPROBE_DISP_DIFFUSE.to_raw() as i64, 2);
        assert_eq!(eLightProbeDisplay::LIGHTPROBE_DISP_REFLECTIVE.to_raw() as i64, 3);
        assert_eq!(eLightProbeGridCacheLayout::LIGHTPROBE_CACHE_UNIFORM_GRID.to_raw() as i64, 0);
        assert_eq!(eLightProbeGridCacheLayout::LIGHTPROBE_CACHE_ADAPTIVE_RESOLUTION.to_raw() as i64, 1);
        assert_eq!(eLightProbe_Flag::LIGHTPROBE_FLAG_CUSTOM_PARALLAX.to_raw() as i64, 1);
        assert_eq!(eLightProbe_Flag::LIGHTPROBE_FLAG_SHOW_INFLUENCE.to_raw() as i64, 2);
        assert_eq!(eLightProbe_Flag::LIGHTPROBE_FLAG_SHOW_PARALLAX.to_raw() as i64, 4);
        assert_eq!(eLightProbe_Flag::LIGHTPROBE_FLAG_SHOW_CLIP_DIST.to_raw() as i64, 8);
        assert_eq!(eLightProbe_Flag::LIGHTPROBE_FLAG_SHOW_DATA.to_raw() as i64, 16);
        assert_eq!(eLightProbe_Flag::LIGHTPROBE_FLAG_INVERT_GROUP.to_raw() as i64, 32);
        assert_eq!(eLightProbe_Flag::LIGHTPROBE_DS_EXPAND.to_raw() as i64, 64);
        assert_eq!(eLightCacheTexture_DataType::LIGHTCACHETEX_BYTE.to_raw() as i64, 1);
        assert_eq!(eLightCacheTexture_DataType::LIGHTCACHETEX_FLOAT.to_raw() as i64, 2);
        assert_eq!(eLightCacheTexture_DataType::LIGHTCACHETEX_UINT.to_raw() as i64, 4);
        assert_eq!(eLightCache_Flag::LIGHTCACHE_BAKED.to_raw() as i64, 1);
        assert_eq!(eLightCache_Flag::LIGHTCACHE_BAKING.to_raw() as i64, 2);
        assert_eq!(eLightCache_Flag::LIGHTCACHE_CUBE_READY.to_raw() as i64, 4);
        assert_eq!(eLightCache_Flag::LIGHTCACHE_GRID_READY.to_raw() as i64, 8);
        assert_eq!(eLightCache_Flag::LIGHTCACHE_UPDATE_CUBE.to_raw() as i64, 16);
        assert_eq!(eLightCache_Flag::LIGHTCACHE_UPDATE_GRID.to_raw() as i64, 32);
        assert_eq!(eLightCache_Flag::LIGHTCACHE_UPDATE_WORLD.to_raw() as i64, 64);
        assert_eq!(eLightCache_Flag::LIGHTCACHE_UPDATE_AUTO.to_raw() as i64, 128);
        assert_eq!(eLightCache_Flag::LIGHTCACHE_INVALID.to_raw() as i64, 256);
        assert_eq!(eLightCache_Flag::LIGHTCACHE_NOT_USABLE.to_raw() as i64, 512);
        assert_eq!(eLightProbeObjectCacheType::LIGHTPROBE_CACHE_TYPE_NONE.to_raw() as i64, 0);
        assert_eq!(eLightProbeObjectCacheType::LIGHTPROBE_CACHE_TYPE_STATIC.to_raw() as i64, 1);
        assert_eq!(eLightProbeShape::LIGHTPROBE_SHAPE_ELLIPSOID.to_raw() as i64, 0);
        assert_eq!(eLightProbeShape::LIGHTPROBE_SHAPE_BOX.to_raw() as i64, 1);
        assert_eq!(eLightProbeType::LIGHTPROBE_TYPE_SPHERE.to_raw() as i64, 0);
        assert_eq!(eLightProbeType::LIGHTPROBE_TYPE_PLANE.to_raw() as i64, 1);
        assert_eq!(eLightProbeType::LIGHTPROBE_TYPE_VOLUME.to_raw() as i64, 2);
        assert_eq!(eLightCacheType::LIGHTCACHE_TYPE_STATIC.to_raw() as i64, 0);
        assert_eq!(eLightProbe_GridFlag::LIGHTPROBE_GRID_CAPTURE_WORLD.to_raw() as i64, 1);
        assert_eq!(eLightProbe_GridFlag::LIGHTPROBE_GRID_CAPTURE_INDIRECT.to_raw() as i64, 2);
        assert_eq!(eLightProbe_GridFlag::LIGHTPROBE_GRID_CAPTURE_EMISSION.to_raw() as i64, 4);
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for LightProbeGridCacheFrame {
    fn clone(&self) -> Self {
        Self { size: self.size.clone(), data_layout: self.data_layout.clone(), block_len: self.block_len.clone(), block_size: self.block_size.clone(), block_infos: self.block_infos.clone(), baking: self.baking.clone(), irradiance: self.irradiance.clone(), visibility: self.visibility.clone(), connectivity: self.connectivity.clone(), _pad: self._pad.clone(), surfels_len: self.surfels_len.clone(), surfels: self.surfels }
    }
}
impl PartialEq for LightProbeGridCacheFrame {
    fn eq(&self, other: &Self) -> bool {
        self.size == other.size && self.data_layout == other.data_layout && self.block_len == other.block_len && self.block_size == other.block_size && self.block_infos == other.block_infos && self.baking == other.baking && self.irradiance == other.irradiance && self.visibility == other.visibility && self.connectivity == other.connectivity && self._pad == other._pad && self.surfels_len == other.surfels_len && self.surfels == other.surfels
    }
}
