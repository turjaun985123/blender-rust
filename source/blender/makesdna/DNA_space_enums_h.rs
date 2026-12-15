// Rust port of Blender's `source/blender/makesdna/DNA_space_enums.h` (DNA data definitions).
//
// Field order and the explicit `_pad*` members mirror the C++ structs
// exactly: DNA layout is part of the .blend file format, so these types
// are `#[repr(C)]` and padding is preserved rather than recomputed.
// Pointer fields stay raw pointers (non-owning, as in DNA; null by
// default), char buffers stay fixed-size `[i8; N]` arrays, and C++
// flag/plain enums become transparent newtypes over their DNA integer
// type so flag combinations and values read from older files remain
// representable. Neighbour types used by value are duplicated locally
// (marked as such) until module wiring dedupes them; pointer-only
// neighbours are opaque. Deprecated DNA members kept under
// `DNA_DEPRECATED_ALLOW` in C++ are included so old files can be read.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_space_enums.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1227;

/// Conversion status of this file.
pub const STATUS: &str = "written";


// ---------------------------------------------------------------------
// Definitions from source/blender/makesdna/DNA_space_enums.h

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpace_Link_Flag(pub i8);
#[allow(non_upper_case_globals)]
impl eSpace_Link_Flag {
    pub const SPACE_FLAG_TYPE_TEMPORARY: Self = Self(1);
    pub const SPACE_FLAG_TYPE_WAS_ACTIVE: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpace_Link_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpace_Link_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpace_Link_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpace_Link_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpace_Link_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpace_Link_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpace_Link_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpace_Link_Flag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceInfo_RptMask(pub i8);
#[allow(non_upper_case_globals)]
impl eSpaceInfo_RptMask {
    pub const INFO_RPT_DEBUG: Self = Self(1);
    pub const INFO_RPT_INFO: Self = Self(2);
    pub const INFO_RPT_OP: Self = Self(4);
    pub const INFO_RPT_WARN: Self = Self(8);
    pub const INFO_RPT_ERR: Self = Self(16);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceInfo_RptMask {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceInfo_RptMask {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceInfo_RptMask {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceInfo_RptMask {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceInfo_RptMask {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceInfo_RptMask {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceInfo_RptMask {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpaceInfo_RptMask {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceButtons_Context_Legacy(pub i16);
#[allow(non_upper_case_globals)]
impl eSpaceButtons_Context_Legacy {
    pub const CONTEXT_SCENE: Self = Self(0);
    pub const CONTEXT_OBJECT: Self = Self(1);
    pub const CONTEXT_SHADING: Self = Self(3);
    pub const CONTEXT_EDITING: Self = Self(4);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceButtons_Context_Legacy {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceButtons_Context_Legacy {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceButtons_Context_Legacy {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceButtons_Context_Legacy {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceButtons_Context_Legacy {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceButtons_Context_Legacy {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceButtons_Context_Legacy {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSpaceButtons_Context_Legacy {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceButtons_Legacy(pub i16);
#[allow(non_upper_case_globals)]
impl eSpaceButtons_Legacy {
    pub const BUTS_LAMP: Self = Self(1);
    pub const BUTS_MAT: Self = Self(2);
    pub const BUTS_TEX: Self = Self(3);
    pub const BUTS_ANIM: Self = Self(4);
    pub const BUTS_WORLD: Self = Self(5);
    pub const BUTS_RENDER: Self = Self(6);
    pub const BUTS_EDIT: Self = Self(7);
    pub const BUTS_FPAINT: Self = Self(9);
    pub const BUTS_RADIO: Self = Self(10);
    pub const BUTS_SCRIPT: Self = Self(11);
    pub const BUTS_CONSTRAINT: Self = Self(13);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceButtons_Legacy {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceButtons_Legacy {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceButtons_Legacy {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceButtons_Legacy {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceButtons_Legacy {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceButtons_Legacy {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceButtons_Legacy {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSpaceButtons_Legacy {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceButtons_Context(pub i16);
#[allow(non_upper_case_globals)]
impl eSpaceButtons_Context {
    pub const BCONTEXT_SEPARATOR: Self = Self(-1);
    pub const BCONTEXT_RENDER: Self = Self(0);
    pub const BCONTEXT_SCENE: Self = Self(1);
    pub const BCONTEXT_WORLD: Self = Self(2);
    pub const BCONTEXT_OBJECT: Self = Self(3);
    pub const BCONTEXT_DATA: Self = Self(4);
    pub const BCONTEXT_MATERIAL: Self = Self(5);
    pub const BCONTEXT_TEXTURE: Self = Self(6);
    pub const BCONTEXT_PARTICLE: Self = Self(7);
    pub const BCONTEXT_PHYSICS: Self = Self(8);
    pub const BCONTEXT_BONE: Self = Self(9);
    pub const BCONTEXT_MODIFIER: Self = Self(10);
    pub const BCONTEXT_CONSTRAINT: Self = Self(11);
    pub const BCONTEXT_BONE_CONSTRAINT: Self = Self(12);
    pub const BCONTEXT_VIEW_LAYER: Self = Self(13);
    pub const BCONTEXT_TOOL: Self = Self(14);
    pub const BCONTEXT_SHADERFX: Self = Self(15);
    pub const BCONTEXT_OUTPUT: Self = Self(16);
    pub const BCONTEXT_COLLECTION: Self = Self(17);
    pub const BCONTEXT_STRIP: Self = Self(18);
    pub const BCONTEXT_STRIP_MODIFIER: Self = Self(19);
    pub const BCONTEXT_COMPOSITOR: Self = Self(20);
    pub const BCONTEXT_TOT: Self = Self(21);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceButtons_Context {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceButtons_Context {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceButtons_Context {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceButtons_Context {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceButtons_Context {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceButtons_Context {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceButtons_Context {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSpaceButtons_Context {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceButtons_Flag(pub i8);
#[allow(non_upper_case_globals)]
impl eSpaceButtons_Flag {
    pub const SB_PIN_CONTEXT: Self = Self(2);
    pub const SB_FLAG_UNUSED_2: Self = Self(4);
    pub const SB_FLAG_UNUSED_3: Self = Self(8);
    pub const SB_TEX_USER_LIMITED: Self = Self(8);
    pub const SB_SHADING_CONTEXT: Self = Self(16);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceButtons_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceButtons_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceButtons_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceButtons_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceButtons_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceButtons_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceButtons_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpaceButtons_Flag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceButtons_OutlinerSync(pub i8);
#[allow(non_upper_case_globals)]
impl eSpaceButtons_OutlinerSync {
    pub const PROPERTIES_SYNC_AUTO: Self = Self(0);
    pub const PROPERTIES_SYNC_NEVER: Self = Self(1);
    pub const PROPERTIES_SYNC_ALWAYS: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceButtons_OutlinerSync {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceButtons_OutlinerSync {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceButtons_OutlinerSync {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceButtons_OutlinerSync {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceButtons_OutlinerSync {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceButtons_OutlinerSync {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceButtons_OutlinerSync {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpaceButtons_OutlinerSync {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceOutliner_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eSpaceOutliner_Flag {
    pub const SO_FLAG_UNUSED_1: Self = Self(4);
    pub const SO_FLAG_UNUSED_4: Self = Self(16);
    pub const SO_SYNC_SELECT: Self = Self(32);
    pub const SO_MODE_COLUMN: Self = Self(64);
    pub const SO_SCROLL_TO_ACTIVE: Self = Self(128);
    pub const SO_EXPAND_ON_FOCUS: Self = Self(256);
    pub const SO_USERS_COLUMN: Self = Self(512);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceOutliner_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceOutliner_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceOutliner_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceOutliner_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceOutliner_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceOutliner_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceOutliner_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSpaceOutliner_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceOutliner_SortMethod(pub i16);
#[allow(non_upper_case_globals)]
impl eSpaceOutliner_SortMethod {
    pub const SO_SORT_NONE: Self = Self(0);
    pub const SO_SORT_ALPHA: Self = Self(1);
    pub const SO_SORT_CUSTOM: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceOutliner_SortMethod {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceOutliner_SortMethod {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceOutliner_SortMethod {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceOutliner_SortMethod {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceOutliner_SortMethod {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceOutliner_SortMethod {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceOutliner_SortMethod {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSpaceOutliner_SortMethod {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceOutliner_Filter(pub i32);
#[allow(non_upper_case_globals)]
impl eSpaceOutliner_Filter {
    pub const SO_FILTER_SEARCH: Self = Self(1);
    pub const SO_FILTER_CLEARED_1: Self = Self(2);
    pub const SO_FILTER_NO_OBJECT: Self = Self(4);
    pub const SO_FILTER_NO_OB_CONTENT: Self = Self(8);
    pub const SO_FILTER_NO_CHILDREN: Self = Self(16);
    pub const SO_FILTER_UNUSED_5: Self = Self(32);
    pub const SO_FILTER_SHOW_SYSTEM_OVERRIDES: Self = Self(32);
    pub const SO_FILTER_NO_OB_MESH: Self = Self(64);
    pub const SO_FILTER_NO_OB_ARMATURE: Self = Self(128);
    pub const SO_FILTER_NO_OB_EMPTY: Self = Self(256);
    pub const SO_FILTER_NO_OB_LAMP: Self = Self(512);
    pub const SO_FILTER_NO_OB_CAMERA: Self = Self(1024);
    pub const SO_FILTER_NO_OB_OTHERS: Self = Self(2048);
    pub const SO_FILTER_OB_STATE_SELECTABLE: Self = Self(4096);
    pub const SO_FILTER_OB_STATE_VISIBLE: Self = Self(8192);
    pub const SO_FILTER_OB_STATE_INVERSE: Self = Self(16384);
    pub const SO_FILTER_OB_STATE_SELECTED: Self = Self(32768);
    pub const SO_FILTER_OB_STATE_ACTIVE: Self = Self(65536);
    pub const SO_FILTER_NO_COLLECTION: Self = Self(131072);
    pub const SO_FILTER_NO_VIEW_LAYERS: Self = Self(262144);
    pub const SO_FILTER_ID_TYPE: Self = Self(524288);
    pub const SO_FILTER_NO_OB_GREASE_PENCIL: Self = Self(1048576);
    pub const SO_FILTER_NO_OB_DATA: Self = Self(2097152);
    pub const SO_FILTER_NO_OB_ANIMATION: Self = Self(4194304);
    pub const SO_FILTER_NO_OB_CONSTRAINTS: Self = Self(8388608);
    pub const SO_FILTER_NO_OB_SHAPE_KEYS: Self = Self(16777216);
    pub const SO_FILTER_NO_OB_MATERIAL: Self = Self(33554432);
    pub const SO_FILTER_NO_OB_DEFGROUP: Self = Self(67108864);
    pub const SO_FILTER_NO_OB_MODIFIERS: Self = Self(134217728);
    pub const SO_FILTER_NO_ARMATURE_BONE_COLLECTION: Self = Self(268435456);
    pub const SO_FILTER_NO_GREASE_PENCIL_EFFECTS: Self = Self(536870912);
    pub const SO_FILTER_NO_POSE_BONES: Self = Self(1073741824);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceOutliner_Filter {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceOutliner_Filter {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceOutliner_Filter {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceOutliner_Filter {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceOutliner_Filter {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceOutliner_Filter {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceOutliner_Filter {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSpaceOutliner_Filter {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceOutliner_StateFilter(pub i8);
#[allow(non_upper_case_globals)]
impl eSpaceOutliner_StateFilter {
    pub const SO_FILTER_OB_ALL: Self = Self(0);
    pub const SO_FILTER_OB_VISIBLE: Self = Self(1);
    pub const SO_FILTER_OB_HIDDEN: Self = Self(2);
    pub const SO_FILTER_OB_SELECTED: Self = Self(3);
    pub const SO_FILTER_OB_ACTIVE: Self = Self(4);
    pub const SO_FILTER_OB_SELECTABLE: Self = Self(5);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceOutliner_StateFilter {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceOutliner_StateFilter {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceOutliner_StateFilter {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceOutliner_StateFilter {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceOutliner_StateFilter {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceOutliner_StateFilter {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceOutliner_StateFilter {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpaceOutliner_StateFilter {
    fn from(bits: i8) -> Self { Self(bits) }
}

pub const SO_FILTER_OB_TYPE: eSpaceOutliner_Filter = eSpaceOutliner_Filter(eSpaceOutliner_Filter::SO_FILTER_NO_OB_MESH.0 | eSpaceOutliner_Filter::SO_FILTER_NO_OB_ARMATURE.0 | eSpaceOutliner_Filter::SO_FILTER_NO_OB_EMPTY.0 | eSpaceOutliner_Filter::SO_FILTER_NO_OB_LAMP.0 | eSpaceOutliner_Filter::SO_FILTER_NO_OB_CAMERA.0 | eSpaceOutliner_Filter::SO_FILTER_NO_OB_GREASE_PENCIL.0 | eSpaceOutliner_Filter::SO_FILTER_NO_OB_OTHERS.0);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceOutliner_ShowRestrictFlag(pub i8);
#[allow(non_upper_case_globals)]
impl eSpaceOutliner_ShowRestrictFlag {
    pub const SO_RESTRICT_ENABLE: Self = Self(1);
    pub const SO_RESTRICT_SELECT: Self = Self(2);
    pub const SO_RESTRICT_HIDE: Self = Self(4);
    pub const SO_RESTRICT_VIEWPORT: Self = Self(8);
    pub const SO_RESTRICT_RENDER: Self = Self(16);
    pub const SO_RESTRICT_HOLDOUT: Self = Self(32);
    pub const SO_RESTRICT_INDIRECT_ONLY: Self = Self(64);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceOutliner_ShowRestrictFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceOutliner_ShowRestrictFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceOutliner_ShowRestrictFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceOutliner_ShowRestrictFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceOutliner_ShowRestrictFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceOutliner_ShowRestrictFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceOutliner_ShowRestrictFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpaceOutliner_ShowRestrictFlag {
    fn from(bits: i8) -> Self { Self(bits) }
}

pub const SO_FILTER_OB_STATE: eSpaceOutliner_Filter = eSpaceOutliner_Filter(eSpaceOutliner_Filter::SO_FILTER_OB_STATE_VISIBLE.0 | eSpaceOutliner_Filter::SO_FILTER_OB_STATE_SELECTED.0 | eSpaceOutliner_Filter::SO_FILTER_OB_STATE_ACTIVE.0 | eSpaceOutliner_Filter::SO_FILTER_OB_STATE_SELECTABLE.0);

pub const SO_FILTER_OB_CONTENT_TYPE: eSpaceOutliner_Filter = eSpaceOutliner_Filter(eSpaceOutliner_Filter::SO_FILTER_NO_OB_DATA.0 | eSpaceOutliner_Filter::SO_FILTER_NO_OB_ANIMATION.0 | eSpaceOutliner_Filter::SO_FILTER_NO_OB_CONSTRAINTS.0 | eSpaceOutliner_Filter::SO_FILTER_NO_OB_SHAPE_KEYS.0 | eSpaceOutliner_Filter::SO_FILTER_NO_OB_MATERIAL.0 | eSpaceOutliner_Filter::SO_FILTER_NO_OB_DEFGROUP.0 | eSpaceOutliner_Filter::SO_FILTER_NO_OB_MODIFIERS.0 | eSpaceOutliner_Filter::SO_FILTER_NO_ARMATURE_BONE_COLLECTION.0 | eSpaceOutliner_Filter::SO_FILTER_NO_GREASE_PENCIL_EFFECTS.0 | eSpaceOutliner_Filter::SO_FILTER_NO_POSE_BONES.0);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceOutliner_Mode(pub i16);
#[allow(non_upper_case_globals)]
impl eSpaceOutliner_Mode {
    pub const SO_SCENES: Self = Self(0);
    pub const SO_LIBRARIES: Self = Self(7);
    pub const SO_SEQUENCE: Self = Self(10);
    pub const SO_DATA_API: Self = Self(11);
    pub const SO_ID_ORPHANS: Self = Self(14);
    pub const SO_VIEW_LAYER: Self = Self(15);
    pub const SO_OVERRIDES_LIBRARY: Self = Self(16);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceOutliner_Mode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceOutliner_Mode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceOutliner_Mode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceOutliner_Mode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceOutliner_Mode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceOutliner_Mode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceOutliner_Mode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSpaceOutliner_Mode {
    fn from(bits: i16) -> Self { Self(bits) }
}

pub const SO_FILTER_ANY: eSpaceOutliner_Filter = eSpaceOutliner_Filter(eSpaceOutliner_Filter::SO_FILTER_NO_OB_CONTENT.0 | eSpaceOutliner_Filter::SO_FILTER_NO_CHILDREN.0 | SO_FILTER_OB_TYPE.0 | SO_FILTER_OB_STATE.0 | eSpaceOutliner_Filter::SO_FILTER_NO_COLLECTION.0 | eSpaceOutliner_Filter::SO_FILTER_NO_VIEW_LAYERS.0 | SO_FILTER_OB_CONTENT_TYPE.0);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceOutliner_LibOverrideViewMode(pub i16);
#[allow(non_upper_case_globals)]
impl eSpaceOutliner_LibOverrideViewMode {
    pub const SO_LIB_OVERRIDE_VIEW_PROPERTIES: Self = Self(0);
    pub const SO_LIB_OVERRIDE_VIEW_HIERARCHIES: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceOutliner_LibOverrideViewMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceOutliner_LibOverrideViewMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceOutliner_LibOverrideViewMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceOutliner_LibOverrideViewMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceOutliner_LibOverrideViewMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceOutliner_LibOverrideViewMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceOutliner_LibOverrideViewMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSpaceOutliner_LibOverrideViewMode {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceOutliner_StoreFlag(pub i16);
#[allow(non_upper_case_globals)]
impl eSpaceOutliner_StoreFlag {
    pub const SO_TREESTORE_CLEANUP: Self = Self(1);
    pub const SO_TREESTORE_UNUSED_1: Self = Self(2);
    pub const SO_TREESTORE_REBUILD: Self = Self(4);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceOutliner_StoreFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceOutliner_StoreFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceOutliner_StoreFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceOutliner_StoreFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceOutliner_StoreFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceOutliner_StoreFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceOutliner_StoreFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSpaceOutliner_StoreFlag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceOutliner_Search_Flags(pub i8);
#[allow(non_upper_case_globals)]
impl eSpaceOutliner_Search_Flags {
    pub const SO_FIND_CASE_SENSITIVE: Self = Self(1);
    pub const SO_FIND_COMPLETE: Self = Self(2);
    pub const SO_SEARCH_RECURSIVE: Self = Self(4);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceOutliner_Search_Flags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceOutliner_Search_Flags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceOutliner_Search_Flags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceOutliner_Search_Flags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceOutliner_Search_Flags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceOutliner_Search_Flags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceOutliner_Search_Flags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpaceOutliner_Search_Flags {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eGraphEdit_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eGraphEdit_Flag {
    pub const SIPO_NOTRANSKEYCULL: Self = Self(2);
    pub const SIPO_NOHANDLES: Self = Self(4);
    pub const SIPO_AUTOLOCK_AXIS: Self = Self(8);
    pub const SIPO_DRAWTIME: Self = Self(16);
    pub const SIPO_SLIDERS: Self = Self(128);
    pub const SIPO_NODRAWCURSOR: Self = Self(256);
    pub const SIPO_SELVHANDLESONLY: Self = Self(512);
    pub const SIPO_NOREALTIMEUPDATES: Self = Self(2048);
    pub const SIPO_NORMALIZE: Self = Self(16384);
    pub const SIPO_NORMALIZE_FREEZE: Self = Self(32768);
    pub const SIPO_SHOW_MARKERS: Self = Self(65536);
    pub const SIPO_NO_DRAW_EXTRAPOLATION: Self = Self(131072);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eGraphEdit_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eGraphEdit_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eGraphEdit_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eGraphEdit_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eGraphEdit_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eGraphEdit_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eGraphEdit_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eGraphEdit_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eGraphEdit_Mode(pub i16);
#[allow(non_upper_case_globals)]
impl eGraphEdit_Mode {
    pub const SIPO_MODE_ANIMATION: Self = Self(0);
    pub const SIPO_MODE_DRIVERS: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eGraphEdit_Mode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eGraphEdit_Mode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eGraphEdit_Mode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eGraphEdit_Mode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eGraphEdit_Mode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eGraphEdit_Mode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eGraphEdit_Mode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eGraphEdit_Mode {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eGraphEdit_Runtime_Flag(pub i8);
#[allow(non_upper_case_globals)]
impl eGraphEdit_Runtime_Flag {
    pub const SIPO_RUNTIME_FLAG_NEED_CHAN_SYNC: Self = Self(1);
    pub const SIPO_RUNTIME_FLAG_NEED_CHAN_SYNC_COLOR: Self = Self(2);
    pub const SIPO_RUNTIME_FLAG_TWEAK_HANDLES_LEFT: Self = Self(4);
    pub const SIPO_RUNTIME_FLAG_TWEAK_HANDLES_RIGHT: Self = Self(8);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eGraphEdit_Runtime_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eGraphEdit_Runtime_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eGraphEdit_Runtime_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eGraphEdit_Runtime_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eGraphEdit_Runtime_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eGraphEdit_Runtime_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eGraphEdit_Runtime_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eGraphEdit_Runtime_Flag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceNla_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eSpaceNla_Flag {
    pub const SNLA_FLAG_UNUSED_0: Self = Self(1);
    pub const SNLA_FLAG_UNUSED_1: Self = Self(2);
    pub const SNLA_DRAWTIME: Self = Self(4);
    pub const SNLA_FLAG_UNUSED_3: Self = Self(8);
    pub const SNLA_NOSTRIPCURVES: Self = Self(32);
    pub const SNLA_NOREALTIMEUPDATES: Self = Self(64);
    pub const SNLA_NOLOCALMARKERS: Self = Self(128);
    pub const SNLA_SHOW_MARKERS: Self = Self(256);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceNla_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceNla_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceNla_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceNla_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceNla_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceNla_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceNla_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSpaceNla_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceSeq_SequencerPreviewOverlay_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eSpaceSeq_SequencerPreviewOverlay_Flag {
    pub const SEQ_PREVIEW_SHOW_2D_CURSOR: Self = Self(2);
    pub const SEQ_PREVIEW_SHOW_OUTLINE_SELECTED: Self = Self(4);
    pub const SEQ_PREVIEW_SHOW_SAFE_MARGINS: Self = Self(8);
    pub const SEQ_PREVIEW_SHOW_GPENCIL: Self = Self(16);
    pub const SEQ_PREVIEW_SHOW_SAFE_CENTER: Self = Self(512);
    pub const SEQ_PREVIEW_SHOW_METADATA: Self = Self(1024);
    pub const SEQ_PREVIEW_SHOW_COMPOSITION_GUIDES: Self = Self(2048);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceSeq_SequencerPreviewOverlay_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceSeq_SequencerPreviewOverlay_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceSeq_SequencerPreviewOverlay_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceSeq_SequencerPreviewOverlay_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceSeq_SequencerPreviewOverlay_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceSeq_SequencerPreviewOverlay_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceSeq_SequencerPreviewOverlay_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSpaceSeq_SequencerPreviewOverlay_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceSeq_SequencerTimelineOverlay_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eSpaceSeq_SequencerTimelineOverlay_Flag {
    pub const SEQ_TIMELINE_SHOW_STRIP_OFFSETS: Self = Self(2);
    pub const SEQ_TIMELINE_STRIP_END_THUMBNAILS: Self = Self(4);
    pub const SEQ_TIMELINE_SHOW_STRIP_COLOR_TAG: Self = Self(8);
    pub const SEQ_TIMELINE_SHOW_STRIP_RETIMING: Self = Self(16);
    pub const SEQ_TIMELINE_SHOW_FCURVES: Self = Self(32);
    pub const SEQ_TIMELINE_ALL_WAVEFORMS: Self = Self(128);
    pub const SEQ_TIMELINE_NO_WAVEFORMS: Self = Self(256);
    pub const SEQ_TIMELINE_WAVEFORMS_HALF: Self = Self(512);
    pub const SEQ_TIMELINE_SHOW_STRIP_NAME: Self = Self(16384);
    pub const SEQ_TIMELINE_SHOW_STRIP_SOURCE: Self = Self(32768);
    pub const SEQ_TIMELINE_SHOW_STRIP_DURATION: Self = Self(65536);
    pub const SEQ_TIMELINE_SHOW_GRID: Self = Self(262144);
    pub const SEQ_TIMELINE_CONTINUOUS_THUMBNAILS: Self = Self(524288);
    pub const SEQ_TIMELINE_MIDDLE_THUMBNAILS: Self = Self(1048576);
    pub const SEQ_TIMELINE_SHOW_THUMBNAILS: Self = Self(2097152);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceSeq_SequencerTimelineOverlay_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceSeq_SequencerTimelineOverlay_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceSeq_SequencerTimelineOverlay_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceSeq_SequencerTimelineOverlay_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceSeq_SequencerTimelineOverlay_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceSeq_SequencerTimelineOverlay_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceSeq_SequencerTimelineOverlay_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSpaceSeq_SequencerTimelineOverlay_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceSeq_SequencerCacheOverlay_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eSpaceSeq_SequencerCacheOverlay_Flag {
    pub const SEQ_CACHE_SHOW: Self = Self(2);
    pub const SEQ_CACHE_SHOW_RAW: Self = Self(4);
    pub const SEQ_CACHE_SHOW_FINAL_OUT: Self = Self(32);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceSeq_SequencerCacheOverlay_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceSeq_SequencerCacheOverlay_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceSeq_SequencerCacheOverlay_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceSeq_SequencerCacheOverlay_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceSeq_SequencerCacheOverlay_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceSeq_SequencerCacheOverlay_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceSeq_SequencerCacheOverlay_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSpaceSeq_SequencerCacheOverlay_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceSeq_RegionType(pub i16);
#[allow(non_upper_case_globals)]
impl eSpaceSeq_RegionType {
    pub const SEQ_DRAW_IMG_IMBUF: Self = Self(1);
    pub const SEQ_DRAW_IMG_WAVEFORM: Self = Self(2);
    pub const SEQ_DRAW_IMG_VECTORSCOPE: Self = Self(3);
    pub const SEQ_DRAW_IMG_HISTOGRAM: Self = Self(4);
    pub const SEQ_DRAW_IMG_RGBPARADE: Self = Self(5);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceSeq_RegionType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceSeq_RegionType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceSeq_RegionType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceSeq_RegionType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceSeq_RegionType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceSeq_RegionType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceSeq_RegionType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSpaceSeq_RegionType {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceSeq_DrawFlag(pub i8);
#[allow(non_upper_case_globals)]
impl eSpaceSeq_DrawFlag {
    pub const SEQ_DRAW_UNUSED_0: Self = Self(1);
    pub const SEQ_DRAW_UNUSED_1: Self = Self(2);
    pub const SEQ_DRAW_EDIT_POINT_PREVIEW: Self = Self(4);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceSeq_DrawFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceSeq_DrawFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceSeq_DrawFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceSeq_DrawFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceSeq_DrawFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceSeq_DrawFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceSeq_DrawFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpaceSeq_DrawFlag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceSeq_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eSpaceSeq_Flag {
    pub const SEQ_DRAWFRAMES: Self = Self(1);
    pub const SEQ_MARKER_TRANS: Self = Self(2);
    pub const SEQ_DRAW_COLOR_SEPARATED_UNUSED_2: Self = Self(4);
    pub const SEQ_CLAMP_VIEW: Self = Self(8);
    pub const SPACE_SEQ_DESELECT_STRIP_HANDLE: Self = Self(16);
    pub const SPACE_SEQ_FLAG_UNUSED_5: Self = Self(32);
    pub const SEQ_USE_ALPHA: Self = Self(64);
    pub const SPACE_SEQ_FLAG_UNUSED_10: Self = Self(1024);
    pub const SEQ_SHOW_MARKERS: Self = Self(2048);
    pub const SEQ_ZOOM_TO_FIT: Self = Self(4096);
    pub const SEQ_SHOW_OVERLAY: Self = Self(8192);
    pub const SPACE_SEQ_FLAG_UNUSED_14: Self = Self(16384);
    pub const SPACE_SEQ_FLAG_UNUSED_15: Self = Self(32768);
    pub const SPACE_SEQ_FLAG_UNUSED_16: Self = Self(65536);
    pub const SEQ_USE_PROXIES: Self = Self(131072);
    pub const SEQ_SHOW_GRID: Self = Self(262144);
    pub const SEQ_SHOW_SCRUBBING_REGION: Self = Self(524288);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceSeq_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceSeq_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceSeq_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceSeq_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceSeq_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceSeq_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceSeq_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSpaceSeq_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceSeq_Displays(pub i8);
#[allow(non_upper_case_globals)]
impl eSpaceSeq_Displays {
    pub const SEQ_VIEW_SEQUENCE: Self = Self(1);
    pub const SEQ_VIEW_PREVIEW: Self = Self(2);
    pub const SEQ_VIEW_SEQUENCE_PREVIEW: Self = Self(3);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceSeq_Displays {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceSeq_Displays {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceSeq_Displays {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceSeq_Displays {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceSeq_Displays {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceSeq_Displays {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceSeq_Displays {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpaceSeq_Displays {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceSeq_Proxy_RenderSize(pub i16);
#[allow(non_upper_case_globals)]
impl eSpaceSeq_Proxy_RenderSize {
    pub const SEQ_RENDER_SIZE_NONE: Self = Self(-1);
    pub const SEQ_RENDER_SIZE_SCENE: Self = Self(0);
    pub const SEQ_RENDER_SIZE_PROXY_25: Self = Self(25);
    pub const SEQ_RENDER_SIZE_PROXY_50: Self = Self(50);
    pub const SEQ_RENDER_SIZE_PROXY_75: Self = Self(75);
    pub const SEQ_RENDER_SIZE_PROXY_100: Self = Self(99);
    pub const SEQ_RENDER_SIZE_FULL_DEPRECATED: Self = Self(100);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceSeq_Proxy_RenderSize {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceSeq_Proxy_RenderSize {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceSeq_Proxy_RenderSize {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceSeq_Proxy_RenderSize {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceSeq_Proxy_RenderSize {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceSeq_Proxy_RenderSize {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceSeq_Proxy_RenderSize {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSpaceSeq_Proxy_RenderSize {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceSeq_Gizmo_Flag(pub i8);
#[allow(non_upper_case_globals)]
impl eSpaceSeq_Gizmo_Flag {
    pub const SEQ_GIZMO_HIDE: Self = Self(1);
    pub const SEQ_GIZMO_HIDE_NAVIGATE: Self = Self(2);
    pub const SEQ_GIZMO_HIDE_CONTEXT: Self = Self(4);
    pub const SEQ_GIZMO_HIDE_TOOL: Self = Self(8);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceSeq_Gizmo_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceSeq_Gizmo_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceSeq_Gizmo_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceSeq_Gizmo_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceSeq_Gizmo_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceSeq_Gizmo_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceSeq_Gizmo_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpaceSeq_Gizmo_Flag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceSeq_OverlayFrameType(pub i8);
#[allow(non_upper_case_globals)]
impl eSpaceSeq_OverlayFrameType {
    pub const SEQ_OVERLAY_FRAME_TYPE_RECT: Self = Self(0);
    pub const SEQ_OVERLAY_FRAME_TYPE_REFERENCE: Self = Self(1);
    pub const SEQ_OVERLAY_FRAME_TYPE_CURRENT: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceSeq_OverlayFrameType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceSeq_OverlayFrameType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceSeq_OverlayFrameType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceSeq_OverlayFrameType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceSeq_OverlayFrameType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceSeq_OverlayFrameType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceSeq_OverlayFrameType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpaceSeq_OverlayFrameType {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFileAssetImportMethod(pub i16);
#[allow(non_upper_case_globals)]
impl eFileAssetImportMethod {
    pub const FILE_ASSET_IMPORT_LINK: Self = Self(0);
    pub const FILE_ASSET_IMPORT_APPEND: Self = Self(1);
    pub const FILE_ASSET_IMPORT_APPEND_REUSE: Self = Self(2);
    pub const FILE_ASSET_IMPORT_FOLLOW_PREFS: Self = Self(3);
    pub const FILE_ASSET_IMPORT_PACK: Self = Self(4);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFileAssetImportMethod {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFileAssetImportMethod {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFileAssetImportMethod {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFileAssetImportMethod {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFileAssetImportMethod {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFileAssetImportMethod {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFileAssetImportMethod {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eFileAssetImportMethod {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFileAssetImportFlags(pub i16);
#[allow(non_upper_case_globals)]
impl eFileAssetImportFlags {
    pub const FILE_ASSET_IMPORT_INSTANCE_COLLECTIONS_ON_LINK: Self = Self(1);
    pub const FILE_ASSET_IMPORT_INSTANCE_COLLECTIONS_ON_APPEND: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFileAssetImportFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFileAssetImportFlags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFileAssetImportFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFileAssetImportFlags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFileAssetImportFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFileAssetImportFlags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFileAssetImportFlags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eFileAssetImportFlags {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFileSel_AssetParams_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eFileSel_AssetParams_Flag {
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFileSel_AssetParams_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFileSel_AssetParams_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFileSel_AssetParams_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFileSel_AssetParams_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFileSel_AssetParams_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFileSel_AssetParams_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFileSel_AssetParams_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eFileSel_AssetParams_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFileBrowse_Mode(pub i8);
#[allow(non_upper_case_globals)]
impl eFileBrowse_Mode {
    pub const FILE_BROWSE_MODE_FILES: Self = Self(0);
    pub const FILE_BROWSE_MODE_ASSETS: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFileBrowse_Mode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFileBrowse_Mode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFileBrowse_Mode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFileBrowse_Mode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFileBrowse_Mode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFileBrowse_Mode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFileBrowse_Mode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eFileBrowse_Mode {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFileDisplayType(pub i16);
#[allow(non_upper_case_globals)]
impl eFileDisplayType {
    pub const FILE_DEFAULTDISPLAY: Self = Self(0);
    pub const FILE_VERTICALDISPLAY: Self = Self(1);
    pub const FILE_HORIZONTALDISPLAY: Self = Self(2);
    pub const FILE_IMGDISPLAY: Self = Self(3);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFileDisplayType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFileDisplayType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFileDisplayType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFileDisplayType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFileDisplayType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFileDisplayType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFileDisplayType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eFileDisplayType {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFileSortType(pub i16);
#[allow(non_upper_case_globals)]
impl eFileSortType {
    pub const FILE_SORT_DEFAULT: Self = Self(0);
    pub const FILE_SORT_ALPHA: Self = Self(1);
    pub const FILE_SORT_EXTENSION: Self = Self(2);
    pub const FILE_SORT_TIME: Self = Self(3);
    pub const FILE_SORT_SIZE: Self = Self(4);
    pub const FILE_SORT_ASSET_CATALOG: Self = Self(5);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFileSortType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFileSortType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFileSortType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFileSortType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFileSortType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFileSortType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFileSortType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eFileSortType {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFileTags(pub i16);
#[allow(non_upper_case_globals)]
impl eFileTags {
    pub const FILE_TAG_REBUILD_MAIN_FILES: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFileTags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFileTags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFileTags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFileTags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFileTags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFileTags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFileTags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eFileTags {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFileDetails(pub i8);
#[allow(non_upper_case_globals)]
impl eFileDetails {
    pub const FILE_DETAILS_SIZE: Self = Self(1);
    pub const FILE_DETAILS_DATETIME: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFileDetails {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFileDetails {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFileDetails {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFileDetails {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFileDetails {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFileDetails {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFileDetails {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eFileDetails {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFileSelectType(pub i16);
#[allow(non_upper_case_globals)]
impl eFileSelectType {
    pub const FILE_LOADLIB: Self = Self(1);
    pub const FILE_MAIN_ASSET: Self = Self(3);
    pub const FILE_ASSET_LIBRARY: Self = Self(4);
    pub const FILE_ASSET_LIBRARY_ALL: Self = Self(5);
    pub const FILE_ASSET_LIBRARY_REMOTE: Self = Self(6);
    pub const FILE_ASSET_LIBRARY_ESSENTIALS: Self = Self(7);
    pub const FILE_UNIX: Self = Self(8);
    pub const FILE_BLENDER: Self = Self(8);
    pub const FILE_SPECIAL: Self = Self(9);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFileSelectType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFileSelectType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFileSelectType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFileSelectType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFileSelectType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFileSelectType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFileSelectType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eFileSelectType {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFileSel_Params_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eFileSel_Params_Flag {
    pub const FILE_PARAMS_FLAG_UNUSED_1: Self = Self(1);
    pub const FILE_RELPATH: Self = Self(2);
    pub const FILE_LINK: Self = Self(4);
    pub const FILE_HIDE_DOT: Self = Self(8);
    pub const FILE_AUTOSELECT: Self = Self(16);
    pub const FILE_ACTIVE_COLLECTION: Self = Self(32);
    pub const FILE_PARAMS_FLAG_UNUSED_2: Self = Self(64);
    pub const FILE_DIRSEL_ONLY: Self = Self(128);
    pub const FILE_FILTER: Self = Self(256);
    pub const FILE_PARAMS_FLAG_UNUSED_3: Self = Self(512);
    pub const FILE_PATH_TOKENS_ALLOW: Self = Self(1024);
    pub const FILE_SORT_INVERT: Self = Self(2048);
    pub const FILE_HIDE_TOOL_PROPS: Self = Self(4096);
    pub const FILE_CHECK_EXISTING: Self = Self(8192);
    pub const FILE_ASSETS_ONLY: Self = Self(16384);
    pub const FILE_FILTER_ASSET_CATALOG: Self = Self(-32768);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFileSel_Params_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFileSel_Params_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFileSel_Params_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFileSel_Params_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFileSel_Params_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFileSel_Params_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFileSel_Params_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eFileSel_Params_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFileSel_Params_AssetCatalogVisibility(pub i16);
#[allow(non_upper_case_globals)]
impl eFileSel_Params_AssetCatalogVisibility {
    pub const FILE_SHOW_ASSETS_ALL_CATALOGS: Self = Self(0);
    pub const FILE_SHOW_ASSETS_FROM_CATALOG: Self = Self(1);
    pub const FILE_SHOW_ASSETS_WITHOUT_CATALOG: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFileSel_Params_AssetCatalogVisibility {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFileSel_Params_AssetCatalogVisibility {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFileSel_Params_AssetCatalogVisibility {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFileSel_Params_AssetCatalogVisibility {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFileSel_Params_AssetCatalogVisibility {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFileSel_Params_AssetCatalogVisibility {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFileSel_Params_AssetCatalogVisibility {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eFileSel_Params_AssetCatalogVisibility {
    fn from(bits: i16) -> Self { Self(bits) }
}

pub const FILE_MAXDIR: i32 = 768;

pub const FILE_MAXFILE: i32 = 256;

pub const FILE_MAX: i32 = 1024;

pub const FILE_MAX_LIBEXTRA: i32 = 1282;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFileSel_Params_RenameFlag(pub i16);
#[allow(non_upper_case_globals)]
impl eFileSel_Params_RenameFlag {
    pub const FILE_PARAMS_RENAME_PENDING: Self = Self(1);
    pub const FILE_PARAMS_RENAME_ACTIVE: Self = Self(2);
    pub const FILE_PARAMS_RENAME_POSTSCROLL_PENDING: Self = Self(4);
    pub const FILE_PARAMS_RENAME_POSTSCROLL_ACTIVE: Self = Self(8);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFileSel_Params_RenameFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFileSel_Params_RenameFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFileSel_Params_RenameFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFileSel_Params_RenameFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFileSel_Params_RenameFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFileSel_Params_RenameFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFileSel_Params_RenameFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eFileSel_Params_RenameFlag {
    fn from(bits: i16) -> Self { Self(bits) }
}

pub const FILE_SELECT_MAX_RECURSIONS: i32 = 641;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFileSel_File_Types(pub i32);
#[allow(non_upper_case_globals)]
impl eFileSel_File_Types {
    pub const FILE_TYPE_BLENDER: Self = Self(4);
    pub const FILE_TYPE_BLENDER_BACKUP: Self = Self(8);
    pub const FILE_TYPE_IMAGE: Self = Self(16);
    pub const FILE_TYPE_MOVIE: Self = Self(32);
    pub const FILE_TYPE_PYSCRIPT: Self = Self(64);
    pub const FILE_TYPE_FTFONT: Self = Self(128);
    pub const FILE_TYPE_SOUND: Self = Self(256);
    pub const FILE_TYPE_TEXT: Self = Self(512);
    pub const FILE_TYPE_ARCHIVE: Self = Self(1024);
    pub const FILE_TYPE_FOLDER: Self = Self(2048);
    pub const FILE_TYPE_BTX: Self = Self(4096);
    pub const FILE_TYPE_UNUSED_13: Self = Self(8192);
    pub const FILE_TYPE_OPERATOR: Self = Self(16384);
    pub const FILE_TYPE_BUNDLE: Self = Self(32768);
    pub const FILE_TYPE_ALEMBIC: Self = Self(65536);
    pub const FILE_TYPE_OBJECT_IO: Self = Self(131072);
    pub const FILE_TYPE_USD: Self = Self(262144);
    pub const FILE_TYPE_VOLUME: Self = Self(524288);
    pub const FILE_TYPE_ASSET: Self = Self(268435456);
    pub const FILE_TYPE_ASSET_ONLINE: Self = Self(536870912);
    pub const FILE_TYPE_DIR: Self = Self(1073741824);
    pub const FILE_TYPE_BLENDERLIB: Self = Self(-2147483648);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFileSel_File_Types {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFileSel_File_Types {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFileSel_File_Types {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFileSel_File_Types {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFileSel_File_Types {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFileSel_File_Types {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFileSel_File_Types {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eFileSel_File_Types {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eDirEntry_SelectFlag(pub i8);
#[allow(non_upper_case_globals)]
impl eDirEntry_SelectFlag {
    pub const FILE_SEL_HIGHLIGHTED: Self = Self(4);
    pub const FILE_SEL_SELECTED: Self = Self(8);
    pub const FILE_SEL_EDITING: Self = Self(16);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eDirEntry_SelectFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eDirEntry_SelectFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eDirEntry_SelectFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eDirEntry_SelectFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eDirEntry_SelectFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eDirEntry_SelectFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eDirEntry_SelectFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eDirEntry_SelectFlag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFileEntry_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eFileEntry_Flag {
    pub const FILE_ENTRY_INVALID_PREVIEW: Self = Self(1);
    pub const FILE_ENTRY_NAME_FREE: Self = Self(2);
    pub const FILE_ENTRY_PREVIEW_LOADING: Self = Self(4);
    pub const FILE_ENTRY_BLENDERLIB_NO_PREVIEW: Self = Self(8);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFileEntry_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFileEntry_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFileEntry_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFileEntry_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFileEntry_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFileEntry_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFileEntry_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eFileEntry_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceImage_GridShapeSource(pub i8);
#[allow(non_upper_case_globals)]
impl eSpaceImage_GridShapeSource {
    pub const SI_GRID_SHAPE_DYNAMIC: Self = Self(0);
    pub const SI_GRID_SHAPE_FIXED: Self = Self(1);
    pub const SI_GRID_SHAPE_PIXEL: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceImage_GridShapeSource {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceImage_GridShapeSource {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceImage_GridShapeSource {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceImage_GridShapeSource {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceImage_GridShapeSource {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceImage_GridShapeSource {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceImage_GridShapeSource {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpaceImage_GridShapeSource {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceImage_UVDT(pub i8);
#[allow(non_upper_case_globals)]
impl eSpaceImage_UVDT {
    pub const SI_UVDT_OUTLINE: Self = Self(0);
    pub const SI_UVDT_DASH: Self = Self(1);
    pub const SI_UVDT_BLACK: Self = Self(2);
    pub const SI_UVDT_WHITE: Self = Self(3);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceImage_UVDT {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceImage_UVDT {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceImage_UVDT {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceImage_UVDT {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceImage_UVDT {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceImage_UVDT {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceImage_UVDT {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpaceImage_UVDT {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceImage_UVDT_Stretch(pub i8);
#[allow(non_upper_case_globals)]
impl eSpaceImage_UVDT_Stretch {
    pub const SI_UVDT_STRETCH_ANGLE: Self = Self(0);
    pub const SI_UVDT_STRETCH_AREA: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceImage_UVDT_Stretch {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceImage_UVDT_Stretch {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceImage_UVDT_Stretch {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceImage_UVDT_Stretch {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceImage_UVDT_Stretch {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceImage_UVDT_Stretch {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceImage_UVDT_Stretch {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpaceImage_UVDT_Stretch {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceImage_PixelRoundMode(pub i8);
#[allow(non_upper_case_globals)]
impl eSpaceImage_PixelRoundMode {
    pub const SI_PIXEL_ROUND_DISABLED: Self = Self(0);
    pub const SI_PIXEL_ROUND_CENTER: Self = Self(1);
    pub const SI_PIXEL_ROUND_CORNER: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceImage_PixelRoundMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceImage_PixelRoundMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceImage_PixelRoundMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceImage_PixelRoundMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceImage_PixelRoundMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceImage_PixelRoundMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceImage_PixelRoundMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpaceImage_PixelRoundMode {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceImage_Mode(pub i8);
#[allow(non_upper_case_globals)]
impl eSpaceImage_Mode {
    pub const SI_MODE_VIEW: Self = Self(0);
    pub const SI_MODE_PAINT: Self = Self(1);
    pub const SI_MODE_MASK: Self = Self(2);
    pub const SI_MODE_UV: Self = Self(3);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceImage_Mode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceImage_Mode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceImage_Mode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceImage_Mode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceImage_Mode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceImage_Mode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceImage_Mode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpaceImage_Mode {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceImage_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eSpaceImage_Flag {
    pub const SI_FLAG_UNUSED_0: Self = Self(1);
    pub const SI_FLAG_UNUSED_1: Self = Self(2);
    pub const SI_CLIP_UV: Self = Self(4);
    pub const SI_FLAG_UNUSED_3: Self = Self(8);
    pub const SI_NO_DRAWFACES: Self = Self(16);
    pub const SI_DRAWSHADOW: Self = Self(32);
    pub const SI_FLAG_UNUSED_6: Self = Self(64);
    pub const SI_FLAG_UNUSED_7: Self = Self(128);
    pub const SI_FLAG_UNUSED_8: Self = Self(256);
    pub const SI_COORDFLOATS: Self = Self(512);
    pub const SI_FLAG_UNUSED_10: Self = Self(1024);
    pub const SI_LIVE_UNWRAP: Self = Self(2048);
    pub const SI_USE_ALPHA: Self = Self(4096);
    pub const SI_SHOW_ALPHA: Self = Self(8192);
    pub const SI_SHOW_ZBUF: Self = Self(16384);
    pub const SI_PREVSPACE: Self = Self(32768);
    pub const SI_FULLWINDOW: Self = Self(65536);
    pub const SI_FLAG_UNUSED_17: Self = Self(131072);
    pub const SI_FLAG_UNUSED_18: Self = Self(262144);
    pub const SI_DRAW_TILE: Self = Self(524288);
    pub const SI_FLAG_UNUSED_20: Self = Self(1048576);
    pub const SI_DRAW_STRETCH: Self = Self(2097152);
    pub const SI_SHOW_GPENCIL: Self = Self(4194304);
    pub const SI_FLAG_UNUSED_23: Self = Self(8388608);
    pub const SI_FLAG_UNUSED_24: Self = Self(16777216);
    pub const SI_NO_DRAW_TEXPAINT: Self = Self(33554432);
    pub const SI_DRAW_METADATA: Self = Self(67108864);
    pub const SI_SHOW_R: Self = Self(134217728);
    pub const SI_SHOW_G: Self = Self(268435456);
    pub const SI_SHOW_B: Self = Self(536870912);
    pub const SI_GRID_OVER_IMAGE: Self = Self(1073741824);
    pub const SI_NO_DRAW_UV_GUIDE: Self = Self(-2147483648);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceImage_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceImage_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceImage_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceImage_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceImage_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceImage_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceImage_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSpaceImage_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceImageOverlay_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eSpaceImageOverlay_Flag {
    pub const SI_OVERLAY_SHOW_OVERLAYS: Self = Self(1);
    pub const SI_OVERLAY_SHOW_GRID_BACKGROUND: Self = Self(2);
    pub const SI_OVERLAY_DRAW_RENDER_REGION: Self = Self(4);
    pub const SI_OVERLAY_DRAW_TEXT_INFO: Self = Self(8);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceImageOverlay_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceImageOverlay_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceImageOverlay_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceImageOverlay_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceImageOverlay_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceImageOverlay_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceImageOverlay_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSpaceImageOverlay_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceImage_Gizmo_Flag(pub i8);
#[allow(non_upper_case_globals)]
impl eSpaceImage_Gizmo_Flag {
    pub const SI_GIZMO_HIDE: Self = Self(1);
    pub const SI_GIZMO_HIDE_NAVIGATE: Self = Self(2);
    pub const SI_GIZMO_HIDE_ACTIVE_NODE: Self = Self(4);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceImage_Gizmo_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceImage_Gizmo_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceImage_Gizmo_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceImage_Gizmo_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceImage_Gizmo_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceImage_Gizmo_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceImage_Gizmo_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpaceImage_Gizmo_Flag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceText_Flags(pub i16);
#[allow(non_upper_case_globals)]
impl eSpaceText_Flags {
    pub const ST_SCROLL_SELECT: Self = Self(1);
    pub const ST_FLAG_UNUSED_4: Self = Self(16);
    pub const ST_FIND_WRAP: Self = Self(32);
    pub const ST_FIND_ALL: Self = Self(64);
    pub const ST_SHOW_MARGIN: Self = Self(128);
    pub const ST_MATCH_CASE: Self = Self(256);
    pub const ST_FLAG_UNUSED_9: Self = Self(512);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceText_Flags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceText_Flags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceText_Flags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceText_Flags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceText_Flags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceText_Flags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceText_Flags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSpaceText_Flags {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceNodeOverlay_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eSpaceNodeOverlay_Flag {
    pub const SN_OVERLAY_SHOW_OVERLAYS: Self = Self(2);
    pub const SN_OVERLAY_SHOW_WIRE_COLORS: Self = Self(4);
    pub const SN_OVERLAY_SHOW_TIMINGS: Self = Self(8);
    pub const SN_OVERLAY_SHOW_PATH: Self = Self(16);
    pub const SN_OVERLAY_SHOW_NAMED_ATTRIBUTES: Self = Self(32);
    pub const SN_OVERLAY_SHOW_PREVIEWS: Self = Self(64);
    pub const SN_OVERLAY_SHOW_REROUTE_AUTO_LABELS: Self = Self(128);
    pub const SN_OVERLAY_SHOW_RENDER_REGION: Self = Self(256);
    pub const SN_OVERLAY_SHOW_TEXT_INFO: Self = Self(512);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceNodeOverlay_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceNodeOverlay_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceNodeOverlay_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceNodeOverlay_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceNodeOverlay_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceNodeOverlay_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceNodeOverlay_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSpaceNodeOverlay_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceNodeOverlay_preview_shape(pub i32);
#[allow(non_upper_case_globals)]
impl eSpaceNodeOverlay_preview_shape {
    pub const SN_OVERLAY_PREVIEW_FLAT: Self = Self(0);
    pub const SN_OVERLAY_PREVIEW_3D: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceNodeOverlay_preview_shape {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceNodeOverlay_preview_shape {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceNodeOverlay_preview_shape {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceNodeOverlay_preview_shape {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceNodeOverlay_preview_shape {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceNodeOverlay_preview_shape {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceNodeOverlay_preview_shape {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSpaceNodeOverlay_preview_shape {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceNode_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eSpaceNode_Flag {
    pub const SNODE_BACKDRAW: Self = Self(2);
    pub const SNODE_SHOW_GPENCIL: Self = Self(4);
    pub const SNODE_USE_ALPHA: Self = Self(8);
    pub const SNODE_SHOW_ALPHA: Self = Self(16);
    pub const SNODE_SHOW_R: Self = Self(128);
    pub const SNODE_SHOW_G: Self = Self(256);
    pub const SNODE_SHOW_B: Self = Self(512);
    pub const SNODE_FLAG_UNUSED_5: Self = Self(32);
    pub const SNODE_FLAG_UNUSED_6: Self = Self(64);
    pub const SNODE_FLAG_UNUSED_10: Self = Self(1024);
    pub const SNODE_FLAG_UNUSED_11: Self = Self(2048);
    pub const SNODE_PIN: Self = Self(4096);
    pub const SNODE_FLAG_UNUSED_12: Self = Self(8192);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceNode_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceNode_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceNode_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceNode_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceNode_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceNode_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceNode_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSpaceNode_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

pub const SI_GRID_STEPS_LEN: i32 = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceNode_Gizmo_Flag(pub i8);
#[allow(non_upper_case_globals)]
impl eSpaceNode_Gizmo_Flag {
    pub const SNODE_GIZMO_HIDE: Self = Self(1);
    pub const SNODE_GIZMO_HIDE_ACTIVE_NODE: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceNode_Gizmo_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceNode_Gizmo_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceNode_Gizmo_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceNode_Gizmo_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceNode_Gizmo_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceNode_Gizmo_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceNode_Gizmo_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpaceNode_Gizmo_Flag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceNode_TexFrom(pub i16);
#[allow(non_upper_case_globals)]
impl eSpaceNode_TexFrom {
    pub const SNODE_TEX_WORLD: Self = Self(1);
    pub const SNODE_TEX_BRUSH: Self = Self(2);
    pub const SNODE_TEX_LINESTYLE: Self = Self(3);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceNode_TexFrom {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceNode_TexFrom {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceNode_TexFrom {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceNode_TexFrom {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceNode_TexFrom {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceNode_TexFrom {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceNode_TexFrom {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSpaceNode_TexFrom {
    fn from(bits: i16) -> Self { Self(bits) }
}

pub const ST_MAX_FIND_STR: i32 = 256;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceNode_ShaderFrom(pub i8);
#[allow(non_upper_case_globals)]
impl eSpaceNode_ShaderFrom {
    pub const SNODE_SHADER_OBJECT: Self = Self(0);
    pub const SNODE_SHADER_WORLD: Self = Self(1);
    pub const SNODE_SHADER_LINESTYLE: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceNode_ShaderFrom {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceNode_ShaderFrom {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceNode_ShaderFrom {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceNode_ShaderFrom {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceNode_ShaderFrom {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceNode_ShaderFrom {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceNode_ShaderFrom {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpaceNode_ShaderFrom {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct SpaceNodeGeometryNodesType(pub i8);
#[allow(non_upper_case_globals)]
impl SpaceNodeGeometryNodesType {
    pub const SNODE_GEOMETRY_MODIFIER: Self = Self(0);
    pub const SNODE_GEOMETRY_TOOL: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for SpaceNodeGeometryNodesType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for SpaceNodeGeometryNodesType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for SpaceNodeGeometryNodesType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for SpaceNodeGeometryNodesType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for SpaceNodeGeometryNodesType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for SpaceNodeGeometryNodesType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for SpaceNodeGeometryNodesType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for SpaceNodeGeometryNodesType {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct SpaceNodeCompositorNodesType(pub i8);
#[allow(non_upper_case_globals)]
impl SpaceNodeCompositorNodesType {
    pub const SNODE_COMPOSITOR_SCENE: Self = Self(0);
    pub const SNODE_COMPOSITOR_SEQUENCER: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for SpaceNodeCompositorNodesType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for SpaceNodeCompositorNodesType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for SpaceNodeCompositorNodesType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for SpaceNodeCompositorNodesType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for SpaceNodeCompositorNodesType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for SpaceNodeCompositorNodesType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for SpaceNodeCompositorNodesType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for SpaceNodeCompositorNodesType {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceNode_InsertOffsetDir(pub i8);
#[allow(non_upper_case_globals)]
impl eSpaceNode_InsertOffsetDir {
    pub const SNODE_INSERTOFS_DIR_RIGHT: Self = Self(0);
    pub const SNODE_INSERTOFS_DIR_LEFT: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceNode_InsertOffsetDir {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceNode_InsertOffsetDir {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceNode_InsertOffsetDir {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceNode_InsertOffsetDir {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceNode_InsertOffsetDir {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceNode_InsertOffsetDir {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceNode_InsertOffsetDir {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpaceNode_InsertOffsetDir {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eConsoleLine_Type(pub i32);
#[allow(non_upper_case_globals)]
impl eConsoleLine_Type {
    pub const CONSOLE_LINE_OUTPUT: Self = Self(0);
    pub const CONSOLE_LINE_INPUT: Self = Self(1);
    pub const CONSOLE_LINE_INFO: Self = Self(2);
    pub const CONSOLE_LINE_ERROR: Self = Self(3);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eConsoleLine_Type {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eConsoleLine_Type {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eConsoleLine_Type {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eConsoleLine_Type {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eConsoleLine_Type {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eConsoleLine_Type {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eConsoleLine_Type {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eConsoleLine_Type {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceClipOverlay_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eSpaceClipOverlay_Flag {
    pub const SC_SHOW_OVERLAYS: Self = Self(1);
    pub const SC_SHOW_CURSOR: Self = Self(2);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceClipOverlay_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceClipOverlay_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceClipOverlay_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceClipOverlay_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceClipOverlay_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceClipOverlay_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceClipOverlay_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSpaceClipOverlay_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceClip_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eSpaceClip_Flag {
    pub const SC_SHOW_MARKER_PATTERN: Self = Self(1);
    pub const SC_SHOW_MARKER_SEARCH: Self = Self(2);
    pub const SC_LOCK_SELECTION: Self = Self(4);
    pub const SC_SHOW_TINY_MARKER: Self = Self(8);
    pub const SC_SHOW_TRACK_PATH: Self = Self(16);
    pub const SC_SHOW_BUNDLES: Self = Self(32);
    pub const SC_MUTE_FOOTAGE: Self = Self(64);
    pub const SC_HIDE_DISABLED: Self = Self(128);
    pub const SC_SHOW_NAMES: Self = Self(256);
    pub const SC_SHOW_GRID: Self = Self(512);
    pub const SC_SHOW_STABLE: Self = Self(1024);
    pub const SC_MANUAL_CALIBRATION: Self = Self(2048);
    pub const SC_SHOW_ANNOTATION: Self = Self(4096);
    pub const SC_SHOW_FILTERS: Self = Self(8192);
    pub const SC_SHOW_GRAPH_FRAMES: Self = Self(16384);
    pub const SC_SHOW_GRAPH_TRACKS_MOTION: Self = Self(32768);
    pub const SC_LOCK_TIMECURSOR: Self = Self(131072);
    pub const SC_SHOW_SECONDS: Self = Self(262144);
    pub const SC_SHOW_GRAPH_SEL_ONLY: Self = Self(524288);
    pub const SC_SHOW_GRAPH_HIDDEN: Self = Self(1048576);
    pub const SC_SHOW_GRAPH_TRACKS_ERROR: Self = Self(2097152);
    pub const SC_SHOW_METADATA: Self = Self(4194304);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceClip_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceClip_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceClip_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceClip_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceClip_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceClip_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceClip_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSpaceClip_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceClip_Mode(pub i16);
#[allow(non_upper_case_globals)]
impl eSpaceClip_Mode {
    pub const SC_MODE_TRACKING: Self = Self(0);
    pub const SC_MODE_MASKEDIT: Self = Self(3);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceClip_Mode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceClip_Mode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceClip_Mode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceClip_Mode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceClip_Mode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceClip_Mode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceClip_Mode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSpaceClip_Mode {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceClip_View(pub i16);
#[allow(non_upper_case_globals)]
impl eSpaceClip_View {
    pub const SC_VIEW_CLIP: Self = Self(0);
    pub const SC_VIEW_GRAPH: Self = Self(1);
    pub const SC_VIEW_DOPESHEET: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceClip_View {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceClip_View {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceClip_View {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceClip_View {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceClip_View {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceClip_View {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceClip_View {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSpaceClip_View {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceClip_GPencil_Source(pub i16);
#[allow(non_upper_case_globals)]
impl eSpaceClip_GPencil_Source {
    pub const SC_GPENCIL_SRC_CLIP: Self = Self(0);
    pub const SC_GPENCIL_SRC_TRACK: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceClip_GPencil_Source {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceClip_GPencil_Source {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceClip_GPencil_Source {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceClip_GPencil_Source {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceClip_GPencil_Source {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceClip_GPencil_Source {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceClip_GPencil_Source {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSpaceClip_GPencil_Source {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceClip_Gizmo_Flag(pub i8);
#[allow(non_upper_case_globals)]
impl eSpaceClip_Gizmo_Flag {
    pub const SCLIP_GIZMO_HIDE: Self = Self(1);
    pub const SCLIP_GIZMO_HIDE_NAVIGATE: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceClip_Gizmo_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceClip_Gizmo_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceClip_Gizmo_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceClip_Gizmo_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceClip_Gizmo_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceClip_Gizmo_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceClip_Gizmo_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpaceClip_Gizmo_Flag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceSpreadsheet_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eSpaceSpreadsheet_Flag {
    pub const SPREADSHEET_FLAG_PINNED: Self = Self(1);
    pub const SPREADSHEET_FLAG_CONTEXT_PATH_COLLAPSED_LEGACY: Self = Self(2);
    pub const SPREADSHEET_FLAG_SHOW_INTERNAL_ATTRIBUTES: Self = Self(4);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceSpreadsheet_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceSpreadsheet_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceSpreadsheet_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceSpreadsheet_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceSpreadsheet_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceSpreadsheet_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceSpreadsheet_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSpaceSpreadsheet_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceSpreadsheet_FilterFlag(pub u8);
#[allow(non_upper_case_globals)]
impl eSpaceSpreadsheet_FilterFlag {
    pub const SPREADSHEET_FILTER_SELECTED_ONLY: Self = Self(1);
    pub const SPREADSHEET_FILTER_ENABLE: Self = Self(2);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn from_bits(bits: u8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceSpreadsheet_FilterFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceSpreadsheet_FilterFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceSpreadsheet_FilterFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceSpreadsheet_FilterFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceSpreadsheet_FilterFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceSpreadsheet_FilterFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceSpreadsheet_FilterFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u8> for eSpaceSpreadsheet_FilterFlag {
    fn from(bits: u8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceSpreadsheet_RowFilterFlag(pub u8);
#[allow(non_upper_case_globals)]
impl eSpaceSpreadsheet_RowFilterFlag {
    pub const SPREADSHEET_ROW_FILTER_UI_EXPAND: Self = Self(1);
    pub const SPREADSHEET_ROW_FILTER_BOOL_VALUE: Self = Self(2);
    pub const SPREADSHEET_ROW_FILTER_ENABLED: Self = Self(4);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn from_bits(bits: u8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceSpreadsheet_RowFilterFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceSpreadsheet_RowFilterFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceSpreadsheet_RowFilterFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceSpreadsheet_RowFilterFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceSpreadsheet_RowFilterFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceSpreadsheet_RowFilterFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceSpreadsheet_RowFilterFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u8> for eSpaceSpreadsheet_RowFilterFlag {
    fn from(bits: u8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpreadsheetFilterOperation(pub u8);
#[allow(non_upper_case_globals)]
impl eSpreadsheetFilterOperation {
    pub const SPREADSHEET_ROW_FILTER_EQUAL: Self = Self(0);
    pub const SPREADSHEET_ROW_FILTER_GREATER: Self = Self(1);
    pub const SPREADSHEET_ROW_FILTER_LESS: Self = Self(2);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn from_bits(bits: u8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpreadsheetFilterOperation {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpreadsheetFilterOperation {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpreadsheetFilterOperation {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpreadsheetFilterOperation {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpreadsheetFilterOperation {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpreadsheetFilterOperation {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpreadsheetFilterOperation {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u8> for eSpreadsheetFilterOperation {
    fn from(bits: u8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceSpreadsheet_ObjectEvalState(pub u8);
#[allow(non_upper_case_globals)]
impl eSpaceSpreadsheet_ObjectEvalState {
    pub const SPREADSHEET_OBJECT_EVAL_STATE_EVALUATED: Self = Self(0);
    pub const SPREADSHEET_OBJECT_EVAL_STATE_ORIGINAL: Self = Self(1);
    pub const SPREADSHEET_OBJECT_EVAL_STATE_VIEWER_NODE: Self = Self(2);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn from_bits(bits: u8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceSpreadsheet_ObjectEvalState {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceSpreadsheet_ObjectEvalState {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceSpreadsheet_ObjectEvalState {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceSpreadsheet_ObjectEvalState {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceSpreadsheet_ObjectEvalState {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceSpreadsheet_ObjectEvalState {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceSpreadsheet_ObjectEvalState {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u8> for eSpaceSpreadsheet_ObjectEvalState {
    fn from(bits: u8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpaceSpreadsheet_ContextType(pub i32);
#[allow(non_upper_case_globals)]
impl eSpaceSpreadsheet_ContextType {
    pub const SPREADSHEET_CONTEXT_OBJECT: Self = Self(0);
    pub const SPREADSHEET_CONTEXT_MODIFIER: Self = Self(1);
    pub const SPREADSHEET_CONTEXT_NODE: Self = Self(2);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpaceSpreadsheet_ContextType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpaceSpreadsheet_ContextType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpaceSpreadsheet_ContextType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpaceSpreadsheet_ContextType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpaceSpreadsheet_ContextType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpaceSpreadsheet_ContextType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpaceSpreadsheet_ContextType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSpaceSpreadsheet_ContextType {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpreadsheetColumnValueType(pub i32);
#[allow(non_upper_case_globals)]
impl eSpreadsheetColumnValueType {
    pub const SPREADSHEET_VALUE_TYPE_UNKNOWN: Self = Self(-1);
    pub const SPREADSHEET_VALUE_TYPE_BOOL: Self = Self(0);
    pub const SPREADSHEET_VALUE_TYPE_INT32: Self = Self(1);
    pub const SPREADSHEET_VALUE_TYPE_FLOAT: Self = Self(2);
    pub const SPREADSHEET_VALUE_TYPE_FLOAT2: Self = Self(3);
    pub const SPREADSHEET_VALUE_TYPE_FLOAT3: Self = Self(4);
    pub const SPREADSHEET_VALUE_TYPE_COLOR: Self = Self(5);
    pub const SPREADSHEET_VALUE_TYPE_INSTANCES: Self = Self(6);
    pub const SPREADSHEET_VALUE_TYPE_STRING: Self = Self(7);
    pub const SPREADSHEET_VALUE_TYPE_BYTE_COLOR: Self = Self(8);
    pub const SPREADSHEET_VALUE_TYPE_INT8: Self = Self(9);
    pub const SPREADSHEET_VALUE_TYPE_INT32_2D: Self = Self(10);
    pub const SPREADSHEET_VALUE_TYPE_QUATERNION: Self = Self(11);
    pub const SPREADSHEET_VALUE_TYPE_FLOAT4X4: Self = Self(12);
    pub const SPREADSHEET_VALUE_TYPE_BUNDLE_ITEM: Self = Self(13);
    pub const SPREADSHEET_VALUE_TYPE_INT64: Self = Self(14);
    pub const SPREADSHEET_VALUE_TYPE_INT32_3D: Self = Self(15);
    pub const SPREADSHEET_VALUE_TYPE_FLOAT4: Self = Self(16);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpreadsheetColumnValueType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpreadsheetColumnValueType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpreadsheetColumnValueType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpreadsheetColumnValueType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpreadsheetColumnValueType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpreadsheetColumnValueType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpreadsheetColumnValueType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSpreadsheetColumnValueType {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpreadsheetColumnFlag(pub i32);
#[allow(non_upper_case_globals)]
impl eSpreadsheetColumnFlag {
    pub const SPREADSHEET_COLUMN_FLAG_UNAVAILABLE: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpreadsheetColumnFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpreadsheetColumnFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpreadsheetColumnFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpreadsheetColumnFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpreadsheetColumnFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpreadsheetColumnFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpreadsheetColumnFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSpreadsheetColumnFlag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpreadsheetTableIDType(pub i32);
#[allow(non_upper_case_globals)]
impl eSpreadsheetTableIDType {
    pub const SPREADSHEET_TABLE_ID_TYPE_GEOMETRY: Self = Self(0);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpreadsheetTableIDType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpreadsheetTableIDType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpreadsheetTableIDType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpreadsheetTableIDType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpreadsheetTableIDType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpreadsheetTableIDType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpreadsheetTableIDType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSpreadsheetTableIDType {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpreadsheetTableFlag(pub i32);
#[allow(non_upper_case_globals)]
impl eSpreadsheetTableFlag {
    pub const SPREADSHEET_TABLE_FLAG_MANUALLY_EDITED: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpreadsheetTableFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpreadsheetTableFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpreadsheetTableFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpreadsheetTableFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpreadsheetTableFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpreadsheetTableFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpreadsheetTableFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSpreadsheetTableFlag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSpace_Type(pub i8);
#[allow(non_upper_case_globals)]
impl eSpace_Type {
    pub const SPACE_EMPTY: Self = Self(0);
    pub const SPACE_VIEW3D: Self = Self(1);
    pub const SPACE_GRAPH: Self = Self(2);
    pub const SPACE_OUTLINER: Self = Self(3);
    pub const SPACE_PROPERTIES: Self = Self(4);
    pub const SPACE_FILE: Self = Self(5);
    pub const SPACE_IMAGE: Self = Self(6);
    pub const SPACE_INFO: Self = Self(7);
    pub const SPACE_SEQ: Self = Self(8);
    pub const SPACE_TEXT: Self = Self(9);
    pub const SPACE_IMASEL: Self = Self(10);
    pub const SPACE_SOUND: Self = Self(11);
    pub const SPACE_ACTION: Self = Self(12);
    pub const SPACE_NLA: Self = Self(13);
    pub const SPACE_SCRIPT: Self = Self(14);
    pub const SPACE_TIME: Self = Self(15);
    pub const SPACE_NODE: Self = Self(16);
    pub const SPACE_LOGIC: Self = Self(17);
    pub const SPACE_CONSOLE: Self = Self(18);
    pub const SPACE_USERPREF: Self = Self(19);
    pub const SPACE_CLIP: Self = Self(20);
    pub const SPACE_TOPBAR: Self = Self(21);
    pub const SPACE_STATUSBAR: Self = Self(22);
    pub const SPACE_SPREADSHEET: Self = Self(23);
    pub const SPACE_PROJECT: Self = Self(24);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSpace_Type {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSpace_Type {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSpace_Type {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSpace_Type {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSpace_Type {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSpace_Type {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSpace_Type {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSpace_Type {
    fn from(bits: i8) -> Self { Self(bits) }
}

/// `SPREADSHEET_WIDTH_UNIT` from the original header, with the UI style
/// values passed in: `ui_unit_x` is `UI_UNIT_X`, `widget_points` is the
/// current style's widget point size and `default_text_points` is
/// `UI_DEFAULT_TEXT_POINTS`.
pub fn spreadsheet_width_unit(ui_unit_x: f32, widget_points: f32, default_text_points: f32) -> f32 {
    ui_unit_x * widget_points / default_text_points
}

pub const SPACE_TYPE_NUM: i32 = 25;

pub const SPACE_TYPE_ANY: i32 = -1;

pub const IMG_SIZE_FALLBACK: i32 = 256;


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dna_defaults_and_values() {
        assert_eq!(eSpace_Link_Flag::SPACE_FLAG_TYPE_TEMPORARY.0, 1);
        assert_eq!(eSpace_Link_Flag::SPACE_FLAG_TYPE_WAS_ACTIVE.0, 2);
        assert_eq!(core::mem::size_of::<eSpace_Link_Flag>(), core::mem::size_of::<i8>());
        assert_eq!(eSpaceInfo_RptMask::INFO_RPT_DEBUG.0, 1);
        assert_eq!(eSpaceInfo_RptMask::INFO_RPT_ERR.0, 16);
        assert_eq!(core::mem::size_of::<eSpaceInfo_RptMask>(), core::mem::size_of::<i8>());
        assert_eq!(eSpaceButtons_Context_Legacy::CONTEXT_SCENE.0, 0);
        assert_eq!(eSpaceButtons_Context_Legacy::CONTEXT_EDITING.0, 4);
        assert_eq!(core::mem::size_of::<eSpaceButtons_Context_Legacy>(), core::mem::size_of::<i16>());
        assert_eq!(eSpaceButtons_Legacy::BUTS_LAMP.0, 1);
        assert_eq!(eSpaceButtons_Legacy::BUTS_CONSTRAINT.0, 13);
        assert_eq!(core::mem::size_of::<eSpaceButtons_Legacy>(), core::mem::size_of::<i16>());
        assert_eq!(eSpaceButtons_Context::BCONTEXT_SEPARATOR.0, -1);
        assert_eq!(eSpaceButtons_Context::BCONTEXT_TOT.0, 21);
        assert_eq!(core::mem::size_of::<eSpaceButtons_Context>(), core::mem::size_of::<i16>());
        assert_eq!(eSpaceButtons_Flag::SB_PIN_CONTEXT.0, 2);
        assert_eq!(eSpaceButtons_Flag::SB_SHADING_CONTEXT.0, 16);
        assert_eq!(core::mem::size_of::<eSpaceButtons_Flag>(), core::mem::size_of::<i8>());
        assert_eq!(eSpaceButtons_OutlinerSync::PROPERTIES_SYNC_AUTO.0, 0);
        assert_eq!(eSpaceButtons_OutlinerSync::PROPERTIES_SYNC_ALWAYS.0, 2);
        assert_eq!(core::mem::size_of::<eSpaceButtons_OutlinerSync>(), core::mem::size_of::<i8>());
        assert_eq!(eSpaceOutliner_Flag::SO_FLAG_UNUSED_1.0, 4);
        assert_eq!(eSpaceOutliner_Flag::SO_USERS_COLUMN.0, 512);
        assert_eq!(core::mem::size_of::<eSpaceOutliner_Flag>(), core::mem::size_of::<i16>());
        assert_eq!(eSpaceOutliner_SortMethod::SO_SORT_NONE.0, 0);
        assert_eq!(eSpaceOutliner_SortMethod::SO_SORT_CUSTOM.0, 2);
        assert_eq!(core::mem::size_of::<eSpaceOutliner_SortMethod>(), core::mem::size_of::<i16>());
        assert_eq!(eSpaceOutliner_Filter::SO_FILTER_SEARCH.0, 1);
        assert_eq!(eSpaceOutliner_Filter::SO_FILTER_NO_POSE_BONES.0, 1073741824);
        assert_eq!(core::mem::size_of::<eSpaceOutliner_Filter>(), core::mem::size_of::<i32>());
        assert_eq!(eSpaceOutliner_StateFilter::SO_FILTER_OB_ALL.0, 0);
        assert_eq!(eSpaceOutliner_StateFilter::SO_FILTER_OB_SELECTABLE.0, 5);
        assert_eq!(core::mem::size_of::<eSpaceOutliner_StateFilter>(), core::mem::size_of::<i8>());
        assert_eq!(eSpaceOutliner_ShowRestrictFlag::SO_RESTRICT_ENABLE.0, 1);
        assert_eq!(eSpaceOutliner_ShowRestrictFlag::SO_RESTRICT_INDIRECT_ONLY.0, 64);
        assert_eq!(core::mem::size_of::<eSpaceOutliner_ShowRestrictFlag>(), core::mem::size_of::<i8>());
        assert_eq!(eSpaceOutliner_Mode::SO_SCENES.0, 0);
        assert_eq!(eSpaceOutliner_Mode::SO_OVERRIDES_LIBRARY.0, 16);
        assert_eq!(core::mem::size_of::<eSpaceOutliner_Mode>(), core::mem::size_of::<i16>());
        assert_eq!(eSpaceOutliner_LibOverrideViewMode::SO_LIB_OVERRIDE_VIEW_PROPERTIES.0, 0);
        assert_eq!(eSpaceOutliner_LibOverrideViewMode::SO_LIB_OVERRIDE_VIEW_HIERARCHIES.0, 1);
        assert_eq!(core::mem::size_of::<eSpaceOutliner_LibOverrideViewMode>(), core::mem::size_of::<i16>());
        assert_eq!(eSpaceOutliner_StoreFlag::SO_TREESTORE_CLEANUP.0, 1);
        assert_eq!(eSpaceOutliner_StoreFlag::SO_TREESTORE_REBUILD.0, 4);
        assert_eq!(core::mem::size_of::<eSpaceOutliner_StoreFlag>(), core::mem::size_of::<i16>());
        assert_eq!(eSpaceOutliner_Search_Flags::SO_FIND_CASE_SENSITIVE.0, 1);
        assert_eq!(eSpaceOutliner_Search_Flags::SO_SEARCH_RECURSIVE.0, 4);
        assert_eq!(core::mem::size_of::<eSpaceOutliner_Search_Flags>(), core::mem::size_of::<i8>());
        assert_eq!(eGraphEdit_Flag::SIPO_NOTRANSKEYCULL.0, 2);
        assert_eq!(eGraphEdit_Flag::SIPO_NO_DRAW_EXTRAPOLATION.0, 131072);
        assert_eq!(core::mem::size_of::<eGraphEdit_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eGraphEdit_Mode::SIPO_MODE_ANIMATION.0, 0);
        assert_eq!(eGraphEdit_Mode::SIPO_MODE_DRIVERS.0, 1);
        assert_eq!(core::mem::size_of::<eGraphEdit_Mode>(), core::mem::size_of::<i16>());
        assert_eq!(eGraphEdit_Runtime_Flag::SIPO_RUNTIME_FLAG_NEED_CHAN_SYNC.0, 1);
        assert_eq!(eGraphEdit_Runtime_Flag::SIPO_RUNTIME_FLAG_TWEAK_HANDLES_RIGHT.0, 8);
        assert_eq!(core::mem::size_of::<eGraphEdit_Runtime_Flag>(), core::mem::size_of::<i8>());
        assert_eq!(eSpaceNla_Flag::SNLA_FLAG_UNUSED_0.0, 1);
        assert_eq!(eSpaceNla_Flag::SNLA_SHOW_MARKERS.0, 256);
        assert_eq!(core::mem::size_of::<eSpaceNla_Flag>(), core::mem::size_of::<i16>());
        assert_eq!(eSpaceSeq_SequencerPreviewOverlay_Flag::SEQ_PREVIEW_SHOW_2D_CURSOR.0, 2);
        assert_eq!(eSpaceSeq_SequencerPreviewOverlay_Flag::SEQ_PREVIEW_SHOW_COMPOSITION_GUIDES.0, 2048);
        assert_eq!(core::mem::size_of::<eSpaceSeq_SequencerPreviewOverlay_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eSpaceSeq_SequencerTimelineOverlay_Flag::SEQ_TIMELINE_SHOW_STRIP_OFFSETS.0, 2);
        assert_eq!(eSpaceSeq_SequencerTimelineOverlay_Flag::SEQ_TIMELINE_SHOW_THUMBNAILS.0, 2097152);
        assert_eq!(core::mem::size_of::<eSpaceSeq_SequencerTimelineOverlay_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eSpaceSeq_SequencerCacheOverlay_Flag::SEQ_CACHE_SHOW.0, 2);
        assert_eq!(eSpaceSeq_SequencerCacheOverlay_Flag::SEQ_CACHE_SHOW_FINAL_OUT.0, 32);
        assert_eq!(core::mem::size_of::<eSpaceSeq_SequencerCacheOverlay_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eSpaceSeq_RegionType::SEQ_DRAW_IMG_IMBUF.0, 1);
        assert_eq!(eSpaceSeq_RegionType::SEQ_DRAW_IMG_RGBPARADE.0, 5);
        assert_eq!(core::mem::size_of::<eSpaceSeq_RegionType>(), core::mem::size_of::<i16>());
        assert_eq!(eSpaceSeq_DrawFlag::SEQ_DRAW_UNUSED_0.0, 1);
        assert_eq!(eSpaceSeq_DrawFlag::SEQ_DRAW_EDIT_POINT_PREVIEW.0, 4);
        assert_eq!(core::mem::size_of::<eSpaceSeq_DrawFlag>(), core::mem::size_of::<i8>());
        assert_eq!(eSpaceSeq_Flag::SEQ_DRAWFRAMES.0, 1);
        assert_eq!(eSpaceSeq_Flag::SEQ_SHOW_SCRUBBING_REGION.0, 524288);
        assert_eq!(core::mem::size_of::<eSpaceSeq_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eSpaceSeq_Displays::SEQ_VIEW_SEQUENCE.0, 1);
        assert_eq!(eSpaceSeq_Displays::SEQ_VIEW_SEQUENCE_PREVIEW.0, 3);
        assert_eq!(core::mem::size_of::<eSpaceSeq_Displays>(), core::mem::size_of::<i8>());
        assert_eq!(eSpaceSeq_Proxy_RenderSize::SEQ_RENDER_SIZE_NONE.0, -1);
        assert_eq!(eSpaceSeq_Proxy_RenderSize::SEQ_RENDER_SIZE_FULL_DEPRECATED.0, 100);
        assert_eq!(core::mem::size_of::<eSpaceSeq_Proxy_RenderSize>(), core::mem::size_of::<i16>());
        assert_eq!(eSpaceSeq_Gizmo_Flag::SEQ_GIZMO_HIDE.0, 1);
        assert_eq!(eSpaceSeq_Gizmo_Flag::SEQ_GIZMO_HIDE_TOOL.0, 8);
        assert_eq!(core::mem::size_of::<eSpaceSeq_Gizmo_Flag>(), core::mem::size_of::<i8>());
        assert_eq!(eSpaceSeq_OverlayFrameType::SEQ_OVERLAY_FRAME_TYPE_RECT.0, 0);
        assert_eq!(eSpaceSeq_OverlayFrameType::SEQ_OVERLAY_FRAME_TYPE_CURRENT.0, 2);
        assert_eq!(core::mem::size_of::<eSpaceSeq_OverlayFrameType>(), core::mem::size_of::<i8>());
        assert_eq!(eFileAssetImportMethod::FILE_ASSET_IMPORT_LINK.0, 0);
        assert_eq!(eFileAssetImportMethod::FILE_ASSET_IMPORT_PACK.0, 4);
        assert_eq!(core::mem::size_of::<eFileAssetImportMethod>(), core::mem::size_of::<i16>());
        assert_eq!(eFileAssetImportFlags::FILE_ASSET_IMPORT_INSTANCE_COLLECTIONS_ON_LINK.0, 1);
        assert_eq!(eFileAssetImportFlags::FILE_ASSET_IMPORT_INSTANCE_COLLECTIONS_ON_APPEND.0, 2);
        assert_eq!(core::mem::size_of::<eFileAssetImportFlags>(), core::mem::size_of::<i16>());
        assert_eq!(eFileBrowse_Mode::FILE_BROWSE_MODE_FILES.0, 0);
        assert_eq!(eFileBrowse_Mode::FILE_BROWSE_MODE_ASSETS.0, 1);
        assert_eq!(core::mem::size_of::<eFileBrowse_Mode>(), core::mem::size_of::<i8>());
        assert_eq!(eFileDisplayType::FILE_DEFAULTDISPLAY.0, 0);
        assert_eq!(eFileDisplayType::FILE_IMGDISPLAY.0, 3);
        assert_eq!(core::mem::size_of::<eFileDisplayType>(), core::mem::size_of::<i16>());
        assert_eq!(eFileSortType::FILE_SORT_DEFAULT.0, 0);
        assert_eq!(eFileSortType::FILE_SORT_ASSET_CATALOG.0, 5);
        assert_eq!(core::mem::size_of::<eFileSortType>(), core::mem::size_of::<i16>());
        assert_eq!(eFileTags::FILE_TAG_REBUILD_MAIN_FILES.0, 1);
        assert_eq!(core::mem::size_of::<eFileTags>(), core::mem::size_of::<i16>());
        assert_eq!(eFileDetails::FILE_DETAILS_SIZE.0, 1);
        assert_eq!(eFileDetails::FILE_DETAILS_DATETIME.0, 2);
        assert_eq!(core::mem::size_of::<eFileDetails>(), core::mem::size_of::<i8>());
        assert_eq!(eFileSelectType::FILE_LOADLIB.0, 1);
        assert_eq!(eFileSelectType::FILE_SPECIAL.0, 9);
        assert_eq!(core::mem::size_of::<eFileSelectType>(), core::mem::size_of::<i16>());
        assert_eq!(eFileSel_Params_Flag::FILE_PARAMS_FLAG_UNUSED_1.0, 1);
        assert_eq!(eFileSel_Params_Flag::FILE_FILTER_ASSET_CATALOG.0, -32768);
        assert_eq!(core::mem::size_of::<eFileSel_Params_Flag>(), core::mem::size_of::<i16>());
        assert_eq!(eFileSel_Params_AssetCatalogVisibility::FILE_SHOW_ASSETS_ALL_CATALOGS.0, 0);
        assert_eq!(eFileSel_Params_AssetCatalogVisibility::FILE_SHOW_ASSETS_WITHOUT_CATALOG.0, 2);
        assert_eq!(core::mem::size_of::<eFileSel_Params_AssetCatalogVisibility>(), core::mem::size_of::<i16>());
        assert_eq!(eFileSel_Params_RenameFlag::FILE_PARAMS_RENAME_PENDING.0, 1);
        assert_eq!(eFileSel_Params_RenameFlag::FILE_PARAMS_RENAME_POSTSCROLL_ACTIVE.0, 8);
        assert_eq!(core::mem::size_of::<eFileSel_Params_RenameFlag>(), core::mem::size_of::<i16>());
        assert_eq!(eFileSel_File_Types::FILE_TYPE_BLENDER.0, 4);
        assert_eq!(eFileSel_File_Types::FILE_TYPE_BLENDERLIB.0, -2147483648);
        assert_eq!(core::mem::size_of::<eFileSel_File_Types>(), core::mem::size_of::<i32>());
        assert_eq!(eDirEntry_SelectFlag::FILE_SEL_HIGHLIGHTED.0, 4);
        assert_eq!(eDirEntry_SelectFlag::FILE_SEL_EDITING.0, 16);
        assert_eq!(core::mem::size_of::<eDirEntry_SelectFlag>(), core::mem::size_of::<i8>());
        assert_eq!(eFileEntry_Flag::FILE_ENTRY_INVALID_PREVIEW.0, 1);
        assert_eq!(eFileEntry_Flag::FILE_ENTRY_BLENDERLIB_NO_PREVIEW.0, 8);
        assert_eq!(core::mem::size_of::<eFileEntry_Flag>(), core::mem::size_of::<i16>());
        assert_eq!(eSpaceImage_GridShapeSource::SI_GRID_SHAPE_DYNAMIC.0, 0);
        assert_eq!(eSpaceImage_GridShapeSource::SI_GRID_SHAPE_PIXEL.0, 2);
        assert_eq!(core::mem::size_of::<eSpaceImage_GridShapeSource>(), core::mem::size_of::<i8>());
        assert_eq!(eSpaceImage_UVDT::SI_UVDT_OUTLINE.0, 0);
        assert_eq!(eSpaceImage_UVDT::SI_UVDT_WHITE.0, 3);
        assert_eq!(core::mem::size_of::<eSpaceImage_UVDT>(), core::mem::size_of::<i8>());
        assert_eq!(eSpaceImage_UVDT_Stretch::SI_UVDT_STRETCH_ANGLE.0, 0);
        assert_eq!(eSpaceImage_UVDT_Stretch::SI_UVDT_STRETCH_AREA.0, 1);
        assert_eq!(core::mem::size_of::<eSpaceImage_UVDT_Stretch>(), core::mem::size_of::<i8>());
        assert_eq!(eSpaceImage_PixelRoundMode::SI_PIXEL_ROUND_DISABLED.0, 0);
        assert_eq!(eSpaceImage_PixelRoundMode::SI_PIXEL_ROUND_CORNER.0, 2);
        assert_eq!(core::mem::size_of::<eSpaceImage_PixelRoundMode>(), core::mem::size_of::<i8>());
        assert_eq!(eSpaceImage_Mode::SI_MODE_VIEW.0, 0);
        assert_eq!(eSpaceImage_Mode::SI_MODE_UV.0, 3);
        assert_eq!(core::mem::size_of::<eSpaceImage_Mode>(), core::mem::size_of::<i8>());
        assert_eq!(eSpaceImage_Flag::SI_FLAG_UNUSED_0.0, 1);
        assert_eq!(eSpaceImage_Flag::SI_NO_DRAW_UV_GUIDE.0, -2147483648);
        assert_eq!(core::mem::size_of::<eSpaceImage_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eSpaceImageOverlay_Flag::SI_OVERLAY_SHOW_OVERLAYS.0, 1);
        assert_eq!(eSpaceImageOverlay_Flag::SI_OVERLAY_DRAW_TEXT_INFO.0, 8);
        assert_eq!(core::mem::size_of::<eSpaceImageOverlay_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eSpaceImage_Gizmo_Flag::SI_GIZMO_HIDE.0, 1);
        assert_eq!(eSpaceImage_Gizmo_Flag::SI_GIZMO_HIDE_ACTIVE_NODE.0, 4);
        assert_eq!(core::mem::size_of::<eSpaceImage_Gizmo_Flag>(), core::mem::size_of::<i8>());
        assert_eq!(eSpaceText_Flags::ST_SCROLL_SELECT.0, 1);
        assert_eq!(eSpaceText_Flags::ST_FLAG_UNUSED_9.0, 512);
        assert_eq!(core::mem::size_of::<eSpaceText_Flags>(), core::mem::size_of::<i16>());
        assert_eq!(eSpaceNodeOverlay_Flag::SN_OVERLAY_SHOW_OVERLAYS.0, 2);
        assert_eq!(eSpaceNodeOverlay_Flag::SN_OVERLAY_SHOW_TEXT_INFO.0, 512);
        assert_eq!(core::mem::size_of::<eSpaceNodeOverlay_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eSpaceNodeOverlay_preview_shape::SN_OVERLAY_PREVIEW_FLAT.0, 0);
        assert_eq!(eSpaceNodeOverlay_preview_shape::SN_OVERLAY_PREVIEW_3D.0, 1);
        assert_eq!(core::mem::size_of::<eSpaceNodeOverlay_preview_shape>(), core::mem::size_of::<i32>());
        assert_eq!(eSpaceNode_Flag::SNODE_BACKDRAW.0, 2);
        assert_eq!(eSpaceNode_Flag::SNODE_FLAG_UNUSED_12.0, 8192);
        assert_eq!(core::mem::size_of::<eSpaceNode_Flag>(), core::mem::size_of::<i16>());
        assert_eq!(eSpaceNode_Gizmo_Flag::SNODE_GIZMO_HIDE.0, 1);
        assert_eq!(eSpaceNode_Gizmo_Flag::SNODE_GIZMO_HIDE_ACTIVE_NODE.0, 2);
        assert_eq!(core::mem::size_of::<eSpaceNode_Gizmo_Flag>(), core::mem::size_of::<i8>());
        assert_eq!(eSpaceNode_TexFrom::SNODE_TEX_WORLD.0, 1);
        assert_eq!(eSpaceNode_TexFrom::SNODE_TEX_LINESTYLE.0, 3);
        assert_eq!(core::mem::size_of::<eSpaceNode_TexFrom>(), core::mem::size_of::<i16>());
        assert_eq!(eSpaceNode_ShaderFrom::SNODE_SHADER_OBJECT.0, 0);
        assert_eq!(eSpaceNode_ShaderFrom::SNODE_SHADER_LINESTYLE.0, 2);
        assert_eq!(core::mem::size_of::<eSpaceNode_ShaderFrom>(), core::mem::size_of::<i8>());
        assert_eq!(SpaceNodeGeometryNodesType::SNODE_GEOMETRY_MODIFIER.0, 0);
        assert_eq!(SpaceNodeGeometryNodesType::SNODE_GEOMETRY_TOOL.0, 1);
        assert_eq!(core::mem::size_of::<SpaceNodeGeometryNodesType>(), core::mem::size_of::<i8>());
        assert_eq!(SpaceNodeCompositorNodesType::SNODE_COMPOSITOR_SCENE.0, 0);
        assert_eq!(SpaceNodeCompositorNodesType::SNODE_COMPOSITOR_SEQUENCER.0, 1);
        assert_eq!(core::mem::size_of::<SpaceNodeCompositorNodesType>(), core::mem::size_of::<i8>());
        assert_eq!(eSpaceNode_InsertOffsetDir::SNODE_INSERTOFS_DIR_RIGHT.0, 0);
        assert_eq!(eSpaceNode_InsertOffsetDir::SNODE_INSERTOFS_DIR_LEFT.0, 1);
        assert_eq!(core::mem::size_of::<eSpaceNode_InsertOffsetDir>(), core::mem::size_of::<i8>());
        assert_eq!(eConsoleLine_Type::CONSOLE_LINE_OUTPUT.0, 0);
        assert_eq!(eConsoleLine_Type::CONSOLE_LINE_ERROR.0, 3);
        assert_eq!(core::mem::size_of::<eConsoleLine_Type>(), core::mem::size_of::<i32>());
        assert_eq!(eSpaceClipOverlay_Flag::SC_SHOW_OVERLAYS.0, 1);
        assert_eq!(eSpaceClipOverlay_Flag::SC_SHOW_CURSOR.0, 2);
        assert_eq!(core::mem::size_of::<eSpaceClipOverlay_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eSpaceClip_Flag::SC_SHOW_MARKER_PATTERN.0, 1);
        assert_eq!(eSpaceClip_Flag::SC_SHOW_METADATA.0, 4194304);
        assert_eq!(core::mem::size_of::<eSpaceClip_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eSpaceClip_Mode::SC_MODE_TRACKING.0, 0);
        assert_eq!(eSpaceClip_Mode::SC_MODE_MASKEDIT.0, 3);
        assert_eq!(core::mem::size_of::<eSpaceClip_Mode>(), core::mem::size_of::<i16>());
        assert_eq!(eSpaceClip_View::SC_VIEW_CLIP.0, 0);
        assert_eq!(eSpaceClip_View::SC_VIEW_DOPESHEET.0, 2);
        assert_eq!(core::mem::size_of::<eSpaceClip_View>(), core::mem::size_of::<i16>());
        assert_eq!(eSpaceClip_GPencil_Source::SC_GPENCIL_SRC_CLIP.0, 0);
        assert_eq!(eSpaceClip_GPencil_Source::SC_GPENCIL_SRC_TRACK.0, 1);
        assert_eq!(core::mem::size_of::<eSpaceClip_GPencil_Source>(), core::mem::size_of::<i16>());
        assert_eq!(eSpaceClip_Gizmo_Flag::SCLIP_GIZMO_HIDE.0, 1);
        assert_eq!(eSpaceClip_Gizmo_Flag::SCLIP_GIZMO_HIDE_NAVIGATE.0, 2);
        assert_eq!(core::mem::size_of::<eSpaceClip_Gizmo_Flag>(), core::mem::size_of::<i8>());
        assert_eq!(eSpaceSpreadsheet_Flag::SPREADSHEET_FLAG_PINNED.0, 1);
        assert_eq!(eSpaceSpreadsheet_Flag::SPREADSHEET_FLAG_SHOW_INTERNAL_ATTRIBUTES.0, 4);
        assert_eq!(core::mem::size_of::<eSpaceSpreadsheet_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eSpaceSpreadsheet_FilterFlag::SPREADSHEET_FILTER_SELECTED_ONLY.0, 1);
        assert_eq!(eSpaceSpreadsheet_FilterFlag::SPREADSHEET_FILTER_ENABLE.0, 2);
        assert_eq!(core::mem::size_of::<eSpaceSpreadsheet_FilterFlag>(), core::mem::size_of::<u8>());
        assert_eq!(eSpaceSpreadsheet_RowFilterFlag::SPREADSHEET_ROW_FILTER_UI_EXPAND.0, 1);
        assert_eq!(eSpaceSpreadsheet_RowFilterFlag::SPREADSHEET_ROW_FILTER_ENABLED.0, 4);
        assert_eq!(core::mem::size_of::<eSpaceSpreadsheet_RowFilterFlag>(), core::mem::size_of::<u8>());
        assert_eq!(eSpreadsheetFilterOperation::SPREADSHEET_ROW_FILTER_EQUAL.0, 0);
        assert_eq!(eSpreadsheetFilterOperation::SPREADSHEET_ROW_FILTER_LESS.0, 2);
        assert_eq!(core::mem::size_of::<eSpreadsheetFilterOperation>(), core::mem::size_of::<u8>());
        assert_eq!(eSpaceSpreadsheet_ObjectEvalState::SPREADSHEET_OBJECT_EVAL_STATE_EVALUATED.0, 0);
        assert_eq!(eSpaceSpreadsheet_ObjectEvalState::SPREADSHEET_OBJECT_EVAL_STATE_VIEWER_NODE.0, 2);
        assert_eq!(core::mem::size_of::<eSpaceSpreadsheet_ObjectEvalState>(), core::mem::size_of::<u8>());
        assert_eq!(eSpaceSpreadsheet_ContextType::SPREADSHEET_CONTEXT_OBJECT.0, 0);
        assert_eq!(eSpaceSpreadsheet_ContextType::SPREADSHEET_CONTEXT_NODE.0, 2);
        assert_eq!(core::mem::size_of::<eSpaceSpreadsheet_ContextType>(), core::mem::size_of::<i32>());
        assert_eq!(eSpreadsheetColumnValueType::SPREADSHEET_VALUE_TYPE_UNKNOWN.0, -1);
        assert_eq!(eSpreadsheetColumnValueType::SPREADSHEET_VALUE_TYPE_FLOAT4.0, 16);
        assert_eq!(core::mem::size_of::<eSpreadsheetColumnValueType>(), core::mem::size_of::<i32>());
        assert_eq!(eSpreadsheetColumnFlag::SPREADSHEET_COLUMN_FLAG_UNAVAILABLE.0, 1);
        assert_eq!(core::mem::size_of::<eSpreadsheetColumnFlag>(), core::mem::size_of::<i32>());
        assert_eq!(eSpreadsheetTableIDType::SPREADSHEET_TABLE_ID_TYPE_GEOMETRY.0, 0);
        assert_eq!(core::mem::size_of::<eSpreadsheetTableIDType>(), core::mem::size_of::<i32>());
        assert_eq!(eSpreadsheetTableFlag::SPREADSHEET_TABLE_FLAG_MANUALLY_EDITED.0, 1);
        assert_eq!(core::mem::size_of::<eSpreadsheetTableFlag>(), core::mem::size_of::<i32>());
        assert_eq!(eSpace_Type::SPACE_EMPTY.0, 0);
        assert_eq!(eSpace_Type::SPACE_PROJECT.0, 24);
        assert_eq!(core::mem::size_of::<eSpace_Type>(), core::mem::size_of::<i8>());

        assert_eq!(FILE_MAX, 1024);
        assert_eq!(SPACE_TYPE_ANY, -1);
        assert!((spreadsheet_width_unit(20.0, 10.0, 10.0) - 20.0).abs() < 1e-6);
    }
}
