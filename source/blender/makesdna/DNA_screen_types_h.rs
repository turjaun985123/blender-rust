// Rust port of Blender's `source/blender/makesdna/DNA_screen_types.h` (DNA data definitions).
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
pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_screen_types.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 987;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: AssetShelfSettings methods AssetShelfSettings, operator=, ~AssetShelfSettings (declared in header, bodies live outside it; zero-initialisation is covered by Default); RegionAssetShelf methods get_from_asset_shelf_region, ensure_from_asset_shelf_region (declared in header, bodies live outside it; zero-initialisation is covered by Default)";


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
#[derive(Debug)]
#[repr(C)]
pub struct ListBaseT<T> {
    pub first_: *mut T,
    pub last_: *mut T,
}
// Manual impls: both fields are raw pointers, so equality/hash do not
// depend on `T` (a derive would add spurious `T: PartialEq/Eq/Hash` bounds).
impl<T> PartialEq for ListBaseT<T> {
    fn eq(&self, other: &Self) -> bool { self.first_ == other.first_ && self.last_ == other.last_ }
}
impl<T> Eq for ListBaseT<T> {}
impl<T> core::hash::Hash for ListBaseT<T> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) { core::hash::Hash::hash(&self.first_, state); core::hash::Hash::hash(&self.last_, state); }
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

/// Neighbour type duplicated from `DNA_asset_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eAssetLibraryType(pub i16);
#[allow(non_upper_case_globals)]
impl eAssetLibraryType {
    pub const ASSET_LIBRARY_LOCAL: Self = Self(1);
    pub const ASSET_LIBRARY_ALL: Self = Self(2);
    pub const ASSET_LIBRARY_ESSENTIALS: Self = Self(3);
    pub const ASSET_LIBRARY_ONLINE_ESSENTIALS: Self = Self(4);
    pub const ASSET_LIBRARY_CUSTOM: Self = Self(100);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eAssetLibraryType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eAssetLibraryType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eAssetLibraryType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eAssetLibraryType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eAssetLibraryType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eAssetLibraryType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eAssetLibraryType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eAssetLibraryType {
    fn from(bits: i16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_view2d_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eView2D_Align(pub i16);
#[allow(non_upper_case_globals)]
impl eView2D_Align {
    pub const V2D_ALIGN_FREE: Self = Self(0);
    pub const V2D_ALIGN_NO_POS_X: Self = Self(1);
    pub const V2D_ALIGN_NO_NEG_X: Self = Self(2);
    pub const V2D_ALIGN_NO_POS_Y: Self = Self(4);
    pub const V2D_ALIGN_NO_NEG_Y: Self = Self(8);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eView2D_Align {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eView2D_Align {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eView2D_Align {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eView2D_Align {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eView2D_Align {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eView2D_Align {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eView2D_Align {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eView2D_Align {
    fn from(bits: i16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_view2d_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eView2D_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eView2D_Flag {
    pub const V2D_VIEWSYNC_SCREEN_TIME: Self = Self(1);
    pub const V2D_VIEWSYNC_AREA_VERTICAL: Self = Self(2);
    pub const V2D_PIXELOFS_X: Self = Self(4);
    pub const V2D_PIXELOFS_Y: Self = Self(8);
    pub const V2D_IS_NAVIGATING: Self = Self(512);
    pub const V2D_IS_INIT: Self = Self(1024);
    pub const V2D_SNAP_TO_PAGESIZE_Y: Self = Self(2048);
    pub const V2D_ZOOM_IGNORE_KEEPOFS: Self = Self(4096);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eView2D_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eView2D_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eView2D_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eView2D_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eView2D_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eView2D_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eView2D_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eView2D_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_view2d_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eView2D_KeepOfs(pub i16);
#[allow(non_upper_case_globals)]
impl eView2D_KeepOfs {
    pub const V2D_LOCKOFS_X: Self = Self(2);
    pub const V2D_LOCKOFS_Y: Self = Self(4);
    pub const V2D_KEEPOFS_X: Self = Self(8);
    pub const V2D_KEEPOFS_Y: Self = Self(16);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eView2D_KeepOfs {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eView2D_KeepOfs {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eView2D_KeepOfs {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eView2D_KeepOfs {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eView2D_KeepOfs {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eView2D_KeepOfs {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eView2D_KeepOfs {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eView2D_KeepOfs {
    fn from(bits: i16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_view2d_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eView2D_KeepTot(pub i16);
#[allow(non_upper_case_globals)]
impl eView2D_KeepTot {
    pub const V2D_KEEPTOT_FREE: Self = Self(0);
    pub const V2D_KEEPTOT_BOUNDS: Self = Self(1);
    pub const V2D_KEEPTOT_STRICT: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eView2D_KeepTot {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eView2D_KeepTot {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eView2D_KeepTot {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eView2D_KeepTot {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eView2D_KeepTot {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eView2D_KeepTot {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eView2D_KeepTot {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eView2D_KeepTot {
    fn from(bits: i16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_view2d_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eView2D_KeepZoom(pub i16);
#[allow(non_upper_case_globals)]
impl eView2D_KeepZoom {
    pub const V2D_LIMITZOOM: Self = Self(1);
    pub const V2D_KEEPASPECT: Self = Self(2);
    pub const V2D_KEEPZOOM: Self = Self(4);
    pub const V2D_LOCKZOOM_X: Self = Self(256);
    pub const V2D_LOCKZOOM_Y: Self = Self(512);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eView2D_KeepZoom {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eView2D_KeepZoom {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eView2D_KeepZoom {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eView2D_KeepZoom {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eView2D_KeepZoom {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eView2D_KeepZoom {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eView2D_KeepZoom {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eView2D_KeepZoom {
    fn from(bits: i16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_view2d_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eView2D_Scroll(pub i16);
#[allow(non_upper_case_globals)]
impl eView2D_Scroll {
    pub const V2D_SCROLL_LEFT: Self = Self(1);
    pub const V2D_SCROLL_RIGHT: Self = Self(2);
    pub const V2D_SCROLL_VERTICAL: Self = Self(3);
    pub const V2D_SCROLL_TOP: Self = Self(4);
    pub const V2D_SCROLL_BOTTOM: Self = Self(8);
    pub const V2D_SCROLL_HORIZONTAL: Self = Self(12);
    pub const V2D_SCROLL_VERTICAL_HANDLES: Self = Self(32);
    pub const V2D_SCROLL_HORIZONTAL_HANDLES: Self = Self(64);
    pub const V2D_SCROLL_VERTICAL_HIDE: Self = Self(128);
    pub const V2D_SCROLL_HORIZONTAL_HIDE: Self = Self(256);
    pub const V2D_SCROLL_VERTICAL_FULLR: Self = Self(512);
    pub const V2D_SCROLL_HORIZONTAL_FULLR: Self = Self(1024);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eView2D_Scroll {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eView2D_Scroll {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eView2D_Scroll {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eView2D_Scroll {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eView2D_Scroll {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eView2D_Scroll {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eView2D_Scroll {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eView2D_Scroll {
    fn from(bits: i16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_view2d_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eView2D_ScrollUI(pub i16);
#[allow(non_upper_case_globals)]
impl eView2D_ScrollUI {
    pub const V2D_SCROLL_H_ACTIVE: Self = Self(1);
    pub const V2D_SCROLL_V_ACTIVE: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eView2D_ScrollUI {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eView2D_ScrollUI {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eView2D_ScrollUI {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eView2D_ScrollUI {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eView2D_ScrollUI {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eView2D_ScrollUI {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eView2D_ScrollUI {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eView2D_ScrollUI {
    fn from(bits: i16) -> Self { Self(bits) }
}

/// Neighbour type duplicated from `DNA_asset_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct AssetLibraryReference {
    pub r#type: eAssetLibraryType,
    pub _pad1: [i8; 2],
    pub custom_library_index: i32,
}
impl Default for AssetLibraryReference {
    fn default() -> Self {
        Self {
            r#type: eAssetLibraryType::ASSET_LIBRARY_LOCAL,
            _pad1: Default::default(),
            custom_library_index: -1,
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

/// Neighbour type duplicated from `DNA_vec_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct rcti {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}
impl Default for rcti {
    fn default() -> Self {
        Self {
            xmin: Default::default(),
            xmax: Default::default(),
            ymin: Default::default(),
            ymax: Default::default(),
        }
    }
}

/// Neighbour type duplicated from `DNA_vec_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct vec2s {
    pub x: i16,
    pub y: i16,
}
impl Default for vec2s {
    fn default() -> Self {
        Self {
            x: Default::default(),
            y: Default::default(),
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

/// Neighbour type duplicated from `DNA_view2d_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct View2D {
    pub tot: rctf,
    pub cur: rctf,
    pub vert: rcti,
    pub hor: rcti,
    pub mask: rcti,
    pub min: [f32; 2],
    pub max: [f32; 2],
    pub minzoom: f32,
    pub maxzoom: f32,
    pub scroll: eView2D_Scroll,
    pub scroll_ui: eView2D_ScrollUI,
    pub keeptot: eView2D_KeepTot,
    pub keepzoom: eView2D_KeepZoom,
    pub keepofs: eView2D_KeepOfs,
    pub flag: eView2D_Flag,
    pub align: eView2D_Align,
    pub winx: i16,
    pub winy: i16,
    pub oldwinx: i16,
    pub oldwiny: i16,
    pub around: i16,
    pub alpha_vert: i8,
    pub alpha_hor: i8,
    pub _pad: [i8; 2],
    pub page_size_y: f32,
    pub sms: *mut SmoothView2DStore,
    pub smooth_timer: *mut wmTimer,
}
impl Default for View2D {
    fn default() -> Self {
        Self {
            tot: Default::default(),
            cur: Default::default(),
            vert: Default::default(),
            hor: Default::default(),
            mask: Default::default(),
            min: Default::default(),
            max: Default::default(),
            minzoom: 0.0,
            maxzoom: 0.0,
            scroll: Default::default(),
            scroll_ui: Default::default(),
            keeptot: Default::default(),
            keepzoom: Default::default(),
            keepofs: Default::default(),
            flag: Default::default(),
            align: Default::default(),
            winx: 0,
            winy: 0,
            oldwinx: 0,
            oldwiny: 0,
            around: 0,
            alpha_vert: 0,
            alpha_hor: 0,
            _pad: Default::default(),
            page_size_y: 0.0,
            sms: core::ptr::null_mut(),
            smooth_timer: core::ptr::null_mut(),
        }
    }
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct ARegionRuntime {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct AZone {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_asset_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct AssetCatalogPathLink {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_asset_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct AssetMetaData {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct AssetShelfType {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct FileHandlerType {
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

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Layout {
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

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct PanelType {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Panel_Runtime {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_ID.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct PreviewImage {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_scene_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Scene {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct SmoothView2DStore {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_space_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct SpaceLink {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct SpaceType {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_workspace_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct bToolRef {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct uiListType {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct wmEventHandler {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct wmOperatorType {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct wmTimer {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct wmTooltipState {
    _opaque: [u8; 0],
}


// ---------------------------------------------------------------------
// Definitions from source/blender/makesdna/DNA_screen_types.h

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eScreen_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eScreen_Flag {
    pub const SCREEN_DEPRECATED: Self = Self(1);
    pub const SCREEN_COLLAPSE_STATUSBAR: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eScreen_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eScreen_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eScreen_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eScreen_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eScreen_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eScreen_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eScreen_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eScreen_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eScreen_State(pub i8);
#[allow(non_upper_case_globals)]
impl eScreen_State {
    pub const SCREENNORMAL: Self = Self(0);
    pub const SCREENMAXIMIZED: Self = Self(1);
    pub const SCREENFULL: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eScreen_State {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eScreen_State {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eScreen_State {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eScreen_State {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eScreen_State {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eScreen_State {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eScreen_State {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for eScreen_State {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eScreen_Fullscreen_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eScreen_Fullscreen_Flag {
    pub const FULLSCREEN_RESTORE_GIZMO_NAVIGATE: Self = Self(1);
    pub const FULLSCREEN_RESTORE_TEXT: Self = Self(2);
    pub const FULLSCREEN_RESTORE_STATS: Self = Self(4);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eScreen_Fullscreen_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eScreen_Fullscreen_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eScreen_Fullscreen_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eScreen_Fullscreen_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eScreen_Fullscreen_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eScreen_Fullscreen_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eScreen_Fullscreen_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eScreen_Fullscreen_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eScreen_Redraws_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eScreen_Redraws_Flag {
    pub const TIME_REGION: Self = Self(1);
    pub const TIME_ALL_3D_WIN: Self = Self(2);
    pub const TIME_ALL_ANIM_WIN: Self = Self(4);
    pub const TIME_ALL_BUTS_WIN: Self = Self(8);
    pub const TIME_SEQ: Self = Self(32);
    pub const TIME_ALL_IMAGE_WIN: Self = Self(64);
    pub const TIME_NODES: Self = Self(256);
    pub const TIME_CLIPS: Self = Self(512);
    pub const TIME_SPREADSHEETS: Self = Self(1024);
    pub const TIME_FOLLOW: Self = Self(-32768);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eScreen_Redraws_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eScreen_Redraws_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eScreen_Redraws_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eScreen_Redraws_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eScreen_Redraws_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eScreen_Redraws_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eScreen_Redraws_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eScreen_Redraws_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Copy, Debug)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct bScreen {
    pub id: ID,
    pub vertbase: ListBaseT<ScrVert>,
    pub edgebase: ListBaseT<ScrEdge>,
    pub areabase: ListBaseT<ScrArea>,
    pub regionbase: ListBaseT<ARegion>,
    pub scene: *mut Scene,
    pub flag: eScreen_Flag,
    pub winid: i16,
    pub redraws_flag: eScreen_Redraws_Flag,
    pub temp: i8,
    pub state: eScreen_State,
    pub do_draw: i8,
    pub do_refresh: i8,
    pub do_draw_gesture: i8,
    pub do_draw_cursor_overlay: i8,
    pub do_draw_drag: i8,
    pub skip_handling: i8,
    pub scrubbing: i8,
    pub _pad: [i8; 1],
    pub active_region: *mut ARegion,
    pub animtimer: *mut wmTimer,
    pub context: *mut core::ffi::c_void,
    pub fullscreen_flag: eScreen_Fullscreen_Flag,
    pub _pad2: [i8; 6],
    pub tool_tip: *mut wmTooltipState,
    pub preview: *mut PreviewImage,
}
impl bScreen {
    pub const id_type: ID_Type = ID_Type::ID_SCR;
}
impl Default for bScreen {
    fn default() -> Self {
        Self {
            id: Default::default(),
            vertbase: ListBaseT::EMPTY,
            edgebase: ListBaseT::EMPTY,
            areabase: ListBaseT::EMPTY,
            regionbase: ListBaseT::EMPTY,
            scene: core::ptr::null_mut(),
            flag: Default::default(),
            winid: 0,
            redraws_flag: Default::default(),
            temp: 0,
            state: eScreen_State::SCREENNORMAL,
            do_draw: 0,
            do_refresh: 0,
            do_draw_gesture: 0,
            do_draw_cursor_overlay: 0,
            do_draw_drag: 0,
            skip_handling: 0,
            scrubbing: 0,
            _pad: Default::default(),
            active_region: core::ptr::null_mut(),
            animtimer: core::ptr::null_mut(),
            context: core::ptr::null_mut(),
            fullscreen_flag: Default::default(),
            _pad2: Default::default(),
            tool_tip: core::ptr::null_mut(),
            preview: core::ptr::null_mut(),
        }
    }
}

/// `AREAMAP_FROM_SCREEN` from the original header: the area map is the
/// `vertbase`/`edgebase`/`areabase` triple at the head of `bScreen`, viewed
/// as a `ScrAreaMap` (identical layout: three list bases).
pub fn areamap_from_screen(screen: &bScreen) -> &ScrAreaMap {
    // SAFETY: ScrAreaMap is three ListBaseT fields; bScreen starts with the
    // same three list bases in the same order, so the reinterpretation the
    // C++ macro performs is layout-identical.
    unsafe { &*core::ptr::addr_of!(screen.vertbase).cast::<ScrAreaMap>() }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ScrVert {
    pub next: *mut ScrVert,
    pub prev: *mut ScrVert,
    pub newv: *mut ScrVert,
    pub vec: vec2s,
    pub flag: i16,
    pub editflag: i16,
}
impl Default for ScrVert {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            newv: core::ptr::null_mut(),
            vec: Default::default(),
            flag: 0,
            editflag: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ScrEdge {
    pub next: *mut ScrEdge,
    pub prev: *mut ScrEdge,
    pub v1: *mut ScrVert,
    pub v2: *mut ScrVert,
    pub border: i16,
    pub flag: i16,
    pub _pad: [i8; 4],
}
impl Default for ScrEdge {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            v1: core::ptr::null_mut(),
            v2: core::ptr::null_mut(),
            border: 0,
            flag: 0,
            _pad: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ScrAreaMap {
    pub vertbase: ListBaseT<ScrVert>,
    pub edgebase: ListBaseT<ScrEdge>,
    pub areabase: ListBaseT<ScrArea>,
}
impl Default for ScrAreaMap {
    fn default() -> Self {
        Self {
            vertbase: ListBaseT::EMPTY,
            edgebase: ListBaseT::EMPTY,
            areabase: ListBaseT::EMPTY,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct LayoutPanelStateFlag(pub u8);
#[allow(non_upper_case_globals)]
impl LayoutPanelStateFlag {
    pub const LAYOUT_PANEL_STATE_FLAG_OPEN: Self = Self(1);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn from_bits(bits: u8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for LayoutPanelStateFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for LayoutPanelStateFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for LayoutPanelStateFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for LayoutPanelStateFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for LayoutPanelStateFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for LayoutPanelStateFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for LayoutPanelStateFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u8> for LayoutPanelStateFlag {
    fn from(bits: u8) -> Self { Self(bits) }
}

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ePanel_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl ePanel_Flag {
    pub const PNL_SELECT: Self = Self(1);
    pub const PNL_UNUSED_1: Self = Self(2);
    pub const PNL_CLOSED: Self = Self(4);
    pub const PNL_PIN: Self = Self(32);
    pub const PNL_POPOVER: Self = Self(64);
    pub const PNL_INSTANCED_LIST_ORDER_CHANGED: Self = Self(128);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ePanel_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ePanel_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ePanel_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ePanel_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ePanel_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ePanel_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ePanel_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for ePanel_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct LayoutPanelState {
    pub next: *mut LayoutPanelState,
    pub prev: *mut LayoutPanelState,
    pub idname: *mut i8,
    pub flag: LayoutPanelStateFlag,
    pub _pad: [i8; 3],
    pub last_used: u32,
}
impl Default for LayoutPanelState {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            idname: core::ptr::null_mut(),
            flag: Default::default(),
            _pad: Default::default(),
            last_used: 0,
        }
    }
}

#[derive(Copy, Debug)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct Panel {
    pub next: *mut Panel,
    pub prev: *mut Panel,
    pub r#type: *mut PanelType,
    pub layout: *mut Layout,
    pub panelname: [i8; 64],
    pub drawname: *mut i8,
    pub ofsx: i32,
    pub ofsy: i32,
    pub sizex: i32,
    pub sizey: i32,
    pub blocksizex: i32,
    pub blocksizey: i32,
    pub labelofs: i16,
    pub flag: ePanel_Flag,
    pub runtime_flag: i16,
    pub _pad: [i8; 6],
    pub sortorder: i32,
    pub activedata: *mut core::ffi::c_void,
    pub children: ListBaseT<Panel>,
    pub layout_panel_states: ListBaseT<LayoutPanelState>,
    pub layout_panel_states_clock: u32,
    pub _pad2: [i8; 4],
    pub runtime: *mut Panel_Runtime,
}
impl Default for Panel {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            r#type: core::ptr::null_mut(),
            layout: core::ptr::null_mut(),
            panelname: [0; 64],
            drawname: core::ptr::null_mut(),
            ofsx: 0,
            ofsy: 0,
            sizex: 0,
            sizey: 0,
            blocksizex: 0,
            blocksizey: 0,
            labelofs: 0,
            flag: Default::default(),
            runtime_flag: 0,
            _pad: Default::default(),
            sortorder: 0,
            activedata: core::ptr::null_mut(),
            children: ListBaseT::EMPTY,
            layout_panel_states: ListBaseT::EMPTY,
            layout_panel_states_clock: 0,
            _pad2: Default::default(),
            runtime: core::ptr::null_mut(),
        }
    }
}

pub const PNL_CATEGORY_FALLBACK: &str = "Misc";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct PanelCategoryDyn {
    pub next: *mut PanelCategoryDyn,
    pub prev: *mut PanelCategoryDyn,
    pub idname: [i8; 64],
    pub icon: i32,
}
impl Default for PanelCategoryDyn {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            idname: [0; 64],
            icon: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct PanelCategoryStack {
    pub next: *mut PanelCategoryStack,
    pub prev: *mut PanelCategoryStack,
    pub idname: [i8; 64],
}
impl Default for PanelCategoryStack {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            idname: [0; 64],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct euiList_LayoutType(pub i32);
#[allow(non_upper_case_globals)]
impl euiList_LayoutType {
    pub const UILST_LAYOUT_DEFAULT: Self = Self(0);
    pub const UILST_LAYOUT_COMPACT: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for euiList_LayoutType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for euiList_LayoutType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for euiList_LayoutType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for euiList_LayoutType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for euiList_LayoutType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for euiList_LayoutType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for euiList_LayoutType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for euiList_LayoutType {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct euiList_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl euiList_Flag {
    pub const UILST_SCROLL_TO_ACTIVE_ITEM: Self = Self(1);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for euiList_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for euiList_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for euiList_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for euiList_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for euiList_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for euiList_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for euiList_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for euiList_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct euiList_Filter(pub i32);
#[allow(non_upper_case_globals)]
impl euiList_Filter {
    pub const UILST_FLT_ITEM_NEVER_SHOW: Self = Self(65536);
    pub const UILST_FLT_ITEM: Self = Self(1073741824);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for euiList_Filter {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for euiList_Filter {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for euiList_Filter {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for euiList_Filter {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for euiList_Filter {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for euiList_Filter {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for euiList_Filter {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for euiList_Filter {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct euiList_FilterFlag(pub i32);
#[allow(non_upper_case_globals)]
impl euiList_FilterFlag {
    pub const UILST_FLT_SHOW: Self = Self(1);
    pub const UILST_FLT_EXCLUDE: Self = Self(1073741824);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for euiList_FilterFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for euiList_FilterFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for euiList_FilterFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for euiList_FilterFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for euiList_FilterFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for euiList_FilterFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for euiList_FilterFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for euiList_FilterFlag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct euiList_FilterSortFlag(pub i32);
#[allow(non_upper_case_globals)]
impl euiList_FilterSortFlag {
    pub const UILST_FLT_SORT_ALPHA: Self = Self(1);
    pub const UILST_FLT_SORT_LOCK: Self = Self(1073741824);
    pub const UILST_FLT_SORT_REVERSE: Self = Self(-2147483648);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for euiList_FilterSortFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for euiList_FilterSortFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for euiList_FilterSortFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for euiList_FilterSortFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for euiList_FilterSortFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for euiList_FilterSortFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for euiList_FilterSortFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for euiList_FilterSortFlag {
    fn from(bits: i32) -> Self { Self(bits) }
}

pub const UI_LIST_AUTO_SIZE_THRESHOLD: i32 = 1;

pub type uiListFreeRuntimeDataFunc = Option<extern "C" fn(*mut uiList)>;

#[derive(Copy, Debug)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct uiListDyn {
    pub free_runtime_data_fn: uiListFreeRuntimeDataFunc,
    pub height: i32,
    pub visual_height: i32,
    pub visual_height_min: i32,
    pub items_len: i32,
    pub items_shown: i32,
    pub resize: i32,
    pub resize_prev: i32,
    pub customdata: *mut core::ffi::c_void,
    pub items_filter_flags: *mut i32,
    pub items_filter_neworder: *mut i32,
    pub custom_drag_optype: *mut wmOperatorType,
}
impl Default for uiListDyn {
    fn default() -> Self {
        Self {
            free_runtime_data_fn: Default::default(),
            height: 0,
            visual_height: 0,
            visual_height_min: 0,
            items_len: 0,
            items_shown: 0,
            resize: 0,
            resize_prev: 0,
            customdata: core::ptr::null_mut(),
            items_filter_flags: core::ptr::null_mut(),
            items_filter_neworder: core::ptr::null_mut(),
            custom_drag_optype: core::ptr::null_mut(),
        }
    }
}

pub const UILST_FLT_SORT_MASK: u32 = 3221225471;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct uiList {
    pub next: *mut uiList,
    pub prev: *mut uiList,
    pub r#type: *mut uiListType,
    pub list_id: [i8; 256],
    pub layout_type: euiList_LayoutType,
    pub flag: euiList_Flag,
    pub list_scroll: i32,
    pub list_grip: i32,
    pub list_last_len: i32,
    pub list_last_activei: i32,
    pub filter_byname: [i8; 256],
    pub filter_flag: euiList_FilterFlag,
    pub filter_sort_flag: euiList_FilterSortFlag,
    pub properties: *mut IDProperty,
    pub dyn_data: *mut uiListDyn,
}
impl Default for uiList {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            r#type: core::ptr::null_mut(),
            list_id: [0; 256],
            layout_type: euiList_LayoutType::UILST_LAYOUT_DEFAULT,
            flag: Default::default(),
            list_scroll: 0,
            list_grip: 0,
            list_last_len: 0,
            list_last_activei: 0,
            filter_byname: [0; 256],
            filter_flag: Default::default(),
            filter_sort_flag: Default::default(),
            properties: core::ptr::null_mut(),
            dyn_data: core::ptr::null_mut(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct uiViewStateFlag(pub u16);
#[allow(non_upper_case_globals)]
impl uiViewStateFlag {
    pub const UI_VIEW_SHOW_FILTER_OPTIONS: Self = Self(1);
    pub const UI_VIEW_SORT_ALPHA: Self = Self(2);
    pub const UI_VIEW_FILTER_INVERT: Self = Self(4);
    pub const fn bits(self) -> u16 { self.0 }
    pub const fn from_bits(bits: u16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for uiViewStateFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for uiViewStateFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for uiViewStateFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for uiViewStateFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for uiViewStateFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for uiViewStateFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for uiViewStateFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u16> for uiViewStateFlag {
    fn from(bits: u16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct uiViewState {
    pub custom_height: i32,
    pub scroll_offset: i32,
    pub flag: uiViewStateFlag,
    pub _pad: [i8; 5],
    pub invert_sort_type: u8,
    pub search_string: [i8; 256],
}
impl Default for uiViewState {
    fn default() -> Self {
        Self {
            custom_height: 0,
            scroll_offset: 0,
            flag: Default::default(),
            _pad: Default::default(),
            invert_sort_type: 0,
            search_string: [0; 256],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct uiViewStateLink {
    pub next: *mut uiViewStateLink,
    pub prev: *mut uiViewStateLink,
    pub idname: [i8; 64],
    pub state: uiViewState,
}
impl Default for uiViewStateLink {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            idname: [0; 64],
            state: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct uiActiveItemStateFlag(pub u8);
#[allow(non_upper_case_globals)]
impl uiActiveItemStateFlag {
    pub const UI_ACTIVE_ITEM_STATE_FLAG_PENDING: Self = Self(1);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn from_bits(bits: u8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for uiActiveItemStateFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for uiActiveItemStateFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for uiActiveItemStateFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for uiActiveItemStateFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for uiActiveItemStateFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for uiActiveItemStateFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for uiActiveItemStateFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u8> for uiActiveItemStateFlag {
    fn from(bits: u8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct uiActiveItemState {
    pub next: *mut uiActiveItemState,
    pub prev: *mut uiActiveItemState,
    pub idname: *mut i8,
    pub active_index: i32,
    pub last_used: u32,
    pub flag: uiActiveItemStateFlag,
    pub _pad: [i8; 7],
}
impl Default for uiActiveItemState {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            idname: core::ptr::null_mut(),
            active_index: 0,
            last_used: 0,
            flag: Default::default(),
            _pad: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct TransformOrientation {
    pub next: *mut TransformOrientation,
    pub prev: *mut TransformOrientation,
    pub name: [i8; 64],
    pub mat: [[f32; 3]; 3],
    pub _pad: [i8; 4],
}
impl Default for TransformOrientation {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            name: [0; 64],
            mat: Default::default(),
            _pad: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct uiPreviewTag(pub i16);
#[allow(non_upper_case_globals)]
impl uiPreviewTag {
    pub const UI_PREVIEW_TAG_DIRTY: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for uiPreviewTag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for uiPreviewTag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for uiPreviewTag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for uiPreviewTag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for uiPreviewTag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for uiPreviewTag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for uiPreviewTag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for uiPreviewTag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct uiPreview {
    pub next: *mut uiPreview,
    pub prev: *mut uiPreview,
    pub preview_id: [i8; 64],
    pub height: i16,
    pub tag: uiPreviewTag,
    pub id_session_uid: u32,
}
impl Default for uiPreview {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            preview_id: [0; 64],
            height: 0,
            tag: Default::default(),
            id_session_uid: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct TextboxState {
    pub visible_lines: i32,
    pub scroll: i32,
}
impl Default for TextboxState {
    fn default() -> Self {
        Self {
            visible_lines: 3,
            scroll: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct uiTextboxStateLink {
    pub next: *mut uiTextboxStateLink,
    pub prev: *mut uiTextboxStateLink,
    pub idname: *mut i8,
    pub state: TextboxState,
}
impl Default for uiTextboxStateLink {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            idname: core::ptr::null_mut(),
            state: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct GlobalAreaFlag(pub i16);
#[allow(non_upper_case_globals)]
impl GlobalAreaFlag {
    pub const GLOBAL_AREA_IS_HIDDEN: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for GlobalAreaFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for GlobalAreaFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for GlobalAreaFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for GlobalAreaFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for GlobalAreaFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for GlobalAreaFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for GlobalAreaFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for GlobalAreaFlag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct GlobalAreaAlign(pub i16);
#[allow(non_upper_case_globals)]
impl GlobalAreaAlign {
    pub const GLOBAL_AREA_ALIGN_TOP: Self = Self(0);
    pub const GLOBAL_AREA_ALIGN_BOTTOM: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for GlobalAreaAlign {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for GlobalAreaAlign {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for GlobalAreaAlign {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for GlobalAreaAlign {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for GlobalAreaAlign {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for GlobalAreaAlign {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for GlobalAreaAlign {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for GlobalAreaAlign {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ScrGlobalAreaData {
    pub cur_fixed_height: i16,
    pub size_min: i16,
    pub size_max: i16,
    pub align: GlobalAreaAlign,
    pub flag: GlobalAreaFlag,
    pub _pad: [i8; 2],
}
impl Default for ScrGlobalAreaData {
    fn default() -> Self {
        Self {
            cur_fixed_height: 0,
            size_min: 0,
            size_max: 0,
            align: GlobalAreaAlign::GLOBAL_AREA_ALIGN_TOP,
            flag: Default::default(),
            _pad: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eScrArea_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eScrArea_Flag {
    pub const HEADER_NO_PULLDOWN: Self = Self(1);
    pub const AREA_TEMP_INFO: Self = Self(8);
    pub const AREA_FLAG_REGION_SIZE_UPDATE: Self = Self(8);
    pub const AREA_FLAG_ACTIVE_TOOL_UPDATE: Self = Self(16);
    pub const AREA_FLAG_UNUSED_6: Self = Self(64);
    pub const AREA_FLAG_STACKED_FULLSCREEN: Self = Self(128);
    pub const AREA_FLAG_ACTIONZONES_UPDATE: Self = Self(256);
    pub const AREA_FLAG_OFFSCREEN: Self = Self(512);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eScrArea_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eScrArea_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eScrArea_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eScrArea_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eScrArea_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eScrArea_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eScrArea_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eScrArea_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ScrArea_Runtime {
    pub tool: *mut bToolRef,
    pub is_tool_set: i8,
    pub _pad0: [i8; 7],
}
impl Default for ScrArea_Runtime {
    fn default() -> Self {
        Self {
            tool: core::ptr::null_mut(),
            is_tool_set: 0,
            _pad0: Default::default(),
        }
    }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ScrArea {
    pub next: *mut ScrArea,
    pub prev: *mut ScrArea,
    pub v1: *mut ScrVert,
    pub v2: *mut ScrVert,
    pub v3: *mut ScrVert,
    pub v4: *mut ScrVert,
    pub full: *mut bScreen,
    pub totrct: rcti,
    pub spacetype: i8,
    pub butspacetype: i8,
    pub butspacetype_subtype: i16,
    pub winx: i16,
    pub winy: i16,
    pub headertype: i8,
    pub do_refresh: i8,
    pub flag: eScrArea_Flag,
    pub region_active_win: i16,
    pub _pad: [i8; 2],
    pub r#type: *mut SpaceType,
    pub global: *mut ScrGlobalAreaData,
    pub quadview_ratio: [f32; 2],
    pub spacedata: ListBaseT<SpaceLink>,
    pub regionbase: ListBaseT<ARegion>,
    pub handlers: ListBaseT<wmEventHandler>,
    pub actionzones: ListBaseT<AZone>,
    pub runtime: ScrArea_Runtime,
}
impl ScrArea {
    /// Bitwise shallow copy, mirroring the C++ DNA shallow-copy
    /// constructor: pointer fields are duplicated, not owned twice
    /// in any ownership sense (these are raw non-owning pointers).
    pub fn shallow_copy(&self) -> Self {
        // SAFETY: Self is repr(C) plain data with raw-pointer fields;
        // a bitwise copy is exactly the documented C++ semantics.
        unsafe { core::ptr::read(self) }
    }
}
impl Default for ScrArea {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            v1: core::ptr::null_mut(),
            v2: core::ptr::null_mut(),
            v3: core::ptr::null_mut(),
            v4: core::ptr::null_mut(),
            full: core::ptr::null_mut(),
            totrct: Default::default(),
            spacetype: 0,
            butspacetype: 0,
            butspacetype_subtype: 0,
            winx: 0,
            winy: 0,
            headertype: 0,
            do_refresh: 0,
            flag: Default::default(),
            region_active_win: 0,
            _pad: Default::default(),
            r#type: core::ptr::null_mut(),
            global: core::ptr::null_mut(),
            quadview_ratio: Default::default(),
            spacedata: ListBaseT::EMPTY,
            regionbase: ListBaseT::EMPTY,
            handlers: ListBaseT::EMPTY,
            actionzones: ListBaseT::EMPTY,
            runtime: Default::default(),
        }
    }
}

pub const AREAGRID: i32 = 1;

pub const AREAMINX: i32 = 29;

pub const HEADER_PADDING_Y: i32 = 6;

pub const HEADERY: i32 = 26;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRegion_Type(pub i16);
#[allow(non_upper_case_globals)]
impl eRegion_Type {
    pub const RGN_TYPE_WINDOW: Self = Self(0);
    pub const RGN_TYPE_HEADER: Self = Self(1);
    pub const RGN_TYPE_CHANNELS: Self = Self(2);
    pub const RGN_TYPE_TEMPORARY: Self = Self(3);
    pub const RGN_TYPE_UI: Self = Self(4);
    pub const RGN_TYPE_TOOLS: Self = Self(5);
    pub const RGN_TYPE_TOOL_PROPS: Self = Self(6);
    pub const RGN_TYPE_PREVIEW: Self = Self(7);
    pub const RGN_TYPE_HUD: Self = Self(8);
    pub const RGN_TYPE_NAV_BAR: Self = Self(9);
    pub const RGN_TYPE_EXECUTE: Self = Self(10);
    pub const RGN_TYPE_FOOTER: Self = Self(11);
    pub const RGN_TYPE_TOOL_HEADER: Self = Self(12);
    pub const RGN_TYPE_XR: Self = Self(13);
    pub const RGN_TYPE_ASSET_SHELF: Self = Self(14);
    pub const RGN_TYPE_ASSET_SHELF_HEADER: Self = Self(15);
    pub const RGN_TYPE_SCRUBBING: Self = Self(16);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRegion_Type {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRegion_Type {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRegion_Type {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRegion_Type {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRegion_Type {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRegion_Type {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRegion_Type {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eRegion_Type {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRegion_Alignment(pub i16);
#[allow(non_upper_case_globals)]
impl eRegion_Alignment {
    pub const RGN_ALIGN_NONE: Self = Self(0);
    pub const RGN_ALIGN_TOP: Self = Self(1);
    pub const RGN_ALIGN_BOTTOM: Self = Self(2);
    pub const RGN_ALIGN_LEFT: Self = Self(3);
    pub const RGN_ALIGN_RIGHT: Self = Self(4);
    pub const RGN_ALIGN_HSPLIT: Self = Self(5);
    pub const RGN_ALIGN_VSPLIT: Self = Self(6);
    pub const RGN_ALIGN_FLOAT: Self = Self(7);
    pub const RGN_ALIGN_QSPLIT: Self = Self(8);
    pub const RGN_SPLIT_PREV: Self = Self(32);
    pub const RGN_SPLIT_SCALE_PREV: Self = Self(64);
    pub const RGN_ALIGN_HIDE_WITH_PREV: Self = Self(128);
    pub const RGN_STACK_ON_PREV: Self = Self(256);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRegion_Alignment {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRegion_Alignment {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRegion_Alignment {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRegion_Alignment {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRegion_Alignment {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRegion_Alignment {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRegion_Alignment {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eRegion_Alignment {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRegion_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eRegion_Flag {
    pub const RGN_FLAG_HIDDEN: Self = Self(1);
    pub const RGN_FLAG_TOO_SMALL: Self = Self(2);
    pub const RGN_FLAG_DYNAMIC_SIZE: Self = Self(4);
    pub const RGN_FLAG_TEMP_REGIONDATA: Self = Self(8);
    pub const RGN_FLAG_NO_USER_RESIZE: Self = Self(16);
    pub const RGN_FLAG_SIZE_CLAMP_X: Self = Self(32);
    pub const RGN_FLAG_SIZE_CLAMP_Y: Self = Self(64);
    pub const RGN_FLAG_HIDDEN_BY_USER: Self = Self(128);
    pub const RGN_FLAG_SEARCH_FILTER_ACTIVE: Self = Self(256);
    pub const RGN_FLAG_SEARCH_FILTER_UPDATE: Self = Self(512);
    pub const RGN_FLAG_POLL_FAILED: Self = Self(1024);
    pub const RGN_FLAG_RESIZE_RESPECT_BUTTON_SECTIONS: Self = Self(2048);
    pub const RGN_FLAG_INDICATE_OVERFLOW: Self = Self(4096);
    pub const RGN_FLAG_SEARCH_FILTER_SHOW: Self = Self(8192);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRegion_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRegion_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRegion_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRegion_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRegion_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRegion_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRegion_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eRegion_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

pub const RGN_TYPE_NUM: i32 = 17;

pub const RGN_TYPE_ANY: i32 = -1;

/// `RGN_TYPE_IS_HEADER_ANY` from the original header.
pub fn rgn_type_is_header_any(region_type: eRegion_Type) -> bool {
    (1i32 << region_type.0)
        & ((1 << eRegion_Type::RGN_TYPE_HEADER.0)
            | (1 << eRegion_Type::RGN_TYPE_TOOL_HEADER.0)
            | (1 << eRegion_Type::RGN_TYPE_FOOTER.0)
            | (1 << eRegion_Type::RGN_TYPE_ASSET_SHELF_HEADER.0)
            | (1 << eRegion_Type::RGN_TYPE_SCRUBBING.0))
        != 0
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eRegion_DrawFlag(pub i32);
#[allow(non_upper_case_globals)]
impl eRegion_DrawFlag {
    pub const RGN_DRAW: Self = Self(1);
    pub const RGN_DRAW_PARTIAL: Self = Self(2);
    pub const RGN_DRAW_NO_REBUILD: Self = Self(4);
    pub const RGN_DRAWING: Self = Self(8);
    pub const RGN_REFRESH_UI: Self = Self(16);
    pub const RGN_DRAW_EDITOR_OVERLAYS: Self = Self(32);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eRegion_DrawFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eRegion_DrawFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eRegion_DrawFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eRegion_DrawFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eRegion_DrawFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eRegion_DrawFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eRegion_DrawFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eRegion_DrawFlag {
    fn from(bits: i32) -> Self { Self(bits) }
}

/// `RGN_ALIGN_ENUM_FROM_MASK` from the original header.
pub fn rgn_align_enum_from_mask(align: eRegion_Alignment) -> eRegion_Alignment {
    align & eRegion_Alignment((1 << 4) - 1)
}

#[derive(Copy, Debug)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ARegion {
    pub next: *mut ARegion,
    pub prev: *mut ARegion,
    pub v2d: View2D,
    pub winrct: rcti,
    pub winx: i16,
    pub winy: i16,
    pub category_scroll: i32,
    pub regiontype: eRegion_Type,
    pub alignment: eRegion_Alignment,
    pub flag: eRegion_Flag,
    pub sizex: i16,
    pub sizey: i16,
    pub overlap: i16,
    pub flagfullscreen: i16,
    pub _pad: [i8; 2],
    pub panels: ListBaseT<Panel>,
    pub panels_category_active: ListBaseT<PanelCategoryStack>,
    pub ui_lists: ListBaseT<uiList>,
    pub ui_previews: ListBaseT<uiPreview>,
    pub view_states: ListBaseT<uiViewStateLink>,
    pub textbox_states: ListBaseT<uiTextboxStateLink>,
    pub active_item_states: ListBaseT<uiActiveItemState>,
    pub active_item_states_clock: u32,
    pub _pad1: [i8; 4],
    pub regiondata: *mut core::ffi::c_void,
    pub runtime: *mut ARegionRuntime,
}
impl Default for ARegion {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            v2d: Default::default(),
            winrct: Default::default(),
            winx: 0,
            winy: 0,
            category_scroll: 0,
            regiontype: eRegion_Type::RGN_TYPE_WINDOW,
            alignment: eRegion_Alignment::RGN_ALIGN_NONE,
            flag: Default::default(),
            sizex: 0,
            sizey: 0,
            overlap: 0,
            flagfullscreen: 0,
            _pad: Default::default(),
            panels: ListBaseT::EMPTY,
            panels_category_active: ListBaseT::EMPTY,
            ui_lists: ListBaseT::EMPTY,
            ui_previews: ListBaseT::EMPTY,
            view_states: ListBaseT::EMPTY,
            textbox_states: ListBaseT::EMPTY,
            active_item_states: ListBaseT::EMPTY,
            active_item_states_clock: 0,
            _pad1: Default::default(),
            regiondata: core::ptr::null_mut(),
            runtime: core::ptr::null_mut(),
        }
    }
}

/// `RGN_ALIGN_FLAG_FROM_MASK` from the original header.
pub fn rgn_align_flag_from_mask(align: eRegion_Alignment) -> eRegion_Alignment {
    align & !eRegion_Alignment((1 << 4) - 1)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct AssetShelfSettings_DisplayFlag(pub i16);
#[allow(non_upper_case_globals)]
impl AssetShelfSettings_DisplayFlag {
    pub const ASSETSHELF_SHOW_NAMES: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for AssetShelfSettings_DisplayFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for AssetShelfSettings_DisplayFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for AssetShelfSettings_DisplayFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for AssetShelfSettings_DisplayFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for AssetShelfSettings_DisplayFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for AssetShelfSettings_DisplayFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for AssetShelfSettings_DisplayFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for AssetShelfSettings_DisplayFlag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct AssetShelf_InstanceFlag(pub i16);
#[allow(non_upper_case_globals)]
impl AssetShelf_InstanceFlag {
    pub const ASSETSHELF_REGION_IS_HIDDEN: Self = Self(1);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for AssetShelf_InstanceFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for AssetShelf_InstanceFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for AssetShelf_InstanceFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for AssetShelf_InstanceFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for AssetShelf_InstanceFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for AssetShelf_InstanceFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for AssetShelf_InstanceFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for AssetShelf_InstanceFlag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct AssetShelfSettings {
    pub asset_library_reference: AssetLibraryReference,
    pub enabled_catalog_paths: ListBaseT<AssetCatalogPathLink>,
    pub active_catalog_path: *const i8,
    pub search_string: [i8; 64],
    pub preview_size: i16,
    pub display_flag: AssetShelfSettings_DisplayFlag,
    pub _pad1: [i8; 4],
}
impl Default for AssetShelfSettings {
    fn default() -> Self {
        Self {
            asset_library_reference: Default::default(),
            enabled_catalog_paths: ListBaseT::EMPTY,
            active_catalog_path: core::ptr::null(),
            search_string: [0; 64],
            preview_size: 0,
            display_flag: Default::default(),
            _pad1: Default::default(),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct AssetShelf {
    pub next: *mut AssetShelf,
    pub prev: *mut AssetShelf,
    pub idname: [i8; 64],
    pub r#type: *mut AssetShelfType,
    pub settings: AssetShelfSettings,
    pub preferred_row_count: i16,
    pub instance_flag: AssetShelf_InstanceFlag,
    pub _pad: [i8; 4],
}
impl AssetShelf {
    /// Bitwise shallow copy, mirroring the C++ DNA shallow-copy
    /// constructor: pointer fields are duplicated, not owned twice
    /// in any ownership sense (these are raw non-owning pointers).
    pub fn shallow_copy(&self) -> Self {
        // SAFETY: Self is repr(C) plain data with raw-pointer fields;
        // a bitwise copy is exactly the documented C++ semantics.
        unsafe { core::ptr::read(self) }
    }
}
impl Default for AssetShelf {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            idname: [0; 64],
            r#type: core::ptr::null_mut(),
            settings: Default::default(),
            preferred_row_count: 0,
            instance_flag: Default::default(),
            _pad: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct RegionAssetShelf {
    pub shelves: ListBaseT<AssetShelf>,
    pub active_shelf: *mut AssetShelf,
}
impl Default for RegionAssetShelf {
    fn default() -> Self {
        Self {
            shelves: ListBaseT::EMPTY,
            active_shelf: core::ptr::null_mut(),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct FileHandler {
    pub r#type: *mut FileHandlerType,
}
impl FileHandler {
    /// Bitwise shallow copy, mirroring the C++ DNA shallow-copy
    /// constructor: pointer fields are duplicated, not owned twice
    /// in any ownership sense (these are raw non-owning pointers).
    pub fn shallow_copy(&self) -> Self {
        // SAFETY: Self is repr(C) plain data with raw-pointer fields;
        // a bitwise copy is exactly the documented C++ semantics.
        unsafe { core::ptr::read(self) }
    }
}
impl Default for FileHandler {
    fn default() -> Self {
        Self {
            r#type: core::ptr::null_mut(),
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dna_defaults_and_values() {
        assert_eq!(eScreen_Flag::SCREEN_DEPRECATED.0, 1);
        assert_eq!(eScreen_Flag::SCREEN_COLLAPSE_STATUSBAR.0, 2);
        assert_eq!(core::mem::size_of::<eScreen_Flag>(), core::mem::size_of::<i16>());
        assert_eq!(eScreen_State::SCREENNORMAL.0, 0);
        assert_eq!(eScreen_State::SCREENFULL.0, 2);
        assert_eq!(core::mem::size_of::<eScreen_State>(), core::mem::size_of::<i8>());
        assert_eq!(eScreen_Fullscreen_Flag::FULLSCREEN_RESTORE_GIZMO_NAVIGATE.0, 1);
        assert_eq!(eScreen_Fullscreen_Flag::FULLSCREEN_RESTORE_STATS.0, 4);
        assert_eq!(core::mem::size_of::<eScreen_Fullscreen_Flag>(), core::mem::size_of::<i16>());
        assert_eq!(eScreen_Redraws_Flag::TIME_REGION.0, 1);
        assert_eq!(eScreen_Redraws_Flag::TIME_FOLLOW.0, -32768);
        assert_eq!(core::mem::size_of::<eScreen_Redraws_Flag>(), core::mem::size_of::<i16>());
        assert_eq!(LayoutPanelStateFlag::LAYOUT_PANEL_STATE_FLAG_OPEN.0, 1);
        assert_eq!(core::mem::size_of::<LayoutPanelStateFlag>(), core::mem::size_of::<u8>());
        assert_eq!(uiPanelDataExpansion::UI_PANEL_DATA_EXPAND_ROOT.0, 1);
        assert_eq!(uiPanelDataExpansion::UI_SUBPANEL_DATA_EXPAND_15.0, 32768);
        assert_eq!(core::mem::size_of::<uiPanelDataExpansion>(), core::mem::size_of::<u16>());
        assert_eq!(ePanel_Flag::PNL_SELECT.0, 1);
        assert_eq!(ePanel_Flag::PNL_INSTANCED_LIST_ORDER_CHANGED.0, 128);
        assert_eq!(core::mem::size_of::<ePanel_Flag>(), core::mem::size_of::<i16>());
        assert_eq!(euiList_LayoutType::UILST_LAYOUT_DEFAULT.0, 0);
        assert_eq!(euiList_LayoutType::UILST_LAYOUT_COMPACT.0, 1);
        assert_eq!(core::mem::size_of::<euiList_LayoutType>(), core::mem::size_of::<i32>());
        assert_eq!(euiList_Flag::UILST_SCROLL_TO_ACTIVE_ITEM.0, 1);
        assert_eq!(core::mem::size_of::<euiList_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(euiList_Filter::UILST_FLT_ITEM_NEVER_SHOW.0, 65536);
        assert_eq!(euiList_Filter::UILST_FLT_ITEM.0, 1073741824);
        assert_eq!(core::mem::size_of::<euiList_Filter>(), core::mem::size_of::<i32>());
        assert_eq!(euiList_FilterFlag::UILST_FLT_SHOW.0, 1);
        assert_eq!(euiList_FilterFlag::UILST_FLT_EXCLUDE.0, 1073741824);
        assert_eq!(core::mem::size_of::<euiList_FilterFlag>(), core::mem::size_of::<i32>());
        assert_eq!(euiList_FilterSortFlag::UILST_FLT_SORT_ALPHA.0, 1);
        assert_eq!(euiList_FilterSortFlag::UILST_FLT_SORT_REVERSE.0, -2147483648);
        assert_eq!(core::mem::size_of::<euiList_FilterSortFlag>(), core::mem::size_of::<i32>());
        assert_eq!(uiViewStateFlag::UI_VIEW_SHOW_FILTER_OPTIONS.0, 1);
        assert_eq!(uiViewStateFlag::UI_VIEW_FILTER_INVERT.0, 4);
        assert_eq!(core::mem::size_of::<uiViewStateFlag>(), core::mem::size_of::<u16>());
        assert_eq!(uiActiveItemStateFlag::UI_ACTIVE_ITEM_STATE_FLAG_PENDING.0, 1);
        assert_eq!(core::mem::size_of::<uiActiveItemStateFlag>(), core::mem::size_of::<u8>());
        assert_eq!(uiPreviewTag::UI_PREVIEW_TAG_DIRTY.0, 1);
        assert_eq!(core::mem::size_of::<uiPreviewTag>(), core::mem::size_of::<i16>());
        assert_eq!(GlobalAreaFlag::GLOBAL_AREA_IS_HIDDEN.0, 1);
        assert_eq!(core::mem::size_of::<GlobalAreaFlag>(), core::mem::size_of::<i16>());
        assert_eq!(GlobalAreaAlign::GLOBAL_AREA_ALIGN_TOP.0, 0);
        assert_eq!(GlobalAreaAlign::GLOBAL_AREA_ALIGN_BOTTOM.0, 1);
        assert_eq!(core::mem::size_of::<GlobalAreaAlign>(), core::mem::size_of::<i16>());
        assert_eq!(eScrArea_Flag::HEADER_NO_PULLDOWN.0, 1);
        assert_eq!(eScrArea_Flag::AREA_FLAG_OFFSCREEN.0, 512);
        assert_eq!(core::mem::size_of::<eScrArea_Flag>(), core::mem::size_of::<i16>());
        assert_eq!(eRegion_Type::RGN_TYPE_WINDOW.0, 0);
        assert_eq!(eRegion_Type::RGN_TYPE_SCRUBBING.0, 16);
        assert_eq!(core::mem::size_of::<eRegion_Type>(), core::mem::size_of::<i16>());
        assert_eq!(eRegion_Alignment::RGN_ALIGN_NONE.0, 0);
        assert_eq!(eRegion_Alignment::RGN_STACK_ON_PREV.0, 256);
        assert_eq!(core::mem::size_of::<eRegion_Alignment>(), core::mem::size_of::<i16>());
        assert_eq!(eRegion_Flag::RGN_FLAG_HIDDEN.0, 1);
        assert_eq!(eRegion_Flag::RGN_FLAG_SEARCH_FILTER_SHOW.0, 8192);
        assert_eq!(core::mem::size_of::<eRegion_Flag>(), core::mem::size_of::<i16>());
        assert_eq!(eRegion_DrawFlag::RGN_DRAW.0, 1);
        assert_eq!(eRegion_DrawFlag::RGN_DRAW_EDITOR_OVERLAYS.0, 32);
        assert_eq!(core::mem::size_of::<eRegion_DrawFlag>(), core::mem::size_of::<i32>());
        assert_eq!(AssetShelfSettings_DisplayFlag::ASSETSHELF_SHOW_NAMES.0, 1);
        assert_eq!(core::mem::size_of::<AssetShelfSettings_DisplayFlag>(), core::mem::size_of::<i16>());
        assert_eq!(AssetShelf_InstanceFlag::ASSETSHELF_REGION_IS_HIDDEN.0, 1);
        assert_eq!(core::mem::size_of::<AssetShelf_InstanceFlag>(), core::mem::size_of::<i16>());
        let _ = bScreen::default();
        assert_eq!(bScreen::default().state, eScreen_State::SCREENNORMAL);
        let _ = ScrVert::default();
        let _ = ScrEdge::default();
        let _ = ScrAreaMap::default();
        let _ = LayoutPanelState::default();
        let _ = Panel::default();
        let _ = PanelCategoryDyn::default();
        let _ = PanelCategoryStack::default();
        let _ = uiListDyn::default();
        let _ = uiList::default();
        assert_eq!(uiList::default().layout_type, euiList_LayoutType::UILST_LAYOUT_DEFAULT);
        let _ = uiViewState::default();
        let _ = uiViewStateLink::default();
        let _ = uiActiveItemState::default();
        let _ = TransformOrientation::default();
        let _ = uiPreview::default();
        let _ = TextboxState::default();
        assert_eq!(TextboxState::default().visible_lines, 3);
        let _ = uiTextboxStateLink::default();
        let _ = ScrGlobalAreaData::default();
        assert_eq!(ScrGlobalAreaData::default().align, GlobalAreaAlign::GLOBAL_AREA_ALIGN_TOP);
        let _ = ScrArea_Runtime::default();
        let _ = ScrArea::default();
        let _ = ARegion::default();
        assert_eq!(ARegion::default().regiontype, eRegion_Type::RGN_TYPE_WINDOW);
        assert_eq!(ARegion::default().alignment, eRegion_Alignment::RGN_ALIGN_NONE);
        let _ = AssetShelfSettings::default();
        let _ = AssetShelf::default();
        let _ = RegionAssetShelf::default();
        let _ = FileHandler::default();
        assert_eq!(core::mem::size_of::<ListBaseT<u8>>(), 2 * core::mem::size_of::<usize>());

        assert!(rgn_type_is_header_any(eRegion_Type::RGN_TYPE_HEADER));
        assert!(!rgn_type_is_header_any(eRegion_Type::RGN_TYPE_WINDOW));
        let align = eRegion_Alignment::RGN_ALIGN_TOP | eRegion_Alignment::RGN_SPLIT_PREV;
        assert_eq!(rgn_align_enum_from_mask(align), eRegion_Alignment::RGN_ALIGN_TOP);
        assert_eq!(rgn_align_flag_from_mask(align), eRegion_Alignment::RGN_SPLIT_PREV);
        let screen = bScreen::default();
        assert!(areamap_from_screen(&screen).vertbase.is_empty());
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
impl Clone for bScreen {
    fn clone(&self) -> Self {
        Self { id: self.id.clone(), vertbase: self.vertbase.clone(), edgebase: self.edgebase.clone(), areabase: self.areabase.clone(), regionbase: self.regionbase.clone(), scene: self.scene.clone(), flag: self.flag.clone(), winid: self.winid.clone(), redraws_flag: self.redraws_flag.clone(), temp: self.temp.clone(), state: self.state.clone(), do_draw: self.do_draw.clone(), do_refresh: self.do_refresh.clone(), do_draw_gesture: self.do_draw_gesture.clone(), do_draw_cursor_overlay: self.do_draw_cursor_overlay.clone(), do_draw_drag: self.do_draw_drag.clone(), skip_handling: self.skip_handling.clone(), scrubbing: self.scrubbing.clone(), _pad: self._pad.clone(), active_region: self.active_region.clone(), animtimer: self.animtimer.clone(), context: self.context, fullscreen_flag: self.fullscreen_flag.clone(), _pad2: self._pad2.clone(), tool_tip: self.tool_tip.clone(), preview: self.preview.clone() }
    }
}
impl PartialEq for bScreen {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.vertbase == other.vertbase && self.edgebase == other.edgebase && self.areabase == other.areabase && self.regionbase == other.regionbase && self.scene == other.scene && self.flag == other.flag && self.winid == other.winid && self.redraws_flag == other.redraws_flag && self.temp == other.temp && self.state == other.state && self.do_draw == other.do_draw && self.do_refresh == other.do_refresh && self.do_draw_gesture == other.do_draw_gesture && self.do_draw_cursor_overlay == other.do_draw_cursor_overlay && self.do_draw_drag == other.do_draw_drag && self.skip_handling == other.skip_handling && self.scrubbing == other.scrubbing && self._pad == other._pad && self.active_region == other.active_region && self.animtimer == other.animtimer && self.context == other.context && self.fullscreen_flag == other.fullscreen_flag && self._pad2 == other._pad2 && self.tool_tip == other.tool_tip && self.preview == other.preview
    }
}
impl Clone for Panel {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), r#type: self.r#type.clone(), layout: self.layout.clone(), panelname: self.panelname.clone(), drawname: self.drawname.clone(), ofsx: self.ofsx.clone(), ofsy: self.ofsy.clone(), sizex: self.sizex.clone(), sizey: self.sizey.clone(), blocksizex: self.blocksizex.clone(), blocksizey: self.blocksizey.clone(), labelofs: self.labelofs.clone(), flag: self.flag.clone(), runtime_flag: self.runtime_flag.clone(), _pad: self._pad.clone(), sortorder: self.sortorder.clone(), activedata: self.activedata, children: self.children.clone(), layout_panel_states: self.layout_panel_states.clone(), layout_panel_states_clock: self.layout_panel_states_clock.clone(), _pad2: self._pad2.clone(), runtime: self.runtime.clone() }
    }
}
impl PartialEq for Panel {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.r#type == other.r#type && self.layout == other.layout && self.panelname == other.panelname && self.drawname == other.drawname && self.ofsx == other.ofsx && self.ofsy == other.ofsy && self.sizex == other.sizex && self.sizey == other.sizey && self.blocksizex == other.blocksizex && self.blocksizey == other.blocksizey && self.labelofs == other.labelofs && self.flag == other.flag && self.runtime_flag == other.runtime_flag && self._pad == other._pad && self.sortorder == other.sortorder && self.activedata == other.activedata && self.children == other.children && self.layout_panel_states == other.layout_panel_states && self.layout_panel_states_clock == other.layout_panel_states_clock && self._pad2 == other._pad2 && self.runtime == other.runtime
    }
}
impl Clone for uiListDyn {
    fn clone(&self) -> Self {
        Self { free_runtime_data_fn: self.free_runtime_data_fn.clone(), height: self.height.clone(), visual_height: self.visual_height.clone(), visual_height_min: self.visual_height_min.clone(), items_len: self.items_len.clone(), items_shown: self.items_shown.clone(), resize: self.resize.clone(), resize_prev: self.resize_prev.clone(), customdata: self.customdata, items_filter_flags: self.items_filter_flags.clone(), items_filter_neworder: self.items_filter_neworder.clone(), custom_drag_optype: self.custom_drag_optype.clone() }
    }
}
impl PartialEq for uiListDyn {
    fn eq(&self, other: &Self) -> bool {
        self.free_runtime_data_fn == other.free_runtime_data_fn && self.height == other.height && self.visual_height == other.visual_height && self.visual_height_min == other.visual_height_min && self.items_len == other.items_len && self.items_shown == other.items_shown && self.resize == other.resize && self.resize_prev == other.resize_prev && self.customdata == other.customdata && self.items_filter_flags == other.items_filter_flags && self.items_filter_neworder == other.items_filter_neworder && self.custom_drag_optype == other.custom_drag_optype
    }
}
impl Clone for ARegion {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), v2d: self.v2d.clone(), winrct: self.winrct.clone(), winx: self.winx.clone(), winy: self.winy.clone(), category_scroll: self.category_scroll.clone(), regiontype: self.regiontype.clone(), alignment: self.alignment.clone(), flag: self.flag.clone(), sizex: self.sizex.clone(), sizey: self.sizey.clone(), overlap: self.overlap.clone(), flagfullscreen: self.flagfullscreen.clone(), _pad: self._pad.clone(), panels: self.panels.clone(), panels_category_active: self.panels_category_active.clone(), ui_lists: self.ui_lists.clone(), ui_previews: self.ui_previews.clone(), view_states: self.view_states.clone(), textbox_states: self.textbox_states.clone(), active_item_states: self.active_item_states.clone(), active_item_states_clock: self.active_item_states_clock.clone(), _pad1: self._pad1.clone(), regiondata: self.regiondata, runtime: self.runtime.clone() }
    }
}
impl PartialEq for ARegion {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.v2d == other.v2d && self.winrct == other.winrct && self.winx == other.winx && self.winy == other.winy && self.category_scroll == other.category_scroll && self.regiontype == other.regiontype && self.alignment == other.alignment && self.flag == other.flag && self.sizex == other.sizex && self.sizey == other.sizey && self.overlap == other.overlap && self.flagfullscreen == other.flagfullscreen && self._pad == other._pad && self.panels == other.panels && self.panels_category_active == other.panels_category_active && self.ui_lists == other.ui_lists && self.ui_previews == other.ui_previews && self.view_states == other.view_states && self.textbox_states == other.textbox_states && self.active_item_states == other.active_item_states && self.active_item_states_clock == other.active_item_states_clock && self._pad1 == other._pad1 && self.regiondata == other.regiondata && self.runtime == other.runtime
    }
}
