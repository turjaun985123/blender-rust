// Rust port of Blender's `source/blender/makesdna/DNA_scene_types.h` (DNA data definitions).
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
pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_scene_types.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 3114;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: function-like macro BASE_VISIBLE (depends on code outside this header)";


// ---------------------------------------------------------------------
// Neighbour types (duplicated/opaque for self-containment)

/// Doubly-linked list head, duplicated from `DNA_listBase.h`.
/// Written to .blend files as two pointers; never change this layout.
#[derive(Copy, Debug, Hash)]
#[repr(C)]
pub struct ListBase {
    pub first_: *mut core::ffi::c_void,
    pub last_: *mut core::ffi::c_void,
}

impl Default for ListBase {
    fn default() -> Self {
        Self { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() }
    }
}

/// Typed list head; layout-identical to `ListBase` (two pointers).
#[derive(Debug, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ListBaseT<T> {
    pub first_: *mut T,
    pub last_: *mut T,
}

impl<T> ListBaseT<T> {
    pub const EMPTY: Self = Self {
        first_: core::ptr::null_mut(),
        last_: core::ptr::null_mut(),
    };

    pub fn is_empty(&self) -> bool {
        self.first_.is_null()
    }

    pub fn is_single(&self) -> bool {
        !self.first_.is_null() && self.last_ == self.first_
    }

    pub fn clear_no_delete(&mut self) {
        self.first_ = core::ptr::null_mut();
        self.last_ = core::ptr::null_mut();
    }

    pub fn first(&self) -> *mut T {
        self.first_
    }

    pub fn last(&self) -> *mut T {
        self.last_
    }
}

impl<T> Default for ListBaseT<T> {
    fn default() -> Self {
        Self::EMPTY
    }
}

// Manual impls without a `T: Copy` bound: the head is just two raw
// pointers, and list element types are often themselves non-Copy or
// contain a ListBaseT of their own type.
impl<T> Clone for ListBaseT<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for ListBaseT<T> {}

/// Build a fixed-size DNA char buffer from a byte string, zero-padded.
pub const fn dna_char_array<const N: usize>(bytes: &[u8]) -> [i8; N] {
    let mut out = [0i8; N];
    let mut i = 0;
    while i < bytes.len() && i < N {
        out[i] = bytes[i] as i8;
        i += 1;
    }
    out
}

/// Neighbour type duplicated from `DNA_ID_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ID_Type(pub u16);
#[allow(non_upper_case_globals)]
impl ID_Type {
    pub const ID_SCE: Self = Self(17235);
    pub const ID_LI: Self = Self(18764);
    pub const ID_OB: Self = Self(16975);
    pub const ID_ME: Self = Self(17741);
    pub const ID_CU_LEGACY: Self = Self(21827);
    pub const ID_MB: Self = Self(16973);
    pub const ID_MA: Self = Self(16717);
    pub const ID_TE: Self = Self(17748);
    pub const ID_IM: Self = Self(19785);
    pub const ID_LT: Self = Self(21580);
    pub const ID_LA: Self = Self(16716);
    pub const ID_CA: Self = Self(16707);
    pub const ID_KE: Self = Self(17739);
    pub const ID_WO: Self = Self(20311);
    pub const ID_SCR: Self = Self(21075);
    pub const ID_VF: Self = Self(18006);
    pub const ID_TXT: Self = Self(22612);
    pub const ID_SPK: Self = Self(19283);
    pub const ID_SO: Self = Self(20307);
    pub const ID_GR: Self = Self(21063);
    pub const ID_AR: Self = Self(21057);
    pub const ID_AC: Self = Self(17217);
    pub const ID_NT: Self = Self(21582);
    pub const ID_BR: Self = Self(21058);
    pub const ID_PA: Self = Self(16720);
    pub const ID_GD_LEGACY: Self = Self(17479);
    pub const ID_WM: Self = Self(19799);
    pub const ID_MC: Self = Self(17229);
    pub const ID_MSK: Self = Self(21325);
    pub const ID_LS: Self = Self(21324);
    pub const ID_PAL: Self = Self(19536);
    pub const ID_PC: Self = Self(17232);
    pub const ID_CF: Self = Self(17987);
    pub const ID_WS: Self = Self(21335);
    pub const ID_LP: Self = Self(20556);
    pub const ID_CV: Self = Self(22083);
    pub const ID_PT: Self = Self(21584);
    pub const ID_VO: Self = Self(20310);
    pub const ID_GP: Self = Self(20551);
    pub const ID_OV: Self = Self(22095);
    pub const fn bits(self) -> u16 { self.0 }
    pub const fn from_bits(bits: u16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ID_Type {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ID_Type {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ID_Type {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ID_Type {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ID_Type {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ID_Type {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ID_Type {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u16> for ID_Type {
    fn from(bits: u16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_image_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ImColorMode(pub i8);
#[allow(non_upper_case_globals)]
impl ImColorMode {
    pub const BW: Self = Self(8);
    pub const BW_A: Self = Self(16);
    pub const RGB: Self = Self(24);
    pub const RGBA: Self = Self(32);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ImColorMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ImColorMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ImColorMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ImColorMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ImColorMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ImColorMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ImColorMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for ImColorMode {
    fn from(bits: i8) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_object_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ObjectType(pub i16);
#[allow(non_upper_case_globals)]
impl ObjectType {
    pub const OB_EMPTY: Self = Self(0);
    pub const OB_MESH: Self = Self(1);
    pub const OB_CURVES_LEGACY: Self = Self(2);
    pub const OB_SURF: Self = Self(3);
    pub const OB_FONT: Self = Self(4);
    pub const OB_MBALL: Self = Self(5);
    pub const OB_LAMP: Self = Self(10);
    pub const OB_CAMERA: Self = Self(11);
    pub const OB_SPEAKER: Self = Self(12);
    pub const OB_LIGHTPROBE: Self = Self(13);
    pub const OB_LATTICE: Self = Self(22);
    pub const OB_ARMATURE: Self = Self(25);
    pub const OB_GPENCIL_LEGACY: Self = Self(26);
    pub const OB_CURVES: Self = Self(27);
    pub const OB_POINTCLOUD: Self = Self(28);
    pub const OB_VOLUME: Self = Self(29);
    pub const OB_GREASE_PENCIL: Self = Self(30);
    pub const OB_TYPE_MAX: Self = Self(31);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ObjectType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ObjectType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ObjectType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ObjectType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ObjectType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ObjectType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ObjectType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for ObjectType {
    fn from(bits: i16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_scene_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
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

/// Neighbour type duplicated from `DNA_view3d_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct View3DShadingUseCompositor(pub i8);
#[allow(non_upper_case_globals)]
impl View3DShadingUseCompositor {
    pub const V3D_SHADING_USE_COMPOSITOR_DISABLED: Self = Self(0);
    pub const V3D_SHADING_USE_COMPOSITOR_CAMERA: Self = Self(1);
    pub const V3D_SHADING_USE_COMPOSITOR_ALWAYS: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for View3DShadingUseCompositor {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for View3DShadingUseCompositor {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for View3DShadingUseCompositor {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for View3DShadingUseCompositor {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for View3DShadingUseCompositor {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for View3DShadingUseCompositor {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for View3DShadingUseCompositor {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for View3DShadingUseCompositor {
    fn from(bits: i8) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_userdef_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eAutokey_Mode(pub i16);
#[allow(non_upper_case_globals)]
impl eAutokey_Mode {
    pub const AUTOKEY_ON: Self = Self(1);
    pub const AUTOKEY_MODE_NORMAL: Self = Self(3);
    pub const AUTOKEY_MODE_EDITKEYS: Self = Self(5);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eAutokey_Mode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eAutokey_Mode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eAutokey_Mode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eAutokey_Mode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eAutokey_Mode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eAutokey_Mode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eAutokey_Mode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eAutokey_Mode {
    fn from(bits: i16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_brush_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eAutomasking_flag(pub i32);
#[allow(non_upper_case_globals)]
impl eAutomasking_flag {
    pub const BRUSH_AUTOMASKING_TOPOLOGY: Self = Self(1);
    pub const BRUSH_AUTOMASKING_FACE_SETS: Self = Self(2);
    pub const BRUSH_AUTOMASKING_BOUNDARY_EDGES: Self = Self(4);
    pub const BRUSH_AUTOMASKING_BOUNDARY_FACE_SETS: Self = Self(8);
    pub const BRUSH_AUTOMASKING_CAVITY_NORMAL: Self = Self(16);
    pub const BRUSH_AUTOMASKING_CAVITY_INVERTED: Self = Self(32);
    pub const BRUSH_AUTOMASKING_CAVITY_ALL: Self = Self(48);
    pub const BRUSH_AUTOMASKING_CAVITY_USE_CURVE: Self = Self(64);
    pub const BRUSH_AUTOMASKING_BRUSH_NORMAL: Self = Self(256);
    pub const BRUSH_AUTOMASKING_VIEW_NORMAL: Self = Self(512);
    pub const BRUSH_AUTOMASKING_VIEW_OCCLUSION: Self = Self(1024);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eAutomasking_flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eAutomasking_flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eAutomasking_flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eAutomasking_flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eAutomasking_flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eAutomasking_flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eAutomasking_flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eAutomasking_flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_layer_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eBase_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eBase_Flag {
    pub const BASE_SELECTED: Self = Self(1);
    pub const BASE_HIDDEN: Self = Self(256);
    pub const BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT: Self = Self(2);
    pub const BASE_SELECTABLE: Self = Self(4);
    pub const BASE_FROM_DUPLI: Self = Self(8);
    pub const BASE_ENABLED_AND_VISIBLE_IN_DEFAULT_VIEWPORT: Self = Self(16);
    pub const BASE_FROM_SET: Self = Self(32);
    pub const BASE_ENABLED_VIEWPORT: Self = Self(64);
    pub const BASE_ENABLED_RENDER: Self = Self(128);
    pub const BASE_HOLDOUT: Self = Self(1024);
    pub const BASE_INDIRECT_ONLY: Self = Self(2048);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eBase_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eBase_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eBase_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eBase_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eBase_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eBase_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eBase_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eBase_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_color_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eColorManageDisplay_Emulation(pub i8);
#[allow(non_upper_case_globals)]
impl eColorManageDisplay_Emulation {
    pub const COLORMANAGE_DISPLAY_EMULATION_AUTO: Self = Self(0);
    pub const COLORMANAGE_DISPLAY_EMULATION_OFF: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eColorManageDisplay_Emulation {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eColorManageDisplay_Emulation {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eColorManageDisplay_Emulation {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eColorManageDisplay_Emulation {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eColorManageDisplay_Emulation {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eColorManageDisplay_Emulation {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eColorManageDisplay_Emulation {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eColorManageDisplay_Emulation {
    fn from(bits: i8) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_color_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eColorManageView_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eColorManageView_Flag {
    pub const COLORMANAGE_VIEW_USE_CURVES: Self = Self(1);
    pub const COLORMANAGE_VIEW_USE_DEPRECATED: Self = Self(2);
    pub const COLORMANAGE_VIEW_USE_WHITE_BALANCE: Self = Self(4);
    pub const COLORMANAGE_VIEW_ONLY_VIEW_LOOK: Self = Self(8);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eColorManageView_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eColorManageView_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eColorManageView_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eColorManageView_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eColorManageView_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eColorManageView_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eColorManageView_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eColorManageView_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_color_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eCurveMapPoint_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eCurveMapPoint_Flag {
    pub const CUMA_SELECT: Self = Self(1);
    pub const CUMA_HANDLE_VECTOR: Self = Self(2);
    pub const CUMA_HANDLE_AUTO_ANIM: Self = Self(4);
    pub const CUMA_REMOVE: Self = Self(8);
    pub const CUMA_ACTIVE: Self = Self(16);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eCurveMapPoint_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eCurveMapPoint_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eCurveMapPoint_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eCurveMapPoint_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eCurveMapPoint_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eCurveMapPoint_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eCurveMapPoint_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eCurveMapPoint_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_color_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eCurveMappingFlags(pub i32);
#[allow(non_upper_case_globals)]
impl eCurveMappingFlags {
    pub const CUMA_DO_CLIP: Self = Self(1);
    pub const CUMA_PREMULLED: Self = Self(2);
    pub const CUMA_DRAW_CFRA: Self = Self(4);
    pub const CUMA_DRAW_SAMPLE: Self = Self(8);
    pub const CUMA_EXTEND_EXTRAPOLATE: Self = Self(16);
    pub const CUMA_USE_WRAPPING: Self = Self(32);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eCurveMappingFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eCurveMappingFlags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eCurveMappingFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eCurveMappingFlags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eCurveMappingFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eCurveMappingFlags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eCurveMappingFlags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eCurveMappingFlags {
    fn from(bits: i32) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_color_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eCurveMappingPreset(pub i32);
#[allow(non_upper_case_globals)]
impl eCurveMappingPreset {
    pub const CURVE_PRESET_LINE: Self = Self(0);
    pub const CURVE_PRESET_SHARP: Self = Self(1);
    pub const CURVE_PRESET_SMOOTH: Self = Self(2);
    pub const CURVE_PRESET_MAX: Self = Self(3);
    pub const CURVE_PRESET_MID8: Self = Self(4);
    pub const CURVE_PRESET_ROUND: Self = Self(5);
    pub const CURVE_PRESET_ROOT: Self = Self(6);
    pub const CURVE_PRESET_GAUSS: Self = Self(7);
    pub const CURVE_PRESET_BELL: Self = Self(8);
    pub const CURVE_PRESET_CONSTANT_MEDIAN: Self = Self(9);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eCurveMappingPreset {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eCurveMappingPreset {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eCurveMappingPreset {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eCurveMappingPreset {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eCurveMappingPreset {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eCurveMappingPreset {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eCurveMappingPreset {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eCurveMappingPreset {
    fn from(bits: i32) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_color_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eCurveMappingTone(pub i16);
#[allow(non_upper_case_globals)]
impl eCurveMappingTone {
    pub const CURVE_TONE_STANDARD: Self = Self(0);
    pub const CURVE_TONE_FILMLIKE: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eCurveMappingTone {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eCurveMappingTone {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eCurveMappingTone {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eCurveMappingTone {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eCurveMappingTone {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eCurveMappingTone {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eCurveMappingTone {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eCurveMappingTone {
    fn from(bits: i16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_object_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eDrawType(pub i8);
#[allow(non_upper_case_globals)]
impl eDrawType {
    pub const OB_BOUNDBOX: Self = Self(1);
    pub const OB_WIRE: Self = Self(2);
    pub const OB_SOLID: Self = Self(3);
    pub const OB_MATERIAL: Self = Self(4);
    pub const OB_TEXTURE: Self = Self(5);
    pub const OB_RENDER: Self = Self(6);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eDrawType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eDrawType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eDrawType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eDrawType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eDrawType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eDrawType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eDrawType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eDrawType {
    fn from(bits: i8) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_freestyle_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFreestyleConfig_Flags(pub i32);
#[allow(non_upper_case_globals)]
impl eFreestyleConfig_Flags {
    pub const FREESTYLE_SUGGESTIVE_CONTOURS_FLAG: Self = Self(1);
    pub const FREESTYLE_RIDGES_AND_VALLEYS_FLAG: Self = Self(2);
    pub const FREESTYLE_MATERIAL_BOUNDARIES_FLAG: Self = Self(4);
    pub const FREESTYLE_FACE_SMOOTHNESS_FLAG: Self = Self(8);
    pub const FREESTYLE_CULLING: Self = Self(32);
    pub const FREESTYLE_VIEW_MAP_CACHE: Self = Self(64);
    pub const FREESTYLE_AS_RENDER_PASS: Self = Self(128);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFreestyleConfig_Flags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFreestyleConfig_Flags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFreestyleConfig_Flags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFreestyleConfig_Flags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFreestyleConfig_Flags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFreestyleConfig_Flags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFreestyleConfig_Flags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eFreestyleConfig_Flags {
    fn from(bits: i32) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_freestyle_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFreestyleControl_Mode(pub i32);
#[allow(non_upper_case_globals)]
impl eFreestyleControl_Mode {
    pub const FREESTYLE_CONTROL_SCRIPT_MODE: Self = Self(1);
    pub const FREESTYLE_CONTROL_EDITOR_MODE: Self = Self(2);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFreestyleControl_Mode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFreestyleControl_Mode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFreestyleControl_Mode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFreestyleControl_Mode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFreestyleControl_Mode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFreestyleControl_Mode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFreestyleControl_Mode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eFreestyleControl_Mode {
    fn from(bits: i32) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_scene_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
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

/// Neighbour type duplicated from `DNA_image_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eImageUser_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eImageUser_Flag {
    pub const IMA_ANIM_ALWAYS: Self = Self(1);
    pub const IMA_SHOW_SEQUENCER_SCENE: Self = Self(2);
    pub const IMA_NEED_FRAME_RECALC: Self = Self(8);
    pub const IMA_SHOW_STEREO: Self = Self(16);
    pub const IMA_USER_FRAME_IN_RANGE: Self = Self(1024);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eImageUser_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eImageUser_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eImageUser_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eImageUser_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eImageUser_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eImageUser_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eImageUser_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eImageUser_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_object_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eObjectMode(pub i32);
#[allow(non_upper_case_globals)]
impl eObjectMode {
    pub const OB_MODE_OBJECT: Self = Self(0);
    pub const OB_MODE_EDIT: Self = Self(1);
    pub const OB_MODE_SCULPT: Self = Self(2);
    pub const OB_MODE_VERTEX_PAINT: Self = Self(4);
    pub const OB_MODE_WEIGHT_PAINT: Self = Self(8);
    pub const OB_MODE_TEXTURE_PAINT: Self = Self(16);
    pub const OB_MODE_PARTICLE_EDIT: Self = Self(32);
    pub const OB_MODE_POSE: Self = Self(64);
    pub const OB_MODE_EDIT_GPENCIL_LEGACY: Self = Self(128);
    pub const OB_MODE_PAINT_GREASE_PENCIL: Self = Self(256);
    pub const OB_MODE_SCULPT_GREASE_PENCIL: Self = Self(512);
    pub const OB_MODE_WEIGHT_GREASE_PENCIL: Self = Self(1024);
    pub const OB_MODE_VERTEX_GREASE_PENCIL: Self = Self(2048);
    pub const OB_MODE_SCULPT_CURVES: Self = Self(4096);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eObjectMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eObjectMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eObjectMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eObjectMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eObjectMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eObjectMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eObjectMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eObjectMode {
    fn from(bits: i32) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_scene_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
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

/// Neighbour type duplicated from `DNA_scene_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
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

/// Neighbour type duplicated from `DNA_scene_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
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

/// Neighbour type duplicated from `DNA_scene_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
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

/// Neighbour type duplicated from `DNA_scene_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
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

/// Neighbour type duplicated from `DNA_scene_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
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

/// Neighbour type duplicated from `DNA_scene_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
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

/// Neighbour type duplicated from `DNA_scene_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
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

/// Neighbour type duplicated from `DNA_scene_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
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

/// Neighbour type duplicated from `DNA_scene_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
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

/// Neighbour type duplicated from `DNA_view3d_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eV3DPlaceDepth(pub i8);
#[allow(non_upper_case_globals)]
impl eV3DPlaceDepth {
    pub const V3D_PLACE_DEPTH_SURFACE: Self = Self(0);
    pub const V3D_PLACE_DEPTH_CURSOR_PLANE: Self = Self(1);
    pub const V3D_PLACE_DEPTH_CURSOR_VIEW: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eV3DPlaceDepth {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eV3DPlaceDepth {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eV3DPlaceDepth {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eV3DPlaceDepth {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eV3DPlaceDepth {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eV3DPlaceDepth {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eV3DPlaceDepth {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eV3DPlaceDepth {
    fn from(bits: i8) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_view3d_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eV3DPlaceOrient(pub i8);
#[allow(non_upper_case_globals)]
impl eV3DPlaceOrient {
    pub const V3D_PLACE_ORIENT_SURFACE: Self = Self(0);
    pub const V3D_PLACE_ORIENT_DEFAULT: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eV3DPlaceOrient {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eV3DPlaceOrient {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eV3DPlaceOrient {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eV3DPlaceOrient {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eV3DPlaceOrient {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eV3DPlaceOrient {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eV3DPlaceOrient {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eV3DPlaceOrient {
    fn from(bits: i8) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_view3d_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eV3DShadingBackgroundType(pub i8);
#[allow(non_upper_case_globals)]
impl eV3DShadingBackgroundType {
    pub const V3D_SHADING_BACKGROUND_THEME: Self = Self(0);
    pub const V3D_SHADING_BACKGROUND_WORLD: Self = Self(1);
    pub const V3D_SHADING_BACKGROUND_VIEWPORT: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eV3DShadingBackgroundType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eV3DShadingBackgroundType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eV3DShadingBackgroundType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eV3DShadingBackgroundType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eV3DShadingBackgroundType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eV3DShadingBackgroundType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eV3DShadingBackgroundType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eV3DShadingBackgroundType {
    fn from(bits: i8) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_view3d_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eV3DShadingColorType(pub i8);
#[allow(non_upper_case_globals)]
impl eV3DShadingColorType {
    pub const V3D_SHADING_MATERIAL_COLOR: Self = Self(0);
    pub const V3D_SHADING_RANDOM_COLOR: Self = Self(1);
    pub const V3D_SHADING_SINGLE_COLOR: Self = Self(2);
    pub const V3D_SHADING_TEXTURE_COLOR: Self = Self(3);
    pub const V3D_SHADING_OBJECT_COLOR: Self = Self(4);
    pub const V3D_SHADING_VERTEX_COLOR: Self = Self(5);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eV3DShadingColorType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eV3DShadingColorType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eV3DShadingColorType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eV3DShadingColorType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eV3DShadingColorType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eV3DShadingColorType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eV3DShadingColorType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eV3DShadingColorType {
    fn from(bits: i8) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_view3d_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eV3DShadingLightingMode(pub i8);
#[allow(non_upper_case_globals)]
impl eV3DShadingLightingMode {
    pub const V3D_LIGHTING_FLAT: Self = Self(0);
    pub const V3D_LIGHTING_STUDIO: Self = Self(1);
    pub const V3D_LIGHTING_MATCAP: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eV3DShadingLightingMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eV3DShadingLightingMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eV3DShadingLightingMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eV3DShadingLightingMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eV3DShadingLightingMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eV3DShadingLightingMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eV3DShadingLightingMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eV3DShadingLightingMode {
    fn from(bits: i8) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_scene_enums.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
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

/// Neighbour type duplicated from `DNA_view3d_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eView3DShading_CavityType(pub i8);
#[allow(non_upper_case_globals)]
impl eView3DShading_CavityType {
    pub const V3D_SHADING_CAVITY_SSAO: Self = Self(0);
    pub const V3D_SHADING_CAVITY_CURVATURE: Self = Self(1);
    pub const V3D_SHADING_CAVITY_BOTH: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eView3DShading_CavityType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eView3DShading_CavityType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eView3DShading_CavityType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eView3DShading_CavityType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eView3DShading_CavityType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eView3DShading_CavityType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eView3DShading_CavityType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eView3DShading_CavityType {
    fn from(bits: i8) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_view3d_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eView3DShading_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eView3DShading_Flag {
    pub const V3D_SHADING_OBJECT_OUTLINE: Self = Self(1);
    pub const V3D_SHADING_XRAY: Self = Self(2);
    pub const V3D_SHADING_SHADOW: Self = Self(4);
    pub const V3D_SHADING_SCENE_LIGHTS: Self = Self(8);
    pub const V3D_SHADING_SPECULAR_HIGHLIGHT: Self = Self(16);
    pub const V3D_SHADING_CAVITY: Self = Self(32);
    pub const V3D_SHADING_MATCAP_FLIP_X: Self = Self(64);
    pub const V3D_SHADING_SCENE_WORLD: Self = Self(128);
    pub const V3D_SHADING_XRAY_WIREFRAME: Self = Self(256);
    pub const V3D_SHADING_WORLD_ORIENTATION: Self = Self(512);
    pub const V3D_SHADING_BACKFACE_CULLING: Self = Self(1024);
    pub const V3D_SHADING_DEPTH_OF_FIELD: Self = Self(2048);
    pub const V3D_SHADING_SCENE_LIGHTS_RENDER: Self = Self(4096);
    pub const V3D_SHADING_SCENE_WORLD_RENDER: Self = Self(8192);
    pub const V3D_SHADING_STUDIOLIGHT_VIEW_ROTATION: Self = Self(16384);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eView3DShading_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eView3DShading_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eView3DShading_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eView3DShading_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eView3DShading_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eView3DShading_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eView3DShading_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eView3DShading_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_screen_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct uiPanelDataExpansion(pub u16);
#[allow(non_upper_case_globals)]
impl uiPanelDataExpansion {
    pub const UI_PANEL_DATA_EXPAND_ROOT: Self = Self(1);
    pub const UI_SUBPANEL_DATA_EXPAND_1: Self = Self(2);
    pub const UI_SUBPANEL_DATA_EXPAND_2: Self = Self(4);
    pub const UI_SUBPANEL_DATA_EXPAND_3: Self = Self(8);
    pub const UI_SUBPANEL_DATA_EXPAND_4: Self = Self(16);
    pub const UI_SUBPANEL_DATA_EXPAND_5: Self = Self(32);
    pub const UI_SUBPANEL_DATA_EXPAND_6: Self = Self(64);
    pub const UI_SUBPANEL_DATA_EXPAND_7: Self = Self(128);
    pub const UI_SUBPANEL_DATA_EXPAND_8: Self = Self(256);
    pub const UI_SUBPANEL_DATA_EXPAND_9: Self = Self(512);
    pub const UI_SUBPANEL_DATA_EXPAND_10: Self = Self(1024);
    pub const UI_SUBPANEL_DATA_EXPAND_11: Self = Self(2048);
    pub const UI_SUBPANEL_DATA_EXPAND_12: Self = Self(4096);
    pub const UI_SUBPANEL_DATA_EXPAND_13: Self = Self(8192);
    pub const UI_SUBPANEL_DATA_EXPAND_14: Self = Self(16384);
    pub const UI_SUBPANEL_DATA_EXPAND_15: Self = Self(32768);
    pub const fn bits(self) -> u16 { self.0 }
    pub const fn from_bits(bits: u16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for uiPanelDataExpansion {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for uiPanelDataExpansion {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for uiPanelDataExpansion {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for uiPanelDataExpansion {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for uiPanelDataExpansion {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for uiPanelDataExpansion {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for uiPanelDataExpansion {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u16> for uiPanelDataExpansion {
    fn from(bits: u16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_color_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ColorManagedColorspaceSettings {
    pub name: [i8; 64],
    pub interop_id: [i8; 64],
}
impl Default for ColorManagedColorspaceSettings {
    fn default() -> Self {
        Self {
            name: [0; 64],
            interop_id: [0; 64],
        }
    }
}

/// Neighbour type duplicated from `DNA_color_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ColorManagedDisplaySettings {
    pub display_device: [i8; 64],
    pub emulation: eColorManageDisplay_Emulation,
    pub _pad: [i8; 7],
}
impl Default for ColorManagedDisplaySettings {
    fn default() -> Self {
        Self {
            display_device: [0; 64],
            emulation: Default::default(),
            _pad: Default::default(),
        }
    }
}

/// Neighbour type duplicated from `DNA_color_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Copy, Debug)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ColorManagedViewSettings {
    pub flag: eColorManageView_Flag,
    pub _pad: [i8; 4],
    pub look: [i8; 64],
    pub view_transform: [i8; 64],
    pub exposure: f32,
    pub gamma: f32,
    pub temperature: f32,
    pub tint: f32,
    pub curve_mapping: *mut CurveMapping,
    pub _pad2: *mut core::ffi::c_void,
}
impl Default for ColorManagedViewSettings {
    fn default() -> Self {
        Self {
            flag: Default::default(),
            _pad: Default::default(),
            look: [0; 64],
            view_transform: [0; 64],
            exposure: 0.0,
            gamma: 0.0,
            temperature: 0.0,
            tint: 0.0,
            curve_mapping: core::ptr::null_mut(),
            _pad2: core::ptr::null_mut(),
        }
    }
}

/// Neighbour type duplicated from `DNA_color_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct CurveMap {
    pub totpoint: i16,
    pub flag: i16,
    pub range: f32,
    pub mintable: f32,
    pub maxtable: f32,
    pub ext_in: [f32; 2],
    pub ext_out: [f32; 2],
    pub curve: *mut CurveMapPoint,
    pub table: *mut CurveMapPoint,
    pub premultable: *mut CurveMapPoint,
    pub premul_ext_in: [f32; 2],
    pub premul_ext_out: [f32; 2],
    pub default_handle_type: eCurveMapPoint_Flag,
    pub _pad: [i8; 6],
}
impl CurveMap {
    /// Bitwise shallow copy, mirroring the C++ DNA shallow-copy
    /// constructor: pointer fields are duplicated, not owned twice
    /// in any ownership sense (these are raw non-owning pointers).
    pub fn shallow_copy(&self) -> Self {
        // SAFETY: Self is repr(C) plain data with raw-pointer fields;
        // a bitwise copy is exactly the documented C++ semantics.
        unsafe { core::ptr::read(self) }
    }
}
impl Default for CurveMap {
    fn default() -> Self {
        Self {
            totpoint: 0,
            flag: 0,
            range: 0.0,
            mintable: 0.0,
            maxtable: 0.0,
            ext_in: Default::default(),
            ext_out: Default::default(),
            curve: core::ptr::null_mut(),
            table: core::ptr::null_mut(),
            premultable: core::ptr::null_mut(),
            premul_ext_in: Default::default(),
            premul_ext_out: Default::default(),
            default_handle_type: Default::default(),
            _pad: Default::default(),
        }
    }
}

/// Neighbour type duplicated from `DNA_customdata_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct CustomData_MeshMasks {
    pub vmask: u64,
    pub emask: u64,
    pub fmask: u64,
    pub pmask: u64,
    pub lmask: u64,
}
impl Default for CustomData_MeshMasks {
    fn default() -> Self {
        Self {
            vmask: 0,
            emask: 0,
            fmask: 0,
            pmask: 0,
            lmask: 0,
        }
    }
}

/// Neighbour type duplicated from `DNA_freestyle_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct FreestyleConfig {
    pub modules: ListBaseT<FreestyleModuleConfig>,
    pub mode: eFreestyleControl_Mode,
    pub raycasting_algorithm: i32,
    pub flags: eFreestyleConfig_Flags,
    pub sphere_radius: f32,
    pub dkr_epsilon: f32,
    pub crease_angle: f32,
    pub linesets: ListBaseT<FreestyleLineSet>,
}
impl Default for FreestyleConfig {
    fn default() -> Self {
        Self {
            modules: ListBaseT::EMPTY,
            mode: Default::default(),
            raycasting_algorithm: 0,
            flags: Default::default(),
            sphere_radius: 0.0,
            dkr_epsilon: 0.0,
            crease_angle: 0.0,
            linesets: ListBaseT::EMPTY,
        }
    }
}

/// Neighbour type duplicated from `DNA_ID.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct IDHash {
    pub data: [i8; 16],
}
impl Default for IDHash {
    fn default() -> Self {
        Self {
            data: [0; 16],
        }
    }
}

/// Neighbour type duplicated from `DNA_image_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ImageUser {
    pub layer: i16,
    pub pass: i16,
    pub view: i16,
    pub multi_index: i16,
    pub tile: i32,
    pub frames: i32,
    pub offset: i32,
    pub sfra: i32,
    pub cycl: i8,
    pub _pad1: i8,
    pub flag: eImageUser_Flag,
    pub framenr: i32,
    pub scene: *mut Scene,
    pub multiview_eye: i8,
    pub _pad2: [i8; 7],
}
impl Default for ImageUser {
    fn default() -> Self {
        Self {
            layer: 0,
            pass: 0,
            view: 0,
            multi_index: 0,
            tile: 0,
            frames: 0,
            offset: 0,
            sfra: 0,
            cycl: 0,
            _pad1: 0,
            flag: Default::default(),
            framenr: 0,
            scene: core::ptr::null_mut(),
            multiview_eye: 0,
            _pad2: Default::default(),
        }
    }
}

/// Neighbour type duplicated from `DNA_view3d_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct View3DCursor {
    pub location: [f32; 3],
    pub rotation_quaternion: [f32; 4],
    pub rotation_euler: [f32; 3],
    pub rotation_axis: [f32; 3],
    pub rotation_angle: f32,
    pub rotation_mode: i16,
    pub _pad: [i8; 6],
}
impl Default for View3DCursor {
    fn default() -> Self {
        Self {
            location: Default::default(),
            rotation_quaternion: [1.0, 0.0, 0.0, 0.0],
            rotation_euler: Default::default(),
            rotation_axis: [0.0, 1.0, 0.0],
            rotation_angle: 0.0,
            rotation_mode: 1,
            _pad: Default::default(),
        }
    }
}

/// Neighbour type duplicated from `DNA_view3d_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Copy, Debug)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct View3DShading {
    pub r#type: eDrawType,
    pub prev_type: eDrawType,
    pub prev_type_wire: eDrawType,
    pub color_type: eV3DShadingColorType,
    pub flag: eView3DShading_Flag,
    pub light: eV3DShadingLightingMode,
    pub background_type: eV3DShadingBackgroundType,
    pub cavity_type: eView3DShading_CavityType,
    pub wire_color_type: eV3DShadingColorType,
    pub use_compositor: View3DShadingUseCompositor,
    pub _pad: i8,
    pub studio_light: [i8; 256],
    pub lookdev_light: [i8; 256],
    pub matcap: [i8; 256],
    pub shadow_intensity: f32,
    pub single_color: [f32; 3],
    pub studiolight_rot_z: f32,
    pub studiolight_background: f32,
    pub studiolight_intensity: f32,
    pub studiolight_blur: f32,
    pub object_outline_color: [f32; 3],
    pub xray_alpha: f32,
    pub xray_alpha_wire: f32,
    pub cavity_valley_factor: f32,
    pub cavity_ridge_factor: f32,
    pub background_color: [f32; 3],
    pub curvature_ridge_factor: f32,
    pub curvature_valley_factor: f32,
    pub render_pass: i32,
    pub aov_name: [i8; 64],
    pub prop: *mut IDProperty,
    pub _pad2: *mut core::ffi::c_void,
}
impl Default for View3DShading {
    fn default() -> Self {
        Self {
            r#type: eDrawType::OB_SOLID,
            prev_type: eDrawType::OB_SOLID,
            prev_type_wire: Default::default(),
            color_type: eV3DShadingColorType::V3D_SHADING_MATERIAL_COLOR,
            flag: eView3DShading_Flag::V3D_SHADING_SPECULAR_HIGHLIGHT | eView3DShading_Flag::V3D_SHADING_XRAY_WIREFRAME | eView3DShading_Flag::V3D_SHADING_SCENE_LIGHTS_RENDER | eView3DShading_Flag::V3D_SHADING_SCENE_WORLD_RENDER,
            light: eV3DShadingLightingMode::V3D_LIGHTING_STUDIO,
            background_type: eV3DShadingBackgroundType::V3D_SHADING_BACKGROUND_THEME,
            cavity_type: eView3DShading_CavityType::V3D_SHADING_CAVITY_CURVATURE,
            wire_color_type: eV3DShadingColorType::V3D_SHADING_SINGLE_COLOR,
            use_compositor: View3DShadingUseCompositor::V3D_SHADING_USE_COMPOSITOR_DISABLED,
            _pad: Default::default(),
            studio_light: [0; 256],
            lookdev_light: [0; 256],
            matcap: [0; 256],
            shadow_intensity: 0.5,
            single_color: [0.8, 0.8, 0.8],
            studiolight_rot_z: 0.0,
            studiolight_background: 0.0,
            studiolight_intensity: 1.0,
            studiolight_blur: 0.0,
            object_outline_color: Default::default(),
            xray_alpha: 0.5,
            xray_alpha_wire: 0.5,
            cavity_valley_factor: 1.0,
            cavity_ridge_factor: 1.0,
            background_color: [0.05, 0.05, 0.05],
            curvature_ridge_factor: 1.0,
            curvature_valley_factor: 1.0,
            render_pass: 1,
            aov_name: [0; 64],
            prop: core::ptr::null_mut(),
            _pad2: core::ptr::null_mut(),
        }
    }
}

/// Neighbour type duplicated from `DNA_vec_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct rctf {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}
impl Default for rctf {
    fn default() -> Self {
        Self {
            xmin: Default::default(),
            xmax: Default::default(),
            ymin: Default::default(),
            ymax: Default::default(),
        }
    }
}

/// Neighbour type duplicated from `DNA_color_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct CurveMapping {
    pub flag: eCurveMappingFlags,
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
    pub _pad: [i8; 6],
}
impl CurveMapping {
    /// Bitwise shallow copy, mirroring the C++ DNA shallow-copy
    /// constructor: pointer fields are duplicated, not owned twice
    /// in any ownership sense (these are raw non-owning pointers).
    pub fn shallow_copy(&self) -> Self {
        // SAFETY: Self is repr(C) plain data with raw-pointer fields;
        // a bitwise copy is exactly the documented C++ semantics.
        unsafe { core::ptr::read(self) }
    }
}
impl Default for CurveMapping {
    fn default() -> Self {
        Self {
            flag: Default::default(),
            cur: 0,
            preset: eCurveMappingPreset::CURVE_PRESET_LINE,
            changed_timestamp: 0,
            curr: Default::default(),
            clipr: Default::default(),
            cm: Default::default(),
            black: Default::default(),
            white: Default::default(),
            bwmul: Default::default(),
            sample: Default::default(),
            tone: eCurveMappingTone::CURVE_TONE_STANDARD,
            _pad: Default::default(),
        }
    }
}

/// Neighbour type duplicated from `DNA_ID.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Copy, Debug)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ID {
    pub next: *mut core::ffi::c_void,
    pub prev: *mut core::ffi::c_void,
    pub newid: *mut ID,
    pub lib: *mut Library,
    pub asset_data: *mut AssetMetaData,
    pub name: [i8; 258],
    pub flag: i16,
    pub tag: i32,
    pub us: i32,
    pub icon_id: i32,
    pub recalc: u32,
    pub recalc_up_to_undo_push: u32,
    pub recalc_after_undo_push: u32,
    pub session_uid: u32,
    pub deep_hash: IDHash,
    pub properties: *mut IDProperty,
    pub system_properties: *mut IDProperty,
    pub _pad1: *mut core::ffi::c_void,
    pub override_library: *mut IDOverrideLibrary,
    pub orig_id: *mut ID,
    pub py_instance: *mut core::ffi::c_void,
    pub library_weak_reference: *mut LibraryWeakReference,
    pub runtime: *mut ID_Runtime,
}
impl ID {

    /// Two-letter data-block type code stored in the first bytes of `name`.
    pub fn id_type(&self) -> ID_Type {
        ID_Type(u16::from(self.name[0] as u8) | (u16::from(self.name[1] as u8) << 8))
    }
}
impl Default for ID {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            newid: core::ptr::null_mut(),
            lib: core::ptr::null_mut(),
            asset_data: core::ptr::null_mut(),
            name: [0; 258],
            flag: 0,
            tag: 0,
            us: 0,
            icon_id: 0,
            recalc: 0,
            recalc_up_to_undo_push: 0,
            recalc_after_undo_push: 0,
            session_uid: 0,
            deep_hash: Default::default(),
            properties: core::ptr::null_mut(),
            system_properties: core::ptr::null_mut(),
            _pad1: core::ptr::null_mut(),
            override_library: core::ptr::null_mut(),
            orig_id: core::ptr::null_mut(),
            py_instance: core::ptr::null_mut(),
            library_weak_reference: core::ptr::null_mut(),
            runtime: core::ptr::null_mut(),
        }
    }
}

/// Opaque neighbour type (defined in DNA_anim_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct AnimData {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_asset_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct AssetMetaData {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_asset_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct AssetWeakReference {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_layer_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Base {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_brush_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Brush {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_collection_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Collection {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_color_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct CurveMapPoint {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_curveprofile_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct CurveProfile {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Depsgraph {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct DepsgraphKey {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_dynamic_override_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct DynamicOverride {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_sequence_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Editing {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_freestyle_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct FreestyleLineSet {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_freestyle_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct FreestyleModuleConfig {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_ID.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct IDOverrideLibrary {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_ID.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct IDProperty {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct ID_Runtime {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_image_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Image {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_anim_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct KeyingSet {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_ID.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Library {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_ID.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct LibraryWeakReference {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_material_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Material {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_movieclip_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct MovieClip {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_object_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Object {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct PaintRuntime {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_brush_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Palette {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_ID.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct PreviewImage {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_rigidbody_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct RigidBodyWorld {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct SceneRuntime {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_screen_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct TransformOrientation {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_layer_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct ViewLayer {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_world_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct World {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_gpencil_legacy_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct bGPdata {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_node_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct bNodeTree {
    _opaque: [u8; 0],
}


// ---------------------------------------------------------------------
// Definitions from source/blender/makesdna/DNA_scene_types.h

/// Feature flag defined by the original header.
pub const USE_SETSCENE_CHECK: bool = true;

pub type SceneDepsgraphsMap = std::collections::HashMap<DepsgraphKey, *mut Depsgraph>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFFMpegEncoder(pub i32);
#[allow(non_upper_case_globals)]
impl eFFMpegEncoder {
    pub const FFM_ENCODER_SOFTWARE: Self = Self(0);
    pub const FFM_ENCODER_HARDWARE: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFFMpegEncoder {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFFMpegEncoder {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFFMpegEncoder {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFFMpegEncoder {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFFMpegEncoder {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFFMpegEncoder {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFFMpegEncoder {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eFFMpegEncoder {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFFMpegPreset(pub i32);
#[allow(non_upper_case_globals)]
impl eFFMpegPreset {
    pub const FFM_PRESET_NONE: Self = Self(0);
    pub const FFM_PRESET_ULTRAFAST: Self = Self(1);
    pub const FFM_PRESET_SUPERFAST: Self = Self(2);
    pub const FFM_PRESET_VERYFAST: Self = Self(3);
    pub const FFM_PRESET_FASTER: Self = Self(4);
    pub const FFM_PRESET_FAST: Self = Self(5);
    pub const FFM_PRESET_MEDIUM: Self = Self(6);
    pub const FFM_PRESET_SLOW: Self = Self(7);
    pub const FFM_PRESET_SLOWER: Self = Self(8);
    pub const FFM_PRESET_VERYSLOW: Self = Self(9);
    pub const FFM_PRESET_GOOD: Self = Self(10);
    pub const FFM_PRESET_BEST: Self = Self(11);
    pub const FFM_PRESET_REALTIME: Self = Self(12);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFFMpegPreset {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFFMpegPreset {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFFMpegPreset {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFFMpegPreset {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFFMpegPreset {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFFMpegPreset {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFFMpegPreset {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eFFMpegPreset {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFFMpegCrf(pub i32);
#[allow(non_upper_case_globals)]
impl eFFMpegCrf {
    pub const FFM_CRF_NONE: Self = Self(-1);
    pub const FFM_CRF_LOSSLESS: Self = Self(0);
    pub const FFM_CRF_PERC_LOSSLESS: Self = Self(17);
    pub const FFM_CRF_HIGH: Self = Self(20);
    pub const FFM_CRF_MEDIUM: Self = Self(23);
    pub const FFM_CRF_LOW: Self = Self(26);
    pub const FFM_CRF_VERYLOW: Self = Self(29);
    pub const FFM_CRF_LOWEST: Self = Self(32);
    pub const FFM_CRF_CUSTOM: Self = Self(128);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFFMpegCrf {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFFMpegCrf {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFFMpegCrf {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFFMpegCrf {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFFMpegCrf {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFFMpegCrf {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFFMpegCrf {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eFFMpegCrf {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFFMpegAudioChannels(pub i32);
#[allow(non_upper_case_globals)]
impl eFFMpegAudioChannels {
    pub const FFM_CHANNELS_MONO: Self = Self(1);
    pub const FFM_CHANNELS_STEREO: Self = Self(2);
    pub const FFM_CHANNELS_SURROUND4: Self = Self(4);
    pub const FFM_CHANNELS_SURROUND51: Self = Self(6);
    pub const FFM_CHANNELS_SURROUND71: Self = Self(8);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFFMpegAudioChannels {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFFMpegAudioChannels {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFFMpegAudioChannels {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFFMpegAudioChannels {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFFMpegAudioChannels {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFFMpegAudioChannels {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFFMpegAudioChannels {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eFFMpegAudioChannels {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFFMpegProresProfile(pub i32);
#[allow(non_upper_case_globals)]
impl eFFMpegProresProfile {
    pub const FFM_PRORES_PROFILE_422_PROXY: Self = Self(0);
    pub const FFM_PRORES_PROFILE_422_LT: Self = Self(1);
    pub const FFM_PRORES_PROFILE_422_STD: Self = Self(2);
    pub const FFM_PRORES_PROFILE_422_HQ: Self = Self(3);
    pub const FFM_PRORES_PROFILE_4444: Self = Self(4);
    pub const FFM_PRORES_PROFILE_4444_XQ: Self = Self(5);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFFMpegProresProfile {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFFMpegProresProfile {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFFMpegProresProfile {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFFMpegProresProfile {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFFMpegProresProfile {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFFMpegProresProfile {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFFMpegProresProfile {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eFFMpegProresProfile {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct IMB_Ffmpeg_Codec_ID(pub i32);
#[allow(non_upper_case_globals)]
impl IMB_Ffmpeg_Codec_ID {
    pub const FFMPEG_CODEC_ID_NONE: Self = Self(0);
    pub const FFMPEG_CODEC_ID_MPEG1VIDEO: Self = Self(1);
    pub const FFMPEG_CODEC_ID_MPEG2VIDEO: Self = Self(2);
    pub const FFMPEG_CODEC_ID_MPEG4: Self = Self(12);
    pub const FFMPEG_CODEC_ID_FLV1: Self = Self(21);
    pub const FFMPEG_CODEC_ID_DVVIDEO: Self = Self(24);
    pub const FFMPEG_CODEC_ID_HUFFYUV: Self = Self(25);
    pub const FFMPEG_CODEC_ID_H264: Self = Self(27);
    pub const FFMPEG_CODEC_ID_THEORA: Self = Self(30);
    pub const FFMPEG_CODEC_ID_FFV1: Self = Self(33);
    pub const FFMPEG_CODEC_ID_QTRLE: Self = Self(55);
    pub const FFMPEG_CODEC_ID_PNG: Self = Self(61);
    pub const FFMPEG_CODEC_ID_DNXHD: Self = Self(99);
    pub const FFMPEG_CODEC_ID_VP9: Self = Self(167);
    pub const FFMPEG_CODEC_ID_H265: Self = Self(173);
    pub const FFMPEG_CODEC_ID_AV1: Self = Self(226);
    pub const FFMPEG_CODEC_ID_PRORES: Self = Self(147);
    pub const FFMPEG_CODEC_ID_PCM_S16LE: Self = Self(65536);
    pub const FFMPEG_CODEC_ID_MP2: Self = Self(86016);
    pub const FFMPEG_CODEC_ID_MP3: Self = Self(86017);
    pub const FFMPEG_CODEC_ID_AAC: Self = Self(86018);
    pub const FFMPEG_CODEC_ID_AC3: Self = Self(86019);
    pub const FFMPEG_CODEC_ID_VORBIS: Self = Self(86021);
    pub const FFMPEG_CODEC_ID_FLAC: Self = Self(86028);
    pub const FFMPEG_CODEC_ID_OPUS: Self = Self(86076);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for IMB_Ffmpeg_Codec_ID {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for IMB_Ffmpeg_Codec_ID {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for IMB_Ffmpeg_Codec_ID {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for IMB_Ffmpeg_Codec_ID {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for IMB_Ffmpeg_Codec_ID {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for IMB_Ffmpeg_Codec_ID {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for IMB_Ffmpeg_Codec_ID {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for IMB_Ffmpeg_Codec_ID {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eFFMpegCodec_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eFFMpegCodec_Flag {
    pub const FFMPEG_MULTIPLEX_AUDIO: Self = Self(1);
    pub const FFMPEG_AUTOSPLIT_OUTPUT: Self = Self(2);
    pub const FFMPEG_LOSSLESS_OUTPUT: Self = Self(4);
    pub const FFMPEG_USE_MAX_B_FRAMES: Self = Self(8);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eFFMpegCodec_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eFFMpegCodec_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eFFMpegCodec_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eFFMpegCodec_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eFFMpegCodec_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eFFMpegCodec_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eFFMpegCodec_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eFFMpegCodec_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct FFMpegCodecData {
    pub r#type: i32,
    pub codec: i32,
    pub audio_codec: i32,
    pub video_bitrate: i32,
    pub audio_bitrate: i32,
    pub audio_mixrate: i32,
    pub audio_channels: eFFMpegAudioChannels,
    pub audio_volume: f32,
    pub gop_size: i32,
    pub max_b_frames: i32,
    pub flags: i32,
    pub constant_rate_factor: eFFMpegCrf,
    pub custom_constant_rate_factor: i32,
    pub ffmpeg_preset: eFFMpegPreset,
    pub encoder: eFFMpegEncoder,
    pub ffmpeg_prores_profile: eFFMpegProresProfile,
    pub rc_min_rate: i32,
    pub rc_max_rate: i32,
    pub rc_buffer_size: i32,
    pub mux_packet_size: i32,
    pub mux_rate: i32,
    pub _pad: [i8; 4],
}
impl FFMpegCodecData {

    pub fn codec_id_get(&self) -> IMB_Ffmpeg_Codec_ID {
        IMB_Ffmpeg_Codec_ID(self.codec)
    }
    pub fn audio_codec_id_get(&self) -> IMB_Ffmpeg_Codec_ID {
        IMB_Ffmpeg_Codec_ID(self.audio_codec)
    }
    pub fn codec_id_set(&mut self, codec_id: IMB_Ffmpeg_Codec_ID) {
        self.codec = codec_id.0;
    }
    pub fn audio_codec_id_set(&mut self, codec_id: IMB_Ffmpeg_Codec_ID) {
        self.audio_codec = codec_id.0;
    }
}
impl Default for FFMpegCodecData {
    fn default() -> Self {
        Self {
            r#type: 0,
            codec: 0,
            audio_codec: 0,
            video_bitrate: 0,
            audio_bitrate: 192,
            audio_mixrate: 48000,
            audio_channels: eFFMpegAudioChannels::FFM_CHANNELS_STEREO,
            audio_volume: 1.0,
            gop_size: 0,
            max_b_frames: 0,
            flags: 0,
            constant_rate_factor: eFFMpegCrf::FFM_CRF_LOSSLESS,
            custom_constant_rate_factor: 23,
            ffmpeg_preset: eFFMpegPreset::FFM_PRESET_NONE,
            encoder: eFFMpegEncoder::FFM_ENCODER_SOFTWARE,
            ffmpeg_prores_profile: eFFMpegProresProfile::FFM_PRORES_PROFILE_422_PROXY,
            rc_min_rate: 0,
            rc_max_rate: 0,
            rc_buffer_size: 0,
            mux_packet_size: 0,
            mux_rate: 0,
            _pad: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eAudio_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eAudio_Flag {
    pub const AUDIO_MUTE: Self = Self(1);
    pub const AUDIO_SYNC: Self = Self(2);
    pub const AUDIO_SCRUB: Self = Self(4);
    pub const AUDIO_VOLUME_ANIMATED: Self = Self(8);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eAudio_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eAudio_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eAudio_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eAudio_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eAudio_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eAudio_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eAudio_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eAudio_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct AudioData {
    pub mixrate: i32,
    pub main: f32,
    pub speed_of_sound: f32,
    pub doppler_factor: f32,
    pub distance_model: i32,
    pub flag: i16,
    pub _pad: [i8; 2],
    pub volume: f32,
    pub _pad2: [i8; 4],
}
impl Default for AudioData {
    fn default() -> Self {
        Self {
            mixrate: 0,
            main: 0.0,
            speed_of_sound: 343.3,
            doppler_factor: 1.0,
            distance_model: 2,
            flag: 2,
            _pad: Default::default(),
            volume: 1.0,
            _pad2: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct SceneRenderLayer {
    pub next: *mut SceneRenderLayer,
    pub prev: *mut SceneRenderLayer,
    pub name: [i8; 64],
    pub mat_override: *mut Material,
    pub world_override: *mut World,
    pub lay: u32,
    pub lay_zmask: u32,
    pub lay_exclude: u32,
    pub layflag: eSceneLayer_Flag,
    pub passflag: i32,
    pub pass_xor: i32,
    pub samples: i32,
    pub pass_alpha_threshold: f32,
    pub prop: *mut IDProperty,
    pub freestyleConfig: FreestyleConfig,
}
impl Default for SceneRenderLayer {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            name: [0; 64],
            mat_override: core::ptr::null_mut(),
            world_override: core::ptr::null_mut(),
            lay: 0,
            lay_zmask: 0,
            lay_exclude: 0,
            layflag: Default::default(),
            passflag: 0,
            pass_xor: 0,
            samples: 0,
            pass_alpha_threshold: 0.0,
            prop: core::ptr::null_mut(),
            freestyleConfig: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct SceneRenderView {
    pub next: *mut SceneRenderView,
    pub prev: *mut SceneRenderView,
    pub name: [i8; 64],
    pub suffix: [i8; 64],
    pub viewflag: eSceneView_Flag,
    pub _pad2: [i8; 4],
}
impl Default for SceneRenderView {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            name: [0; 64],
            suffix: [0; 64],
            viewflag: Default::default(),
            _pad2: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct Stereo3dFormat {
    pub flag: eStereo3dFlag,
    pub display_mode: eStereoDisplayMode,
    pub anaglyph_type: eStereo3dAnaglyphType,
    pub interlace_type: eStereo3dInterlaceType,
    pub _pad: [i8; 3],
}
impl Default for Stereo3dFormat {
    fn default() -> Self {
        Self {
            flag: Default::default(),
            display_mode: eStereoDisplayMode::S3D_DISPLAY_ANAGLYPH,
            anaglyph_type: eStereo3dAnaglyphType::S3D_ANAGLYPH_REDCYAN,
            interlace_type: eStereo3dInterlaceType::S3D_INTERLACE_ROW,
            _pad: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct MediaType(pub i8);
#[allow(non_upper_case_globals)]
impl MediaType {
    pub const MEDIA_TYPE_IMAGE: Self = Self(0);
    pub const MEDIA_TYPE_MULTI_LAYER_IMAGE: Self = Self(1);
    pub const MEDIA_TYPE_VIDEO: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for MediaType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for MediaType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for MediaType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for MediaType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for MediaType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for MediaType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for MediaType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for MediaType {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eMediaType_Legacy(pub i8);
#[allow(non_upper_case_globals)]
impl eMediaType_Legacy {
    pub const R_IMF_IMTYPE_TARGA: Self = Self(0);
    pub const R_IMF_IMTYPE_IRIS: Self = Self(1);
    pub const R_IMF_IMTYPE_JPEG90: Self = Self(4);
    pub const R_IMF_IMTYPE_IRIZ: Self = Self(7);
    pub const R_IMF_IMTYPE_RAWTGA: Self = Self(14);
    pub const R_IMF_IMTYPE_PNG: Self = Self(17);
    pub const R_IMF_IMTYPE_BMP: Self = Self(20);
    pub const R_IMF_IMTYPE_RADHDR: Self = Self(21);
    pub const R_IMF_IMTYPE_TIFF: Self = Self(22);
    pub const R_IMF_IMTYPE_OPENEXR: Self = Self(23);
    pub const R_IMF_IMTYPE_FFMPEG: Self = Self(24);
    pub const R_IMF_IMTYPE_CINEON: Self = Self(26);
    pub const R_IMF_IMTYPE_DPX: Self = Self(27);
    pub const R_IMF_IMTYPE_MULTILAYER: Self = Self(28);
    pub const R_IMF_IMTYPE_DDS: Self = Self(29);
    pub const R_IMF_IMTYPE_JP2: Self = Self(30);
    pub const R_IMF_IMTYPE_PSD: Self = Self(34);
    pub const R_IMF_IMTYPE_WEBP: Self = Self(35);
    pub const R_IMF_IMTYPE_AVIF: Self = Self(37);
    pub const R_IMF_IMTYPE_INVALID: Self = Self(-1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eMediaType_Legacy {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eMediaType_Legacy {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eMediaType_Legacy {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eMediaType_Legacy {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eMediaType_Legacy {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eMediaType_Legacy {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eMediaType_Legacy {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eMediaType_Legacy {
    fn from(bits: i8) -> Self { Self(bits) }
}

pub const STEREO_RIGHT_NAME: &str = "right";

pub const STEREO_LEFT_NAME: &str = "left";

pub const STEREO_RIGHT_SUFFIX: &str = "_R";

pub const STEREO_LEFT_SUFFIX: &str = "_L";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eMediaType_Flag(pub i8);
#[allow(non_upper_case_globals)]
impl eMediaType_Flag {
    pub const R_IMF_FLAG_PREVIEW_JPG: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eMediaType_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eMediaType_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eMediaType_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eMediaType_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eMediaType_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eMediaType_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eMediaType_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eMediaType_Flag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eImageFormatDepth(pub i8);
#[allow(non_upper_case_globals)]
impl eImageFormatDepth {
    pub const R_IMF_CHAN_DEPTH_8: Self = Self(2);
    pub const R_IMF_CHAN_DEPTH_10: Self = Self(4);
    pub const R_IMF_CHAN_DEPTH_12: Self = Self(8);
    pub const R_IMF_CHAN_DEPTH_16: Self = Self(16);
    pub const R_IMF_CHAN_DEPTH_32: Self = Self(64);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eImageFormatDepth {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eImageFormatDepth {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eImageFormatDepth {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eImageFormatDepth {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eImageFormatDepth {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eImageFormatDepth {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eImageFormatDepth {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eImageFormatDepth {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eMediaType_ExrCodec(pub i8);
#[allow(non_upper_case_globals)]
impl eMediaType_ExrCodec {
    pub const R_IMF_EXR_CODEC_NONE: Self = Self(0);
    pub const R_IMF_EXR_CODEC_PXR24: Self = Self(1);
    pub const R_IMF_EXR_CODEC_ZIP: Self = Self(2);
    pub const R_IMF_EXR_CODEC_PIZ: Self = Self(3);
    pub const R_IMF_EXR_CODEC_RLE: Self = Self(4);
    pub const R_IMF_EXR_CODEC_ZIPS: Self = Self(5);
    pub const R_IMF_EXR_CODEC_B44: Self = Self(6);
    pub const R_IMF_EXR_CODEC_B44A: Self = Self(7);
    pub const R_IMF_EXR_CODEC_DWAA: Self = Self(8);
    pub const R_IMF_EXR_CODEC_DWAB: Self = Self(9);
    pub const R_IMF_EXR_CODEC_HTJ2K: Self = Self(10);
    pub const R_IMF_EXR_CODEC_MAX: Self = Self(11);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eMediaType_ExrCodec {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eMediaType_ExrCodec {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eMediaType_ExrCodec {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eMediaType_ExrCodec {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eMediaType_ExrCodec {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eMediaType_ExrCodec {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eMediaType_ExrCodec {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eMediaType_ExrCodec {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eMediaType_ExrFlag(pub i8);
#[allow(non_upper_case_globals)]
impl eMediaType_ExrFlag {
    pub const R_IMF_EXR_FLAG_MULTIPART: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eMediaType_ExrFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eMediaType_ExrFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eMediaType_ExrFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eMediaType_ExrFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eMediaType_ExrFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eMediaType_ExrFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eMediaType_ExrFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eMediaType_ExrFlag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eMediaType_Jp2Flag(pub i8);
#[allow(non_upper_case_globals)]
impl eMediaType_Jp2Flag {
    pub const R_IMF_JP2_FLAG_YCC: Self = Self(1);
    pub const R_IMF_JP2_FLAG_CINE_PRESET: Self = Self(2);
    pub const R_IMF_JP2_FLAG_CINE_48: Self = Self(4);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eMediaType_Jp2Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eMediaType_Jp2Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eMediaType_Jp2Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eMediaType_Jp2Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eMediaType_Jp2Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eMediaType_Jp2Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eMediaType_Jp2Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eMediaType_Jp2Flag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eMediaType_Jp2Codec(pub i8);
#[allow(non_upper_case_globals)]
impl eMediaType_Jp2Codec {
    pub const R_IMF_JP2_CODEC_JP2: Self = Self(0);
    pub const R_IMF_JP2_CODEC_J2K: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eMediaType_Jp2Codec {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eMediaType_Jp2Codec {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eMediaType_Jp2Codec {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eMediaType_Jp2Codec {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eMediaType_Jp2Codec {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eMediaType_Jp2Codec {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eMediaType_Jp2Codec {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eMediaType_Jp2Codec {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eMediaType_CineonFlag(pub i8);
#[allow(non_upper_case_globals)]
impl eMediaType_CineonFlag {
    pub const R_IMF_CINEON_FLAG_LOG: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eMediaType_CineonFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eMediaType_CineonFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eMediaType_CineonFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eMediaType_CineonFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eMediaType_CineonFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eMediaType_CineonFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eMediaType_CineonFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eMediaType_CineonFlag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eMediaType_TiffCodec(pub i8);
#[allow(non_upper_case_globals)]
impl eMediaType_TiffCodec {
    pub const R_IMF_TIFF_CODEC_DEFLATE: Self = Self(0);
    pub const R_IMF_TIFF_CODEC_LZW: Self = Self(1);
    pub const R_IMF_TIFF_CODEC_PACKBITS: Self = Self(2);
    pub const R_IMF_TIFF_CODEC_NONE: Self = Self(3);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eMediaType_TiffCodec {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eMediaType_TiffCodec {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eMediaType_TiffCodec {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eMediaType_TiffCodec {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eMediaType_TiffCodec {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eMediaType_TiffCodec {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eMediaType_TiffCodec {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eMediaType_TiffCodec {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eMediaType_ColorManagement(pub i8);
#[allow(non_upper_case_globals)]
impl eMediaType_ColorManagement {
    pub const R_IMF_COLOR_MANAGEMENT_FOLLOW_SCENE: Self = Self(0);
    pub const R_IMF_COLOR_MANAGEMENT_OVERRIDE: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eMediaType_ColorManagement {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eMediaType_ColorManagement {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eMediaType_ColorManagement {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eMediaType_ColorManagement {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eMediaType_ColorManagement {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eMediaType_ColorManagement {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eMediaType_ColorManagement {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eMediaType_ColorManagement {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ImageFormatData {
    pub media_type: MediaType,
    pub imtype: i8,
    pub depth: eImageFormatDepth,
    pub color_mode: ImColorMode,
    pub flag: i8,
    pub quality: i8,
    pub compress: i8,
    pub exr_codec: i8,
    pub exr_flag: i8,
    pub jp2_flag: i8,
    pub jp2_codec: i8,
    pub tiff_codec: i8,
    pub cineon_flag: i8,
    pub _pad: [i8; 3],
    pub cineon_white: i16,
    pub cineon_black: i16,
    pub cineon_gamma: f32,
    pub stereo3d_format: Stereo3dFormat,
    pub views_format: eImageFormat_ViewsFormat,
    pub color_management: i8,
    pub _pad1: [i8; 6],
    pub view_settings: ColorManagedViewSettings,
    pub display_settings: ColorManagedDisplaySettings,
    pub linear_colorspace_settings: ColorManagedColorspaceSettings,
}
impl Default for ImageFormatData {
    fn default() -> Self {
        Self {
            media_type: MediaType::MEDIA_TYPE_IMAGE,
            imtype: 17,
            depth: eImageFormatDepth::R_IMF_CHAN_DEPTH_8,
            color_mode: ImColorMode(32),
            flag: 0,
            quality: 90,
            compress: 15,
            exr_codec: 0,
            exr_flag: 1,
            jp2_flag: 0,
            jp2_codec: 0,
            tiff_codec: 0,
            cineon_flag: 0,
            _pad: Default::default(),
            cineon_white: 0,
            cineon_black: 0,
            cineon_gamma: 0.0,
            stereo3d_format: Default::default(),
            views_format: Default::default(),
            color_management: 0,
            _pad1: Default::default(),
            view_settings: Default::default(),
            display_settings: Default::default(),
            linear_colorspace_settings: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eBakeType(pub i32);
#[allow(non_upper_case_globals)]
impl eBakeType {
    pub const R_BAKE_NORMALS: Self = Self(0);
    pub const R_BAKE_DISPLACEMENT: Self = Self(1);
    pub const R_BAKE_AO: Self = Self(2);
    pub const R_BAKE_VECTOR_DISPLACEMENT: Self = Self(3);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eBakeType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eBakeType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eBakeType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eBakeType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eBakeType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eBakeType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eBakeType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eBakeType {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eBake_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eBake_Flag {
    pub const R_BAKE_CLEAR: Self = Self(1);
    pub const R_BAKE_TO_ACTIVE: Self = Self(4);
    pub const R_BAKE_MULTIRES: Self = Self(16);
    pub const R_BAKE_LORES_MESH: Self = Self(32);
    pub const R_BAKE_CAGE: Self = Self(256);
    pub const R_BAKE_SPLIT_MAT: Self = Self(512);
    pub const R_BAKE_AUTO_NAME: Self = Self(1024);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eBake_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eBake_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eBake_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eBake_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eBake_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eBake_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eBake_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eBake_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eBakeMarginType(pub i8);
#[allow(non_upper_case_globals)]
impl eBakeMarginType {
    pub const R_BAKE_ADJACENT_FACES: Self = Self(0);
    pub const R_BAKE_EXTEND: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eBakeMarginType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eBakeMarginType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eBakeMarginType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eBakeMarginType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eBakeMarginType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eBakeMarginType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eBakeMarginType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eBakeMarginType {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eBakeNormalSwizzle(pub i8);
#[allow(non_upper_case_globals)]
impl eBakeNormalSwizzle {
    pub const R_BAKE_POSX: Self = Self(0);
    pub const R_BAKE_POSY: Self = Self(1);
    pub const R_BAKE_POSZ: Self = Self(2);
    pub const R_BAKE_NEGX: Self = Self(3);
    pub const R_BAKE_NEGY: Self = Self(4);
    pub const R_BAKE_NEGZ: Self = Self(5);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eBakeNormalSwizzle {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eBakeNormalSwizzle {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eBakeNormalSwizzle {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eBakeNormalSwizzle {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eBakeNormalSwizzle {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eBakeNormalSwizzle {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eBakeNormalSwizzle {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eBakeNormalSwizzle {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eBakeTarget(pub i8);
#[allow(non_upper_case_globals)]
impl eBakeTarget {
    pub const R_BAKE_TARGET_IMAGE_TEXTURES: Self = Self(0);
    pub const R_BAKE_TARGET_VERTEX_COLORS: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eBakeTarget {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eBakeTarget {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eBakeTarget {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eBakeTarget {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eBakeTarget {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eBakeTarget {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eBakeTarget {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eBakeTarget {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eBakeSaveMode(pub i8);
#[allow(non_upper_case_globals)]
impl eBakeSaveMode {
    pub const R_BAKE_SAVE_INTERNAL: Self = Self(0);
    pub const R_BAKE_SAVE_EXTERNAL: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eBakeSaveMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eBakeSaveMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eBakeSaveMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eBakeSaveMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eBakeSaveMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eBakeSaveMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eBakeSaveMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eBakeSaveMode {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eBakeViewFrom(pub i8);
#[allow(non_upper_case_globals)]
impl eBakeViewFrom {
    pub const R_BAKE_VIEW_FROM_ABOVE_SURFACE: Self = Self(0);
    pub const R_BAKE_VIEW_FROM_ACTIVE_CAMERA: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eBakeViewFrom {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eBakeViewFrom {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eBakeViewFrom {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eBakeViewFrom {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eBakeViewFrom {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eBakeViewFrom {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eBakeViewFrom {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eBakeViewFrom {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eBakePassFilter(pub i32);
#[allow(non_upper_case_globals)]
impl eBakePassFilter {
    pub const R_BAKE_PASS_FILTER_NONE: Self = Self(0);
    pub const R_BAKE_PASS_FILTER_UNUSED: Self = Self(1);
    pub const R_BAKE_PASS_FILTER_EMIT: Self = Self(2);
    pub const R_BAKE_PASS_FILTER_DIFFUSE: Self = Self(4);
    pub const R_BAKE_PASS_FILTER_GLOSSY: Self = Self(8);
    pub const R_BAKE_PASS_FILTER_TRANSM: Self = Self(16);
    pub const R_BAKE_PASS_FILTER_SUBSURFACE: Self = Self(32);
    pub const R_BAKE_PASS_FILTER_DIRECT: Self = Self(64);
    pub const R_BAKE_PASS_FILTER_INDIRECT: Self = Self(128);
    pub const R_BAKE_PASS_FILTER_COLOR: Self = Self(256);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eBakePassFilter {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eBakePassFilter {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eBakePassFilter {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eBakePassFilter {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eBakePassFilter {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eBakePassFilter {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eBakePassFilter {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eBakePassFilter {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eBakeSpace(pub i8);
#[allow(non_upper_case_globals)]
impl eBakeSpace {
    pub const R_BAKE_SPACE_CAMERA: Self = Self(0);
    pub const R_BAKE_SPACE_WORLD: Self = Self(1);
    pub const R_BAKE_SPACE_OBJECT: Self = Self(2);
    pub const R_BAKE_SPACE_TANGENT: Self = Self(3);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eBakeSpace {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eBakeSpace {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eBakeSpace {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eBakeSpace {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eBakeSpace {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eBakeSpace {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eBakeSpace {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eBakeSpace {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct BakeData {
    pub im_format: ImageFormatData,
    pub filepath: [i8; 1024],
    pub r#type: eBakeType,
    pub width: i16,
    pub height: i16,
    pub margin: i16,
    pub flag: i16,
    pub cage_extrusion: f32,
    pub max_ray_distance: f32,
    pub pass_filter: eBakePassFilter,
    pub normal_swizzle: [i8; 3],
    pub normal_space: eBakeSpace,
    pub displacement_space: eBakeSpace,
    pub target: eBakeTarget,
    pub save_mode: eBakeSaveMode,
    pub margin_type: eBakeMarginType,
    pub view_from: eBakeViewFrom,
    pub _pad: [i8; 7],
    pub cage_object: *mut Object,
}
impl Default for BakeData {
    fn default() -> Self {
        Self {
            im_format: Default::default(),
            filepath: dna_char_array(b"//"),
            r#type: eBakeType::R_BAKE_NORMALS,
            width: 512,
            height: 512,
            margin: 16,
            flag: 1,
            cage_extrusion: 0.0,
            max_ray_distance: 0.0,
            pass_filter: eBakePassFilter(-1),
            normal_swizzle: [0, 1, 2],
            normal_space: eBakeSpace::R_BAKE_SPACE_TANGENT,
            displacement_space: eBakeSpace::R_BAKE_SPACE_OBJECT,
            target: eBakeTarget::R_BAKE_TARGET_IMAGE_TEXTURES,
            save_mode: eBakeSaveMode::R_BAKE_SAVE_INTERNAL,
            margin_type: eBakeMarginType::R_BAKE_ADJACENT_FACES,
            view_from: eBakeViewFrom::R_BAKE_VIEW_FROM_ABOVE_SURFACE,
            _pad: Default::default(),
            cage_object: core::ptr::null_mut(),
        }
    }
}

pub const R_BAKE_PASS_FILTER_ALL: eBakePassFilter = eBakePassFilter(-1);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eQualityOption(pub i16);
#[allow(non_upper_case_globals)]
impl eQualityOption {
    pub const SCE_PERF_HQ_NORMALS: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eQualityOption {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eQualityOption {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eQualityOption {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eQualityOption {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eQualityOption {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eQualityOption {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eQualityOption {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eQualityOption {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eHairType(pub i16);
#[allow(non_upper_case_globals)]
impl eHairType {
    pub const SCE_HAIR_SHAPE_STRAND: Self = Self(0);
    pub const SCE_HAIR_SHAPE_STRIP: Self = Self(1);
    pub const SCE_HAIR_SHAPE_CYLINDER: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eHairType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eHairType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eHairType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eHairType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eHairType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eHairType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eHairType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eHairType {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRender_MotionBlurPosition(pub i32);
#[allow(non_upper_case_globals)]
impl eRender_MotionBlurPosition {
    pub const SCE_MB_CENTER: Self = Self(0);
    pub const SCE_MB_START: Self = Self(1);
    pub const SCE_MB_END: Self = Self(2);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRender_MotionBlurPosition {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRender_MotionBlurPosition {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRender_MotionBlurPosition {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRender_MotionBlurPosition {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRender_MotionBlurPosition {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRender_MotionBlurPosition {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRender_MotionBlurPosition {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eRender_MotionBlurPosition {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eCompositorDevice(pub i32);
#[allow(non_upper_case_globals)]
impl eCompositorDevice {
    pub const SCE_COMPOSITOR_DEVICE_CPU: Self = Self(0);
    pub const SCE_COMPOSITOR_DEVICE_GPU: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eCompositorDevice {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eCompositorDevice {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eCompositorDevice {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eCompositorDevice {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eCompositorDevice {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eCompositorDevice {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eCompositorDevice {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eCompositorDevice {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eCompositorCacheFlags(pub u8);
#[allow(non_upper_case_globals)]
impl eCompositorCacheFlags {
    pub const SCE_COMPOSITOR_CACHE_NONE: Self = Self(0);
    pub const SCE_COMPOSITOR_CACHE_FRAMES: Self = Self(1);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn from_bits(bits: u8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eCompositorCacheFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eCompositorCacheFlags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eCompositorCacheFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eCompositorCacheFlags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eCompositorCacheFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eCompositorCacheFlags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eCompositorCacheFlags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u8> for eCompositorCacheFlags {
    fn from(bits: u8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct CompositorProxyFlags(pub u8);
#[allow(non_upper_case_globals)]
impl CompositorProxyFlags {
    pub const None: Self = Self(0);
    pub const UsePreviewScale: Self = Self(1);
    pub const AdaptToRenderScale: Self = Self(2);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn from_bits(bits: u8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for CompositorProxyFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for CompositorProxyFlags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for CompositorProxyFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for CompositorProxyFlags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for CompositorProxyFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for CompositorProxyFlags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for CompositorProxyFlags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u8> for CompositorProxyFlags {
    fn from(bits: u8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eCompositorPrecision(pub i32);
#[allow(non_upper_case_globals)]
impl eCompositorPrecision {
    pub const SCE_COMPOSITOR_PRECISION_AUTO: Self = Self(0);
    pub const SCE_COMPOSITOR_PRECISION_FULL: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eCompositorPrecision {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eCompositorPrecision {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eCompositorPrecision {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eCompositorPrecision {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eCompositorPrecision {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eCompositorPrecision {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eCompositorPrecision {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eCompositorPrecision {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eCompositorDenoiseDevice(pub i32);
#[allow(non_upper_case_globals)]
impl eCompositorDenoiseDevice {
    pub const SCE_COMPOSITOR_DENOISE_DEVICE_AUTO: Self = Self(0);
    pub const SCE_COMPOSITOR_DENOISE_DEVICE_CPU: Self = Self(1);
    pub const SCE_COMPOSITOR_DENOISE_DEVICE_GPU: Self = Self(2);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eCompositorDenoiseDevice {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eCompositorDenoiseDevice {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eCompositorDenoiseDevice {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eCompositorDenoiseDevice {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eCompositorDenoiseDevice {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eCompositorDenoiseDevice {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eCompositorDenoiseDevice {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eCompositorDenoiseDevice {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eCompositorDenoiseQuality(pub i32);
#[allow(non_upper_case_globals)]
impl eCompositorDenoiseQuality {
    pub const SCE_COMPOSITOR_DENOISE_HIGH: Self = Self(0);
    pub const SCE_COMPOSITOR_DENOISE_BALANCED: Self = Self(1);
    pub const SCE_COMPOSITOR_DENOISE_FAST: Self = Self(2);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eCompositorDenoiseQuality {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eCompositorDenoiseQuality {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eCompositorDenoiseQuality {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eCompositorDenoiseQuality {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eCompositorDenoiseQuality {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eCompositorDenoiseQuality {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eCompositorDenoiseQuality {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eCompositorDenoiseQuality {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRenderOutputMode(pub i32);
#[allow(non_upper_case_globals)]
impl eRenderOutputMode {
    pub const R_SAVE_MODE_DEFAULT: Self = Self(0);
    pub const R_SAVE_MODE_DISABLED: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRenderOutputMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRenderOutputMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRenderOutputMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRenderOutputMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRenderOutputMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRenderOutputMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRenderOutputMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eRenderOutputMode {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRender_TimeJumpUnit(pub i32);
#[allow(non_upper_case_globals)]
impl eRender_TimeJumpUnit {
    pub const SCE_TIME_JUMP_FRAME: Self = Self(0);
    pub const SCE_TIME_JUMP_SECOND: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRender_TimeJumpUnit {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRender_TimeJumpUnit {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRender_TimeJumpUnit {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRender_TimeJumpUnit {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRender_TimeJumpUnit {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRender_TimeJumpUnit {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRender_TimeJumpUnit {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eRender_TimeJumpUnit {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRender_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eRender_Flag {
    pub const SCER_PRV_RANGE: Self = Self(1);
    pub const SCER_LOCK_FRAME_SELECTION: Self = Self(2);
    pub const SCER_ALLOW_PREROLL: Self = Self(4);
    pub const SCER_SHOW_SUBFRAME: Self = Self(8);
    pub const SCER_WRAP_TIMELINE_NAVIGATION: Self = Self(16);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRender_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRender_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRender_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRender_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRender_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRender_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRender_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eRender_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRender_Mode(pub i32);
#[allow(non_upper_case_globals)]
impl eRender_Mode {
    pub const R_MODE_UNUSED_0: Self = Self(1);
    pub const R_SIMPLIFY_NORMALS: Self = Self(2);
    pub const R_MODE_UNUSED_2: Self = Self(4);
    pub const R_MODE_UNUSED_3: Self = Self(8);
    pub const R_MODE_UNUSED_4: Self = Self(16);
    pub const R_MODE_UNUSED_5: Self = Self(32);
    pub const R_MODE_UNUSED_6: Self = Self(64);
    pub const R_MODE_UNUSED_7: Self = Self(128);
    pub const R_MODE_UNUSED_8: Self = Self(256);
    pub const R_BORDER: Self = Self(512);
    pub const R_MODE_UNUSED_10: Self = Self(1024);
    pub const R_CROP: Self = Self(2048);
    pub const R_NO_CAMERA_SWITCH: Self = Self(4096);
    pub const R_MODE_UNUSED_13: Self = Self(8192);
    pub const R_MBLUR: Self = Self(16384);
    pub const R_MODE_UNUSED_16: Self = Self(65536);
    pub const R_MODE_UNUSED_17: Self = Self(131072);
    pub const R_MODE_UNUSED_18: Self = Self(262144);
    pub const R_MODE_UNUSED_19: Self = Self(524288);
    pub const R_FIXED_THREADS: Self = Self(524288);
    pub const R_MODE_UNUSED_20: Self = Self(1048576);
    pub const R_MODE_UNUSED_21: Self = Self(2097152);
    pub const R_NO_OVERWRITE: Self = Self(4194304);
    pub const R_TOUCH: Self = Self(8388608);
    pub const R_SIMPLIFY: Self = Self(16777216);
    pub const R_EDGE_FRS: Self = Self(33554432);
    pub const R_PERSISTENT_DATA: Self = Self(67108864);
    pub const R_MODE_UNUSED_27: Self = Self(134217728);
    pub const R_SAVE_OUTPUT: Self = Self(268435456);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRender_Mode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRender_Mode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRender_Mode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRender_Mode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRender_Mode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRender_Mode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRender_Mode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eRender_Mode {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRender_SeqFlag(pub i8);
#[allow(non_upper_case_globals)]
impl eRender_SeqFlag {
    pub const R_SEQ_UNUSED_0: Self = Self(1);
    pub const R_SEQ_UNUSED_1: Self = Self(2);
    pub const R_SEQ_UNUSED_2: Self = Self(4);
    pub const R_SEQ_UNUSED_3: Self = Self(8);
    pub const R_SEQ_UNUSED_4: Self = Self(16);
    pub const R_SEQ_OVERRIDE_SCENE_SETTINGS: Self = Self(32);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRender_SeqFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRender_SeqFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRender_SeqFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRender_SeqFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRender_SeqFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRender_SeqFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRender_SeqFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eRender_SeqFlag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRender_SceMode(pub i32);
#[allow(non_upper_case_globals)]
impl eRender_SceMode {
    pub const R_DOSEQ: Self = Self(1);
    pub const R_BG_RENDER: Self = Self(2);
    pub const R_PASSEPARTOUT: Self = Self(4);
    pub const R_BUTS_PREVIEW: Self = Self(8);
    pub const R_EXTENSION: Self = Self(16);
    pub const R_MATNODE_PREVIEW: Self = Self(32);
    pub const R_DOCOMP: Self = Self(64);
    pub const R_COMP_CROP: Self = Self(128);
    pub const R_SCEMODE_UNUSED_8: Self = Self(256);
    pub const R_SINGLE_LAYER: Self = Self(512);
    pub const R_SCEMODE_UNUSED_10: Self = Self(1024);
    pub const R_SCEMODE_UNUSED_11: Self = Self(2048);
    pub const R_NO_IMAGE_LOAD: Self = Self(4096);
    pub const R_SCEMODE_UNUSED_13: Self = Self(8192);
    pub const R_NO_FRAME_UPDATE: Self = Self(16384);
    pub const R_SCEMODE_UNUSED_15: Self = Self(32768);
    pub const R_SCEMODE_UNUSED_16: Self = Self(65536);
    pub const R_SCEMODE_UNUSED_17: Self = Self(131072);
    pub const R_TEXNODE_PREVIEW: Self = Self(262144);
    pub const R_SCEMODE_UNUSED_19: Self = Self(524288);
    pub const R_EXR_CACHE_FILE: Self = Self(1048576);
    pub const R_MULTIVIEW: Self = Self(2097152);
    pub const R_USE_TEXTURE_CACHE: Self = Self(4194304);
    pub const R_TEXTURE_CACHE_AUTO_GENERATE: Self = Self(8388608);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRender_SceMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRender_SceMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRender_SceMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRender_SceMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRender_SceMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRender_SceMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRender_SceMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eRender_SceMode {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRender_Stamp(pub i32);
#[allow(non_upper_case_globals)]
impl eRender_Stamp {
    pub const R_STAMP_TIME: Self = Self(1);
    pub const R_STAMP_FRAME: Self = Self(2);
    pub const R_STAMP_DATE: Self = Self(4);
    pub const R_STAMP_CAMERA: Self = Self(8);
    pub const R_STAMP_SCENE: Self = Self(16);
    pub const R_STAMP_NOTE: Self = Self(32);
    pub const R_STAMP_DRAW: Self = Self(64);
    pub const R_STAMP_MARKER: Self = Self(128);
    pub const R_STAMP_FILENAME: Self = Self(256);
    pub const R_STAMP_SEQSTRIP: Self = Self(512);
    pub const R_STAMP_RENDERTIME: Self = Self(1024);
    pub const R_STAMP_CAMERALENS: Self = Self(2048);
    pub const R_STAMP_STRIPMETA: Self = Self(4096);
    pub const R_STAMP_MEMORY: Self = Self(8192);
    pub const R_STAMP_HIDE_LABELS: Self = Self(16384);
    pub const R_STAMP_FRAME_RANGE: Self = Self(32768);
    pub const R_STAMP_HOSTNAME: Self = Self(65536);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRender_Stamp {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRender_Stamp {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRender_Stamp {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRender_Stamp {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRender_Stamp {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRender_Stamp {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRender_Stamp {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eRender_Stamp {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRender_AlphaMode(pub i8);
#[allow(non_upper_case_globals)]
impl eRender_AlphaMode {
    pub const R_ADDSKY: Self = Self(0);
    pub const R_ALPHAPREMUL: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRender_AlphaMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRender_AlphaMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRender_AlphaMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRender_AlphaMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRender_AlphaMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRender_AlphaMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRender_AlphaMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eRender_AlphaMode {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRender_ColorMgtFlag(pub i32);
#[allow(non_upper_case_globals)]
impl eRender_ColorMgtFlag {
    pub const R_COLOR_MANAGEMENT: Self = Self(1);
    pub const R_COLOR_MANAGEMENT_UNUSED_1: Self = Self(2);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRender_ColorMgtFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRender_ColorMgtFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRender_ColorMgtFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRender_ColorMgtFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRender_ColorMgtFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRender_ColorMgtFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRender_ColorMgtFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eRender_ColorMgtFlag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRender_LineThicknessMode(pub i32);
#[allow(non_upper_case_globals)]
impl eRender_LineThicknessMode {
    pub const R_LINE_THICKNESS_ABSOLUTE: Self = Self(1);
    pub const R_LINE_THICKNESS_RELATIVE: Self = Self(2);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRender_LineThicknessMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRender_LineThicknessMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRender_LineThicknessMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRender_LineThicknessMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRender_LineThicknessMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRender_LineThicknessMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRender_LineThicknessMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eRender_LineThicknessMode {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct RenderData {
    pub im_format: ImageFormatData,
    pub ffcodecdata: FFMpegCodecData,
    pub cfra: i32,
    pub sfra: i32,
    pub efra: i32,
    pub subframe: f32,
    pub psfra: i32,
    pub pefra: i32,
    pub images: i32,
    pub framapto: i32,
    pub flag: i16,
    pub threads: i16,
    pub framelen: f32,
    pub frame_step: i32,
    pub dimensionspreset: i16,
    pub size: i16,
    pub xsch: i32,
    pub ysch: i32,
    pub tilex: i32,
    pub tiley: i32,
    pub color_mode: i16,
    pub imtype: i16,
    pub subimtype: i16,
    pub quality: i16,
    pub use_lock_interface: i8,
    pub _pad7: [i8; 3],
    pub scemode: i32,
    pub mode: i32,
    pub frs_sec: i16,
    pub alphamode: i8,
    pub _pad0: [i8; 1],
    pub border: rctf,
    pub layers: ListBaseT<SceneRenderLayer>,
    pub actlay: i16,
    pub _pad1: [i8; 2],
    pub xasp: f32,
    pub yasp: f32,
    pub ppm_factor: f32,
    pub ppm_base: f32,
    pub frs_sec_base: f32,
    pub gauss: f32,
    pub color_mgt_flag: i32,
    pub dither_intensity: f32,
    pub bake_mode: i16,
    pub bake_flag: i16,
    pub bake_margin: i16,
    pub bake_margin_type: i16,
    pub pic: [i8; 1024],
    pub stamp: i32,
    pub stamp_font_id: i16,
    pub _pad3: [i8; 2],
    pub stamp_udata: [i8; 768],
    pub fg_stamp: [f32; 4],
    pub bg_stamp: [f32; 4],
    pub seq_prev_type: i8,
    pub seq_flag: i8,
    pub _pad5: [i8; 4],
    pub simplify_subsurf: i16,
    pub simplify_subsurf_render: i16,
    pub simplify_gpencil: i16,
    pub simplify_particles: f32,
    pub simplify_particles_render: f32,
    pub simplify_volumes: f32,
    pub line_thickness_mode: i32,
    pub unit_line_thickness: f32,
    pub engine: [i8; 32],
    pub perf_flag: eQualityOption,
    pub anisotropic_filter: i16,
    pub bake: BakeData,
    pub _pad8: i32,
    pub preview_pixel_size: i16,
    pub _pad4: i16,
    pub views: ListBaseT<SceneRenderView>,
    pub actview: i16,
    pub views_format: eSceneViews_Format,
    pub _pad9: [i8; 1],
    pub hair_type: eHairType,
    pub hair_subdiv: i16,
    pub motion_blur_shutter: f32,
    pub motion_blur_position: i32,
    pub mblur_shutter_curve: CurveMapping,
    pub compositor_device: eCompositorDevice,
    pub compositor_cache_flags: eCompositorCacheFlags,
    pub compositor_proxy_flags: CompositorProxyFlags,
    pub compositor_proxy_preview_scale: i8,
    pub _pad10: [i8; 1],
    pub compositor_precision: eCompositorPrecision,
    pub compositor_denoise_device: eCompositorDenoiseDevice,
    pub compositor_denoise_preview_quality: eCompositorDenoiseQuality,
    pub compositor_denoise_final_quality: eCompositorDenoiseQuality,
    pub time_jump_delta: f32,
    pub time_jump_unit: i32,
}
impl RenderData {
    /// Bitwise shallow copy, mirroring the C++ DNA shallow-copy
    /// constructor: pointer fields are duplicated, not owned twice
    /// in any ownership sense (these are raw non-owning pointers).
    pub fn shallow_copy(&self) -> Self {
        // SAFETY: Self is repr(C) plain data with raw-pointer fields;
        // a bitwise copy is exactly the documented C++ semantics.
        unsafe { core::ptr::read(self) }
    }
}
impl Clone for RenderData {
    /// DNA shallow copy (see `shallow_copy`): raw-pointer fields are
    /// duplicated by value, exactly as in the C++ DNA copy.
    fn clone(&self) -> Self { self.shallow_copy() }
}
impl Default for RenderData {
    fn default() -> Self {
        Self {
            im_format: Default::default(),
            ffcodecdata: Default::default(),
            cfra: 1,
            sfra: 1,
            efra: 250,
            subframe: 0.0,
            psfra: 0,
            pefra: 0,
            images: 100,
            framapto: 100,
            flag: 0,
            threads: 1,
            framelen: 1.0,
            frame_step: 1,
            dimensionspreset: 0,
            size: 100,
            xsch: 1920,
            ysch: 1080,
            tilex: 256,
            tiley: 256,
            color_mode: 0,
            imtype: 0,
            subimtype: 0,
            quality: 0,
            use_lock_interface: 0,
            _pad7: Default::default(),
            scemode: 4194385,
            mode: 268435456,
            frs_sec: 24,
            alphamode: 0,
            _pad0: Default::default(),
            border: rctf { xmin: 0.0, xmax: 1.0, ymin: 0.0, ymax: 1.0 },
            layers: ListBaseT::EMPTY,
            actlay: 0,
            _pad1: Default::default(),
            xasp: 1.0,
            yasp: 1.0,
            ppm_factor: 72.0,
            ppm_base: 0.0254,
            frs_sec_base: 1.0,
            gauss: 1.5,
            color_mgt_flag: 1,
            dither_intensity: 1.0,
            bake_mode: 0,
            bake_flag: 0,
            bake_margin: 0,
            bake_margin_type: 0,
            pic: dna_char_array(b"//"),
            stamp: 1311,
            stamp_font_id: 12,
            _pad3: Default::default(),
            stamp_udata: [0; 768],
            fg_stamp: [0.8, 0.8, 0.8, 1.0],
            bg_stamp: [0.0, 0.0, 0.0, 0.25],
            seq_prev_type: 3,
            seq_flag: 0,
            _pad5: Default::default(),
            simplify_subsurf: 6,
            simplify_subsurf_render: 0,
            simplify_gpencil: 0,
            simplify_particles: 1.0,
            simplify_particles_render: 0.0,
            simplify_volumes: 1.0,
            line_thickness_mode: 1,
            unit_line_thickness: 1.0,
            engine: [0; 32],
            perf_flag: Default::default(),
            anisotropic_filter: 2,
            bake: Default::default(),
            _pad8: Default::default(),
            preview_pixel_size: 0,
            _pad4: Default::default(),
            views: ListBaseT::EMPTY,
            actview: 0,
            views_format: Default::default(),
            _pad9: Default::default(),
            hair_type: eHairType::SCE_HAIR_SHAPE_STRAND,
            hair_subdiv: 0,
            motion_blur_shutter: 0.5,
            motion_blur_position: 0,
            mblur_shutter_curve: Default::default(),
            compositor_device: eCompositorDevice::SCE_COMPOSITOR_DEVICE_GPU,
            compositor_cache_flags: eCompositorCacheFlags::SCE_COMPOSITOR_CACHE_FRAMES,
            compositor_proxy_flags: CompositorProxyFlags(2),
            compositor_proxy_preview_scale: 50,
            _pad10: Default::default(),
            compositor_precision: eCompositorPrecision::SCE_COMPOSITOR_PRECISION_AUTO,
            compositor_denoise_device: eCompositorDenoiseDevice::SCE_COMPOSITOR_DENOISE_DEVICE_AUTO,
            compositor_denoise_preview_quality: eCompositorDenoiseQuality::SCE_COMPOSITOR_DENOISE_BALANCED,
            compositor_denoise_final_quality: eCompositorDenoiseQuality::SCE_COMPOSITOR_DENOISE_HIGH,
            time_jump_delta: 1.0,
            time_jump_unit: 1,
        }
    }
}

pub const R_STAMP_ALL: eRender_Stamp = eRender_Stamp::from_bits(eRender_Stamp::R_STAMP_TIME.bits() | eRender_Stamp::R_STAMP_FRAME.bits() | eRender_Stamp::R_STAMP_DATE.bits() | eRender_Stamp::R_STAMP_CAMERA.bits() | eRender_Stamp::R_STAMP_SCENE.bits() | eRender_Stamp::R_STAMP_NOTE.bits() | eRender_Stamp::R_STAMP_MARKER.bits() | eRender_Stamp::R_STAMP_FILENAME.bits() | eRender_Stamp::R_STAMP_SEQSTRIP.bits() | eRender_Stamp::R_STAMP_RENDERTIME.bits() | eRender_Stamp::R_STAMP_CAMERALENS.bits() | eRender_Stamp::R_STAMP_MEMORY.bits() | eRender_Stamp::R_STAMP_HIDE_LABELS.bits() | eRender_Stamp::R_STAMP_FRAME_RANGE.bits() | eRender_Stamp::R_STAMP_HOSTNAME.bits());

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct TimeMarker {
    pub next: *mut TimeMarker,
    pub prev: *mut TimeMarker,
    pub frame: i32,
    pub name: [i8; 64],
    pub flag: u32,
    pub camera: *mut Object,
    pub prop: *mut IDProperty,
}
impl Default for TimeMarker {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            frame: 0,
            name: [0; 64],
            flag: 0,
            camera: core::ptr::null_mut(),
            prop: core::ptr::null_mut(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct TimeMarkerFlag(pub u32);
#[allow(non_upper_case_globals)]
impl TimeMarkerFlag {
    pub const TIME_MARKER_ELEVATED_TEMP: Self = Self(2);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for TimeMarkerFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for TimeMarkerFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for TimeMarkerFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for TimeMarkerFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for TimeMarkerFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for TimeMarkerFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for TimeMarkerFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for TimeMarkerFlag {
    fn from(bits: u32) -> Self { Self(bits) }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct UnifiedPaintSettings {
    pub size: i32,
    pub unprojected_size: f32,
    pub alpha: f32,
    pub weight: f32,
    pub color: [f32; 3],
    pub secondary_color: [f32; 3],
    pub rgb: [f32; 3],
    pub secondary_rgb: [f32; 3],
    pub color_jitter_flag: i32,
    pub hsv_jitter: [f32; 3],
    pub curve_rand_hue: *mut CurveMapping,
    pub curve_rand_saturation: *mut CurveMapping,
    pub curve_rand_value: *mut CurveMapping,
    pub input_samples: i32,
    pub flag: eUnifiedPaintSettingsFlags,
}
impl UnifiedPaintSettings {
    /// Bitwise shallow copy, mirroring the C++ DNA shallow-copy
    /// constructor: pointer fields are duplicated, not owned twice
    /// in any ownership sense (these are raw non-owning pointers).
    pub fn shallow_copy(&self) -> Self {
        // SAFETY: Self is repr(C) plain data with raw-pointer fields;
        // a bitwise copy is exactly the documented C++ semantics.
        unsafe { core::ptr::read(self) }
    }
}
impl Default for UnifiedPaintSettings {
    fn default() -> Self {
        Self {
            size: 100,
            unprojected_size: 0.58,
            alpha: 0.5,
            weight: 0.5,
            color: [0.0, 0.0, 0.0],
            secondary_color: [1.0, 1.0, 1.0],
            rgb: [0.0, 0.0, 0.0],
            secondary_rgb: [1.0, 1.0, 1.0],
            color_jitter_flag: 0,
            hsv_jitter: Default::default(),
            curve_rand_hue: core::ptr::null_mut(),
            curve_rand_saturation: core::ptr::null_mut(),
            curve_rand_value: core::ptr::null_mut(),
            input_samples: 1,
            flag: eUnifiedPaintSettingsFlags(0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct NamedBrushAssetReference {
    pub next: *mut NamedBrushAssetReference,
    pub prev: *mut NamedBrushAssetReference,
    pub name: *const i8,
    pub brush_asset_reference: *mut AssetWeakReference,
}
impl Default for NamedBrushAssetReference {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            name: core::ptr::null(),
            brush_asset_reference: core::ptr::null_mut(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ToolSystemBrushBindings {
    pub main_brush_asset_reference: *mut AssetWeakReference,
    pub active_brush_per_brush_type: ListBaseT<NamedBrushAssetReference>,
}
impl Default for ToolSystemBrushBindings {
    fn default() -> Self {
        Self {
            main_brush_asset_reference: core::ptr::null_mut(),
            active_brush_per_brush_type: ListBaseT::EMPTY,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ePaintFlags(pub i32);
#[allow(non_upper_case_globals)]
impl ePaintFlags {
    pub const PAINT_SHOW_BRUSH: Self = Self(1);
    pub const PAINT_FAST_NAVIGATE: Self = Self(2);
    pub const PAINT_SHOW_BRUSH_ON_SURFACE: Self = Self(4);
    pub const PAINT_USE_CAVITY_MASK: Self = Self(8);
    pub const PAINT_SCULPT_DELAY_UPDATES: Self = Self(16);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ePaintFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ePaintFlags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ePaintFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ePaintFlags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ePaintFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ePaintFlags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ePaintFlags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for ePaintFlags {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ePaintDebugFlags(pub i32);
#[allow(non_upper_case_globals)]
impl ePaintDebugFlags {
    pub const PAINT_DEBUG_SHOW_BVH_NODES: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ePaintDebugFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ePaintDebugFlags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ePaintDebugFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ePaintDebugFlags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ePaintDebugFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ePaintDebugFlags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ePaintDebugFlags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for ePaintDebugFlags {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ePaintCanvasSource(pub i8);
#[allow(non_upper_case_globals)]
impl ePaintCanvasSource {
    pub const PAINT_CANVAS_SOURCE_MATERIAL: Self = Self(0);
    pub const PAINT_CANVAS_SOURCE_IMAGE: Self = Self(1);
    pub const PAINT_CANVAS_SOURCE_COLOR_ATTRIBUTE: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ePaintCanvasSource {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ePaintCanvasSource {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ePaintCanvasSource {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ePaintCanvasSource {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ePaintCanvasSource {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ePaintCanvasSource {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ePaintCanvasSource {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for ePaintCanvasSource {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct MeshAutomaskingSettings {
    pub flags: eAutomasking_flag,
    pub boundary_edges_propagation_steps: i32,
    pub cavity_blur_steps: i32,
    pub cavity_factor: f32,
    pub start_normal_limit: f32,
    pub start_normal_falloff: f32,
    pub view_normal_limit: f32,
    pub view_normal_falloff: f32,
    pub cavity_curve: *mut CurveMapping,
    pub cavity_curve_op: *mut CurveMapping,
}
impl MeshAutomaskingSettings {
    /// Bitwise shallow copy, mirroring the C++ DNA shallow-copy
    /// constructor: pointer fields are duplicated, not owned twice
    /// in any ownership sense (these are raw non-owning pointers).
    pub fn shallow_copy(&self) -> Self {
        // SAFETY: Self is repr(C) plain data with raw-pointer fields;
        // a bitwise copy is exactly the documented C++ semantics.
        unsafe { core::ptr::read(self) }
    }
}
impl Default for MeshAutomaskingSettings {
    fn default() -> Self {
        Self {
            flags: eAutomasking_flag(0),
            boundary_edges_propagation_steps: 1,
            cavity_blur_steps: 2,
            cavity_factor: 0.5,
            start_normal_limit: 0.34906585,
            start_normal_falloff: 0.25,
            view_normal_limit: 1.570796,
            view_normal_falloff: 0.25,
            cavity_curve: core::ptr::null_mut(),
            cavity_curve_op: core::ptr::null_mut(),
        }
    }
}

pub const PAINT_MAX_INPUT_SAMPLES: i32 = 64;

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct Paint {
    pub brush: *mut Brush,
    pub brush_asset_reference: *mut AssetWeakReference,
    pub tool_brush_bindings: ToolSystemBrushBindings,
    pub palette: *mut Palette,
    pub cavity_curve: *mut CurveMapping,
    pub flags: ePaintFlags,
    pub debug_flags: ePaintDebugFlags,
    pub num_input_samples_deprecated: i32,
    pub symmetry_flags: ePaintSymmetryFlags,
    pub curve_visibility_flags: PaintCurveVisibilityFlags,
    pub tile_offset: [f32; 3],
    pub unified_paint_settings: UnifiedPaintSettings,
    pub mesh_automasking_settings: *mut MeshAutomaskingSettings,
    pub runtime: *mut PaintRuntime,
}
impl Paint {
    /// Bitwise shallow copy, mirroring the C++ DNA shallow-copy
    /// constructor: pointer fields are duplicated, not owned twice
    /// in any ownership sense (these are raw non-owning pointers).
    pub fn shallow_copy(&self) -> Self {
        // SAFETY: Self is repr(C) plain data with raw-pointer fields;
        // a bitwise copy is exactly the documented C++ semantics.
        unsafe { core::ptr::read(self) }
    }
}
impl Default for Paint {
    fn default() -> Self {
        Self {
            brush: core::ptr::null_mut(),
            brush_asset_reference: core::ptr::null_mut(),
            tool_brush_bindings: Default::default(),
            palette: core::ptr::null_mut(),
            cavity_curve: core::ptr::null_mut(),
            flags: ePaintFlags::PAINT_SHOW_BRUSH,
            debug_flags: Default::default(),
            num_input_samples_deprecated: 0,
            symmetry_flags: ePaintSymmetryFlags::PAINT_SYMMETRY_FEATHER,
            curve_visibility_flags: Default::default(),
            tile_offset: [1.0, 1.0, 1.0],
            unified_paint_settings: Default::default(),
            mesh_automasking_settings: core::ptr::null_mut(),
            runtime: core::ptr::null_mut(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eImagePaint_Interpolation(pub i32);
#[allow(non_upper_case_globals)]
impl eImagePaint_Interpolation {
    pub const IMAGEPAINT_INTERP_LINEAR: Self = Self(0);
    pub const IMAGEPAINT_INTERP_CLOSEST: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eImagePaint_Interpolation {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eImagePaint_Interpolation {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eImagePaint_Interpolation {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eImagePaint_Interpolation {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eImagePaint_Interpolation {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eImagePaint_Interpolation {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eImagePaint_Interpolation {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eImagePaint_Interpolation {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eImagePaint_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eImagePaint_Flag {
    pub const IMAGEPAINT_DRAWING: Self = Self(1);
    pub const IMAGEPAINT_PROJECT_XRAY: Self = Self(16);
    pub const IMAGEPAINT_PROJECT_BACKFACE: Self = Self(32);
    pub const IMAGEPAINT_PROJECT_FLAT: Self = Self(64);
    pub const IMAGEPAINT_PROJECT_LAYER_CLONE: Self = Self(128);
    pub const IMAGEPAINT_PROJECT_LAYER_STENCIL: Self = Self(256);
    pub const IMAGEPAINT_PROJECT_LAYER_STENCIL_INV: Self = Self(512);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eImagePaint_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eImagePaint_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eImagePaint_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eImagePaint_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eImagePaint_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eImagePaint_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eImagePaint_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eImagePaint_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eImagePaint_MissingData(pub i16);
#[allow(non_upper_case_globals)]
impl eImagePaint_MissingData {
    pub const IMAGEPAINT_MISSING_UVS: Self = Self(1);
    pub const IMAGEPAINT_MISSING_MATERIAL: Self = Self(2);
    pub const IMAGEPAINT_MISSING_TEX: Self = Self(4);
    pub const IMAGEPAINT_MISSING_STENCIL: Self = Self(8);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eImagePaint_MissingData {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eImagePaint_MissingData {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eImagePaint_MissingData {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eImagePaint_MissingData {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eImagePaint_MissingData {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eImagePaint_MissingData {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eImagePaint_MissingData {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eImagePaint_MissingData {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ImagePaintSettings {
    pub paint: Paint,
    pub flag: eImagePaint_Flag,
    pub missing_data: eImagePaint_MissingData,
    pub seam_bleed: i16,
    pub normal_angle: i16,
    pub screen_grab_size: [i16; 2],
    pub mode: i32,
    pub stencil: *mut Image,
    pub clone: *mut Image,
    pub canvas: *mut Image,
    pub stencil_col: [f32; 3],
    pub dither: f32,
    pub interp: eImagePaint_Interpolation,
    pub _pad: [i8; 4],
    pub clone_offset: [f32; 2],
    pub clone_alpha: f32,
    pub _pad2: [i8; 4],
}
impl Default for ImagePaintSettings {
    fn default() -> Self {
        Self {
            paint: Default::default(),
            flag: Default::default(),
            missing_data: Default::default(),
            seam_bleed: 2,
            normal_angle: 80,
            screen_grab_size: Default::default(),
            mode: 0,
            stencil: core::ptr::null_mut(),
            clone: core::ptr::null_mut(),
            canvas: core::ptr::null_mut(),
            stencil_col: Default::default(),
            dither: 0.0,
            interp: eImagePaint_Interpolation::IMAGEPAINT_INTERP_LINEAR,
            _pad: Default::default(),
            clone_offset: Default::default(),
            clone_alpha: 0.5,
            _pad2: Default::default(),
        }
    }
}

pub const IMAGEPAINT_MODE_MATERIAL: ePaintCanvasSource = ePaintCanvasSource::PAINT_CANVAS_SOURCE_MATERIAL;

pub const IMAGEPAINT_MODE_IMAGE: ePaintCanvasSource = ePaintCanvasSource::PAINT_CANVAS_SOURCE_IMAGE;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct PaintModeSettings {
    pub canvas_source: ePaintCanvasSource,
    pub _pad: [i8; 7],
    pub canvas_image: *mut Image,
    pub image_user: ImageUser,
}
impl Default for PaintModeSettings {
    fn default() -> Self {
        Self {
            canvas_source: ePaintCanvasSource::PAINT_CANVAS_SOURCE_MATERIAL,
            _pad: Default::default(),
            canvas_image: core::ptr::null_mut(),
            image_user: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleEdit_BrushType(pub i16);
#[allow(non_upper_case_globals)]
impl eParticleEdit_BrushType {
    pub const PE_BRUSH_NONE: Self = Self(-1);
    pub const PE_BRUSH_COMB: Self = Self(0);
    pub const PE_BRUSH_CUT: Self = Self(1);
    pub const PE_BRUSH_LENGTH: Self = Self(2);
    pub const PE_BRUSH_PUFF: Self = Self(3);
    pub const PE_BRUSH_ADD: Self = Self(4);
    pub const PE_BRUSH_SMOOTH: Self = Self(5);
    pub const PE_BRUSH_WEIGHT: Self = Self(6);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleEdit_BrushType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleEdit_BrushType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleEdit_BrushType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleEdit_BrushType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleEdit_BrushType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleEdit_BrushType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleEdit_BrushType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticleEdit_BrushType {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleEdit_BrushFlag(pub i32);
#[allow(non_upper_case_globals)]
impl eParticleEdit_BrushFlag {
    pub const PE_BRUSH_DATA_PUFF_VOLUME: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleEdit_BrushFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleEdit_BrushFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleEdit_BrushFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleEdit_BrushFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleEdit_BrushFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleEdit_BrushFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleEdit_BrushFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eParticleEdit_BrushFlag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleEdit_EditType(pub i32);
#[allow(non_upper_case_globals)]
impl eParticleEdit_EditType {
    pub const PE_TYPE_PARTICLES: Self = Self(0);
    pub const PE_TYPE_SOFTBODY: Self = Self(1);
    pub const PE_TYPE_CLOTH: Self = Self(2);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleEdit_EditType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleEdit_EditType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleEdit_EditType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleEdit_EditType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleEdit_EditType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleEdit_EditType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleEdit_EditType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eParticleEdit_EditType {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleEdit_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eParticleEdit_Flag {
    pub const PE_KEEP_LENGTHS: Self = Self(1);
    pub const PE_LOCK_FIRST: Self = Self(2);
    pub const PE_DEFLECT_EMITTER: Self = Self(4);
    pub const PE_INTERPOLATE_ADDED: Self = Self(8);
    pub const PE_DRAW_PART: Self = Self(16);
    pub const PE_UNUSED_6: Self = Self(64);
    pub const PE_FADE_TIME: Self = Self(128);
    pub const PE_AUTO_VELOCITY: Self = Self(256);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleEdit_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleEdit_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleEdit_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleEdit_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleEdit_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleEdit_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleEdit_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eParticleEdit_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ParticleBrushData {
    pub size: i16,
    pub step: i16,
    pub invert: i16,
    pub count: i16,
    pub flag: i32,
    pub strength: f32,
}
impl Default for ParticleBrushData {
    fn default() -> Self {
        Self {
            size: 50,
            step: 10,
            invert: 0,
            count: 10,
            flag: 0,
            strength: 0.5,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eParticleEdit_SelectMode(pub i32);
#[allow(non_upper_case_globals)]
impl eParticleEdit_SelectMode {
    pub const SCE_SELECT_PATH: Self = Self(1);
    pub const SCE_SELECT_POINT: Self = Self(2);
    pub const SCE_SELECT_END: Self = Self(4);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eParticleEdit_SelectMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eParticleEdit_SelectMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eParticleEdit_SelectMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eParticleEdit_SelectMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eParticleEdit_SelectMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eParticleEdit_SelectMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eParticleEdit_SelectMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eParticleEdit_SelectMode {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Copy, Debug)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ParticleEditSettings {
    pub flag: i16,
    pub totrekey: i16,
    pub totaddkey: i16,
    pub brushtype: i16,
    pub brush: [ParticleBrushData; 7],
    pub paintcursor: *mut core::ffi::c_void,
    pub emitterdist: f32,
    pub _pad0: [i8; 4],
    pub selectmode: i32,
    pub edittype: i32,
    pub draw_step: i32,
    pub fade_frames: i32,
    pub scene: *mut Scene,
    pub object: *mut Object,
    pub shape_object: *mut Object,
}
impl Default for ParticleEditSettings {
    fn default() -> Self {
        Self {
            flag: 263,
            totrekey: 5,
            totaddkey: 5,
            brushtype: 0,
            brush: Default::default(),
            paintcursor: core::ptr::null_mut(),
            emitterdist: 0.25,
            _pad0: Default::default(),
            selectmode: 1,
            edittype: 0,
            draw_step: 2,
            fade_frames: 2,
            scene: core::ptr::null_mut(),
            object: core::ptr::null_mut(),
            shape_object: core::ptr::null_mut(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSculptFlags(pub i32);
#[allow(non_upper_case_globals)]
impl eSculptFlags {
    pub const SCULPT_FLAG_UNUSED_0: Self = Self(1);
    pub const SCULPT_FLAG_UNUSED_1: Self = Self(2);
    pub const SCULPT_FLAG_UNUSED_2: Self = Self(4);
    pub const SCULPT_LOCK_X: Self = Self(8);
    pub const SCULPT_LOCK_Y: Self = Self(16);
    pub const SCULPT_LOCK_Z: Self = Self(32);
    pub const SCULPT_FLAG_UNUSED_6: Self = Self(64);
    pub const SCULPT_FLAG_UNUSED_7: Self = Self(128);
    pub const SCULPT_ONLY_DEFORM: Self = Self(256);
    pub const SCULPT_FLAG_UNUSED_8: Self = Self(1024);
    pub const SCULPT_DYNTOPO_SUBDIVIDE: Self = Self(4096);
    pub const SCULPT_DYNTOPO_COLLAPSE: Self = Self(2048);
    pub const SCULPT_DYNTOPO_DETAIL_CONSTANT: Self = Self(8192);
    pub const SCULPT_DYNTOPO_DETAIL_BRUSH: Self = Self(16384);
    pub const SCULPT_DYNTOPO_DETAIL_MANUAL: Self = Self(65536);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSculptFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSculptFlags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSculptFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSculptFlags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSculptFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSculptFlags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSculptFlags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSculptFlags {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSculptTransformMode(pub i32);
#[allow(non_upper_case_globals)]
impl eSculptTransformMode {
    pub const SCULPT_TRANSFORM_MODE_ALL_VERTICES: Self = Self(0);
    pub const SCULPT_TRANSFORM_MODE_RADIUS_ELASTIC: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSculptTransformMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSculptTransformMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSculptTransformMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSculptTransformMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSculptTransformMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSculptTransformMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSculptTransformMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSculptTransformMode {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct Sculpt {
    pub paint: Paint,
    pub flags: eSculptFlags,
    pub transform_mode: eSculptTransformMode,
    pub automasking_flags: i32,
    pub radial_symm_legacy: [i32; 3],
    pub detail_size: f32,
    pub symmetrize_direction: i32,
    pub gravity_factor: f32,
    pub constant_detail: f32,
    pub detail_percent: f32,
    pub automasking_boundary_edges_propagation_steps: i32,
    pub automasking_cavity_blur_steps: i32,
    pub automasking_cavity_factor: f32,
    pub automasking_start_normal_limit: f32,
    pub automasking_start_normal_falloff: f32,
    pub automasking_view_normal_limit: f32,
    pub automasking_view_normal_falloff: f32,
    pub automasking_cavity_curve: *mut CurveMapping,
    pub automasking_cavity_curve_op: *mut CurveMapping,
    pub gravity_object: *mut Object,
}
impl Sculpt {
    /// Bitwise shallow copy, mirroring the C++ DNA shallow-copy
    /// constructor: pointer fields are duplicated, not owned twice
    /// in any ownership sense (these are raw non-owning pointers).
    pub fn shallow_copy(&self) -> Self {
        // SAFETY: Self is repr(C) plain data with raw-pointer fields;
        // a bitwise copy is exactly the documented C++ semantics.
        unsafe { core::ptr::read(self) }
    }
}
impl Default for Sculpt {
    fn default() -> Self {
        Self {
            paint: Default::default(),
            flags: eSculptFlags::SCULPT_DYNTOPO_SUBDIVIDE | eSculptFlags::SCULPT_DYNTOPO_COLLAPSE,
            transform_mode: eSculptTransformMode::SCULPT_TRANSFORM_MODE_ALL_VERTICES,
            automasking_flags: 0,
            radial_symm_legacy: Default::default(),
            detail_size: 12.0,
            symmetrize_direction: 0,
            gravity_factor: 0.0,
            constant_detail: 3.0,
            detail_percent: 25.0,
            automasking_boundary_edges_propagation_steps: 1,
            automasking_cavity_blur_steps: 0,
            automasking_cavity_factor: 0.0,
            automasking_start_normal_limit: 0.34906585,
            automasking_start_normal_falloff: 0.25,
            automasking_view_normal_limit: 1.570796,
            automasking_view_normal_falloff: 0.25,
            automasking_cavity_curve: core::ptr::null_mut(),
            automasking_cavity_curve_op: core::ptr::null_mut(),
            gravity_object: core::ptr::null_mut(),
        }
    }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct CurvesSculpt {
    pub paint: Paint,
}
impl Default for CurvesSculpt {
    fn default() -> Self {
        Self {
            paint: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct UvSculpt {
    pub curve_distance_falloff: *mut CurveMapping,
    pub size: i32,
    pub strength: f32,
    pub curve_distance_falloff_preset: i8,
    pub _pad: [i8; 7],
}
impl Default for UvSculpt {
    fn default() -> Self {
        Self {
            curve_distance_falloff: core::ptr::null_mut(),
            size: 100,
            strength: 1.0,
            curve_distance_falloff_preset: 1,
            _pad: Default::default(),
        }
    }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct GpPaint {
    pub paint: Paint,
    pub flag: i32,
    pub mode: i32,
}
impl Default for GpPaint {
    fn default() -> Self {
        Self {
            paint: Default::default(),
            flag: 0,
            mode: 0,
        }
    }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct GpVertexPaint {
    pub paint: Paint,
    pub flag: i32,
    pub _pad: [i8; 4],
}
impl Default for GpVertexPaint {
    fn default() -> Self {
        Self {
            paint: Default::default(),
            flag: 0,
            _pad: Default::default(),
        }
    }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct GpSculptPaint {
    pub paint: Paint,
    pub flag: i32,
    pub _pad: [i8; 4],
}
impl Default for GpSculptPaint {
    fn default() -> Self {
        Self {
            paint: Default::default(),
            flag: 0,
            _pad: Default::default(),
        }
    }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct GpWeightPaint {
    pub paint: Paint,
    pub flag: i32,
    pub _pad: [i8; 4],
}
impl Default for GpWeightPaint {
    fn default() -> Self {
        Self {
            paint: Default::default(),
            flag: 0,
            _pad: Default::default(),
        }
    }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct VPaint {
    pub paint: Paint,
    pub flag: i8,
    pub _pad: [i8; 7],
}
impl Default for VPaint {
    fn default() -> Self {
        Self {
            paint: Default::default(),
            flag: 0,
            _pad: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eGP_Lockaxis_Types(pub i32);
#[allow(non_upper_case_globals)]
impl eGP_Lockaxis_Types {
    pub const GP_LOCKAXIS_VIEW: Self = Self(0);
    pub const GP_LOCKAXIS_X: Self = Self(1);
    pub const GP_LOCKAXIS_Y: Self = Self(2);
    pub const GP_LOCKAXIS_Z: Self = Self(3);
    pub const GP_LOCKAXIS_CURSOR: Self = Self(4);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eGP_Lockaxis_Types {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eGP_Lockaxis_Types {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eGP_Lockaxis_Types {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eGP_Lockaxis_Types {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eGP_Lockaxis_Types {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eGP_Lockaxis_Types {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eGP_Lockaxis_Types {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eGP_Lockaxis_Types {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eGP_Sculpt_SettingsFlag(pub i32);
#[allow(non_upper_case_globals)]
impl eGP_Sculpt_SettingsFlag {
    pub const GP_SCULPT_SETT_FLAG_FRAME_FALLOFF: Self = Self(1);
    pub const GP_SCULPT_SETT_FLAG_PRIMITIVE_CURVE: Self = Self(2);
    pub const GP_SCULPT_SETT_FLAG_SCALE_THICKNESS: Self = Self(8);
    pub const GP_SCULPT_SETT_FLAG_AUTOMASK_STROKE: Self = Self(16);
    pub const GP_SCULPT_SETT_FLAG_AUTOMASK_LAYER_STROKE: Self = Self(32);
    pub const GP_SCULPT_SETT_FLAG_AUTOMASK_MATERIAL_STROKE: Self = Self(64);
    pub const GP_SCULPT_SETT_FLAG_AUTOMASK_LAYER_ACTIVE: Self = Self(128);
    pub const GP_SCULPT_SETT_FLAG_AUTOMASK_MATERIAL_ACTIVE: Self = Self(256);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eGP_Sculpt_SettingsFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eGP_Sculpt_SettingsFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eGP_Sculpt_SettingsFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eGP_Sculpt_SettingsFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eGP_Sculpt_SettingsFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eGP_Sculpt_SettingsFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eGP_Sculpt_SettingsFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eGP_Sculpt_SettingsFlag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eGP_Sculpt_SelectMaskFlag(pub i8);
#[allow(non_upper_case_globals)]
impl eGP_Sculpt_SelectMaskFlag {
    pub const GP_SCULPT_MASK_SELECTMODE_POINT: Self = Self(1);
    pub const GP_SCULPT_MASK_SELECTMODE_STROKE: Self = Self(2);
    pub const GP_SCULPT_MASK_SELECTMODE_SEGMENT: Self = Self(4);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eGP_Sculpt_SelectMaskFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eGP_Sculpt_SelectMaskFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eGP_Sculpt_SelectMaskFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eGP_Sculpt_SelectMaskFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eGP_Sculpt_SelectMaskFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eGP_Sculpt_SelectMaskFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eGP_Sculpt_SelectMaskFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eGP_Sculpt_SelectMaskFlag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eGP_Vertex_SelectMaskFlag(pub i8);
#[allow(non_upper_case_globals)]
impl eGP_Vertex_SelectMaskFlag {
    pub const GP_VERTEX_MASK_SELECTMODE_POINT: Self = Self(1);
    pub const GP_VERTEX_MASK_SELECTMODE_STROKE: Self = Self(2);
    pub const GP_VERTEX_MASK_SELECTMODE_SEGMENT: Self = Self(4);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eGP_Vertex_SelectMaskFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eGP_Vertex_SelectMaskFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eGP_Vertex_SelectMaskFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eGP_Vertex_SelectMaskFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eGP_Vertex_SelectMaskFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eGP_Vertex_SelectMaskFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eGP_Vertex_SelectMaskFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eGP_Vertex_SelectMaskFlag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eGP_Interpolate_SettingsFlag(pub i16);
#[allow(non_upper_case_globals)]
impl eGP_Interpolate_SettingsFlag {
    pub const GP_TOOLFLAG_INTERPOLATE_ALL_LAYERS: Self = Self(1);
    pub const GP_TOOLFLAG_INTERPOLATE_ONLY_SELECTED: Self = Self(2);
    pub const GP_TOOLFLAG_INTERPOLATE_EXCLUDE_BREAKDOWNS: Self = Self(4);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eGP_Interpolate_SettingsFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eGP_Interpolate_SettingsFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eGP_Interpolate_SettingsFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eGP_Interpolate_SettingsFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eGP_Interpolate_SettingsFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eGP_Interpolate_SettingsFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eGP_Interpolate_SettingsFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eGP_Interpolate_SettingsFlag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eGP_Interpolate_Type(pub i16);
#[allow(non_upper_case_globals)]
impl eGP_Interpolate_Type {
    pub const GP_IPO_LINEAR: Self = Self(0);
    pub const GP_IPO_CURVEMAP: Self = Self(1);
    pub const GP_IPO_BACK: Self = Self(3);
    pub const GP_IPO_BOUNCE: Self = Self(4);
    pub const GP_IPO_CIRC: Self = Self(5);
    pub const GP_IPO_CUBIC: Self = Self(6);
    pub const GP_IPO_ELASTIC: Self = Self(7);
    pub const GP_IPO_EXPO: Self = Self(8);
    pub const GP_IPO_QUAD: Self = Self(9);
    pub const GP_IPO_QUART: Self = Self(10);
    pub const GP_IPO_QUINT: Self = Self(11);
    pub const GP_IPO_SINE: Self = Self(12);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eGP_Interpolate_Type {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eGP_Interpolate_Type {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eGP_Interpolate_Type {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eGP_Interpolate_Type {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eGP_Interpolate_Type {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eGP_Interpolate_Type {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eGP_Interpolate_Type {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eGP_Interpolate_Type {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct GP_Sculpt_Guide {
    pub use_guide: i8,
    pub use_snapping: i8,
    pub reference_point: i8,
    pub r#type: i8,
    pub _pad2: [i8; 4],
    pub angle: f32,
    pub angle_snap: f32,
    pub spacing: f32,
    pub location: [f32; 3],
    pub reference_object: *mut Object,
}
impl Default for GP_Sculpt_Guide {
    fn default() -> Self {
        Self {
            use_guide: 0,
            use_snapping: 0,
            reference_point: 0,
            r#type: 0,
            _pad2: Default::default(),
            angle: 0.0,
            angle_snap: 0.0,
            spacing: 20.0,
            location: Default::default(),
            reference_object: core::ptr::null_mut(),
        }
    }
}

#[derive(Copy, Debug)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct GP_Sculpt_Settings {
    pub paintcursor: *mut core::ffi::c_void,
    pub flag: eGP_Sculpt_SettingsFlag,
    pub lock_axis: eGP_Lockaxis_Types,
    pub isect_threshold: f32,
    pub _pad: [i8; 4],
    pub cur_falloff: *mut CurveMapping,
    pub cur_primitive: *mut CurveMapping,
    pub guide: GP_Sculpt_Guide,
}
impl Default for GP_Sculpt_Settings {
    fn default() -> Self {
        Self {
            paintcursor: core::ptr::null_mut(),
            flag: Default::default(),
            lock_axis: eGP_Lockaxis_Types::GP_LOCKAXIS_VIEW,
            isect_threshold: 0.0,
            _pad: Default::default(),
            cur_falloff: core::ptr::null_mut(),
            cur_primitive: core::ptr::null_mut(),
            guide: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct GP_Interpolate_Settings {
    pub custom_ipo: *mut CurveMapping,
}
impl Default for GP_Interpolate_Settings {
    fn default() -> Self {
        Self {
            custom_ipo: core::ptr::null_mut(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eCurvePaint_Flag(pub i8);
#[allow(non_upper_case_globals)]
impl eCurvePaint_Flag {
    pub const CURVE_PAINT_FLAG_CORNERS_DETECT: Self = Self(1);
    pub const CURVE_PAINT_FLAG_PRESSURE_RADIUS: Self = Self(2);
    pub const CURVE_PAINT_FLAG_DEPTH_STROKE_ENDPOINTS: Self = Self(4);
    pub const CURVE_PAINT_FLAG_DEPTH_STROKE_OFFSET_ABS: Self = Self(8);
    pub const CURVE_PAINT_FLAG_DEPTH_ONLY_SELECTED: Self = Self(16);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eCurvePaint_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eCurvePaint_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eCurvePaint_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eCurvePaint_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eCurvePaint_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eCurvePaint_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eCurvePaint_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eCurvePaint_Flag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eCurvePaint_FitMethod(pub i8);
#[allow(non_upper_case_globals)]
impl eCurvePaint_FitMethod {
    pub const CURVE_PAINT_FIT_METHOD_REFIT: Self = Self(0);
    pub const CURVE_PAINT_FIT_METHOD_SPLIT: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eCurvePaint_FitMethod {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eCurvePaint_FitMethod {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eCurvePaint_FitMethod {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eCurvePaint_FitMethod {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eCurvePaint_FitMethod {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eCurvePaint_FitMethod {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eCurvePaint_FitMethod {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eCurvePaint_FitMethod {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eCurvePaint_DepthMode(pub i8);
#[allow(non_upper_case_globals)]
impl eCurvePaint_DepthMode {
    pub const CURVE_PAINT_PROJECT_CURSOR: Self = Self(0);
    pub const CURVE_PAINT_PROJECT_SURFACE: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eCurvePaint_DepthMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eCurvePaint_DepthMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eCurvePaint_DepthMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eCurvePaint_DepthMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eCurvePaint_DepthMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eCurvePaint_DepthMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eCurvePaint_DepthMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eCurvePaint_DepthMode {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eCurvePaint_SurfacePlane(pub i8);
#[allow(non_upper_case_globals)]
impl eCurvePaint_SurfacePlane {
    pub const CURVE_PAINT_SURFACE_PLANE_NORMAL_VIEW: Self = Self(0);
    pub const CURVE_PAINT_SURFACE_PLANE_NORMAL_SURFACE: Self = Self(1);
    pub const CURVE_PAINT_SURFACE_PLANE_VIEW: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eCurvePaint_SurfacePlane {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eCurvePaint_SurfacePlane {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eCurvePaint_SurfacePlane {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eCurvePaint_SurfacePlane {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eCurvePaint_SurfacePlane {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eCurvePaint_SurfacePlane {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eCurvePaint_SurfacePlane {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eCurvePaint_SurfacePlane {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eCurvePaint_AutoMerge(pub i8);
#[allow(non_upper_case_globals)]
impl eCurvePaint_AutoMerge {
    pub const AUTO_MERGE: Self = Self(1);
    pub const AUTO_MERGE_AND_SPLIT: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eCurvePaint_AutoMerge {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eCurvePaint_AutoMerge {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eCurvePaint_AutoMerge {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eCurvePaint_AutoMerge {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eCurvePaint_AutoMerge {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eCurvePaint_AutoMerge {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eCurvePaint_AutoMerge {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eCurvePaint_AutoMerge {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct CurvePaintSettings {
    pub curve_type: i8,
    pub flag: i8,
    pub depth_mode: i8,
    pub surface_plane: i8,
    pub fit_method: i8,
    pub _pad: i8,
    pub error_threshold: i16,
    pub radius_min: f32,
    pub radius_max: f32,
    pub radius_taper_start: f32,
    pub radius_taper_end: f32,
    pub surface_offset: f32,
    pub corner_angle: f32,
}
impl Default for CurvePaintSettings {
    fn default() -> Self {
        Self {
            curve_type: 1,
            flag: 1,
            depth_mode: 0,
            surface_plane: 0,
            fit_method: 0,
            _pad: Default::default(),
            error_threshold: 8,
            radius_min: 0.0,
            radius_max: 1.0,
            radius_taper_start: 0.0,
            radius_taper_end: 0.0,
            surface_offset: 0.0,
            corner_angle: 1.2217304763960306,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct MeshStatVis {
    pub r#type: i8,
    pub _pad1: [i8; 2],
    pub overhang_axis: i8,
    pub overhang_min: f32,
    pub overhang_max: f32,
    pub thickness_min: f32,
    pub thickness_max: f32,
    pub thickness_samples: i8,
    pub _pad2: [i8; 3],
    pub distort_min: f32,
    pub distort_max: f32,
    pub sharp_min: f32,
    pub sharp_max: f32,
}
impl Default for MeshStatVis {
    fn default() -> Self {
        Self {
            r#type: 0,
            _pad1: Default::default(),
            overhang_axis: 5,
            overhang_min: 0.0,
            overhang_max: 0.7853981633974483,
            thickness_min: 0.0,
            thickness_max: 0.1,
            thickness_samples: 1,
            _pad2: Default::default(),
            distort_min: 0.08726646259971647,
            distort_max: 0.7853981633974483,
            sharp_min: 1.5707963267948966,
            sharp_max: 3.141592653589793,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSeqOverlapMode(pub i32);
#[allow(non_upper_case_globals)]
impl eSeqOverlapMode {
    pub const SEQ_OVERLAP_RIPPLE: Self = Self(0);
    pub const SEQ_OVERLAP_OVERWRITE: Self = Self(1);
    pub const SEQ_OVERLAP_SHUFFLE: Self = Self(2);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSeqOverlapMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSeqOverlapMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSeqOverlapMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSeqOverlapMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSeqOverlapMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSeqOverlapMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSeqOverlapMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSeqOverlapMode {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSeqRippleFlag(pub i32);
#[allow(non_upper_case_globals)]
impl eSeqRippleFlag {
    pub const SEQ_RIPPLE_ALL_CHANNELS: Self = Self(1);
    pub const SEQ_RIPPLE_MARKERS: Self = Self(2);
    pub const SEQ_RIPPLE_INSERT: Self = Self(4);
    pub const SEQ_RIPPLE_CLEAR_RANGES: Self = Self(8);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSeqRippleFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSeqRippleFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSeqRippleFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSeqRippleFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSeqRippleFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSeqRippleFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSeqRippleFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSeqRippleFlag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSequencerSnapMode(pub i16);
#[allow(non_upper_case_globals)]
impl eSequencerSnapMode {
    pub const SEQ_SNAP_TO_STRIPS: Self = Self(1);
    pub const SEQ_SNAP_TO_CURRENT_FRAME: Self = Self(2);
    pub const SEQ_SNAP_TO_STRIP_HOLD: Self = Self(4);
    pub const SEQ_SNAP_TO_MARKERS: Self = Self(8);
    pub const SEQ_SNAP_TO_PREVIEW_BORDERS: Self = Self(16);
    pub const SEQ_SNAP_TO_PREVIEW_CENTER: Self = Self(32);
    pub const SEQ_SNAP_TO_STRIPS_PREVIEW: Self = Self(64);
    pub const SEQ_SNAP_TO_RETIMING: Self = Self(128);
    pub const SEQ_SNAP_TO_INCREMENT: Self = Self(256);
    pub const SEQ_SNAP_TO_FRAME_RANGE: Self = Self(512);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSequencerSnapMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSequencerSnapMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSequencerSnapMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSequencerSnapMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSequencerSnapMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSequencerSnapMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSequencerSnapMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSequencerSnapMode {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSequencerSnapFlag(pub i16);
#[allow(non_upper_case_globals)]
impl eSequencerSnapFlag {
    pub const SEQ_SNAP_IGNORE_MUTED: Self = Self(1);
    pub const SEQ_SNAP_IGNORE_SOUND: Self = Self(2);
    pub const SEQ_SNAP_CURRENT_FRAME_TO_STRIPS: Self = Self(4);
    pub const SEQ_SNAP_TO_ALL_CHANNEL_STRIPS: Self = Self(8);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSequencerSnapFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSequencerSnapFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSequencerSnapFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSequencerSnapFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSequencerSnapFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSequencerSnapFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSequencerSnapFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSequencerSnapFlag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct SequencerToolSettings {
    pub fit_method: eSeqImageFitMethod,
    pub snap_mode: eSequencerSnapMode,
    pub snap_flag: eSequencerSnapFlag,
    pub overlap_mode: eSeqOverlapMode,
    pub ripple_flag: eSeqRippleFlag,
    pub snap_distance: i32,
    pub pivot_point: i32,
}
impl Default for SequencerToolSettings {
    fn default() -> Self {
        Self {
            fit_method: eSeqImageFitMethod::SEQ_SCALE_TO_FIT,
            snap_mode: eSequencerSnapMode::SEQ_SNAP_TO_STRIPS | eSequencerSnapMode::SEQ_SNAP_TO_CURRENT_FRAME | eSequencerSnapMode::SEQ_SNAP_TO_STRIP_HOLD | eSequencerSnapMode::SEQ_SNAP_TO_MARKERS | eSequencerSnapMode::SEQ_SNAP_TO_RETIMING | eSequencerSnapMode::SEQ_SNAP_TO_PREVIEW_BORDERS | eSequencerSnapMode::SEQ_SNAP_TO_PREVIEW_CENTER | eSequencerSnapMode::SEQ_SNAP_TO_STRIPS_PREVIEW | eSequencerSnapMode::SEQ_SNAP_TO_FRAME_RANGE,
            snap_flag: eSequencerSnapFlag::SEQ_SNAP_TO_ALL_CHANNEL_STRIPS,
            overlap_mode: eSeqOverlapMode::SEQ_OVERLAP_SHUFFLE,
            ripple_flag: eSeqRippleFlag::SEQ_RIPPLE_ALL_CHANNELS | eSeqRippleFlag::SEQ_RIPPLE_MARKERS | eSeqRippleFlag::SEQ_RIPPLE_CLEAR_RANGES,
            snap_distance: 15,
            pivot_point: 3,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eTool_TransformFlag(pub i32);
#[allow(non_upper_case_globals)]
impl eTool_TransformFlag {
    pub const SCE_XFORM_AXIS_ALIGN: Self = Self(1);
    pub const SCE_XFORM_DATA_ORIGIN: Self = Self(2);
    pub const SCE_XFORM_SKIP_CHILDREN: Self = Self(4);
    pub const SCE_XFORM_SCULPT_PIVOT: Self = Self(8);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eTool_TransformFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eTool_TransformFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eTool_TransformFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eTool_TransformFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eTool_TransformFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eTool_TransformFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eTool_TransformFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eTool_TransformFlag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eTool_ObjectFlag(pub i32);
#[allow(non_upper_case_globals)]
impl eTool_ObjectFlag {
    pub const SCE_OBJECT_MODE_LOCK: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eTool_ObjectFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eTool_ObjectFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eTool_ObjectFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eTool_ObjectFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eTool_ObjectFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eTool_ObjectFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eTool_ObjectFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eTool_ObjectFlag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eTool_WorkspaceToolFlag(pub i32);
#[allow(non_upper_case_globals)]
impl eTool_WorkspaceToolFlag {
    pub const SCE_WORKSPACE_TOOL_FALLBACK: Self = Self(0);
    pub const SCE_WORKSPACE_TOOL_DEFAULT: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eTool_WorkspaceToolFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eTool_WorkspaceToolFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eTool_WorkspaceToolFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eTool_WorkspaceToolFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eTool_WorkspaceToolFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eTool_WorkspaceToolFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eTool_WorkspaceToolFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eTool_WorkspaceToolFlag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSnapFlag(pub i16);
#[allow(non_upper_case_globals)]
impl eSnapFlag {
    pub const SCE_SNAP: Self = Self(1);
    pub const SCE_SNAP_ROTATE: Self = Self(2);
    pub const SCE_SNAP_PEEL_OBJECT: Self = Self(4);
    pub const SCE_SNAP_NOT_TO_ACTIVE: Self = Self(16);
    pub const SCE_SNAP_ABS_GRID: Self = Self(32);
    pub const SCE_SNAP_ABS_TIME_STEP: Self = Self(32);
    pub const SCE_SNAP_BACKFACE_CULLING: Self = Self(64);
    pub const SCE_SNAP_KEEP_ON_SAME_OBJECT: Self = Self(128);
    pub const SCE_SNAP_TO_INCLUDE_EDITED: Self = Self(256);
    pub const SCE_SNAP_TO_INCLUDE_NONEDITED: Self = Self(512);
    pub const SCE_SNAP_TO_ONLY_SELECTABLE: Self = Self(1024);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSnapFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSnapFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSnapFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSnapFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSnapFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSnapFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSnapFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSnapFlag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSnapSourceOP(pub i8);
#[allow(non_upper_case_globals)]
impl eSnapSourceOP {
    pub const SCE_SNAP_SOURCE_CLOSEST: Self = Self(0);
    pub const SCE_SNAP_SOURCE_CENTER: Self = Self(1);
    pub const SCE_SNAP_SOURCE_MEDIAN: Self = Self(2);
    pub const SCE_SNAP_SOURCE_ACTIVE: Self = Self(3);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSnapSourceOP {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSnapSourceOP {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSnapSourceOP {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSnapSourceOP {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSnapSourceOP {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSnapSourceOP {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSnapSourceOP {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSnapSourceOP {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSnapTargetOP(pub i16);
#[allow(non_upper_case_globals)]
impl eSnapTargetOP {
    pub const SCE_SNAP_TARGET_ALL: Self = Self(0);
    pub const SCE_SNAP_TARGET_NOT_SELECTED: Self = Self(1);
    pub const SCE_SNAP_TARGET_NOT_ACTIVE: Self = Self(2);
    pub const SCE_SNAP_TARGET_NOT_EDITED: Self = Self(4);
    pub const SCE_SNAP_TARGET_ONLY_SELECTABLE: Self = Self(8);
    pub const SCE_SNAP_TARGET_NOT_NONEDITED: Self = Self(16);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSnapTargetOP {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSnapTargetOP {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSnapTargetOP {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSnapTargetOP {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSnapTargetOP {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSnapTargetOP {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSnapTargetOP {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSnapTargetOP {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSnapMode(pub i16);
#[allow(non_upper_case_globals)]
impl eSnapMode {
    pub const SCE_SNAP_TO_NONE: Self = Self(0);
    pub const SCE_SNAP_TO_FRAME: Self = Self(1);
    pub const SCE_SNAP_TO_SECOND: Self = Self(2);
    pub const SCE_SNAP_TO_MARKERS: Self = Self(4);
    pub const SCE_SNAP_TO_KEYS: Self = Self(8);
    pub const SCE_SNAP_TO_STRIPS: Self = Self(16);
    pub const SCE_SNAP_TO_POINT: Self = Self(1);
    pub const SCE_SNAP_TO_EDGE_MIDPOINT: Self = Self(2);
    pub const SCE_SNAP_TO_EDGE_ENDPOINT: Self = Self(4);
    pub const SCE_SNAP_TO_EDGE_PERPENDICULAR: Self = Self(8);
    pub const SCE_SNAP_TO_EDGE: Self = Self(16);
    pub const SCE_SNAP_TO_FACE: Self = Self(32);
    pub const SCE_SNAP_TO_VOLUME: Self = Self(64);
    pub const SCE_SNAP_TO_GRID: Self = Self(128);
    pub const SCE_SNAP_TO_INCREMENT: Self = Self(256);
    pub const SCE_SNAP_INDIVIDUAL_NEAREST: Self = Self(512);
    pub const SCE_SNAP_INDIVIDUAL_PROJECT: Self = Self(1024);
    pub const SCE_SNAP_TO_FACE_MIDPOINT: Self = Self(2048);
    pub const SCE_SNAP_TO_ORIGIN: Self = Self(4096);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSnapMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSnapMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSnapMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSnapMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSnapMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSnapMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSnapMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eSnapMode {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eTool_UvSculptFlag(pub i32);
#[allow(non_upper_case_globals)]
impl eTool_UvSculptFlag {
    pub const UV_SCULPT_LOCK_BORDERS: Self = Self(1);
    pub const UV_SCULPT_ALL_ISLANDS: Self = Self(2);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eTool_UvSculptFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eTool_UvSculptFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eTool_UvSculptFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eTool_UvSculptFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eTool_UvSculptFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eTool_UvSculptFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eTool_UvSculptFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eTool_UvSculptFlag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eGpPaint_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eGpPaint_Flag {
    pub const GPPAINT_FLAG_USE_MATERIAL: Self = Self(0);
    pub const GPPAINT_FLAG_USE_VERTEXCOLOR: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eGpPaint_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eGpPaint_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eGpPaint_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eGpPaint_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eGpPaint_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eGpPaint_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eGpPaint_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eGpPaint_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eVPaint_Flag(pub i8);
#[allow(non_upper_case_globals)]
impl eVPaint_Flag {
    pub const VP_FLAG_VGROUP_RESTRICT: Self = Self(-128);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eVPaint_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eVPaint_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eVPaint_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eVPaint_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eVPaint_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eVPaint_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eVPaint_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eVPaint_Flag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSnapTransformMode(pub i8);
#[allow(non_upper_case_globals)]
impl eSnapTransformMode {
    pub const SCE_SNAP_TRANSFORM_MODE_TRANSLATE: Self = Self(1);
    pub const SCE_SNAP_TRANSFORM_MODE_ROTATE: Self = Self(2);
    pub const SCE_SNAP_TRANSFORM_MODE_SCALE: Self = Self(4);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSnapTransformMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSnapTransformMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSnapTransformMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSnapTransformMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSnapTransformMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSnapTransformMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSnapTransformMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSnapTransformMode {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eTool_SelectMode(pub i32);
#[allow(non_upper_case_globals)]
impl eTool_SelectMode {
    pub const SCE_SELECT_VERTEX: Self = Self(1);
    pub const SCE_SELECT_EDGE: Self = Self(2);
    pub const SCE_SELECT_FACE: Self = Self(4);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eTool_SelectMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eTool_SelectMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eTool_SelectMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eTool_SelectMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eTool_SelectMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eTool_SelectMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eTool_SelectMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eTool_SelectMode {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eMeshStatVis_Type(pub i8);
#[allow(non_upper_case_globals)]
impl eMeshStatVis_Type {
    pub const SCE_STATVIS_OVERHANG: Self = Self(0);
    pub const SCE_STATVIS_THICKNESS: Self = Self(1);
    pub const SCE_STATVIS_INTERSECT: Self = Self(2);
    pub const SCE_STATVIS_DISTORT: Self = Self(3);
    pub const SCE_STATVIS_SHARP: Self = Self(4);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eMeshStatVis_Type {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eMeshStatVis_Type {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eMeshStatVis_Type {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eMeshStatVis_Type {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eMeshStatVis_Type {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eMeshStatVis_Type {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eMeshStatVis_Type {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eMeshStatVis_Type {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eTool_ProportionalFalloff(pub i8);
#[allow(non_upper_case_globals)]
impl eTool_ProportionalFalloff {
    pub const PROP_SMOOTH: Self = Self(0);
    pub const PROP_SPHERE: Self = Self(1);
    pub const PROP_ROOT: Self = Self(2);
    pub const PROP_SHARP: Self = Self(3);
    pub const PROP_LIN: Self = Self(4);
    pub const PROP_CONST: Self = Self(5);
    pub const PROP_RANDOM: Self = Self(6);
    pub const PROP_INVSQUARE: Self = Self(7);
    pub const PROP_MODE_MAX: Self = Self(8);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eTool_ProportionalFalloff {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eTool_ProportionalFalloff {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eTool_ProportionalFalloff {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eTool_ProportionalFalloff {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eTool_ProportionalFalloff {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eTool_ProportionalFalloff {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eTool_ProportionalFalloff {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eTool_ProportionalFalloff {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eTool_ProportionalEdit(pub i8);
#[allow(non_upper_case_globals)]
impl eTool_ProportionalEdit {
    pub const PROP_EDIT_USE: Self = Self(1);
    pub const PROP_EDIT_CONNECTED: Self = Self(2);
    pub const PROP_EDIT_PROJECTED: Self = Self(4);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eTool_ProportionalEdit {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eTool_ProportionalEdit {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eTool_ProportionalEdit {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eTool_ProportionalEdit {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eTool_ProportionalEdit {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eTool_ProportionalEdit {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eTool_ProportionalEdit {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eTool_ProportionalEdit {
    fn from(bits: i8) -> Self { Self(bits) }
}

pub const SCE_SNAP_TO_VERTEX: eSnapMode = eSnapMode::from_bits(eSnapMode::SCE_SNAP_TO_POINT.bits() | eSnapMode::SCE_SNAP_TO_EDGE_ENDPOINT.bits());

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eTool_WeightUser(pub i8);
#[allow(non_upper_case_globals)]
impl eTool_WeightUser {
    pub const OB_DRAW_GROUPUSER_NONE: Self = Self(0);
    pub const OB_DRAW_GROUPUSER_ACTIVE: Self = Self(1);
    pub const OB_DRAW_GROUPUSER_ALL: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eTool_WeightUser {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eTool_WeightUser {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eTool_WeightUser {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eTool_WeightUser {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eTool_WeightUser {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eTool_WeightUser {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eTool_WeightUser {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eTool_WeightUser {
    fn from(bits: i8) -> Self { Self(bits) }
}

pub const SCE_SNAP_TO_GEOM: eSnapMode = eSnapMode::from_bits(SCE_SNAP_TO_VERTEX.bits() | eSnapMode::SCE_SNAP_TO_EDGE.bits() | eSnapMode::SCE_SNAP_TO_FACE.bits() | eSnapMode::SCE_SNAP_TO_FACE_MIDPOINT.bits() | eSnapMode::SCE_SNAP_TO_EDGE_MIDPOINT.bits() | eSnapMode::SCE_SNAP_TO_EDGE_PERPENDICULAR.bits());

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eTool_Unwrapper(pub i8);
#[allow(non_upper_case_globals)]
impl eTool_Unwrapper {
    pub const UVCALC_UNWRAP_METHOD_ANGLE: Self = Self(0);
    pub const UVCALC_UNWRAP_METHOD_CONFORMAL: Self = Self(1);
    pub const UVCALC_UNWRAP_METHOD_MINIMUM_STRETCH: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eTool_Unwrapper {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eTool_Unwrapper {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eTool_Unwrapper {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eTool_Unwrapper {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eTool_Unwrapper {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eTool_Unwrapper {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eTool_Unwrapper {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eTool_Unwrapper {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eTool_UvCalcFlag(pub i8);
#[allow(non_upper_case_globals)]
impl eTool_UvCalcFlag {
    pub const UVCALC_FILLHOLES: Self = Self(1);
    pub const UVCALC_NO_ASPECT_CORRECT: Self = Self(2);
    pub const UVCALC_TRANSFORM_CORRECT_SLIDE: Self = Self(4);
    pub const UVCALC_USESUBSURF: Self = Self(8);
    pub const UVCALC_TRANSFORM_CORRECT: Self = Self(16);
    pub const UVCALC_TRANSFORM_CORRECT_KEEP_CONNECTED: Self = Self(32);
    pub const UVCALC_UNWRAP_NO_FLIP: Self = Self(64);
    pub const UVCALC_UNWRAP_USE_WEIGHTS: Self = Self(-128);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eTool_UvCalcFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eTool_UvCalcFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eTool_UvCalcFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eTool_UvCalcFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eTool_UvCalcFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eTool_UvCalcFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eTool_UvCalcFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eTool_UvCalcFlag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eTool_UvFlag(pub i8);
#[allow(non_upper_case_globals)]
impl eTool_UvFlag {
    pub const UV_FLAG_SELECT_SYNC: Self = Self(1);
    pub const UV_FLAG_SHOW_SAME_IMAGE: Self = Self(2);
    pub const UV_FLAG_SELECT_ISLAND: Self = Self(4);
    pub const UV_FLAG_CUSTOM_REGION: Self = Self(8);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eTool_UvFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eTool_UvFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eTool_UvFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eTool_UvFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eTool_UvFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eTool_UvFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eTool_UvFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eTool_UvFlag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eTool_UvSelectMode(pub i8);
#[allow(non_upper_case_globals)]
impl eTool_UvSelectMode {
    pub const UV_SELECT_VERT: Self = Self(1);
    pub const UV_SELECT_EDGE: Self = Self(2);
    pub const UV_SELECT_FACE: Self = Self(4);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eTool_UvSelectMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eTool_UvSelectMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eTool_UvSelectMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eTool_UvSelectMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eTool_UvSelectMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eTool_UvSelectMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eTool_UvSelectMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eTool_UvSelectMode {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eTool_UvSticky(pub i8);
#[allow(non_upper_case_globals)]
impl eTool_UvSticky {
    pub const UV_STICKY_LOCATION: Self = Self(0);
    pub const UV_STICKY_DISABLE: Self = Self(1);
    pub const UV_STICKY_VERT: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eTool_UvSticky {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eTool_UvSticky {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eTool_UvSticky {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eTool_UvSticky {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eTool_UvSticky {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eTool_UvSticky {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eTool_UvSticky {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eTool_UvSticky {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eGPencil_Flags(pub i8);
#[allow(non_upper_case_globals)]
impl eGPencil_Flags {
    pub const GP_USE_MULTI_FRAME_EDITING: Self = Self(1);
    pub const GP_TOOL_FLAG_RETAIN_LAST: Self = Self(2);
    pub const GP_TOOL_FLAG_PAINT_ONBACK: Self = Self(4);
    pub const GP_TOOL_FLAG_THUMBNAIL_LIST: Self = Self(8);
    pub const GP_TOOL_FLAG_CREATE_WEIGHTS: Self = Self(16);
    pub const GP_TOOL_FLAG_AUTOMERGE_STROKE: Self = Self(32);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eGPencil_Flags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eGPencil_Flags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eGPencil_Flags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eGPencil_Flags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eGPencil_Flags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eGPencil_Flags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eGPencil_Flags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eGPencil_Flags {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eGPencil_SimplifyFlags(pub i16);
#[allow(non_upper_case_globals)]
impl eGPencil_SimplifyFlags {
    pub const SIMPLIFY_GPENCIL_ENABLE: Self = Self(1);
    pub const SIMPLIFY_GPENCIL_ON_PLAY: Self = Self(2);
    pub const SIMPLIFY_GPENCIL_FILL: Self = Self(4);
    pub const SIMPLIFY_GPENCIL_MODIFIER: Self = Self(8);
    pub const SIMPLIFY_GPENCIL_FX: Self = Self(32);
    pub const SIMPLIFY_GPENCIL_TINT: Self = Self(128);
    pub const SIMPLIFY_GPENCIL_AA: Self = Self(256);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eGPencil_SimplifyFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eGPencil_SimplifyFlags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eGPencil_SimplifyFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eGPencil_SimplifyFlags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eGPencil_SimplifyFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eGPencil_SimplifyFlags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eGPencil_SimplifyFlags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eGPencil_SimplifyFlags {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eGPencil_Placement_Flags(pub i8);
#[allow(non_upper_case_globals)]
impl eGPencil_Placement_Flags {
    pub const GP_PROJECT_VIEWSPACE: Self = Self(1);
    pub const GP_PROJECT_DEPTH_VIEW: Self = Self(4);
    pub const GP_PROJECT_DEPTH_STROKE: Self = Self(8);
    pub const GP_PROJECT_DEPTH_STROKE_ENDPOINTS: Self = Self(16);
    pub const GP_PROJECT_CURSOR: Self = Self(32);
    pub const GP_PROJECT_DEPTH_STROKE_FIRST: Self = Self(64);
    pub const GP_PROJECT_DEPTH_ONLY_SELECTED: Self = Self(-128);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eGPencil_Placement_Flags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eGPencil_Placement_Flags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eGPencil_Placement_Flags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eGPencil_Placement_Flags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eGPencil_Placement_Flags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eGPencil_Placement_Flags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eGPencil_Placement_Flags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eGPencil_Placement_Flags {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eGPencil_Selectmode_types(pub i8);
#[allow(non_upper_case_globals)]
impl eGPencil_Selectmode_types {
    pub const GP_SELECTMODE_POINT: Self = Self(0);
    pub const GP_SELECTMODE_STROKE: Self = Self(1);
    pub const GP_SELECTMODE_SEGMENT: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eGPencil_Selectmode_types {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eGPencil_Selectmode_types {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eGPencil_Selectmode_types {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eGPencil_Selectmode_types {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eGPencil_Selectmode_types {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eGPencil_Selectmode_types {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eGPencil_Selectmode_types {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eGPencil_Selectmode_types {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eGPencil_GuideTypes(pub i8);
#[allow(non_upper_case_globals)]
impl eGPencil_GuideTypes {
    pub const GP_GUIDE_CIRCULAR: Self = Self(0);
    pub const GP_GUIDE_RADIAL: Self = Self(1);
    pub const GP_GUIDE_PARALLEL: Self = Self(2);
    pub const GP_GUIDE_GRID: Self = Self(3);
    pub const GP_GUIDE_ISO: Self = Self(4);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eGPencil_GuideTypes {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eGPencil_GuideTypes {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eGPencil_GuideTypes {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eGPencil_GuideTypes {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eGPencil_GuideTypes {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eGPencil_GuideTypes {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eGPencil_GuideTypes {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eGPencil_GuideTypes {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eGPencil_Guide_Reference(pub i8);
#[allow(non_upper_case_globals)]
impl eGPencil_Guide_Reference {
    pub const GP_GUIDE_REF_CURSOR: Self = Self(0);
    pub const GP_GUIDE_REF_CUSTOM: Self = Self(1);
    pub const GP_GUIDE_REF_OBJECT: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eGPencil_Guide_Reference {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eGPencil_Guide_Reference {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eGPencil_Guide_Reference {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eGPencil_Guide_Reference {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eGPencil_Guide_Reference {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eGPencil_Guide_Reference {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eGPencil_Guide_Reference {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eGPencil_Guide_Reference {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ToolSettings {
    pub vpaint: *mut VPaint,
    pub wpaint: *mut VPaint,
    pub sculpt: *mut Sculpt,
    pub uvsculpt: UvSculpt,
    pub gp_paint: *mut GpPaint,
    pub gp_vertexpaint: *mut GpVertexPaint,
    pub gp_sculptpaint: *mut GpSculptPaint,
    pub gp_weightpaint: *mut GpWeightPaint,
    pub curves_sculpt: *mut CurvesSculpt,
    pub vgroup_weight: f32,
    pub doublimit: f32,
    pub automerge: i8,
    pub object_flag: i8,
    pub selectmode: i8,
    pub unwrapper: eTool_Unwrapper,
    pub uvcalc_flag: eTool_UvCalcFlag,
    pub uv_flag: eTool_UvFlag,
    pub uv_selectmode: eTool_UvSelectMode,
    pub uv_sticky: eTool_UvSticky,
    pub uv_custom_region: rctf,
    pub uvcalc_margin: f32,
    pub uvcalc_iterations: i32,
    pub uvcalc_weight_factor: f32,
    pub uvcalc_weight_group: [i8; 64],
    pub autoik_chainlen: i16,
    pub gpencil_flags: eGPencil_Flags,
    pub gpencil_v3d_align: eGPencil_Placement_Flags,
    pub gpencil_v2d_align: eGPencil_Placement_Flags,
    pub annotate_v3d_align: eGPencil_Placement_Flags,
    pub annotate_thickness: i16,
    pub gpencil_surface_offset: f32,
    pub gpencil_selectmode_edit: eGPencil_Selectmode_types,
    pub gpencil_selectmode_sculpt: eGP_Sculpt_SelectMaskFlag,
    pub _pad0: [i8; 6],
    pub gp_sculpt: GP_Sculpt_Settings,
    pub gp_interpolate: GP_Interpolate_Settings,
    pub imapaint: ImagePaintSettings,
    pub paint_mode: PaintModeSettings,
    pub particle: ParticleEditSettings,
    pub proportional_size: f32,
    pub select_thresh: f32,
    pub keying_flag: i16,
    pub autokey_mode: eAutokey_Mode,
    pub keyframe_type: i8,
    pub edge_mode: i8,
    pub edge_mode_live_unwrap: i8,
    pub transform_pivot_point: i8,
    pub transform_flag: i8,
    pub snap_node_mode: i8,
    pub snap_mode: eSnapMode,
    pub snap_uv_mode: eSnapMode,
    pub snap_anim_mode: eSnapMode,
    pub snap_playhead_mode: eSnapMode,
    pub snap_flag: eSnapFlag,
    pub snap_flag_node: eSnapFlag,
    pub snap_flag_seq: eSnapFlag,
    pub snap_flag_anim: eSnapFlag,
    pub snap_flag_driver: eSnapFlag,
    pub snap_flag_playhead: eSnapFlag,
    pub snap_uv_flag: eSnapFlag,
    pub snap_target: eSnapSourceOP,
    pub snap_transform_mode_flag: eSnapTransformMode,
    pub snap_face_nearest_steps: i16,
    pub proportional_edit: i8,
    pub prop_mode: i8,
    pub proportional_objects: i8,
    pub proportional_mask: i8,
    pub proportional_action: i8,
    pub proportional_fcurve: i8,
    pub lock_markers: i8,
    pub auto_normalize: i8,
    pub wpaint_lock_relative: i8,
    pub multipaint: i8,
    pub weightuser: eTool_WeightUser,
    pub vgroupsubset: eVGroupSelect,
    pub gpencil_selectmode_vertex: eGP_Vertex_SelectMaskFlag,
    pub uv_sculpt_settings: i8,
    pub workspace_tool_type: i8,
    pub _pad5: [i8; 7],
    pub sculpt_paint_settings: i16,
    pub sculpt_paint_unified_size: i32,
    pub sculpt_paint_unified_unprojected_radius: f32,
    pub sculpt_paint_unified_alpha: f32,
    pub unified_paint_settings: UnifiedPaintSettings,
    pub curve_paint_settings: CurvePaintSettings,
    pub statvis: MeshStatVis,
    pub normal_vector: [f32; 3],
    pub _pad6: [i8; 4],
    pub custom_bevel_profile_preset: *mut CurveProfile,
    pub sequencer_tool_settings: *mut SequencerToolSettings,
    pub snap_mode_tools: eSnapMode,
    pub plane_axis: i8,
    pub plane_depth: eV3DPlaceDepth,
    pub plane_orient: eV3DPlaceOrient,
    pub use_plane_axis_auto: i8,
    pub _pad7: [i8; 2],
    pub snap_angle_increment_2d: f32,
    pub snap_angle_increment_2d_precision: f32,
    pub snap_angle_increment_3d: f32,
    pub snap_angle_increment_3d_precision: f32,
    pub snap_step_seconds: i16,
    pub snap_step_frames: i16,
    pub playhead_snap_distance: i32,
    pub anim_mirror_object: *mut Object,
    pub anim_relative_object: *mut Object,
    pub anim_mirror_bone: [i8; 64],
    pub fix_to_cam_flag: u8,
    pub _pad8: [i8; 7],
}
impl ToolSettings {
    /// Bitwise shallow copy, mirroring the C++ DNA shallow-copy
    /// constructor: pointer fields are duplicated, not owned twice
    /// in any ownership sense (these are raw non-owning pointers).
    pub fn shallow_copy(&self) -> Self {
        // SAFETY: Self is repr(C) plain data with raw-pointer fields;
        // a bitwise copy is exactly the documented C++ semantics.
        unsafe { core::ptr::read(self) }
    }
}
impl Default for ToolSettings {
    fn default() -> Self {
        Self {
            vpaint: core::ptr::null_mut(),
            wpaint: core::ptr::null_mut(),
            sculpt: core::ptr::null_mut(),
            uvsculpt: Default::default(),
            gp_paint: core::ptr::null_mut(),
            gp_vertexpaint: core::ptr::null_mut(),
            gp_sculptpaint: core::ptr::null_mut(),
            gp_weightpaint: core::ptr::null_mut(),
            curves_sculpt: core::ptr::null_mut(),
            vgroup_weight: 1.0,
            doublimit: 0.001,
            automerge: 0,
            object_flag: 1,
            selectmode: 1,
            unwrapper: eTool_Unwrapper::UVCALC_UNWRAP_METHOD_CONFORMAL,
            uvcalc_flag: eTool_UvCalcFlag::UVCALC_TRANSFORM_CORRECT_SLIDE,
            uv_flag: eTool_UvFlag::UV_FLAG_SELECT_SYNC,
            uv_selectmode: eTool_UvSelectMode::UV_SELECT_VERT,
            uv_sticky: eTool_UvSticky::UV_STICKY_LOCATION,
            uv_custom_region: Default::default(),
            uvcalc_margin: 0.001,
            uvcalc_iterations: 10,
            uvcalc_weight_factor: 1.0,
            uvcalc_weight_group: dna_char_array(b"uv_importance"),
            autoik_chainlen: 0,
            gpencil_flags: Default::default(),
            gpencil_v3d_align: eGPencil_Placement_Flags::GP_PROJECT_VIEWSPACE,
            gpencil_v2d_align: eGPencil_Placement_Flags::GP_PROJECT_VIEWSPACE,
            annotate_v3d_align: eGPencil_Placement_Flags::GP_PROJECT_VIEWSPACE | eGPencil_Placement_Flags::GP_PROJECT_CURSOR,
            annotate_thickness: 3,
            gpencil_surface_offset: 0.0,
            gpencil_selectmode_edit: eGPencil_Selectmode_types::GP_SELECTMODE_POINT,
            gpencil_selectmode_sculpt: Default::default(),
            _pad0: Default::default(),
            gp_sculpt: Default::default(),
            gp_interpolate: Default::default(),
            imapaint: Default::default(),
            paint_mode: Default::default(),
            particle: Default::default(),
            proportional_size: 1.0,
            select_thresh: 0.01,
            keying_flag: 0,
            autokey_mode: eAutokey_Mode::AUTOKEY_MODE_NORMAL,
            keyframe_type: 0,
            edge_mode: 0,
            edge_mode_live_unwrap: 0,
            transform_pivot_point: 3,
            transform_flag: 0,
            snap_node_mode: -128,
            snap_mode: eSnapMode::SCE_SNAP_TO_INCREMENT,
            snap_uv_mode: eSnapMode::SCE_SNAP_TO_INCREMENT,
            snap_anim_mode: eSnapMode::SCE_SNAP_TO_FRAME,
            snap_playhead_mode: eSnapMode::SCE_SNAP_TO_KEYS | eSnapMode::SCE_SNAP_TO_STRIPS,
            snap_flag: eSnapFlag::SCE_SNAP_TO_INCLUDE_EDITED | eSnapFlag::SCE_SNAP_TO_INCLUDE_NONEDITED,
            snap_flag_node: Default::default(),
            snap_flag_seq: eSnapFlag::SCE_SNAP,
            snap_flag_anim: eSnapFlag::SCE_SNAP,
            snap_flag_driver: Default::default(),
            snap_flag_playhead: Default::default(),
            snap_uv_flag: Default::default(),
            snap_target: eSnapSourceOP::SCE_SNAP_SOURCE_CLOSEST,
            snap_transform_mode_flag: eSnapTransformMode::SCE_SNAP_TRANSFORM_MODE_TRANSLATE,
            snap_face_nearest_steps: 1,
            proportional_edit: 0,
            prop_mode: 0,
            proportional_objects: 0,
            proportional_mask: 0,
            proportional_action: 0,
            proportional_fcurve: 0,
            lock_markers: 0,
            auto_normalize: 1,
            wpaint_lock_relative: 0,
            multipaint: 1,
            weightuser: eTool_WeightUser::OB_DRAW_GROUPUSER_ACTIVE,
            vgroupsubset: eVGroupSelect::WT_VGROUP_ALL,
            gpencil_selectmode_vertex: Default::default(),
            uv_sculpt_settings: 0,
            workspace_tool_type: 0,
            _pad5: Default::default(),
            sculpt_paint_settings: 0,
            sculpt_paint_unified_size: 0,
            sculpt_paint_unified_unprojected_radius: 0.0,
            sculpt_paint_unified_alpha: 0.0,
            unified_paint_settings: Default::default(),
            curve_paint_settings: Default::default(),
            statvis: Default::default(),
            normal_vector: Default::default(),
            _pad6: Default::default(),
            custom_bevel_profile_preset: core::ptr::null_mut(),
            sequencer_tool_settings: core::ptr::null_mut(),
            snap_mode_tools: eSnapMode(2111),
            plane_axis: 2,
            plane_depth: eV3DPlaceDepth::V3D_PLACE_DEPTH_SURFACE,
            plane_orient: eV3DPlaceOrient::V3D_PLACE_ORIENT_SURFACE,
            use_plane_axis_auto: 0,
            _pad7: Default::default(),
            snap_angle_increment_2d: 0.08726646259971647,
            snap_angle_increment_2d_precision: 0.017453292519943295,
            snap_angle_increment_3d: 0.08726646259971647,
            snap_angle_increment_3d_precision: 0.017453292519943295,
            snap_step_seconds: 1,
            snap_step_frames: 2,
            playhead_snap_distance: 20,
            anim_mirror_object: core::ptr::null_mut(),
            anim_relative_object: core::ptr::null_mut(),
            anim_mirror_bone: [0; 64],
            fix_to_cam_flag: 7,
            _pad8: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eUnit_System(pub i8);
#[allow(non_upper_case_globals)]
impl eUnit_System {
    pub const USER_UNIT_NONE: Self = Self(0);
    pub const USER_UNIT_METRIC: Self = Self(1);
    pub const USER_UNIT_IMPERIAL: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eUnit_System {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eUnit_System {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eUnit_System {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eUnit_System {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eUnit_System {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eUnit_System {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eUnit_System {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eUnit_System {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eUnit_Flag(pub i8);
#[allow(non_upper_case_globals)]
impl eUnit_Flag {
    pub const USER_UNIT_OPT_SPLIT: Self = Self(1);
    pub const USER_UNIT_ROT_RADIANS_DEPRECATED: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eUnit_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eUnit_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eUnit_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eUnit_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eUnit_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eUnit_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eUnit_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eUnit_Flag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eUnit_RotationSystem(pub i8);
#[allow(non_upper_case_globals)]
impl eUnit_RotationSystem {
    pub const USER_UNIT_ROT_DEGREES: Self = Self(0);
    pub const USER_UNIT_ROT_RADIANS: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eUnit_RotationSystem {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eUnit_RotationSystem {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eUnit_RotationSystem {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eUnit_RotationSystem {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eUnit_RotationSystem {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eUnit_RotationSystem {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eUnit_RotationSystem {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eUnit_RotationSystem {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct UnitSettings {
    pub scale_length: f32,
    pub system: i8,
    pub system_rotation: i8,
    pub flag: i16,
    pub length_unit: i8,
    pub mass_unit: i8,
    pub time_unit: i8,
    pub temperature_unit: i8,
    pub _pad: [i8; 4],
}
impl Default for UnitSettings {
    fn default() -> Self {
        Self {
            scale_length: 0.0,
            system: 0,
            system_rotation: 0,
            flag: 0,
            length_unit: 0,
            mass_unit: 0,
            time_unit: 0,
            temperature_unit: 0,
            _pad: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ePhysics_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl ePhysics_Flag {
    pub const PHYS_GLOBAL_GRAVITY: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ePhysics_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ePhysics_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ePhysics_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ePhysics_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ePhysics_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ePhysics_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ePhysics_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for ePhysics_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct PhysicsSettings {
    pub gravity: [f32; 3],
    pub flag: ePhysics_Flag,
    pub quick_cache_step: i32,
    pub _pad0: [i8; 4],
}
impl Default for PhysicsSettings {
    fn default() -> Self {
        Self {
            gravity: [0.0, 0.0, -9.81],
            flag: ePhysics_Flag::PHYS_GLOBAL_GRAVITY,
            quick_cache_step: 0,
            _pad0: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct DisplaySafeAreas {
    pub title: [f32; 2],
    pub action: [f32; 2],
    pub title_center: [f32; 2],
    pub action_center: [f32; 2],
}
impl Default for DisplaySafeAreas {
    fn default() -> Self {
        Self {
            title: [Default::default(), Default::default()],
            action: [Default::default(), Default::default()],
            title_center: [Default::default(), Default::default()],
            action_center: [Default::default(), Default::default()],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSceneDisplay_AA(pub i8);
#[allow(non_upper_case_globals)]
impl eSceneDisplay_AA {
    pub const SCE_DISPLAY_AA_OFF: Self = Self(0);
    pub const SCE_DISPLAY_AA_FXAA: Self = Self(1);
    pub const SCE_DISPLAY_AA_SAMPLES_5: Self = Self(5);
    pub const SCE_DISPLAY_AA_SAMPLES_8: Self = Self(8);
    pub const SCE_DISPLAY_AA_SAMPLES_11: Self = Self(11);
    pub const SCE_DISPLAY_AA_SAMPLES_16: Self = Self(16);
    pub const SCE_DISPLAY_AA_SAMPLES_32: Self = Self(32);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSceneDisplay_AA {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSceneDisplay_AA {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSceneDisplay_AA {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSceneDisplay_AA {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSceneDisplay_AA {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSceneDisplay_AA {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSceneDisplay_AA {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eSceneDisplay_AA {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct SceneDisplay {
    pub light_direction: [f32; 3],
    pub shadow_shift: f32,
    pub shadow_focus: f32,
    pub matcap_ssao_distance: f32,
    pub matcap_ssao_attenuation: f32,
    pub matcap_ssao_samples: i32,
    pub viewport_aa: eSceneDisplay_AA,
    pub render_aa: eSceneDisplay_AA,
    pub _pad: [i8; 6],
    pub shading: View3DShading,
}
impl Default for SceneDisplay {
    fn default() -> Self {
        Self {
            light_direction: [Default::default(), Default::default(), Default::default()],
            shadow_shift: 0.1,
            shadow_focus: 0.0,
            matcap_ssao_distance: 0.2,
            matcap_ssao_attenuation: 1.0,
            matcap_ssao_samples: 16,
            viewport_aa: eSceneDisplay_AA::SCE_DISPLAY_AA_FXAA,
            render_aa: eSceneDisplay_AA::SCE_DISPLAY_AA_SAMPLES_8,
            _pad: Default::default(),
            shading: Default::default(),
        }
    }
}

pub const USER_UNIT_ADAPTIVE: i32 = 255;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct RaytraceEEVEE_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl RaytraceEEVEE_Flag {
    pub const RAYTRACE_EEVEE_USE_DENOISE: Self = Self(1);
    pub const RAYTRACE_EEVEE_USE_BACKFACE: Self = Self(2);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for RaytraceEEVEE_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for RaytraceEEVEE_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for RaytraceEEVEE_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for RaytraceEEVEE_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for RaytraceEEVEE_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for RaytraceEEVEE_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for RaytraceEEVEE_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for RaytraceEEVEE_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct RaytraceEEVEE_DenoiseStages(pub i32);
#[allow(non_upper_case_globals)]
impl RaytraceEEVEE_DenoiseStages {
    pub const RAYTRACE_EEVEE_DENOISE_SPATIAL: Self = Self(1);
    pub const RAYTRACE_EEVEE_DENOISE_TEMPORAL: Self = Self(2);
    pub const RAYTRACE_EEVEE_DENOISE_BILATERAL: Self = Self(4);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for RaytraceEEVEE_DenoiseStages {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for RaytraceEEVEE_DenoiseStages {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for RaytraceEEVEE_DenoiseStages {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for RaytraceEEVEE_DenoiseStages {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for RaytraceEEVEE_DenoiseStages {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for RaytraceEEVEE_DenoiseStages {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for RaytraceEEVEE_DenoiseStages {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for RaytraceEEVEE_DenoiseStages {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct RaytraceEEVEE_Method(pub i32);
#[allow(non_upper_case_globals)]
impl RaytraceEEVEE_Method {
    pub const RAYTRACE_EEVEE_METHOD_PROBE: Self = Self(0);
    pub const RAYTRACE_EEVEE_METHOD_SCREEN: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for RaytraceEEVEE_Method {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for RaytraceEEVEE_Method {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for RaytraceEEVEE_Method {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for RaytraceEEVEE_Method {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for RaytraceEEVEE_Method {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for RaytraceEEVEE_Method {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for RaytraceEEVEE_Method {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for RaytraceEEVEE_Method {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct RaytraceEEVEE {
    pub screen_trace_quality: f32,
    pub screen_trace_thickness: f32,
    pub trace_max_roughness: f32,
    pub resolution_scale: i32,
    pub flag: RaytraceEEVEE_Flag,
    pub denoise_stages: RaytraceEEVEE_DenoiseStages,
    pub backface_radiance_scale: f32,
    pub _pad: [i8; 4],
}
impl Default for RaytraceEEVEE {
    fn default() -> Self {
        Self {
            screen_trace_quality: 0.25,
            screen_trace_thickness: 0.1,
            trace_max_roughness: 0.5,
            resolution_scale: 2,
            flag: RaytraceEEVEE_Flag::RAYTRACE_EEVEE_USE_DENOISE | RaytraceEEVEE_Flag::RAYTRACE_EEVEE_USE_BACKFACE,
            denoise_stages: RaytraceEEVEE_DenoiseStages::RAYTRACE_EEVEE_DENOISE_SPATIAL | RaytraceEEVEE_DenoiseStages::RAYTRACE_EEVEE_DENOISE_TEMPORAL | RaytraceEEVEE_DenoiseStages::RAYTRACE_EEVEE_DENOISE_BILATERAL,
            backface_radiance_scale: 0.25,
            _pad: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSceneEEVEE_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eSceneEEVEE_Flag {
    pub const SCE_EEVEE_VOLUMETRIC_SHADOWS: Self = Self(4);
    pub const SCE_EEVEE_GTAO_ENABLED: Self = Self(16);
    pub const SCE_EEVEE_MOTION_BLUR_ENABLED_DEPRECATED: Self = Self(512);
    pub const SCE_EEVEE_TAA_REPROJECTION: Self = Self(2048);
    pub const SCE_EEVEE_SSR_ENABLED: Self = Self(16384);
    pub const SCE_EEVEE_GI_AUTOBAKE: Self = Self(524288);
    pub const SCE_EEVEE_OVERSCAN: Self = Self(2097152);
    pub const SCE_EEVEE_DOF_JITTER: Self = Self(8388608);
    pub const SCE_EEVEE_SHADOW_ENABLED: Self = Self(16777216);
    pub const SCE_EEVEE_RAYTRACE_OPTIONS_SPLIT: Self = Self(33554432);
    pub const SCE_EEVEE_SHADOW_JITTERED_VIEWPORT: Self = Self(67108864);
    pub const SCE_EEVEE_VOLUME_CUSTOM_RANGE: Self = Self(134217728);
    pub const SCE_EEVEE_FAST_GI_ENABLED: Self = Self(268435456);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSceneEEVEE_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSceneEEVEE_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSceneEEVEE_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSceneEEVEE_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSceneEEVEE_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSceneEEVEE_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSceneEEVEE_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSceneEEVEE_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct FastGI_Method(pub i8);
#[allow(non_upper_case_globals)]
impl FastGI_Method {
    pub const FAST_GI_FULL: Self = Self(0);
    pub const FAST_GI_AO_ONLY: Self = Self(1);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for FastGI_Method {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for FastGI_Method {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for FastGI_Method {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for FastGI_Method {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for FastGI_Method {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for FastGI_Method {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for FastGI_Method {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for FastGI_Method {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct SceneEEVEE {
    pub flag: eSceneEEVEE_Flag,
    pub gi_diffuse_bounces: i32,
    pub gi_cubemap_resolution: i32,
    pub gi_visibility_resolution: i32,
    pub gi_glossy_clamp: f32,
    pub gi_irradiance_pool_size: i32,
    pub _pad0: [i8; 4],
    pub taa_samples: i32,
    pub taa_render_samples: i32,
    pub volumetric_start: f32,
    pub volumetric_end: f32,
    pub volumetric_tile_size: i32,
    pub volumetric_samples: i32,
    pub volumetric_sample_distribution: f32,
    pub volumetric_light_clamp: f32,
    pub volumetric_shadow_samples: i32,
    pub volumetric_ray_depth: i32,
    pub gtao_distance: f32,
    pub gtao_thickness: f32,
    pub fast_gi_bias: f32,
    pub fast_gi_resolution: i32,
    pub fast_gi_step_count: i32,
    pub fast_gi_ray_count: i32,
    pub fast_gi_quality: f32,
    pub fast_gi_distance: f32,
    pub fast_gi_thickness_near: f32,
    pub fast_gi_method: FastGI_Method,
    pub _pad1: [i8; 7],
    pub bokeh_overblur: f32,
    pub bokeh_max_size: f32,
    pub bokeh_threshold: f32,
    pub bokeh_neighbor_max: f32,
    pub motion_blur_samples: i32,
    pub motion_blur_max: i32,
    pub motion_blur_steps: i32,
    pub motion_blur_position_deprecated: i32,
    pub motion_blur_shutter_deprecated: f32,
    pub motion_blur_depth_scale: f32,
    pub shadow_cube_size_deprecated: i32,
    pub shadow_pool_size: i32,
    pub shadow_ray_count: i32,
    pub shadow_step_count: i32,
    pub shadow_resolution_scale: f32,
    pub clamp_surface_direct: f32,
    pub clamp_surface_indirect: f32,
    pub clamp_volume_direct: f32,
    pub clamp_volume_indirect: f32,
    pub direct_light_intensity: f32,
    pub indirect_light_intensity: f32,
    pub ray_tracing_method: RaytraceEEVEE_Method,
    pub ray_tracing_options: RaytraceEEVEE,
    pub overscan: f32,
    pub light_threshold: f32,
    pub time_limit: f32,
    pub _pad2: [i8; 12],
}
impl SceneEEVEE {
    /// Bitwise shallow copy, mirroring the C++ DNA shallow-copy
    /// constructor: pointer fields are duplicated, not owned twice
    /// in any ownership sense (these are raw non-owning pointers).
    pub fn shallow_copy(&self) -> Self {
        // SAFETY: Self is repr(C) plain data with raw-pointer fields;
        // a bitwise copy is exactly the documented C++ semantics.
        unsafe { core::ptr::read(self) }
    }
}
impl Clone for SceneEEVEE {
    /// DNA shallow copy (see `shallow_copy`): raw-pointer fields are
    /// duplicated by value, exactly as in the C++ DNA copy.
    fn clone(&self) -> Self { self.shallow_copy() }
}
impl Default for SceneEEVEE {
    fn default() -> Self {
        Self {
            flag: eSceneEEVEE_Flag::SCE_EEVEE_TAA_REPROJECTION | eSceneEEVEE_Flag::SCE_EEVEE_SHADOW_ENABLED,
            gi_diffuse_bounces: 3,
            gi_cubemap_resolution: 512,
            gi_visibility_resolution: 32,
            gi_glossy_clamp: 0.0,
            gi_irradiance_pool_size: 16,
            _pad0: Default::default(),
            taa_samples: 16,
            taa_render_samples: 64,
            volumetric_start: 0.1,
            volumetric_end: 100.0,
            volumetric_tile_size: 8,
            volumetric_samples: 64,
            volumetric_sample_distribution: 0.8,
            volumetric_light_clamp: 0.0,
            volumetric_shadow_samples: 16,
            volumetric_ray_depth: 16,
            gtao_distance: 0.0,
            gtao_thickness: 0.0,
            fast_gi_bias: 0.05,
            fast_gi_resolution: 2,
            fast_gi_step_count: 8,
            fast_gi_ray_count: 2,
            fast_gi_quality: 0.25,
            fast_gi_distance: 0.0,
            fast_gi_thickness_near: 0.1,
            fast_gi_method: FastGI_Method::FAST_GI_FULL,
            _pad1: Default::default(),
            bokeh_overblur: 5.0,
            bokeh_max_size: 100.0,
            bokeh_threshold: 1.0,
            bokeh_neighbor_max: 10.0,
            motion_blur_samples: 0,
            motion_blur_max: 32,
            motion_blur_steps: 1,
            motion_blur_position_deprecated: 0,
            motion_blur_shutter_deprecated: 0.0,
            motion_blur_depth_scale: 100.0,
            shadow_cube_size_deprecated: 0,
            shadow_pool_size: 512,
            shadow_ray_count: 1,
            shadow_step_count: 6,
            shadow_resolution_scale: 1.0,
            clamp_surface_direct: 0.0,
            clamp_surface_indirect: 10.0,
            clamp_volume_direct: 0.0,
            clamp_volume_indirect: 0.0,
            direct_light_intensity: 1.0,
            indirect_light_intensity: 1.0,
            ray_tracing_method: RaytraceEEVEE_Method::RAYTRACE_EEVEE_METHOD_SCREEN,
            ray_tracing_options: Default::default(),
            overscan: 3.0,
            light_threshold: 0.01,
            time_limit: 0.0,
            _pad2: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct SceneGpencil {
    pub smaa_threshold: f32,
    pub smaa_threshold_render: f32,
    pub aa_samples: i32,
    pub motion_blur_steps: i32,
}
impl Default for SceneGpencil {
    fn default() -> Self {
        Self {
            smaa_threshold: 1.0,
            smaa_threshold_render: 0.25,
            aa_samples: 8,
            motion_blur_steps: 8,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSceneHydra_ExportMethod(pub i32);
#[allow(non_upper_case_globals)]
impl eSceneHydra_ExportMethod {
    pub const SCE_HYDRA_EXPORT_HYDRA: Self = Self(0);
    pub const SCE_HYDRA_EXPORT_USD: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSceneHydra_ExportMethod {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSceneHydra_ExportMethod {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSceneHydra_ExportMethod {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSceneHydra_ExportMethod {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSceneHydra_ExportMethod {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSceneHydra_ExportMethod {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSceneHydra_ExportMethod {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eSceneHydra_ExportMethod {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct SceneHydra {
    pub export_method: eSceneHydra_ExportMethod,
    pub _pad0: i32,
}
impl Default for SceneHydra {
    fn default() -> Self {
        Self {
            export_method: eSceneHydra_ExportMethod::SCE_HYDRA_EXPORT_HYDRA,
            _pad0: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eScene_OrientationSlot(pub i32);
#[allow(non_upper_case_globals)]
impl eScene_OrientationSlot {
    pub const SCE_ORIENT_DEFAULT: Self = Self(0);
    pub const SCE_ORIENT_TRANSLATE: Self = Self(1);
    pub const SCE_ORIENT_ROTATE: Self = Self(2);
    pub const SCE_ORIENT_SCALE: Self = Self(3);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eScene_OrientationSlot {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eScene_OrientationSlot {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eScene_OrientationSlot {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eScene_OrientationSlot {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eScene_OrientationSlot {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eScene_OrientationSlot {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eScene_OrientationSlot {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eScene_OrientationSlot {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct TransformOrientationSlot {
    pub r#type: i32,
    pub index_custom: i32,
    pub flag: i8,
    pub _pad0: [i8; 7],
}
impl Default for TransformOrientationSlot {
    fn default() -> Self {
        Self {
            r#type: 0,
            index_custom: 0,
            flag: 0,
            _pad0: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct SceneCompositorEffectFlags(pub u8);
#[allow(non_upper_case_globals)]
impl SceneCompositorEffectFlags {
    pub const None: Self = Self(0);
    pub const EnableForRender: Self = Self(1);
    pub const EnableForPreview: Self = Self(2);
    pub const IsActive: Self = Self(4);
    pub const ShowNodeGroupSelector: Self = Self(8);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn from_bits(bits: u8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for SceneCompositorEffectFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for SceneCompositorEffectFlags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for SceneCompositorEffectFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for SceneCompositorEffectFlags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for SceneCompositorEffectFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for SceneCompositorEffectFlags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for SceneCompositorEffectFlags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u8> for SceneCompositorEffectFlags {
    fn from(bits: u8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct SceneCompositorEffect {
    pub next: *mut SceneCompositorEffect,
    pub previous: *mut SceneCompositorEffect,
    pub name: [i8; 64],
    pub node_group: *mut bNodeTree,
    pub system_properties: *mut IDProperty,
    pub flags: SceneCompositorEffectFlags,
    pub _pad0: [i8; 1],
    pub ui_panel_data_expansion: uiPanelDataExpansion,
    pub _pad1: [i8; 4],
}
impl Default for SceneCompositorEffect {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            previous: core::ptr::null_mut(),
            name: [0; 64],
            node_group: core::ptr::null_mut(),
            system_properties: core::ptr::null_mut(),
            flags: SceneCompositorEffectFlags(11),
            _pad0: Default::default(),
            ui_panel_data_expansion: uiPanelDataExpansion::UI_PANEL_DATA_EXPAND_ROOT,
            _pad1: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eScene_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl eScene_Flag {
    pub const SCE_DS_SELECTED: Self = Self(1);
    pub const SCE_DS_COLLAPSED: Self = Self(2);
    pub const SCE_NLA_EDIT_ON: Self = Self(4);
    pub const SCE_FRAME_DROP: Self = Self(8);
    pub const SCE_KEYS_NO_SELONLY: Self = Self(16);
    pub const SCE_READFILE_LIBLINK_NEED_SETSCENE_CHECK: Self = Self(32);
    pub const SCE_CUSTOM_SIMULATION_RANGE: Self = Self(64);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eScene_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eScene_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eScene_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eScene_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eScene_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eScene_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eScene_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eScene_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eScenePlaybackLoopMode(pub u8);
#[allow(non_upper_case_globals)]
impl eScenePlaybackLoopMode {
    pub const SCE_LOOP_MODE_INFINITE: Self = Self(0);
    pub const SCE_LOOP_MODE_STOP_END_FRAME: Self = Self(1);
    pub const SCE_LOOP_MODE_STOP_START_FRAME: Self = Self(2);
    pub const SCE_LOOP_MODE_RESTORE: Self = Self(3);
    pub const SCE_LOOP_MODE_BOUNCE: Self = Self(4);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn from_bits(bits: u8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eScenePlaybackLoopMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eScenePlaybackLoopMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eScenePlaybackLoopMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eScenePlaybackLoopMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eScenePlaybackLoopMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eScenePlaybackLoopMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eScenePlaybackLoopMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u8> for eScenePlaybackLoopMode {
    fn from(bits: u8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eScene_IterFlag(pub i32);
#[allow(non_upper_case_globals)]
impl eScene_IterFlag {
    pub const F_START: Self = Self(0);
    pub const F_SCENE: Self = Self(1);
    pub const F_DUPLI: Self = Self(3);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eScene_IterFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eScene_IterFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eScene_IterFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eScene_IterFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eScene_IterFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eScene_IterFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eScene_IterFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eScene_IterFlag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Debug)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct Scene {
    pub id: ID,
    pub adt: *mut AnimData,
    pub camera: *mut Object,
    pub world: *mut World,
    pub set: *mut Scene,
    pub base: ListBaseT<Base>,
    pub basact: *mut Base,
    pub cursor: View3DCursor,
    pub lay: u32,
    pub layact: i32,
    pub _pad2: [i8; 4],
    pub flag: i16,
    pub use_nodes: i8,
    pub _pad3: [i8; 1],
    pub nodetree: *mut bNodeTree,
    pub compositing_node_group: *mut bNodeTree,
    pub compositor_effects: ListBaseT<SceneCompositorEffect>,
    pub ed: *mut Editing,
    pub toolsettings: *mut ToolSettings,
    pub safe_areas: DisplaySafeAreas,
    pub r: RenderData,
    pub audio: AudioData,
    pub markers: ListBaseT<TimeMarker>,
    pub transform_spaces: ListBaseT<TransformOrientation>,
    pub orientation_slots: [TransformOrientationSlot; 4],
    pub fps_info: *mut core::ffi::c_void,
    pub depsgraph_hash: *mut SceneDepsgraphsMap,
    pub playback_loop_mode: eScenePlaybackLoopMode,
    pub _pad7: [i8; 3],
    pub active_keyingset: i32,
    pub keyingsets: ListBaseT<KeyingSet>,
    pub unit: UnitSettings,
    pub gpd: *mut bGPdata,
    pub clip: *mut MovieClip,
    pub physics_settings: PhysicsSettings,
    pub customdata_mask: CustomData_MeshMasks,
    pub customdata_mask_modal: CustomData_MeshMasks,
    pub view_settings: ColorManagedViewSettings,
    pub display_settings: ColorManagedDisplaySettings,
    pub sequencer_colorspace_settings: ColorManagedColorspaceSettings,
    pub rigidbody_world: *mut RigidBodyWorld,
    pub preview: *mut PreviewImage,
    pub view_layers: ListBaseT<ViewLayer>,
    pub master_collection: *mut Collection,
    pub layer_properties: *mut IDProperty,
    pub simulation_frame_start: i32,
    pub simulation_frame_end: i32,
    pub display: SceneDisplay,
    pub eevee: SceneEEVEE,
    pub grease_pencil_settings: SceneGpencil,
    pub hydra: SceneHydra,
    pub dynamic_override: *mut DynamicOverride,
    pub _pad4: *mut core::ffi::c_void,
    pub runtime: *mut SceneRuntime,
}
impl Scene {
    pub const id_type: ID_Type = ID_Type::ID_SCE;

    pub fn frames_per_second(&self) -> f64 {
        f64::from(self.r.frs_sec) / f64::from(self.r.frs_sec_base)
    }
    pub fn playback_start(&self) -> i32 {
        if self.r.flag & eRender_Flag::SCER_PRV_RANGE.0 != 0 {
            self.r.psfra
        } else {
            self.r.sfra
        }
    }
    pub fn playback_end(&self) -> i32 {
        if self.r.flag & eRender_Flag::SCER_PRV_RANGE.0 != 0 {
            self.r.pefra
        } else {
            self.r.efra
        }
    }
    /// Bitwise shallow copy, mirroring the C++ DNA shallow-copy
    /// constructor: pointer fields are duplicated, not owned twice
    /// in any ownership sense (these are raw non-owning pointers).
    pub fn shallow_copy(&self) -> Self {
        // SAFETY: Self is repr(C) plain data with raw-pointer fields;
        // a bitwise copy is exactly the documented C++ semantics.
        unsafe { core::ptr::read(self) }
    }
}
impl Default for Scene {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: core::ptr::null_mut(),
            camera: core::ptr::null_mut(),
            world: core::ptr::null_mut(),
            set: core::ptr::null_mut(),
            base: ListBaseT::EMPTY,
            basact: core::ptr::null_mut(),
            cursor: Default::default(),
            lay: 0,
            layact: 0,
            _pad2: Default::default(),
            flag: 0,
            use_nodes: 0,
            _pad3: Default::default(),
            nodetree: core::ptr::null_mut(),
            compositing_node_group: core::ptr::null_mut(),
            compositor_effects: ListBaseT::EMPTY,
            ed: core::ptr::null_mut(),
            toolsettings: core::ptr::null_mut(),
            safe_areas: Default::default(),
            r: Default::default(),
            audio: Default::default(),
            markers: ListBaseT::EMPTY,
            transform_spaces: ListBaseT::EMPTY,
            orientation_slots: Default::default(),
            fps_info: core::ptr::null_mut(),
            depsgraph_hash: core::ptr::null_mut(),
            playback_loop_mode: eScenePlaybackLoopMode::SCE_LOOP_MODE_INFINITE,
            _pad7: Default::default(),
            active_keyingset: 0,
            keyingsets: ListBaseT::EMPTY,
            unit: Default::default(),
            gpd: core::ptr::null_mut(),
            clip: core::ptr::null_mut(),
            physics_settings: Default::default(),
            customdata_mask: Default::default(),
            customdata_mask_modal: Default::default(),
            view_settings: Default::default(),
            display_settings: Default::default(),
            sequencer_colorspace_settings: Default::default(),
            rigidbody_world: core::ptr::null_mut(),
            preview: core::ptr::null_mut(),
            view_layers: ListBaseT::EMPTY,
            master_collection: core::ptr::null_mut(),
            layer_properties: core::ptr::null_mut(),
            simulation_frame_start: 1,
            simulation_frame_end: 250,
            display: Default::default(),
            eevee: Default::default(),
            grease_pencil_settings: Default::default(),
            hydra: Default::default(),
            dynamic_override: core::ptr::null_mut(),
            _pad4: core::ptr::null_mut(),
            runtime: core::ptr::null_mut(),
        }
    }
}

pub const RE_engine_id_BLENDER_EEVEE: &str = "BLENDER_EEVEE";

pub const RE_engine_id_BLENDER_WORKBENCH: &str = "BLENDER_WORKBENCH";

pub const RE_engine_id_CYCLES: &str = "CYCLES";

pub const RE_engine_id_BLENDER_EEVEE_NEXT: &str = "BLENDER_EEVEE_NEXT";

pub const MAXFRAME: i32 = 1048574;

pub const MAXFRAMEF: f32 = 1048574.0;

pub const MINFRAME: i32 = 0;

pub const MINFRAMEF: f32 = 0.0;

pub const MINAFRAME: i32 = -1048574;

pub const MINAFRAMEF: f32 = -1048574.0;

/// `BASE_SELECTABLE` from the original header. `visible` is the result of
/// the viewport visibility test (`BASE_VISIBLE`), `object_type_exclude_select`
/// is `View3D.object_type_exclude_select` (0 when there is no viewport), and
/// `object_type` is `Base.object.type`.
pub fn base_selectable(
    visible: bool,
    has_viewport: bool,
    object_type_exclude_select: i32,
    object_type: ObjectType,
    base_flag: eBase_Flag,
) -> bool {
    visible
        && (!has_viewport || ((1i32 << object_type.0) & object_type_exclude_select) == 0)
        && base_flag.contains(eBase_Flag::BASE_SELECTABLE)
}

/// `BASE_SELECTED` from the original header; `visible` is `BASE_VISIBLE`.
pub fn base_selected(visible: bool, base_flag: eBase_Flag) -> bool {
    visible && base_flag.contains(eBase_Flag::BASE_SELECTED)
}

/// `BASE_EDITABLE` from the original header. Inputs are the macro's field
/// accesses: viewport visibility, whether the object ID is editable, whether
/// it is a real library override, and that override's flag word
/// (`LIBOVERRIDE_FLAG_SYSTEM_DEFINED` is bit 1).
pub fn base_editable(
    visible: bool,
    id_editable: bool,
    is_override_library_real: bool,
    override_library_flag: i16,
) -> bool {
    visible
        && id_editable
        && (!is_override_library_real || (override_library_flag & (1 << 1)) == 0)
}

/// `BASE_SELECTED_EDITABLE` from the original header; see `base_editable`.
pub fn base_selected_editable(
    visible: bool,
    id_editable: bool,
    is_override_library_real: bool,
    override_library_flag: i16,
    base_flag: eBase_Flag,
) -> bool {
    base_editable(visible, id_editable, is_override_library_real, override_library_flag)
        && base_flag.contains(eBase_Flag::BASE_SELECTED)
}

/// `OBEDIT_FROM_OBACT` from the original header; `mode` is `Object.mode`.
pub fn obedit_from_obact(ob: *mut Object, mode: eObjectMode) -> *mut Object {
    if !ob.is_null() && mode.contains(eObjectMode::OB_MODE_EDIT) {
        ob
    } else {
        core::ptr::null_mut()
    }
}

/// `OBPOSE_FROM_OBACT` from the original header; `mode` is `Object.mode`.
pub fn obpose_from_obact(ob: *mut Object, mode: eObjectMode) -> *mut Object {
    if !ob.is_null() && mode.contains(eObjectMode::OB_MODE_POSE) {
        ob
    } else {
        core::ptr::null_mut()
    }
}

/// `OBWEIGHTPAINT_ALL_FROM_OBACT` from the original header; `mode` is
/// `Object.mode` and the weight-paint mask is `OB_MODE_ALL_WEIGHT_PAINT`.
pub fn obweightpaint_all_from_obact(ob: *mut Object, mode: eObjectMode) -> *mut Object {
    if !ob.is_null()
        && mode.intersects(eObjectMode::OB_MODE_WEIGHT_PAINT | eObjectMode::OB_MODE_WEIGHT_GREASE_PENCIL)
    {
        ob
    } else {
        core::ptr::null_mut()
    }
}

/// `V3D_CAMERA_LOCAL` from the original header; inputs are
/// `View3D.scenelock` and `View3D.camera`.
pub fn v3d_camera_local(scenelock: bool, camera: *mut Object) -> *mut Object {
    if !scenelock && !camera.is_null() {
        camera
    } else {
        core::ptr::null_mut()
    }
}

/// `V3D_CAMERA_SCENE` from the original header; inputs are
/// `View3D.scenelock`, `View3D.camera` and `Scene.camera`.
pub fn v3d_camera_scene(
    scenelock: bool,
    viewport_camera: *mut Object,
    scene_camera: *mut Object,
) -> *mut Object {
    if !scenelock && !viewport_camera.is_null() {
        viewport_camera
    } else {
        scene_camera
    }
}

/// `PRVRANGEON` from the original header; `flag` is `Scene.r.flag`.
pub fn prv_range_on(flag: i16) -> bool {
    flag & eRender_Flag::SCER_PRV_RANGE.0 != 0
}

/// `FRA2TIME` from the original header; `frs_sec`/`frs_sec_base` are
/// `Scene.r.frs_sec` and `Scene.r.frs_sec_base`.
pub fn fra2time(frs_sec: i16, frs_sec_base: f32, frame: f64) -> f64 {
    (f64::from(frs_sec_base) * frame) / f64::from(frs_sec)
}

/// `TIME2FRA` from the original header; see `fra2time`.
pub fn time2fra(frs_sec: i16, frs_sec_base: f32, time: f64) -> f64 {
    (f64::from(frs_sec) * time) / f64::from(frs_sec_base)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dna_defaults_and_values() {
        assert_eq!(eFFMpegEncoder::FFM_ENCODER_SOFTWARE.0, 0);
        assert_eq!(eFFMpegEncoder::FFM_ENCODER_HARDWARE.0, 1);
        assert_eq!(core::mem::size_of::<eFFMpegEncoder>(), core::mem::size_of::<i32>());
        assert_eq!(eFFMpegPreset::FFM_PRESET_NONE.0, 0);
        assert_eq!(eFFMpegPreset::FFM_PRESET_REALTIME.0, 12);
        assert_eq!(core::mem::size_of::<eFFMpegPreset>(), core::mem::size_of::<i32>());
        assert_eq!(eFFMpegCrf::FFM_CRF_NONE.0, -1);
        assert_eq!(eFFMpegCrf::FFM_CRF_CUSTOM.0, 128);
        assert_eq!(core::mem::size_of::<eFFMpegCrf>(), core::mem::size_of::<i32>());
        assert_eq!(eFFMpegAudioChannels::FFM_CHANNELS_MONO.0, 1);
        assert_eq!(eFFMpegAudioChannels::FFM_CHANNELS_SURROUND71.0, 8);
        assert_eq!(core::mem::size_of::<eFFMpegAudioChannels>(), core::mem::size_of::<i32>());
        assert_eq!(eFFMpegProresProfile::FFM_PRORES_PROFILE_422_PROXY.0, 0);
        assert_eq!(eFFMpegProresProfile::FFM_PRORES_PROFILE_4444_XQ.0, 5);
        assert_eq!(core::mem::size_of::<eFFMpegProresProfile>(), core::mem::size_of::<i32>());
        assert_eq!(IMB_Ffmpeg_Codec_ID::FFMPEG_CODEC_ID_NONE.0, 0);
        assert_eq!(IMB_Ffmpeg_Codec_ID::FFMPEG_CODEC_ID_OPUS.0, 86076);
        assert_eq!(core::mem::size_of::<IMB_Ffmpeg_Codec_ID>(), core::mem::size_of::<i32>());
        assert_eq!(eFFMpegCodec_Flag::FFMPEG_MULTIPLEX_AUDIO.0, 1);
        assert_eq!(eFFMpegCodec_Flag::FFMPEG_USE_MAX_B_FRAMES.0, 8);
        assert_eq!(core::mem::size_of::<eFFMpegCodec_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eAudio_Flag::AUDIO_MUTE.0, 1);
        assert_eq!(eAudio_Flag::AUDIO_VOLUME_ANIMATED.0, 8);
        assert_eq!(core::mem::size_of::<eAudio_Flag>(), core::mem::size_of::<i16>());
        assert_eq!(MediaType::MEDIA_TYPE_IMAGE.0, 0);
        assert_eq!(MediaType::MEDIA_TYPE_VIDEO.0, 2);
        assert_eq!(core::mem::size_of::<MediaType>(), core::mem::size_of::<i8>());
        assert_eq!(eMediaType_Legacy::R_IMF_IMTYPE_TARGA.0, 0);
        assert_eq!(eMediaType_Legacy::R_IMF_IMTYPE_INVALID.0, -1);
        assert_eq!(core::mem::size_of::<eMediaType_Legacy>(), core::mem::size_of::<i8>());
        assert_eq!(eMediaType_Flag::R_IMF_FLAG_PREVIEW_JPG.0, 2);
        assert_eq!(core::mem::size_of::<eMediaType_Flag>(), core::mem::size_of::<i8>());
        assert_eq!(eImageFormatDepth::R_IMF_CHAN_DEPTH_8.0, 2);
        assert_eq!(eImageFormatDepth::R_IMF_CHAN_DEPTH_32.0, 64);
        assert_eq!(core::mem::size_of::<eImageFormatDepth>(), core::mem::size_of::<i8>());
        assert_eq!(eMediaType_ExrCodec::R_IMF_EXR_CODEC_NONE.0, 0);
        assert_eq!(eMediaType_ExrCodec::R_IMF_EXR_CODEC_MAX.0, 11);
        assert_eq!(core::mem::size_of::<eMediaType_ExrCodec>(), core::mem::size_of::<i8>());
        assert_eq!(eMediaType_ExrFlag::R_IMF_EXR_FLAG_MULTIPART.0, 1);
        assert_eq!(core::mem::size_of::<eMediaType_ExrFlag>(), core::mem::size_of::<i8>());
        assert_eq!(eMediaType_Jp2Flag::R_IMF_JP2_FLAG_YCC.0, 1);
        assert_eq!(eMediaType_Jp2Flag::R_IMF_JP2_FLAG_CINE_48.0, 4);
        assert_eq!(core::mem::size_of::<eMediaType_Jp2Flag>(), core::mem::size_of::<i8>());
        assert_eq!(eMediaType_Jp2Codec::R_IMF_JP2_CODEC_JP2.0, 0);
        assert_eq!(eMediaType_Jp2Codec::R_IMF_JP2_CODEC_J2K.0, 1);
        assert_eq!(core::mem::size_of::<eMediaType_Jp2Codec>(), core::mem::size_of::<i8>());
        assert_eq!(eMediaType_CineonFlag::R_IMF_CINEON_FLAG_LOG.0, 1);
        assert_eq!(core::mem::size_of::<eMediaType_CineonFlag>(), core::mem::size_of::<i8>());
        assert_eq!(eMediaType_TiffCodec::R_IMF_TIFF_CODEC_DEFLATE.0, 0);
        assert_eq!(eMediaType_TiffCodec::R_IMF_TIFF_CODEC_NONE.0, 3);
        assert_eq!(core::mem::size_of::<eMediaType_TiffCodec>(), core::mem::size_of::<i8>());
        assert_eq!(eMediaType_ColorManagement::R_IMF_COLOR_MANAGEMENT_FOLLOW_SCENE.0, 0);
        assert_eq!(eMediaType_ColorManagement::R_IMF_COLOR_MANAGEMENT_OVERRIDE.0, 1);
        assert_eq!(core::mem::size_of::<eMediaType_ColorManagement>(), core::mem::size_of::<i8>());
        assert_eq!(eBakeType::R_BAKE_NORMALS.0, 0);
        assert_eq!(eBakeType::R_BAKE_VECTOR_DISPLACEMENT.0, 3);
        assert_eq!(core::mem::size_of::<eBakeType>(), core::mem::size_of::<i32>());
        assert_eq!(eBake_Flag::R_BAKE_CLEAR.0, 1);
        assert_eq!(eBake_Flag::R_BAKE_AUTO_NAME.0, 1024);
        assert_eq!(core::mem::size_of::<eBake_Flag>(), core::mem::size_of::<i16>());
        assert_eq!(eBakeMarginType::R_BAKE_ADJACENT_FACES.0, 0);
        assert_eq!(eBakeMarginType::R_BAKE_EXTEND.0, 1);
        assert_eq!(core::mem::size_of::<eBakeMarginType>(), core::mem::size_of::<i8>());
        assert_eq!(eBakeNormalSwizzle::R_BAKE_POSX.0, 0);
        assert_eq!(eBakeNormalSwizzle::R_BAKE_NEGZ.0, 5);
        assert_eq!(core::mem::size_of::<eBakeNormalSwizzle>(), core::mem::size_of::<i8>());
        assert_eq!(eBakeTarget::R_BAKE_TARGET_IMAGE_TEXTURES.0, 0);
        assert_eq!(eBakeTarget::R_BAKE_TARGET_VERTEX_COLORS.0, 1);
        assert_eq!(core::mem::size_of::<eBakeTarget>(), core::mem::size_of::<i8>());
        assert_eq!(eBakeSaveMode::R_BAKE_SAVE_INTERNAL.0, 0);
        assert_eq!(eBakeSaveMode::R_BAKE_SAVE_EXTERNAL.0, 1);
        assert_eq!(core::mem::size_of::<eBakeSaveMode>(), core::mem::size_of::<i8>());
        assert_eq!(eBakeViewFrom::R_BAKE_VIEW_FROM_ABOVE_SURFACE.0, 0);
        assert_eq!(eBakeViewFrom::R_BAKE_VIEW_FROM_ACTIVE_CAMERA.0, 1);
        assert_eq!(core::mem::size_of::<eBakeViewFrom>(), core::mem::size_of::<i8>());
        assert_eq!(eBakePassFilter::R_BAKE_PASS_FILTER_NONE.0, 0);
        assert_eq!(eBakePassFilter::R_BAKE_PASS_FILTER_COLOR.0, 256);
        assert_eq!(core::mem::size_of::<eBakePassFilter>(), core::mem::size_of::<i32>());
        assert_eq!(eBakeSpace::R_BAKE_SPACE_CAMERA.0, 0);
        assert_eq!(eBakeSpace::R_BAKE_SPACE_TANGENT.0, 3);
        assert_eq!(core::mem::size_of::<eBakeSpace>(), core::mem::size_of::<i8>());
        assert_eq!(eQualityOption::SCE_PERF_HQ_NORMALS.0, 1);
        assert_eq!(core::mem::size_of::<eQualityOption>(), core::mem::size_of::<i16>());
        assert_eq!(eHairType::SCE_HAIR_SHAPE_STRAND.0, 0);
        assert_eq!(eHairType::SCE_HAIR_SHAPE_CYLINDER.0, 2);
        assert_eq!(core::mem::size_of::<eHairType>(), core::mem::size_of::<i16>());
        assert_eq!(eRender_MotionBlurPosition::SCE_MB_CENTER.0, 0);
        assert_eq!(eRender_MotionBlurPosition::SCE_MB_END.0, 2);
        assert_eq!(core::mem::size_of::<eRender_MotionBlurPosition>(), core::mem::size_of::<i32>());
        assert_eq!(eCompositorDevice::SCE_COMPOSITOR_DEVICE_CPU.0, 0);
        assert_eq!(eCompositorDevice::SCE_COMPOSITOR_DEVICE_GPU.0, 1);
        assert_eq!(core::mem::size_of::<eCompositorDevice>(), core::mem::size_of::<i32>());
        assert_eq!(eCompositorCacheFlags::SCE_COMPOSITOR_CACHE_NONE.0, 0);
        assert_eq!(eCompositorCacheFlags::SCE_COMPOSITOR_CACHE_FRAMES.0, 1);
        assert_eq!(core::mem::size_of::<eCompositorCacheFlags>(), core::mem::size_of::<u8>());
        assert_eq!(CompositorProxyFlags::None.0, 0);
        assert_eq!(CompositorProxyFlags::AdaptToRenderScale.0, 2);
        assert_eq!(core::mem::size_of::<CompositorProxyFlags>(), core::mem::size_of::<u8>());
        assert_eq!(eCompositorPrecision::SCE_COMPOSITOR_PRECISION_AUTO.0, 0);
        assert_eq!(eCompositorPrecision::SCE_COMPOSITOR_PRECISION_FULL.0, 1);
        assert_eq!(core::mem::size_of::<eCompositorPrecision>(), core::mem::size_of::<i32>());
        assert_eq!(eCompositorDenoiseDevice::SCE_COMPOSITOR_DENOISE_DEVICE_AUTO.0, 0);
        assert_eq!(eCompositorDenoiseDevice::SCE_COMPOSITOR_DENOISE_DEVICE_GPU.0, 2);
        assert_eq!(core::mem::size_of::<eCompositorDenoiseDevice>(), core::mem::size_of::<i32>());
        assert_eq!(eCompositorDenoiseQuality::SCE_COMPOSITOR_DENOISE_HIGH.0, 0);
        assert_eq!(eCompositorDenoiseQuality::SCE_COMPOSITOR_DENOISE_FAST.0, 2);
        assert_eq!(core::mem::size_of::<eCompositorDenoiseQuality>(), core::mem::size_of::<i32>());
        assert_eq!(eRenderOutputMode::R_SAVE_MODE_DEFAULT.0, 0);
        assert_eq!(eRenderOutputMode::R_SAVE_MODE_DISABLED.0, 1);
        assert_eq!(core::mem::size_of::<eRenderOutputMode>(), core::mem::size_of::<i32>());
        assert_eq!(eRender_TimeJumpUnit::SCE_TIME_JUMP_FRAME.0, 0);
        assert_eq!(eRender_TimeJumpUnit::SCE_TIME_JUMP_SECOND.0, 1);
        assert_eq!(core::mem::size_of::<eRender_TimeJumpUnit>(), core::mem::size_of::<i32>());
        assert_eq!(eRender_Flag::SCER_PRV_RANGE.0, 1);
        assert_eq!(eRender_Flag::SCER_WRAP_TIMELINE_NAVIGATION.0, 16);
        assert_eq!(core::mem::size_of::<eRender_Flag>(), core::mem::size_of::<i16>());
        assert_eq!(eRender_Mode::R_MODE_UNUSED_0.0, 1);
        assert_eq!(eRender_Mode::R_SAVE_OUTPUT.0, 268435456);
        assert_eq!(core::mem::size_of::<eRender_Mode>(), core::mem::size_of::<i32>());
        assert_eq!(eRender_SeqFlag::R_SEQ_UNUSED_0.0, 1);
        assert_eq!(eRender_SeqFlag::R_SEQ_OVERRIDE_SCENE_SETTINGS.0, 32);
        assert_eq!(core::mem::size_of::<eRender_SeqFlag>(), core::mem::size_of::<i8>());
        assert_eq!(eRender_SceMode::R_DOSEQ.0, 1);
        assert_eq!(eRender_SceMode::R_TEXTURE_CACHE_AUTO_GENERATE.0, 8388608);
        assert_eq!(core::mem::size_of::<eRender_SceMode>(), core::mem::size_of::<i32>());
        assert_eq!(eRender_Stamp::R_STAMP_TIME.0, 1);
        assert_eq!(eRender_Stamp::R_STAMP_HOSTNAME.0, 65536);
        assert_eq!(core::mem::size_of::<eRender_Stamp>(), core::mem::size_of::<i32>());
        assert_eq!(eRender_AlphaMode::R_ADDSKY.0, 0);
        assert_eq!(eRender_AlphaMode::R_ALPHAPREMUL.0, 1);
        assert_eq!(core::mem::size_of::<eRender_AlphaMode>(), core::mem::size_of::<i8>());
        assert_eq!(eRender_ColorMgtFlag::R_COLOR_MANAGEMENT.0, 1);
        assert_eq!(eRender_ColorMgtFlag::R_COLOR_MANAGEMENT_UNUSED_1.0, 2);
        assert_eq!(core::mem::size_of::<eRender_ColorMgtFlag>(), core::mem::size_of::<i32>());
        assert_eq!(eRender_LineThicknessMode::R_LINE_THICKNESS_ABSOLUTE.0, 1);
        assert_eq!(eRender_LineThicknessMode::R_LINE_THICKNESS_RELATIVE.0, 2);
        assert_eq!(core::mem::size_of::<eRender_LineThicknessMode>(), core::mem::size_of::<i32>());
        assert_eq!(TimeMarkerFlag::TIME_MARKER_ELEVATED_TEMP.0, 2);
        assert_eq!(core::mem::size_of::<TimeMarkerFlag>(), core::mem::size_of::<u32>());
        assert_eq!(ePaintFlags::PAINT_SHOW_BRUSH.0, 1);
        assert_eq!(ePaintFlags::PAINT_SCULPT_DELAY_UPDATES.0, 16);
        assert_eq!(core::mem::size_of::<ePaintFlags>(), core::mem::size_of::<i32>());
        assert_eq!(ePaintDebugFlags::PAINT_DEBUG_SHOW_BVH_NODES.0, 1);
        assert_eq!(core::mem::size_of::<ePaintDebugFlags>(), core::mem::size_of::<i32>());
        assert_eq!(ePaintCanvasSource::PAINT_CANVAS_SOURCE_MATERIAL.0, 0);
        assert_eq!(ePaintCanvasSource::PAINT_CANVAS_SOURCE_COLOR_ATTRIBUTE.0, 2);
        assert_eq!(core::mem::size_of::<ePaintCanvasSource>(), core::mem::size_of::<i8>());
        assert_eq!(eImagePaint_Interpolation::IMAGEPAINT_INTERP_LINEAR.0, 0);
        assert_eq!(eImagePaint_Interpolation::IMAGEPAINT_INTERP_CLOSEST.0, 1);
        assert_eq!(core::mem::size_of::<eImagePaint_Interpolation>(), core::mem::size_of::<i32>());
        assert_eq!(eImagePaint_Flag::IMAGEPAINT_DRAWING.0, 1);
        assert_eq!(eImagePaint_Flag::IMAGEPAINT_PROJECT_LAYER_STENCIL_INV.0, 512);
        assert_eq!(core::mem::size_of::<eImagePaint_Flag>(), core::mem::size_of::<i16>());
        assert_eq!(eImagePaint_MissingData::IMAGEPAINT_MISSING_UVS.0, 1);
        assert_eq!(eImagePaint_MissingData::IMAGEPAINT_MISSING_STENCIL.0, 8);
        assert_eq!(core::mem::size_of::<eImagePaint_MissingData>(), core::mem::size_of::<i16>());
        assert_eq!(eParticleEdit_BrushType::PE_BRUSH_NONE.0, -1);
        assert_eq!(eParticleEdit_BrushType::PE_BRUSH_WEIGHT.0, 6);
        assert_eq!(core::mem::size_of::<eParticleEdit_BrushType>(), core::mem::size_of::<i16>());
        assert_eq!(eParticleEdit_BrushFlag::PE_BRUSH_DATA_PUFF_VOLUME.0, 1);
        assert_eq!(core::mem::size_of::<eParticleEdit_BrushFlag>(), core::mem::size_of::<i32>());
        assert_eq!(eParticleEdit_EditType::PE_TYPE_PARTICLES.0, 0);
        assert_eq!(eParticleEdit_EditType::PE_TYPE_CLOTH.0, 2);
        assert_eq!(core::mem::size_of::<eParticleEdit_EditType>(), core::mem::size_of::<i32>());
        assert_eq!(eParticleEdit_Flag::PE_KEEP_LENGTHS.0, 1);
        assert_eq!(eParticleEdit_Flag::PE_AUTO_VELOCITY.0, 256);
        assert_eq!(core::mem::size_of::<eParticleEdit_Flag>(), core::mem::size_of::<i16>());
        assert_eq!(eParticleEdit_SelectMode::SCE_SELECT_PATH.0, 1);
        assert_eq!(eParticleEdit_SelectMode::SCE_SELECT_END.0, 4);
        assert_eq!(core::mem::size_of::<eParticleEdit_SelectMode>(), core::mem::size_of::<i32>());
        assert_eq!(eSculptFlags::SCULPT_FLAG_UNUSED_0.0, 1);
        assert_eq!(eSculptFlags::SCULPT_DYNTOPO_DETAIL_MANUAL.0, 65536);
        assert_eq!(core::mem::size_of::<eSculptFlags>(), core::mem::size_of::<i32>());
        assert_eq!(eSculptTransformMode::SCULPT_TRANSFORM_MODE_ALL_VERTICES.0, 0);
        assert_eq!(eSculptTransformMode::SCULPT_TRANSFORM_MODE_RADIUS_ELASTIC.0, 1);
        assert_eq!(core::mem::size_of::<eSculptTransformMode>(), core::mem::size_of::<i32>());
        assert_eq!(eGP_Lockaxis_Types::GP_LOCKAXIS_VIEW.0, 0);
        assert_eq!(eGP_Lockaxis_Types::GP_LOCKAXIS_CURSOR.0, 4);
        assert_eq!(core::mem::size_of::<eGP_Lockaxis_Types>(), core::mem::size_of::<i32>());
        assert_eq!(eGP_Sculpt_SettingsFlag::GP_SCULPT_SETT_FLAG_FRAME_FALLOFF.0, 1);
        assert_eq!(eGP_Sculpt_SettingsFlag::GP_SCULPT_SETT_FLAG_AUTOMASK_MATERIAL_ACTIVE.0, 256);
        assert_eq!(core::mem::size_of::<eGP_Sculpt_SettingsFlag>(), core::mem::size_of::<i32>());
        assert_eq!(eGP_Sculpt_SelectMaskFlag::GP_SCULPT_MASK_SELECTMODE_POINT.0, 1);
        assert_eq!(eGP_Sculpt_SelectMaskFlag::GP_SCULPT_MASK_SELECTMODE_SEGMENT.0, 4);
        assert_eq!(core::mem::size_of::<eGP_Sculpt_SelectMaskFlag>(), core::mem::size_of::<i8>());
        assert_eq!(eGP_Vertex_SelectMaskFlag::GP_VERTEX_MASK_SELECTMODE_POINT.0, 1);
        assert_eq!(eGP_Vertex_SelectMaskFlag::GP_VERTEX_MASK_SELECTMODE_SEGMENT.0, 4);
        assert_eq!(core::mem::size_of::<eGP_Vertex_SelectMaskFlag>(), core::mem::size_of::<i8>());
        assert_eq!(eGP_Interpolate_SettingsFlag::GP_TOOLFLAG_INTERPOLATE_ALL_LAYERS.0, 1);
        assert_eq!(eGP_Interpolate_SettingsFlag::GP_TOOLFLAG_INTERPOLATE_EXCLUDE_BREAKDOWNS.0, 4);
        assert_eq!(core::mem::size_of::<eGP_Interpolate_SettingsFlag>(), core::mem::size_of::<i16>());
        assert_eq!(eGP_Interpolate_Type::GP_IPO_LINEAR.0, 0);
        assert_eq!(eGP_Interpolate_Type::GP_IPO_SINE.0, 12);
        assert_eq!(core::mem::size_of::<eGP_Interpolate_Type>(), core::mem::size_of::<i16>());
        assert_eq!(eCurvePaint_Flag::CURVE_PAINT_FLAG_CORNERS_DETECT.0, 1);
        assert_eq!(eCurvePaint_Flag::CURVE_PAINT_FLAG_DEPTH_ONLY_SELECTED.0, 16);
        assert_eq!(core::mem::size_of::<eCurvePaint_Flag>(), core::mem::size_of::<i8>());
        assert_eq!(eCurvePaint_FitMethod::CURVE_PAINT_FIT_METHOD_REFIT.0, 0);
        assert_eq!(eCurvePaint_FitMethod::CURVE_PAINT_FIT_METHOD_SPLIT.0, 1);
        assert_eq!(core::mem::size_of::<eCurvePaint_FitMethod>(), core::mem::size_of::<i8>());
        assert_eq!(eCurvePaint_DepthMode::CURVE_PAINT_PROJECT_CURSOR.0, 0);
        assert_eq!(eCurvePaint_DepthMode::CURVE_PAINT_PROJECT_SURFACE.0, 1);
        assert_eq!(core::mem::size_of::<eCurvePaint_DepthMode>(), core::mem::size_of::<i8>());
        assert_eq!(eCurvePaint_SurfacePlane::CURVE_PAINT_SURFACE_PLANE_NORMAL_VIEW.0, 0);
        assert_eq!(eCurvePaint_SurfacePlane::CURVE_PAINT_SURFACE_PLANE_VIEW.0, 2);
        assert_eq!(core::mem::size_of::<eCurvePaint_SurfacePlane>(), core::mem::size_of::<i8>());
        assert_eq!(eCurvePaint_AutoMerge::AUTO_MERGE.0, 1);
        assert_eq!(eCurvePaint_AutoMerge::AUTO_MERGE_AND_SPLIT.0, 2);
        assert_eq!(core::mem::size_of::<eCurvePaint_AutoMerge>(), core::mem::size_of::<i8>());
        assert_eq!(eSeqOverlapMode::SEQ_OVERLAP_RIPPLE.0, 0);
        assert_eq!(eSeqOverlapMode::SEQ_OVERLAP_SHUFFLE.0, 2);
        assert_eq!(core::mem::size_of::<eSeqOverlapMode>(), core::mem::size_of::<i32>());
        assert_eq!(eSeqRippleFlag::SEQ_RIPPLE_ALL_CHANNELS.0, 1);
        assert_eq!(eSeqRippleFlag::SEQ_RIPPLE_CLEAR_RANGES.0, 8);
        assert_eq!(core::mem::size_of::<eSeqRippleFlag>(), core::mem::size_of::<i32>());
        assert_eq!(eSequencerSnapMode::SEQ_SNAP_TO_STRIPS.0, 1);
        assert_eq!(eSequencerSnapMode::SEQ_SNAP_TO_FRAME_RANGE.0, 512);
        assert_eq!(core::mem::size_of::<eSequencerSnapMode>(), core::mem::size_of::<i16>());
        assert_eq!(eSequencerSnapFlag::SEQ_SNAP_IGNORE_MUTED.0, 1);
        assert_eq!(eSequencerSnapFlag::SEQ_SNAP_TO_ALL_CHANNEL_STRIPS.0, 8);
        assert_eq!(core::mem::size_of::<eSequencerSnapFlag>(), core::mem::size_of::<i16>());
        assert_eq!(eTool_TransformFlag::SCE_XFORM_AXIS_ALIGN.0, 1);
        assert_eq!(eTool_TransformFlag::SCE_XFORM_SCULPT_PIVOT.0, 8);
        assert_eq!(core::mem::size_of::<eTool_TransformFlag>(), core::mem::size_of::<i32>());
        assert_eq!(eTool_ObjectFlag::SCE_OBJECT_MODE_LOCK.0, 1);
        assert_eq!(core::mem::size_of::<eTool_ObjectFlag>(), core::mem::size_of::<i32>());
        assert_eq!(eTool_WorkspaceToolFlag::SCE_WORKSPACE_TOOL_FALLBACK.0, 0);
        assert_eq!(eTool_WorkspaceToolFlag::SCE_WORKSPACE_TOOL_DEFAULT.0, 1);
        assert_eq!(core::mem::size_of::<eTool_WorkspaceToolFlag>(), core::mem::size_of::<i32>());
        assert_eq!(eSnapFlag::SCE_SNAP.0, 1);
        assert_eq!(eSnapFlag::SCE_SNAP_TO_ONLY_SELECTABLE.0, 1024);
        assert_eq!(core::mem::size_of::<eSnapFlag>(), core::mem::size_of::<i16>());
        assert_eq!(eSnapSourceOP::SCE_SNAP_SOURCE_CLOSEST.0, 0);
        assert_eq!(eSnapSourceOP::SCE_SNAP_SOURCE_ACTIVE.0, 3);
        assert_eq!(core::mem::size_of::<eSnapSourceOP>(), core::mem::size_of::<i8>());
        assert_eq!(eSnapTargetOP::SCE_SNAP_TARGET_ALL.0, 0);
        assert_eq!(eSnapTargetOP::SCE_SNAP_TARGET_NOT_NONEDITED.0, 16);
        assert_eq!(core::mem::size_of::<eSnapTargetOP>(), core::mem::size_of::<i16>());
        assert_eq!(eSnapMode::SCE_SNAP_TO_NONE.0, 0);
        assert_eq!(eSnapMode::SCE_SNAP_TO_ORIGIN.0, 4096);
        assert_eq!(core::mem::size_of::<eSnapMode>(), core::mem::size_of::<i16>());
        assert_eq!(eTool_UvSculptFlag::UV_SCULPT_LOCK_BORDERS.0, 1);
        assert_eq!(eTool_UvSculptFlag::UV_SCULPT_ALL_ISLANDS.0, 2);
        assert_eq!(core::mem::size_of::<eTool_UvSculptFlag>(), core::mem::size_of::<i32>());
        assert_eq!(eGpPaint_Flag::GPPAINT_FLAG_USE_MATERIAL.0, 0);
        assert_eq!(eGpPaint_Flag::GPPAINT_FLAG_USE_VERTEXCOLOR.0, 1);
        assert_eq!(core::mem::size_of::<eGpPaint_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eVPaint_Flag::VP_FLAG_VGROUP_RESTRICT.0, -128);
        assert_eq!(core::mem::size_of::<eVPaint_Flag>(), core::mem::size_of::<i8>());
        assert_eq!(eSnapTransformMode::SCE_SNAP_TRANSFORM_MODE_TRANSLATE.0, 1);
        assert_eq!(eSnapTransformMode::SCE_SNAP_TRANSFORM_MODE_SCALE.0, 4);
        assert_eq!(core::mem::size_of::<eSnapTransformMode>(), core::mem::size_of::<i8>());
        assert_eq!(eTool_SelectMode::SCE_SELECT_VERTEX.0, 1);
        assert_eq!(eTool_SelectMode::SCE_SELECT_FACE.0, 4);
        assert_eq!(core::mem::size_of::<eTool_SelectMode>(), core::mem::size_of::<i32>());
        assert_eq!(eMeshStatVis_Type::SCE_STATVIS_OVERHANG.0, 0);
        assert_eq!(eMeshStatVis_Type::SCE_STATVIS_SHARP.0, 4);
        assert_eq!(core::mem::size_of::<eMeshStatVis_Type>(), core::mem::size_of::<i8>());
        assert_eq!(eTool_ProportionalFalloff::PROP_SMOOTH.0, 0);
        assert_eq!(eTool_ProportionalFalloff::PROP_MODE_MAX.0, 8);
        assert_eq!(core::mem::size_of::<eTool_ProportionalFalloff>(), core::mem::size_of::<i8>());
        assert_eq!(eTool_ProportionalEdit::PROP_EDIT_USE.0, 1);
        assert_eq!(eTool_ProportionalEdit::PROP_EDIT_PROJECTED.0, 4);
        assert_eq!(core::mem::size_of::<eTool_ProportionalEdit>(), core::mem::size_of::<i8>());
        assert_eq!(eTool_WeightUser::OB_DRAW_GROUPUSER_NONE.0, 0);
        assert_eq!(eTool_WeightUser::OB_DRAW_GROUPUSER_ALL.0, 2);
        assert_eq!(core::mem::size_of::<eTool_WeightUser>(), core::mem::size_of::<i8>());
        assert_eq!(eTool_Unwrapper::UVCALC_UNWRAP_METHOD_ANGLE.0, 0);
        assert_eq!(eTool_Unwrapper::UVCALC_UNWRAP_METHOD_MINIMUM_STRETCH.0, 2);
        assert_eq!(core::mem::size_of::<eTool_Unwrapper>(), core::mem::size_of::<i8>());
        assert_eq!(eTool_UvCalcFlag::UVCALC_FILLHOLES.0, 1);
        assert_eq!(eTool_UvCalcFlag::UVCALC_UNWRAP_USE_WEIGHTS.0, -128);
        assert_eq!(core::mem::size_of::<eTool_UvCalcFlag>(), core::mem::size_of::<i8>());
        assert_eq!(eTool_UvFlag::UV_FLAG_SELECT_SYNC.0, 1);
        assert_eq!(eTool_UvFlag::UV_FLAG_CUSTOM_REGION.0, 8);
        assert_eq!(core::mem::size_of::<eTool_UvFlag>(), core::mem::size_of::<i8>());
        assert_eq!(eTool_UvSelectMode::UV_SELECT_VERT.0, 1);
        assert_eq!(eTool_UvSelectMode::UV_SELECT_FACE.0, 4);
        assert_eq!(core::mem::size_of::<eTool_UvSelectMode>(), core::mem::size_of::<i8>());
        assert_eq!(eTool_UvSticky::UV_STICKY_LOCATION.0, 0);
        assert_eq!(eTool_UvSticky::UV_STICKY_VERT.0, 2);
        assert_eq!(core::mem::size_of::<eTool_UvSticky>(), core::mem::size_of::<i8>());
        assert_eq!(eGPencil_Flags::GP_USE_MULTI_FRAME_EDITING.0, 1);
        assert_eq!(eGPencil_Flags::GP_TOOL_FLAG_AUTOMERGE_STROKE.0, 32);
        assert_eq!(core::mem::size_of::<eGPencil_Flags>(), core::mem::size_of::<i8>());
        assert_eq!(eGPencil_SimplifyFlags::SIMPLIFY_GPENCIL_ENABLE.0, 1);
        assert_eq!(eGPencil_SimplifyFlags::SIMPLIFY_GPENCIL_AA.0, 256);
        assert_eq!(core::mem::size_of::<eGPencil_SimplifyFlags>(), core::mem::size_of::<i16>());
        assert_eq!(eGPencil_Placement_Flags::GP_PROJECT_VIEWSPACE.0, 1);
        assert_eq!(eGPencil_Placement_Flags::GP_PROJECT_DEPTH_ONLY_SELECTED.0, -128);
        assert_eq!(core::mem::size_of::<eGPencil_Placement_Flags>(), core::mem::size_of::<i8>());
        assert_eq!(eGPencil_Selectmode_types::GP_SELECTMODE_POINT.0, 0);
        assert_eq!(eGPencil_Selectmode_types::GP_SELECTMODE_SEGMENT.0, 2);
        assert_eq!(core::mem::size_of::<eGPencil_Selectmode_types>(), core::mem::size_of::<i8>());
        assert_eq!(eGPencil_GuideTypes::GP_GUIDE_CIRCULAR.0, 0);
        assert_eq!(eGPencil_GuideTypes::GP_GUIDE_ISO.0, 4);
        assert_eq!(core::mem::size_of::<eGPencil_GuideTypes>(), core::mem::size_of::<i8>());
        assert_eq!(eGPencil_Guide_Reference::GP_GUIDE_REF_CURSOR.0, 0);
        assert_eq!(eGPencil_Guide_Reference::GP_GUIDE_REF_OBJECT.0, 2);
        assert_eq!(core::mem::size_of::<eGPencil_Guide_Reference>(), core::mem::size_of::<i8>());
        assert_eq!(eUnit_System::USER_UNIT_NONE.0, 0);
        assert_eq!(eUnit_System::USER_UNIT_IMPERIAL.0, 2);
        assert_eq!(core::mem::size_of::<eUnit_System>(), core::mem::size_of::<i8>());
        assert_eq!(eUnit_Flag::USER_UNIT_OPT_SPLIT.0, 1);
        assert_eq!(eUnit_Flag::USER_UNIT_ROT_RADIANS_DEPRECATED.0, 2);
        assert_eq!(core::mem::size_of::<eUnit_Flag>(), core::mem::size_of::<i8>());
        assert_eq!(eUnit_RotationSystem::USER_UNIT_ROT_DEGREES.0, 0);
        assert_eq!(eUnit_RotationSystem::USER_UNIT_ROT_RADIANS.0, 2);
        assert_eq!(core::mem::size_of::<eUnit_RotationSystem>(), core::mem::size_of::<i8>());
        assert_eq!(ePhysics_Flag::PHYS_GLOBAL_GRAVITY.0, 1);
        assert_eq!(core::mem::size_of::<ePhysics_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eSceneDisplay_AA::SCE_DISPLAY_AA_OFF.0, 0);
        assert_eq!(eSceneDisplay_AA::SCE_DISPLAY_AA_SAMPLES_32.0, 32);
        assert_eq!(core::mem::size_of::<eSceneDisplay_AA>(), core::mem::size_of::<i8>());
        assert_eq!(RaytraceEEVEE_Flag::RAYTRACE_EEVEE_USE_DENOISE.0, 1);
        assert_eq!(RaytraceEEVEE_Flag::RAYTRACE_EEVEE_USE_BACKFACE.0, 2);
        assert_eq!(core::mem::size_of::<RaytraceEEVEE_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(RaytraceEEVEE_DenoiseStages::RAYTRACE_EEVEE_DENOISE_SPATIAL.0, 1);
        assert_eq!(RaytraceEEVEE_DenoiseStages::RAYTRACE_EEVEE_DENOISE_BILATERAL.0, 4);
        assert_eq!(core::mem::size_of::<RaytraceEEVEE_DenoiseStages>(), core::mem::size_of::<i32>());
        assert_eq!(RaytraceEEVEE_Method::RAYTRACE_EEVEE_METHOD_PROBE.0, 0);
        assert_eq!(RaytraceEEVEE_Method::RAYTRACE_EEVEE_METHOD_SCREEN.0, 1);
        assert_eq!(core::mem::size_of::<RaytraceEEVEE_Method>(), core::mem::size_of::<i32>());
        assert_eq!(eSceneEEVEE_Flag::SCE_EEVEE_VOLUMETRIC_SHADOWS.0, 4);
        assert_eq!(eSceneEEVEE_Flag::SCE_EEVEE_FAST_GI_ENABLED.0, 268435456);
        assert_eq!(core::mem::size_of::<eSceneEEVEE_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(FastGI_Method::FAST_GI_FULL.0, 0);
        assert_eq!(FastGI_Method::FAST_GI_AO_ONLY.0, 1);
        assert_eq!(core::mem::size_of::<FastGI_Method>(), core::mem::size_of::<i8>());
        assert_eq!(eSceneHydra_ExportMethod::SCE_HYDRA_EXPORT_HYDRA.0, 0);
        assert_eq!(eSceneHydra_ExportMethod::SCE_HYDRA_EXPORT_USD.0, 1);
        assert_eq!(core::mem::size_of::<eSceneHydra_ExportMethod>(), core::mem::size_of::<i32>());
        assert_eq!(eScene_OrientationSlot::SCE_ORIENT_DEFAULT.0, 0);
        assert_eq!(eScene_OrientationSlot::SCE_ORIENT_SCALE.0, 3);
        assert_eq!(core::mem::size_of::<eScene_OrientationSlot>(), core::mem::size_of::<i32>());
        assert_eq!(SceneCompositorEffectFlags::None.0, 0);
        assert_eq!(SceneCompositorEffectFlags::ShowNodeGroupSelector.0, 8);
        assert_eq!(core::mem::size_of::<SceneCompositorEffectFlags>(), core::mem::size_of::<u8>());
        assert_eq!(eScene_Flag::SCE_DS_SELECTED.0, 1);
        assert_eq!(eScene_Flag::SCE_CUSTOM_SIMULATION_RANGE.0, 64);
        assert_eq!(core::mem::size_of::<eScene_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(eScenePlaybackLoopMode::SCE_LOOP_MODE_INFINITE.0, 0);
        assert_eq!(eScenePlaybackLoopMode::SCE_LOOP_MODE_BOUNCE.0, 4);
        assert_eq!(core::mem::size_of::<eScenePlaybackLoopMode>(), core::mem::size_of::<u8>());
        assert_eq!(eScene_IterFlag::F_START.0, 0);
        assert_eq!(eScene_IterFlag::F_DUPLI.0, 3);
        assert_eq!(core::mem::size_of::<eScene_IterFlag>(), core::mem::size_of::<i32>());
        let _ = FFMpegCodecData::default();
        assert_eq!(FFMpegCodecData::default().audio_bitrate, 192);
        assert_eq!(FFMpegCodecData::default().audio_mixrate, 48000);
        let _ = AudioData::default();
        let _ = SceneRenderLayer::default();
        let _ = SceneRenderView::default();
        let _ = Stereo3dFormat::default();
        assert_eq!(Stereo3dFormat::default().display_mode, eStereoDisplayMode::S3D_DISPLAY_ANAGLYPH);
        assert_eq!(Stereo3dFormat::default().anaglyph_type, eStereo3dAnaglyphType::S3D_ANAGLYPH_REDCYAN);
        let _ = ImageFormatData::default();
        assert_eq!(ImageFormatData::default().media_type, MediaType::MEDIA_TYPE_IMAGE);
        assert_eq!(ImageFormatData::default().depth, eImageFormatDepth::R_IMF_CHAN_DEPTH_8);
        let _ = BakeData::default();
        assert_eq!(BakeData::default().r#type, eBakeType::R_BAKE_NORMALS);
        assert_eq!(BakeData::default().width, 512);
        let _ = RenderData::default();
        assert_eq!(RenderData::default().cfra, 1);
        assert_eq!(RenderData::default().sfra, 1);
        let _ = TimeMarker::default();
        let _ = UnifiedPaintSettings::default();
        assert_eq!(UnifiedPaintSettings::default().size, 100);
        assert_eq!(UnifiedPaintSettings::default().input_samples, 1);
        let _ = NamedBrushAssetReference::default();
        let _ = ToolSystemBrushBindings::default();
        let _ = MeshAutomaskingSettings::default();
        assert_eq!(MeshAutomaskingSettings::default().flags, eAutomasking_flag(0));
        assert_eq!(MeshAutomaskingSettings::default().boundary_edges_propagation_steps, 1);
        let _ = Paint::default();
        assert_eq!(Paint::default().flags, ePaintFlags::PAINT_SHOW_BRUSH);
        assert_eq!(Paint::default().symmetry_flags, ePaintSymmetryFlags::PAINT_SYMMETRY_FEATHER);
        let _ = ImagePaintSettings::default();
        assert_eq!(ImagePaintSettings::default().seam_bleed, 2);
        assert_eq!(ImagePaintSettings::default().normal_angle, 80);
        let _ = PaintModeSettings::default();
        assert_eq!(PaintModeSettings::default().canvas_source, ePaintCanvasSource::PAINT_CANVAS_SOURCE_MATERIAL);
        let _ = ParticleBrushData::default();
        assert_eq!(ParticleBrushData::default().size, 50);
        assert_eq!(ParticleBrushData::default().step, 10);
        let _ = ParticleEditSettings::default();
        assert_eq!(ParticleEditSettings::default().totrekey, 5);
        assert_eq!(ParticleEditSettings::default().totaddkey, 5);
        let _ = Sculpt::default();
        assert_eq!(Sculpt::default().flags, eSculptFlags::SCULPT_DYNTOPO_SUBDIVIDE | eSculptFlags::SCULPT_DYNTOPO_COLLAPSE);
        assert_eq!(Sculpt::default().transform_mode, eSculptTransformMode::SCULPT_TRANSFORM_MODE_ALL_VERTICES);
        let _ = CurvesSculpt::default();
        let _ = UvSculpt::default();
        assert_eq!(UvSculpt::default().size, 100);
        let _ = GpPaint::default();
        let _ = GpVertexPaint::default();
        let _ = GpSculptPaint::default();
        let _ = GpWeightPaint::default();
        let _ = VPaint::default();
        let _ = GP_Sculpt_Guide::default();
        let _ = GP_Sculpt_Settings::default();
        assert_eq!(GP_Sculpt_Settings::default().lock_axis, eGP_Lockaxis_Types::GP_LOCKAXIS_VIEW);
        let _ = GP_Interpolate_Settings::default();
        let _ = CurvePaintSettings::default();
        assert_eq!(CurvePaintSettings::default().error_threshold, 8);
        let _ = MeshStatVis::default();
        assert_eq!(MeshStatVis::default().thickness_samples, 1);
        let _ = SequencerToolSettings::default();
        assert_eq!(SequencerToolSettings::default().fit_method, eSeqImageFitMethod::SEQ_SCALE_TO_FIT);
        assert_eq!(SequencerToolSettings::default().snap_mode, eSequencerSnapMode::SEQ_SNAP_TO_STRIPS | eSequencerSnapMode::SEQ_SNAP_TO_CURRENT_FRAME | eSequencerSnapMode::SEQ_SNAP_TO_STRIP_HOLD | eSequencerSnapMode::SEQ_SNAP_TO_MARKERS | eSequencerSnapMode::SEQ_SNAP_TO_RETIMING | eSequencerSnapMode::SEQ_SNAP_TO_PREVIEW_BORDERS | eSequencerSnapMode::SEQ_SNAP_TO_PREVIEW_CENTER | eSequencerSnapMode::SEQ_SNAP_TO_STRIPS_PREVIEW | eSequencerSnapMode::SEQ_SNAP_TO_FRAME_RANGE);
        let _ = ToolSettings::default();
        assert_eq!(ToolSettings::default().unwrapper, eTool_Unwrapper::UVCALC_UNWRAP_METHOD_CONFORMAL);
        assert_eq!(ToolSettings::default().uvcalc_flag, eTool_UvCalcFlag::UVCALC_TRANSFORM_CORRECT_SLIDE);
        let _ = UnitSettings::default();
        let _ = PhysicsSettings::default();
        assert_eq!(PhysicsSettings::default().flag, ePhysics_Flag::PHYS_GLOBAL_GRAVITY);
        let _ = DisplaySafeAreas::default();
        let _ = SceneDisplay::default();
        assert_eq!(SceneDisplay::default().matcap_ssao_samples, 16);
        assert_eq!(SceneDisplay::default().viewport_aa, eSceneDisplay_AA::SCE_DISPLAY_AA_FXAA);
        let _ = RaytraceEEVEE::default();
        assert_eq!(RaytraceEEVEE::default().resolution_scale, 2);
        assert_eq!(RaytraceEEVEE::default().flag, RaytraceEEVEE_Flag::RAYTRACE_EEVEE_USE_DENOISE | RaytraceEEVEE_Flag::RAYTRACE_EEVEE_USE_BACKFACE);
        let _ = SceneEEVEE::default();
        assert_eq!(SceneEEVEE::default().flag, eSceneEEVEE_Flag::SCE_EEVEE_TAA_REPROJECTION | eSceneEEVEE_Flag::SCE_EEVEE_SHADOW_ENABLED);
        assert_eq!(SceneEEVEE::default().gi_diffuse_bounces, 3);
        let _ = SceneGpencil::default();
        assert_eq!(SceneGpencil::default().aa_samples, 8);
        assert_eq!(SceneGpencil::default().motion_blur_steps, 8);
        let _ = SceneHydra::default();
        assert_eq!(SceneHydra::default().export_method, eSceneHydra_ExportMethod::SCE_HYDRA_EXPORT_HYDRA);
        let _ = TransformOrientationSlot::default();
        let _ = SceneCompositorEffect::default();
        assert_eq!(SceneCompositorEffect::default().flags, SceneCompositorEffectFlags(11));
        assert_eq!(SceneCompositorEffect::default().ui_panel_data_expansion, uiPanelDataExpansion::UI_PANEL_DATA_EXPAND_ROOT);
        let _ = Scene::default();
        assert_eq!(Scene::default().playback_loop_mode, eScenePlaybackLoopMode::SCE_LOOP_MODE_INFINITE);
        assert_eq!(Scene::default().simulation_frame_start, 1);
        assert_eq!(core::mem::size_of::<ListBaseT<u8>>(), 2 * core::mem::size_of::<usize>());

        let scene = Scene::default();
        assert_eq!(scene.r.sfra, 1);
        assert_eq!(scene.r.efra, 250);
        assert_eq!(scene.playback_start(), 1);
        assert_eq!(scene.playback_end(), 250);
        assert!((scene.frames_per_second() - 24.0).abs() < 1e-9);
        assert_eq!(MAXFRAME, 1_048_574);
        assert!((fra2time(24, 1.0, 48.0) - 2.0).abs() < 1e-9);
        assert!((time2fra(24, 1.0, 2.0) - 48.0).abs() < 1e-9);
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for ListBase {
    fn clone(&self) -> Self {
        Self { first_: self.first_, last_: self.last_ }
    }
}
impl PartialEq for ListBase {
    fn eq(&self, other: &Self) -> bool {
        self.first_ == other.first_ && self.last_ == other.last_
    }
}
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
impl Clone for View3DShading {
    fn clone(&self) -> Self {
        Self { r#type: self.r#type.clone(), prev_type: self.prev_type.clone(), prev_type_wire: self.prev_type_wire.clone(), color_type: self.color_type.clone(), flag: self.flag.clone(), light: self.light.clone(), background_type: self.background_type.clone(), cavity_type: self.cavity_type.clone(), wire_color_type: self.wire_color_type.clone(), use_compositor: self.use_compositor.clone(), _pad: self._pad.clone(), studio_light: self.studio_light.clone(), lookdev_light: self.lookdev_light.clone(), matcap: self.matcap.clone(), shadow_intensity: self.shadow_intensity.clone(), single_color: self.single_color.clone(), studiolight_rot_z: self.studiolight_rot_z.clone(), studiolight_background: self.studiolight_background.clone(), studiolight_intensity: self.studiolight_intensity.clone(), studiolight_blur: self.studiolight_blur.clone(), object_outline_color: self.object_outline_color.clone(), xray_alpha: self.xray_alpha.clone(), xray_alpha_wire: self.xray_alpha_wire.clone(), cavity_valley_factor: self.cavity_valley_factor.clone(), cavity_ridge_factor: self.cavity_ridge_factor.clone(), background_color: self.background_color.clone(), curvature_ridge_factor: self.curvature_ridge_factor.clone(), curvature_valley_factor: self.curvature_valley_factor.clone(), render_pass: self.render_pass.clone(), aov_name: self.aov_name.clone(), prop: self.prop.clone(), _pad2: self._pad2 }
    }
}
impl PartialEq for View3DShading {
    fn eq(&self, other: &Self) -> bool {
        self.r#type == other.r#type && self.prev_type == other.prev_type && self.prev_type_wire == other.prev_type_wire && self.color_type == other.color_type && self.flag == other.flag && self.light == other.light && self.background_type == other.background_type && self.cavity_type == other.cavity_type && self.wire_color_type == other.wire_color_type && self.use_compositor == other.use_compositor && self._pad == other._pad && self.studio_light == other.studio_light && self.lookdev_light == other.lookdev_light && self.matcap == other.matcap && self.shadow_intensity == other.shadow_intensity && self.single_color == other.single_color && self.studiolight_rot_z == other.studiolight_rot_z && self.studiolight_background == other.studiolight_background && self.studiolight_intensity == other.studiolight_intensity && self.studiolight_blur == other.studiolight_blur && self.object_outline_color == other.object_outline_color && self.xray_alpha == other.xray_alpha && self.xray_alpha_wire == other.xray_alpha_wire && self.cavity_valley_factor == other.cavity_valley_factor && self.cavity_ridge_factor == other.cavity_ridge_factor && self.background_color == other.background_color && self.curvature_ridge_factor == other.curvature_ridge_factor && self.curvature_valley_factor == other.curvature_valley_factor && self.render_pass == other.render_pass && self.aov_name == other.aov_name && self.prop == other.prop && self._pad2 == other._pad2
    }
}
impl Clone for ID {
    fn clone(&self) -> Self {
        Self { next: self.next, prev: self.prev, newid: self.newid.clone(), lib: self.lib.clone(), asset_data: self.asset_data.clone(), name: self.name.clone(), flag: self.flag.clone(), tag: self.tag.clone(), us: self.us.clone(), icon_id: self.icon_id.clone(), recalc: self.recalc.clone(), recalc_up_to_undo_push: self.recalc_up_to_undo_push.clone(), recalc_after_undo_push: self.recalc_after_undo_push.clone(), session_uid: self.session_uid.clone(), deep_hash: self.deep_hash.clone(), properties: self.properties.clone(), system_properties: self.system_properties.clone(), _pad1: self._pad1, override_library: self.override_library.clone(), orig_id: self.orig_id.clone(), py_instance: self.py_instance, library_weak_reference: self.library_weak_reference.clone(), runtime: self.runtime.clone() }
    }
}
impl PartialEq for ID {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.newid == other.newid && self.lib == other.lib && self.asset_data == other.asset_data && self.name == other.name && self.flag == other.flag && self.tag == other.tag && self.us == other.us && self.icon_id == other.icon_id && self.recalc == other.recalc && self.recalc_up_to_undo_push == other.recalc_up_to_undo_push && self.recalc_after_undo_push == other.recalc_after_undo_push && self.session_uid == other.session_uid && self.deep_hash == other.deep_hash && self.properties == other.properties && self.system_properties == other.system_properties && self._pad1 == other._pad1 && self.override_library == other.override_library && self.orig_id == other.orig_id && self.py_instance == other.py_instance && self.library_weak_reference == other.library_weak_reference && self.runtime == other.runtime
    }
}
impl Clone for ParticleEditSettings {
    fn clone(&self) -> Self {
        Self { flag: self.flag.clone(), totrekey: self.totrekey.clone(), totaddkey: self.totaddkey.clone(), brushtype: self.brushtype.clone(), brush: self.brush.clone(), paintcursor: self.paintcursor, emitterdist: self.emitterdist.clone(), _pad0: self._pad0.clone(), selectmode: self.selectmode.clone(), edittype: self.edittype.clone(), draw_step: self.draw_step.clone(), fade_frames: self.fade_frames.clone(), scene: self.scene.clone(), object: self.object.clone(), shape_object: self.shape_object.clone() }
    }
}
impl PartialEq for ParticleEditSettings {
    fn eq(&self, other: &Self) -> bool {
        self.flag == other.flag && self.totrekey == other.totrekey && self.totaddkey == other.totaddkey && self.brushtype == other.brushtype && self.brush == other.brush && self.paintcursor == other.paintcursor && self.emitterdist == other.emitterdist && self._pad0 == other._pad0 && self.selectmode == other.selectmode && self.edittype == other.edittype && self.draw_step == other.draw_step && self.fade_frames == other.fade_frames && self.scene == other.scene && self.object == other.object && self.shape_object == other.shape_object
    }
}
impl Clone for GP_Sculpt_Settings {
    fn clone(&self) -> Self {
        Self { paintcursor: self.paintcursor, flag: self.flag.clone(), lock_axis: self.lock_axis.clone(), isect_threshold: self.isect_threshold.clone(), _pad: self._pad.clone(), cur_falloff: self.cur_falloff.clone(), cur_primitive: self.cur_primitive.clone(), guide: self.guide.clone() }
    }
}
impl PartialEq for GP_Sculpt_Settings {
    fn eq(&self, other: &Self) -> bool {
        self.paintcursor == other.paintcursor && self.flag == other.flag && self.lock_axis == other.lock_axis && self.isect_threshold == other.isect_threshold && self._pad == other._pad && self.cur_falloff == other.cur_falloff && self.cur_primitive == other.cur_primitive && self.guide == other.guide
    }
}
impl Clone for Scene {
    fn clone(&self) -> Self {
        Self { id: self.id.clone(), adt: self.adt.clone(), camera: self.camera.clone(), world: self.world.clone(), set: self.set.clone(), base: self.base.clone(), basact: self.basact.clone(), cursor: self.cursor.clone(), lay: self.lay.clone(), layact: self.layact.clone(), _pad2: self._pad2.clone(), flag: self.flag.clone(), use_nodes: self.use_nodes.clone(), _pad3: self._pad3.clone(), nodetree: self.nodetree.clone(), compositing_node_group: self.compositing_node_group.clone(), compositor_effects: self.compositor_effects.clone(), ed: self.ed.clone(), toolsettings: self.toolsettings.clone(), safe_areas: self.safe_areas.clone(), r: self.r.clone(), audio: self.audio.clone(), markers: self.markers.clone(), transform_spaces: self.transform_spaces.clone(), orientation_slots: self.orientation_slots.clone(), fps_info: self.fps_info, depsgraph_hash: self.depsgraph_hash.clone(), playback_loop_mode: self.playback_loop_mode.clone(), _pad7: self._pad7.clone(), active_keyingset: self.active_keyingset.clone(), keyingsets: self.keyingsets.clone(), unit: self.unit.clone(), gpd: self.gpd.clone(), clip: self.clip.clone(), physics_settings: self.physics_settings.clone(), customdata_mask: self.customdata_mask.clone(), customdata_mask_modal: self.customdata_mask_modal.clone(), view_settings: self.view_settings.clone(), display_settings: self.display_settings.clone(), sequencer_colorspace_settings: self.sequencer_colorspace_settings.clone(), rigidbody_world: self.rigidbody_world.clone(), preview: self.preview.clone(), view_layers: self.view_layers.clone(), master_collection: self.master_collection.clone(), layer_properties: self.layer_properties.clone(), simulation_frame_start: self.simulation_frame_start.clone(), simulation_frame_end: self.simulation_frame_end.clone(), display: self.display.clone(), eevee: self.eevee.clone(), grease_pencil_settings: self.grease_pencil_settings.clone(), hydra: self.hydra.clone(), dynamic_override: self.dynamic_override.clone(), _pad4: self._pad4, runtime: self.runtime.clone() }
    }
}
impl PartialEq for Scene {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.adt == other.adt && self.camera == other.camera && self.world == other.world && self.set == other.set && self.base == other.base && self.basact == other.basact && self.cursor == other.cursor && self.lay == other.lay && self.layact == other.layact && self._pad2 == other._pad2 && self.flag == other.flag && self.use_nodes == other.use_nodes && self._pad3 == other._pad3 && self.nodetree == other.nodetree && self.compositing_node_group == other.compositing_node_group && self.compositor_effects == other.compositor_effects && self.ed == other.ed && self.toolsettings == other.toolsettings && self.safe_areas == other.safe_areas && self.r == other.r && self.audio == other.audio && self.markers == other.markers && self.transform_spaces == other.transform_spaces && self.orientation_slots == other.orientation_slots && self.fps_info == other.fps_info && self.depsgraph_hash == other.depsgraph_hash && self.playback_loop_mode == other.playback_loop_mode && self._pad7 == other._pad7 && self.active_keyingset == other.active_keyingset && self.keyingsets == other.keyingsets && self.unit == other.unit && self.gpd == other.gpd && self.clip == other.clip && self.physics_settings == other.physics_settings && self.customdata_mask == other.customdata_mask && self.customdata_mask_modal == other.customdata_mask_modal && self.view_settings == other.view_settings && self.display_settings == other.display_settings && self.sequencer_colorspace_settings == other.sequencer_colorspace_settings && self.rigidbody_world == other.rigidbody_world && self.preview == other.preview && self.view_layers == other.view_layers && self.master_collection == other.master_collection && self.layer_properties == other.layer_properties && self.simulation_frame_start == other.simulation_frame_start && self.simulation_frame_end == other.simulation_frame_end && self.display == other.display && self.eevee == other.eevee && self.grease_pencil_settings == other.grease_pencil_settings && self.hydra == other.hydra && self.dynamic_override == other.dynamic_override && self._pad4 == other._pad4 && self.runtime == other.runtime
    }
}
