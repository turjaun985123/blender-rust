// Rust port of Blender's `source/blender/makesdna/DNA_scene_enums.h` (DNA data definitions).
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
pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_scene_enums.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 265;

/// Conversion status of this file.
pub const STATUS: &str = "written";


// ---------------------------------------------------------------------
// Definitions from source/blender/makesdna/DNA_scene_enums.h

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eVGroupSelect(pub i8);
#[allow(non_upper_case_globals)]
impl eVGroupSelect {
    pub const WT_VGROUP_ALL: Self = Self(0);
    pub const WT_VGROUP_ACTIVE: Self = Self(1);
    pub const WT_VGROUP_BONE_SELECT: Self = Self(2);
    pub const WT_VGROUP_BONE_DEFORM: Self = Self(3);
    pub const WT_VGROUP_BONE_DEFORM_OFF: Self = Self(4);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eVGroupSelect {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eVGroupSelect {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eVGroupSelect {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eVGroupSelect {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eVGroupSelect {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eVGroupSelect {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eVGroupSelect {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eVGroupSelect {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSeqImageFitMethod(pub i32);
#[allow(non_upper_case_globals)]
impl eSeqImageFitMethod {
    pub const SEQ_SCALE_TO_FIT: Self = Self(0);
    pub const SEQ_SCALE_TO_FILL: Self = Self(1);
    pub const SEQ_STRETCH_TO_FILL: Self = Self(2);
    pub const SEQ_USE_ORIGINAL_SIZE: Self = Self(3);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSeqImageFitMethod {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSeqImageFitMethod {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSeqImageFitMethod {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSeqImageFitMethod {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSeqImageFitMethod {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSeqImageFitMethod {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSeqImageFitMethod {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSeqImageFitMethod {
    fn from(bits: i32) -> Self { Self(bits) }
}

pub const WT_VGROUP_MASK_ALL: i32 = 31;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ePaintSymmetryFlags(pub i32);
#[allow(non_upper_case_globals)]
impl ePaintSymmetryFlags {
    pub const PAINT_SYMM_NONE: Self = Self(0);
    pub const PAINT_SYMM_X: Self = Self(1);
    pub const PAINT_SYMM_Y: Self = Self(2);
    pub const PAINT_SYMM_Z: Self = Self(4);
    pub const PAINT_SYMMETRY_FEATHER: Self = Self(8);
    pub const PAINT_TILE_X: Self = Self(16);
    pub const PAINT_TILE_Y: Self = Self(32);
    pub const PAINT_TILE_Z: Self = Self(64);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
    /// Postfix-increment equivalent from the original header:
    /// advances the raw value by one and returns the new value.
    pub fn increment(&mut self) -> Self { self.0 += 1; *self }
}
impl core::ops::BitOr for ePaintSymmetryFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ePaintSymmetryFlags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ePaintSymmetryFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ePaintSymmetryFlags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ePaintSymmetryFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ePaintSymmetryFlags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ePaintSymmetryFlags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for ePaintSymmetryFlags {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eUnifiedPaintSettingsFlags(pub i32);
#[allow(non_upper_case_globals)]
impl eUnifiedPaintSettingsFlags {
    pub const UNIFIED_PAINT_SIZE_DEPRECATED: Self = Self(1);
    pub const UNIFIED_PAINT_ALPHA_DEPRECATED: Self = Self(2);
    pub const UNIFIED_PAINT_BRUSH_LOCK_SIZE: Self = Self(4);
    pub const UNIFIED_PAINT_FLAG_UNUSED_0: Self = Self(8);
    pub const UNIFIED_PAINT_FLAG_UNUSED_1: Self = Self(16);
    pub const UNIFIED_PAINT_WEIGHT_DEPRECATED: Self = Self(32);
    pub const UNIFIED_PAINT_COLOR_DEPRECATED: Self = Self(64);
    pub const UNIFIED_PAINT_INPUT_SAMPLES_DEPRECATED: Self = Self(128);
    pub const UNIFIED_PAINT_COLOR_JITTER: Self = Self(256);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eUnifiedPaintSettingsFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eUnifiedPaintSettingsFlags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eUnifiedPaintSettingsFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eUnifiedPaintSettingsFlags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eUnifiedPaintSettingsFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eUnifiedPaintSettingsFlags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eUnifiedPaintSettingsFlags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eUnifiedPaintSettingsFlags {
    fn from(bits: i32) -> Self { Self(bits) }
}

pub const PAINT_SYMM_AXIS_ALL: ePaintSymmetryFlags = ePaintSymmetryFlags::from_bits(ePaintSymmetryFlags::PAINT_SYMM_X.bits() | ePaintSymmetryFlags::PAINT_SYMM_Y.bits() | ePaintSymmetryFlags::PAINT_SYMM_Z.bits());

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct PaintCurveVisibilityFlags(pub i32);
#[allow(non_upper_case_globals)]
impl PaintCurveVisibilityFlags {
    pub const PAINT_CURVE_SHOW_STRENGTH: Self = Self(1);
    pub const PAINT_CURVE_SHOW_SIZE: Self = Self(2);
    pub const PAINT_CURVE_SHOW_JITTER: Self = Self(4);
    pub const PAINT_CURVE_SHOW_HARDNESS: Self = Self(8);
    pub const PAINT_CURVE_SHOW_AUTO_SMOOTH: Self = Self(16);
    pub const PAINT_CURVE_SHOW_SPACING: Self = Self(32);
    pub const PAINT_CURVE_SHOW_PLANE_OFFSET: Self = Self(64);
    pub const PAINT_CURVE_SHOW_AREA_RADIUS: Self = Self(128);
    pub const PAINT_CURVE_SHOW_FLOW: Self = Self(256);
    pub const PAINT_CURVE_SHOW_WET_MIX: Self = Self(512);
    pub const PAINT_CURVE_SHOW_WET_PERSISTENCE: Self = Self(1024);
    pub const PAINT_CURVE_SHOW_DENSITY: Self = Self(2048);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for PaintCurveVisibilityFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for PaintCurveVisibilityFlags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for PaintCurveVisibilityFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for PaintCurveVisibilityFlags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for PaintCurveVisibilityFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for PaintCurveVisibilityFlags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for PaintCurveVisibilityFlags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for PaintCurveVisibilityFlags {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eScenePassType(pub u32);
#[allow(non_upper_case_globals)]
impl eScenePassType {
    pub const SCE_PASS_COMBINED: Self = Self(1);
    pub const SCE_PASS_DEPTH: Self = Self(2);
    pub const SCE_PASS_UNUSED_1: Self = Self(4);
    pub const SCE_PASS_UNUSED_2: Self = Self(8);
    pub const SCE_PASS_UNUSED_3: Self = Self(16);
    pub const SCE_PASS_SHADOW: Self = Self(32);
    pub const SCE_PASS_AO: Self = Self(64);
    pub const SCE_PASS_POSITION: Self = Self(128);
    pub const SCE_PASS_NORMAL: Self = Self(256);
    pub const SCE_PASS_VECTOR: Self = Self(512);
    pub const SCE_PASS_UNUSED_5: Self = Self(1024);
    pub const SCE_PASS_INDEXOB: Self = Self(2048);
    pub const SCE_PASS_UV: Self = Self(4096);
    pub const SCE_PASS_UNUSED_6: Self = Self(8192);
    pub const SCE_PASS_MIST: Self = Self(16384);
    pub const SCE_PASS_UNUSED_7: Self = Self(32768);
    pub const SCE_PASS_EMIT: Self = Self(65536);
    pub const SCE_PASS_ENVIRONMENT: Self = Self(131072);
    pub const SCE_PASS_INDEXMA: Self = Self(262144);
    pub const SCE_PASS_DIFFUSE_DIRECT: Self = Self(524288);
    pub const SCE_PASS_DIFFUSE_INDIRECT: Self = Self(1048576);
    pub const SCE_PASS_DIFFUSE_COLOR: Self = Self(2097152);
    pub const SCE_PASS_GLOSSY_DIRECT: Self = Self(4194304);
    pub const SCE_PASS_GLOSSY_INDIRECT: Self = Self(8388608);
    pub const SCE_PASS_GLOSSY_COLOR: Self = Self(16777216);
    pub const SCE_PASS_TRANSM_DIRECT: Self = Self(33554432);
    pub const SCE_PASS_TRANSM_INDIRECT: Self = Self(67108864);
    pub const SCE_PASS_TRANSM_COLOR: Self = Self(134217728);
    pub const SCE_PASS_SUBSURFACE_DIRECT: Self = Self(268435456);
    pub const SCE_PASS_SUBSURFACE_INDIRECT: Self = Self(536870912);
    pub const SCE_PASS_SUBSURFACE_COLOR: Self = Self(1073741824);
    pub const SCE_PASS_ROUGHNESS: Self = Self(2147483648);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eScenePassType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eScenePassType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eScenePassType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eScenePassType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eScenePassType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eScenePassType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eScenePassType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for eScenePassType {
    fn from(bits: u32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSceneLayer_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eSceneLayer_Flag {
    pub const SCE_LAY_SOLID: Self = Self(1);
    pub const SCE_LAY_UNUSED_1: Self = Self(2);
    pub const SCE_LAY_UNUSED_2: Self = Self(4);
    pub const SCE_LAY_UNUSED_3: Self = Self(8);
    pub const SCE_LAY_SKY: Self = Self(16);
    pub const SCE_LAY_STRAND: Self = Self(32);
    pub const SCE_LAY_FRS: Self = Self(64);
    pub const SCE_LAY_AO: Self = Self(128);
    pub const SCE_LAY_VOLUMES: Self = Self(256);
    pub const SCE_LAY_MOTION_BLUR: Self = Self(512);
    pub const SCE_LAY_GREASE_PENCIL: Self = Self(1024);
    pub const SCE_LAY_FLAG_DEFAULT: Self = Self(32767);
    pub const SCE_LAY_UNUSED_4: Self = Self(32768);
    pub const SCE_LAY_UNUSED_5: Self = Self(65536);
    pub const SCE_LAY_DISABLE: Self = Self(131072);
    pub const SCE_LAY_UNUSED_6: Self = Self(262144);
    pub const SCE_LAY_UNUSED_7: Self = Self(524288);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSceneLayer_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSceneLayer_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSceneLayer_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSceneLayer_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSceneLayer_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSceneLayer_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSceneLayer_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSceneLayer_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

pub const RE_PASSNAME_DEPRECATED: &str = "Deprecated";

pub const RE_PASSNAME_COMBINED: &str = "Combined";

pub const RE_PASSNAME_DEPTH: &str = "Depth";

pub const RE_PASSNAME_VECTOR: &str = "Vector";

pub const RE_PASSNAME_POSITION: &str = "Position";

pub const RE_PASSNAME_NORMAL: &str = "Normal";

pub const RE_PASSNAME_UV: &str = "UV";

pub const RE_PASSNAME_EMIT: &str = "Emission";

pub const RE_PASSNAME_SHADOW: &str = "Shadow";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSceneView_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eSceneView_Flag {
    pub const SCE_VIEW_DISABLE: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSceneView_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSceneView_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSceneView_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSceneView_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSceneView_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSceneView_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSceneView_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSceneView_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

pub const RE_PASSNAME_AO: &str = "Ambient Occlusion";

pub const RE_PASSNAME_ENVIRONMENT: &str = "Environment";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSceneViews_Format(pub i8);
#[allow(non_upper_case_globals)]
impl eSceneViews_Format {
    pub const SCE_VIEWS_FORMAT_STEREO_3D: Self = Self(0);
    pub const SCE_VIEWS_FORMAT_MULTIVIEW: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSceneViews_Format {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSceneViews_Format {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSceneViews_Format {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSceneViews_Format {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSceneViews_Format {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSceneViews_Format {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSceneViews_Format {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSceneViews_Format {
    fn from(bits: i8) -> Self { Self(bits) }
}

pub const RE_PASSNAME_INDEXOB: &str = "Object Index";

pub const RE_PASSNAME_INDEXMA: &str = "Material Index";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eImageFormat_ViewsFormat(pub i8);
#[allow(non_upper_case_globals)]
impl eImageFormat_ViewsFormat {
    pub const R_IMF_VIEWS_INDIVIDUAL: Self = Self(0);
    pub const R_IMF_VIEWS_STEREO_3D: Self = Self(1);
    pub const R_IMF_VIEWS_MULTIVIEW: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eImageFormat_ViewsFormat {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eImageFormat_ViewsFormat {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eImageFormat_ViewsFormat {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eImageFormat_ViewsFormat {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eImageFormat_ViewsFormat {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eImageFormat_ViewsFormat {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eImageFormat_ViewsFormat {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eImageFormat_ViewsFormat {
    fn from(bits: i8) -> Self { Self(bits) }
}

pub const RE_PASSNAME_MIST: &str = "Mist";

pub const RE_PASSNAME_DIFFUSE_DIRECT: &str = "Diffuse Direct";

pub const RE_PASSNAME_DIFFUSE_INDIRECT: &str = "Diffuse Indirect";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eStereoDisplayMode(pub i8);
#[allow(non_upper_case_globals)]
impl eStereoDisplayMode {
    pub const S3D_DISPLAY_ANAGLYPH: Self = Self(0);
    pub const S3D_DISPLAY_INTERLACE: Self = Self(1);
    pub const S3D_DISPLAY_PAGEFLIP: Self = Self(2);
    pub const S3D_DISPLAY_SIDEBYSIDE: Self = Self(3);
    pub const S3D_DISPLAY_TOPBOTTOM: Self = Self(4);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eStereoDisplayMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eStereoDisplayMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eStereoDisplayMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eStereoDisplayMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eStereoDisplayMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eStereoDisplayMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eStereoDisplayMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eStereoDisplayMode {
    fn from(bits: i8) -> Self { Self(bits) }
}

pub const RE_PASSNAME_DIFFUSE_COLOR: &str = "Diffuse Color";

pub const RE_PASSNAME_GLOSSY_DIRECT: &str = "Glossy Direct";

pub const RE_PASSNAME_GLOSSY_INDIRECT: &str = "Glossy Indirect";

pub const RE_PASSNAME_GLOSSY_COLOR: &str = "Glossy Color";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eStereo3dFlag(pub i16);
#[allow(non_upper_case_globals)]
impl eStereo3dFlag {
    pub const S3D_INTERLACE_SWAP: Self = Self(1);
    pub const S3D_SIDEBYSIDE_CROSSEYED: Self = Self(2);
    pub const S3D_SQUEEZED_FRAME: Self = Self(4);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eStereo3dFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eStereo3dFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eStereo3dFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eStereo3dFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eStereo3dFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eStereo3dFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eStereo3dFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eStereo3dFlag {
    fn from(bits: i16) -> Self { Self(bits) }
}

pub const RE_PASSNAME_TRANSM_DIRECT: &str = "Transmission Direct";

pub const RE_PASSNAME_TRANSM_INDIRECT: &str = "Transmission Indirect";

pub const RE_PASSNAME_TRANSM_COLOR: &str = "Transmission Color";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eStereo3dAnaglyphType(pub i8);
#[allow(non_upper_case_globals)]
impl eStereo3dAnaglyphType {
    pub const S3D_ANAGLYPH_REDCYAN: Self = Self(0);
    pub const S3D_ANAGLYPH_GREENMAGENTA: Self = Self(1);
    pub const S3D_ANAGLYPH_YELLOWBLUE: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eStereo3dAnaglyphType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eStereo3dAnaglyphType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eStereo3dAnaglyphType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eStereo3dAnaglyphType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eStereo3dAnaglyphType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eStereo3dAnaglyphType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eStereo3dAnaglyphType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eStereo3dAnaglyphType {
    fn from(bits: i8) -> Self { Self(bits) }
}

pub const RE_PASSNAME_SUBSURFACE_DIRECT: &str = "Subsurface Direct";

pub const RE_PASSNAME_SUBSURFACE_INDIRECT: &str = "Subsurface Indirect";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eStereo3dInterlaceType(pub i8);
#[allow(non_upper_case_globals)]
impl eStereo3dInterlaceType {
    pub const S3D_INTERLACE_ROW: Self = Self(0);
    pub const S3D_INTERLACE_COLUMN: Self = Self(1);
    pub const S3D_INTERLACE_CHECKERBOARD: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eStereo3dInterlaceType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eStereo3dInterlaceType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eStereo3dInterlaceType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eStereo3dInterlaceType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eStereo3dInterlaceType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eStereo3dInterlaceType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eStereo3dInterlaceType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eStereo3dInterlaceType {
    fn from(bits: i8) -> Self { Self(bits) }
}

pub const RE_PASSNAME_SUBSURFACE_COLOR: &str = "Subsurface Color";

pub const RE_PASSNAME_FREESTYLE: &str = "Freestyle";

pub const RE_PASSNAME_VOLUME_LIGHT: &str = "Volume Direct";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eStereoViews(pub i8);
#[allow(non_upper_case_globals)]
impl eStereoViews {
    pub const STEREO_LEFT_ID: Self = Self(0);
    pub const STEREO_RIGHT_ID: Self = Self(1);
    pub const STEREO_3D_ID: Self = Self(2);
    pub const STEREO_MONO_ID: Self = Self(3);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eStereoViews {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eStereoViews {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eStereoViews {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eStereoViews {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eStereoViews {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eStereoViews {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eStereoViews {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eStereoViews {
    fn from(bits: i8) -> Self { Self(bits) }
}

pub const RE_PASSNAME_TRANSPARENT: &str = "Transparent";

pub const RE_PASSNAME_CRYPTOMATTE_OBJECT: &str = "CryptoObject";

pub const RE_PASSNAME_CRYPTOMATTE_ASSET: &str = "CryptoAsset";

pub const RE_PASSNAME_CRYPTOMATTE_MATERIAL: &str = "CryptoMaterial";

pub const RE_PASSNAME_GREASE_PENCIL: &str = "Grease Pencil";

pub const RE_PASSNAME_DENOISING_DEPTH: &str = "Denoising Depth";

pub const RE_PASSNAME_DENOISING_NORMAL: &str = "Denoising Normal";

pub const RE_PASSNAME_DENOISING_ROUGHNESS: &str = "Denoising Roughness";

pub const RE_PASSNAME_DENOISING_DIFFUSE_ALBEDO: &str = "Denoising Diffuse Albedo";

pub const RE_PASSNAME_DENOISING_SPECULAR_ALBEDO: &str = "Denoising Specular Albedo";


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dna_defaults_and_values() {
        assert_eq!(eVGroupSelect::WT_VGROUP_ALL.0, 0);
        assert_eq!(eVGroupSelect::WT_VGROUP_BONE_DEFORM_OFF.0, 4);
        assert_eq!(core::mem::size_of::<eVGroupSelect>(), core::mem::size_of::<i8>());
        assert_eq!(eSeqImageFitMethod::SEQ_SCALE_TO_FIT.0, 0);
        assert_eq!(eSeqImageFitMethod::SEQ_USE_ORIGINAL_SIZE.0, 3);
        assert_eq!(core::mem::size_of::<eSeqImageFitMethod>(), core::mem::size_of::<i32>());
        assert_eq!(ePaintSymmetryFlags::PAINT_SYMM_NONE.0, 0);
        assert_eq!(ePaintSymmetryFlags::PAINT_TILE_Z.0, 64);
        assert_eq!(core::mem::size_of::<ePaintSymmetryFlags>(), core::mem::size_of::<i32>());
        assert_eq!(eUnifiedPaintSettingsFlags::UNIFIED_PAINT_SIZE_DEPRECATED.0, 1);
        assert_eq!(eUnifiedPaintSettingsFlags::UNIFIED_PAINT_COLOR_JITTER.0, 256);
        assert_eq!(core::mem::size_of::<eUnifiedPaintSettingsFlags>(), core::mem::size_of::<i32>());
        assert_eq!(PaintCurveVisibilityFlags::PAINT_CURVE_SHOW_STRENGTH.0, 1);
        assert_eq!(PaintCurveVisibilityFlags::PAINT_CURVE_SHOW_DENSITY.0, 2048);
        assert_eq!(core::mem::size_of::<PaintCurveVisibilityFlags>(), core::mem::size_of::<i32>());
        assert_eq!(eScenePassType::SCE_PASS_COMBINED.0, 1);
        assert_eq!(eScenePassType::SCE_PASS_ROUGHNESS.0, 2147483648);
        assert_eq!(core::mem::size_of::<eScenePassType>(), core::mem::size_of::<u32>());
        assert_eq!(eSceneLayer_Flag::SCE_LAY_SOLID.0, 1);
        assert_eq!(eSceneLayer_Flag::SCE_LAY_UNUSED_7.0, 524288);
        assert_eq!(core::mem::size_of::<eSceneLayer_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eSceneView_Flag::SCE_VIEW_DISABLE.0, 1);
        assert_eq!(core::mem::size_of::<eSceneView_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eSceneViews_Format::SCE_VIEWS_FORMAT_STEREO_3D.0, 0);
        assert_eq!(eSceneViews_Format::SCE_VIEWS_FORMAT_MULTIVIEW.0, 1);
        assert_eq!(core::mem::size_of::<eSceneViews_Format>(), core::mem::size_of::<i8>());
        assert_eq!(eImageFormat_ViewsFormat::R_IMF_VIEWS_INDIVIDUAL.0, 0);
        assert_eq!(eImageFormat_ViewsFormat::R_IMF_VIEWS_MULTIVIEW.0, 2);
        assert_eq!(core::mem::size_of::<eImageFormat_ViewsFormat>(), core::mem::size_of::<i8>());
        assert_eq!(eStereoDisplayMode::S3D_DISPLAY_ANAGLYPH.0, 0);
        assert_eq!(eStereoDisplayMode::S3D_DISPLAY_TOPBOTTOM.0, 4);
        assert_eq!(core::mem::size_of::<eStereoDisplayMode>(), core::mem::size_of::<i8>());
        assert_eq!(eStereo3dFlag::S3D_INTERLACE_SWAP.0, 1);
        assert_eq!(eStereo3dFlag::S3D_SQUEEZED_FRAME.0, 4);
        assert_eq!(core::mem::size_of::<eStereo3dFlag>(), core::mem::size_of::<i16>());
        assert_eq!(eStereo3dAnaglyphType::S3D_ANAGLYPH_REDCYAN.0, 0);
        assert_eq!(eStereo3dAnaglyphType::S3D_ANAGLYPH_YELLOWBLUE.0, 2);
        assert_eq!(core::mem::size_of::<eStereo3dAnaglyphType>(), core::mem::size_of::<i8>());
        assert_eq!(eStereo3dInterlaceType::S3D_INTERLACE_ROW.0, 0);
        assert_eq!(eStereo3dInterlaceType::S3D_INTERLACE_CHECKERBOARD.0, 2);
        assert_eq!(core::mem::size_of::<eStereo3dInterlaceType>(), core::mem::size_of::<i8>());
        assert_eq!(eStereoViews::STEREO_LEFT_ID.0, 0);
        assert_eq!(eStereoViews::STEREO_MONO_ID.0, 3);
        assert_eq!(core::mem::size_of::<eStereoViews>(), core::mem::size_of::<i8>());

        assert_eq!(
            PAINT_SYMM_AXIS_ALL,
            ePaintSymmetryFlags::PAINT_SYMM_X
                | ePaintSymmetryFlags::PAINT_SYMM_Y
                | ePaintSymmetryFlags::PAINT_SYMM_Z
        );
        let mut flags = ePaintSymmetryFlags::PAINT_SYMM_NONE;
        assert_eq!(flags.increment(), ePaintSymmetryFlags::PAINT_SYMM_X);
    }
}
