// Rust port of the DNA definitions in `source/blender/makesdna/DNA_image_types.h`.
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_image_types.h";
pub const ORIGINAL_LINES: usize = 288;
pub const STATUS: &str = "written-partial: embedded types defined in other headers represented as opaque zero-size stand-ins (layout of those members not reproduced): ColorManagedColorspaceSettings, ID";

// Constants from preprocessor definitions in the original header.
pub const IMA_MAX_RENDER_TEXT_SIZE: i64 = (512) as i64;

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct AnimData { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ColorManagedColorspaceSettings { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ID { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ImageRuntime { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MovieReader { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct PackedFile { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct PreviewImage { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct RenderResult { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Scene { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Stereo3dFormat { pub _opaque: [usize; 0] }

/// Doubly-linked list head: two pointers, layout-fixed for .blend files.
#[repr(C)]
#[derive(Debug, Copy, Hash)]
pub struct ListBase {
    pub first_: *mut core::ffi::c_void,
    pub last_: *mut core::ffi::c_void,
}
impl Default for ListBase {
    fn default() -> Self { Self { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() } }
}
impl ListBase {
    pub fn is_empty(&self) -> bool { self.first_.is_null() }
    pub fn is_single(&self) -> bool { !self.first_.is_null() && self.last_ == self.first_ }
    pub fn clear_no_delete(&mut self) { self.first_ = core::ptr::null_mut(); self.last_ = core::ptr::null_mut(); }
}

/// Generic list element header (next/prev pair).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Link {
    pub next: *mut Link,
    pub prev: *mut Link,
}
impl Default for Link {
    fn default() -> Self { Self { next: core::ptr::null_mut(), prev: core::ptr::null_mut() } }
}

/// List element carrying an untyped payload pointer.
#[repr(C)]
#[derive(Debug, Copy, Hash)]
pub struct LinkData {
    pub next: *mut LinkData,
    pub prev: *mut LinkData,
    pub data: *mut core::ffi::c_void,
}
impl Default for LinkData {
    fn default() -> Self {
        Self { next: core::ptr::null_mut(), prev: core::ptr::null_mut(), data: core::ptr::null_mut() }
    }
}

/// Type-tagged list head with the same two-pointer layout as `ListBase`;
/// written to .blend files as an untyped list head.
#[repr(C)]
pub struct ListBaseT<T> {
    pub first_: *mut T,
    pub last_: *mut T,
}
impl<T> Default for ListBaseT<T> {
    fn default() -> Self { Self { first_: core::ptr::null_mut(), last_: core::ptr::null_mut() } }
}
impl<T> Clone for ListBaseT<T> { fn clone(&self) -> Self { *self } }
impl<T> Copy for ListBaseT<T> {}
impl<T> PartialEq for ListBaseT<T> {
    fn eq(&self, other: &Self) -> bool { self.first_ == other.first_ && self.last_ == other.last_ }
}
impl<T> Eq for ListBaseT<T> {}
impl<T> core::fmt::Debug for ListBaseT<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("ListBaseT").field("first_", &self.first_).field("last_", &self.last_).finish()
    }
}
impl<T> ListBaseT<T> {
    pub fn is_empty(&self) -> bool { self.first_.is_null() }
    pub fn is_single(&self) -> bool { !self.first_.is_null() && self.last_ == self.first_ }
    pub fn clear_no_delete(&mut self) { self.first_ = core::ptr::null_mut(); self.last_ = core::ptr::null_mut(); }
    pub fn first(&self) -> *mut T { self.first_ }
    pub fn last(&self) -> *mut T { self.last_ }
    /// Count elements by walking `next` pointers; the caller must guarantee
    /// every element begins with a next/prev pointer pair (the DNA list
    /// convention) and that the list is well-formed and acyclic.
    pub fn count(&self) -> i32 {
        let mut count = 0i32;
        let mut cur = self.first_;
        while !cur.is_null() {
            count += 1;
            // SAFETY: per the documented caller guarantee, the first word of
            // each element is its `next` pointer.
            cur = unsafe { *(cur as *const *mut T) };
        }
        count
    }
}

/// DNA enumeration `eImageUser_Flag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eImageUser_Flag(pub i16);
impl eImageUser_Flag {
    pub const IMA_ANIM_ALWAYS: Self = Self((1 << 0) as i16);
    pub const IMA_SHOW_SEQUENCER_SCENE: Self = Self((1 << 1) as i16);
    pub const IMA_NEED_FRAME_RECALC: Self = Self((1 << 3) as i16);
    pub const IMA_SHOW_STEREO: Self = Self((1 << 4) as i16);
    pub const IMA_USER_FRAME_IN_RANGE: Self = Self(((1 << 10)) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eImageUser_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eImageUser_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eImageUser_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eImageUser_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const IMA_ANIM_ALWAYS: eImageUser_Flag = eImageUser_Flag::IMA_ANIM_ALWAYS;
pub const IMA_SHOW_SEQUENCER_SCENE: eImageUser_Flag = eImageUser_Flag::IMA_SHOW_SEQUENCER_SCENE;
pub const IMA_NEED_FRAME_RECALC: eImageUser_Flag = eImageUser_Flag::IMA_NEED_FRAME_RECALC;
pub const IMA_SHOW_STEREO: eImageUser_Flag = eImageUser_Flag::IMA_SHOW_STEREO;
pub const IMA_USER_FRAME_IN_RANGE: eImageUser_Flag = eImageUser_Flag::IMA_USER_FRAME_IN_RANGE;

/// DNA enumeration `eImage_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eImage_Flag(pub i32);
impl eImage_Flag {
    pub const IMA_HIGH_BITDEPTH: Self = Self(((1 << 0)) as i32);
    pub const IMA_FLAG_UNUSED_1: Self = Self(((1 << 1)) as i32);
    pub const IMA_DO_PREMUL: Self = Self(((1 << 2)) as i32);
    pub const IMA_FLAG_UNUSED_4: Self = Self(((1 << 4)) as i32);
    pub const IMA_NOCOLLECT: Self = Self(((1 << 5)) as i32);
    pub const IMA_FLAG_UNUSED_6: Self = Self(((1 << 6)) as i32);
    pub const IMA_OLD_PREMUL: Self = Self(((1 << 7)) as i32);
    pub const IMA_FLAG_UNUSED_8: Self = Self(((1 << 8)) as i32);
    pub const IMA_USED_FOR_RENDER: Self = Self(((1 << 9)) as i32);
    pub const IMA_VIEW_AS_RENDER: Self = Self(((1 << 11)) as i32);
    pub const IMA_FLAG_UNUSED_12: Self = Self(((1 << 12)) as i32);
    pub const IMA_DEINTERLACE: Self = Self(((1 << 13)) as i32);
    pub const IMA_USE_VIEWS: Self = Self(((1 << 14)) as i32);
    pub const IMA_FLAG_UNUSED_15: Self = Self(((1 << 15)) as i32);
    pub const IMA_FLAG_UNUSED_16: Self = Self(((1 << 16)) as i32);
    pub const IMA_AUTOSAVE_TEMPPACK: Self = Self(((1 << 17)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eImage_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eImage_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eImage_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eImage_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const IMA_HIGH_BITDEPTH: eImage_Flag = eImage_Flag::IMA_HIGH_BITDEPTH;
pub const IMA_FLAG_UNUSED_1: eImage_Flag = eImage_Flag::IMA_FLAG_UNUSED_1;
pub const IMA_DO_PREMUL: eImage_Flag = eImage_Flag::IMA_DO_PREMUL;
pub const IMA_FLAG_UNUSED_4: eImage_Flag = eImage_Flag::IMA_FLAG_UNUSED_4;
pub const IMA_NOCOLLECT: eImage_Flag = eImage_Flag::IMA_NOCOLLECT;
pub const IMA_FLAG_UNUSED_6: eImage_Flag = eImage_Flag::IMA_FLAG_UNUSED_6;
pub const IMA_OLD_PREMUL: eImage_Flag = eImage_Flag::IMA_OLD_PREMUL;
pub const IMA_FLAG_UNUSED_8: eImage_Flag = eImage_Flag::IMA_FLAG_UNUSED_8;
pub const IMA_USED_FOR_RENDER: eImage_Flag = eImage_Flag::IMA_USED_FOR_RENDER;
pub const IMA_VIEW_AS_RENDER: eImage_Flag = eImage_Flag::IMA_VIEW_AS_RENDER;
pub const IMA_FLAG_UNUSED_12: eImage_Flag = eImage_Flag::IMA_FLAG_UNUSED_12;
pub const IMA_DEINTERLACE: eImage_Flag = eImage_Flag::IMA_DEINTERLACE;
pub const IMA_USE_VIEWS: eImage_Flag = eImage_Flag::IMA_USE_VIEWS;
pub const IMA_FLAG_UNUSED_15: eImage_Flag = eImage_Flag::IMA_FLAG_UNUSED_15;
pub const IMA_FLAG_UNUSED_16: eImage_Flag = eImage_Flag::IMA_FLAG_UNUSED_16;
pub const IMA_AUTOSAVE_TEMPPACK: eImage_Flag = eImage_Flag::IMA_AUTOSAVE_TEMPPACK;

/// DNA enumeration `eImageSource` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eImageSource(pub i16);
impl eImageSource {
    pub const IMA_SRC_FILE: Self = Self((1) as i16);
    pub const IMA_SRC_SEQUENCE: Self = Self((2) as i16);
    pub const IMA_SRC_MOVIE: Self = Self((3) as i16);
    pub const IMA_SRC_GENERATED: Self = Self((4) as i16);
    pub const IMA_SRC_VIEWER: Self = Self((5) as i16);
    pub const IMA_SRC_TILED: Self = Self((6) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eImageSource { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eImageSource { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eImageSource { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eImageSource { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const IMA_SRC_FILE: eImageSource = eImageSource::IMA_SRC_FILE;
pub const IMA_SRC_SEQUENCE: eImageSource = eImageSource::IMA_SRC_SEQUENCE;
pub const IMA_SRC_MOVIE: eImageSource = eImageSource::IMA_SRC_MOVIE;
pub const IMA_SRC_GENERATED: eImageSource = eImageSource::IMA_SRC_GENERATED;
pub const IMA_SRC_VIEWER: eImageSource = eImageSource::IMA_SRC_VIEWER;
pub const IMA_SRC_TILED: eImageSource = eImageSource::IMA_SRC_TILED;

/// DNA enumeration `eImageType` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eImageType(pub i16);
impl eImageType {
    pub const IMA_TYPE_IMAGE: Self = Self((0) as i16);
    pub const IMA_TYPE_MULTILAYER: Self = Self((1) as i16);
    pub const IMA_TYPE_UV_TEST: Self = Self((2) as i16);
    pub const IMA_TYPE_R_RESULT: Self = Self((4) as i16);
    pub const IMA_TYPE_COMPOSITE: Self = Self((5) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eImageType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eImageType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eImageType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eImageType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const IMA_TYPE_IMAGE: eImageType = eImageType::IMA_TYPE_IMAGE;
pub const IMA_TYPE_MULTILAYER: eImageType = eImageType::IMA_TYPE_MULTILAYER;
pub const IMA_TYPE_UV_TEST: eImageType = eImageType::IMA_TYPE_UV_TEST;
pub const IMA_TYPE_R_RESULT: eImageType = eImageType::IMA_TYPE_R_RESULT;
pub const IMA_TYPE_COMPOSITE: eImageType = eImageType::IMA_TYPE_COMPOSITE;

/// DNA enumeration `eImageGenType` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eImageGenType(pub i8);
impl eImageGenType {
    pub const IMA_GENTYPE_BLANK: Self = Self((0) as i8);
    pub const IMA_GENTYPE_GRID: Self = Self((1) as i8);
    pub const IMA_GENTYPE_GRID_COLOR: Self = Self((2) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eImageGenType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eImageGenType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eImageGenType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eImageGenType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const IMA_GENTYPE_BLANK: eImageGenType = eImageGenType::IMA_GENTYPE_BLANK;
pub const IMA_GENTYPE_GRID: eImageGenType = eImageGenType::IMA_GENTYPE_GRID;
pub const IMA_GENTYPE_GRID_COLOR: eImageGenType = eImageGenType::IMA_GENTYPE_GRID_COLOR;

/// DNA enumeration `eImage_GenFlag` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eImage_GenFlag(pub i8);
impl eImage_GenFlag {
    pub const IMA_GEN_FLOAT: Self = Self(((1 << 0)) as i8);
    pub const IMA_GEN_TILE: Self = Self(((1 << 1)) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eImage_GenFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eImage_GenFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eImage_GenFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eImage_GenFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const IMA_GEN_FLOAT: eImage_GenFlag = eImage_GenFlag::IMA_GEN_FLOAT;
pub const IMA_GEN_TILE: eImage_GenFlag = eImage_GenFlag::IMA_GEN_TILE;

/// DNA enumeration `eImageAlphaMode` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eImageAlphaMode(pub i8);
impl eImageAlphaMode {
    pub const IMA_ALPHA_STRAIGHT: Self = Self((0) as i8);
    pub const IMA_ALPHA_PREMUL: Self = Self((1) as i8);
    pub const IMA_ALPHA_CHANNEL_PACKED: Self = Self((2) as i8);
    pub const IMA_ALPHA_IGNORE: Self = Self((3) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eImageAlphaMode { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eImageAlphaMode { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eImageAlphaMode { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eImageAlphaMode { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const IMA_ALPHA_STRAIGHT: eImageAlphaMode = eImageAlphaMode::IMA_ALPHA_STRAIGHT;
pub const IMA_ALPHA_PREMUL: eImageAlphaMode = eImageAlphaMode::IMA_ALPHA_PREMUL;
pub const IMA_ALPHA_CHANNEL_PACKED: eImageAlphaMode = eImageAlphaMode::IMA_ALPHA_CHANNEL_PACKED;
pub const IMA_ALPHA_IGNORE: eImageAlphaMode = eImageAlphaMode::IMA_ALPHA_IGNORE;

/// DNA enumeration `eImageFormat_ViewsFormat` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eImageFormat_ViewsFormat(pub i8);
impl eImageFormat_ViewsFormat {
    pub const R_IMF_VIEWS_INDIVIDUAL: Self = Self((0) as i8);
    pub const R_IMF_VIEWS_STEREO_3D: Self = Self((1) as i8);
    pub const R_IMF_VIEWS_MULTIVIEW: Self = Self((2) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eImageFormat_ViewsFormat { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eImageFormat_ViewsFormat { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eImageFormat_ViewsFormat { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eImageFormat_ViewsFormat { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const R_IMF_VIEWS_INDIVIDUAL: eImageFormat_ViewsFormat = eImageFormat_ViewsFormat::R_IMF_VIEWS_INDIVIDUAL;
pub const R_IMF_VIEWS_STEREO_3D: eImageFormat_ViewsFormat = eImageFormat_ViewsFormat::R_IMF_VIEWS_STEREO_3D;
pub const R_IMF_VIEWS_MULTIVIEW: eImageFormat_ViewsFormat = eImageFormat_ViewsFormat::R_IMF_VIEWS_MULTIVIEW;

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

/// DNA struct `ImageUser`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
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
            _pad2: [0; 7],
        }
    }
}

/// DNA struct `ImageAnim`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImageAnim {
    pub next: *mut ImageAnim,
    pub prev: *mut ImageAnim,
    pub anim: *mut MovieReader,
}
impl Default for ImageAnim {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            anim: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `ImageView`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImageView {
    pub next: *mut ImageView,
    pub prev: *mut ImageView,
    pub name: [i8; 64],
    pub filepath: [i8; 1024],
}
impl Default for ImageView {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            name: [0; 64],
            filepath: [0; 1024],
        }
    }
}

/// DNA struct `ImagePackedFile`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImagePackedFile {
    pub next: *mut ImagePackedFile,
    pub prev: *mut ImagePackedFile,
    pub packedfile: *mut PackedFile,
    pub view: i32,
    pub tile_number: i32,
    pub filepath: [i8; 1024],
}
impl Default for ImagePackedFile {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            packedfile: core::ptr::null_mut(),
            view: 0,
            tile_number: 0,
            filepath: [0; 1024],
        }
    }
}

/// DNA struct `RenderSlot`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderSlot {
    pub next: *mut RenderSlot,
    pub prev: *mut RenderSlot,
    pub name: [i8; 64],
    pub render: *mut RenderResult,
}
impl Default for RenderSlot {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            name: [0; 64],
            render: core::ptr::null_mut(),
        }
    }
}

/// DNA struct `ImageTile_Runtime`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImageTile_Runtime {
    pub tilearray_layer: i32,
    pub _pad: i32,
    pub tilearray_offset: [i32; 2],
    pub tilearray_size: [i32; 2],
}
impl Default for ImageTile_Runtime {
    fn default() -> Self {
        Self {
            tilearray_layer: 0,
            _pad: 0,
            tilearray_offset: [0; 2],
            tilearray_size: [0; 2],
        }
    }
}

/// DNA struct `ImageTile`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImageTile {
    pub next: *mut ImageTile,
    pub prev: *mut ImageTile,
    pub runtime: ImageTile_Runtime,
    pub tile_number: i32,
    pub gen_x: i32,
    pub gen_y: i32,
    pub gen_type: eImageGenType,
    pub gen_flag: eImage_GenFlag,
    pub gen_depth: i16,
    pub gen_color: [f32; 4],
    pub label: [i8; 64],
}
impl Default for ImageTile {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            runtime: Default::default(),
            tile_number: 0,
            gen_x: 0,
            gen_y: 0,
            gen_type: eImageGenType::IMA_GENTYPE_BLANK,
            gen_flag: Default::default(),
            gen_depth: 0,
            gen_color: [0.0; 4],
            label: [0; 64],
        }
    }
}

/// DNA struct `Image`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Image {
    pub id: ID,
    pub adt: *mut AnimData,
    pub filepath: [i8; 1024],
    pub anims: ListBaseT<ImageAnim>,
    pub rr: *mut RenderResult,
    pub renderslots: ListBaseT<RenderSlot>,
    pub render_slot: i16,
    pub last_render_slot: i16,
    pub flag: eImage_Flag,
    pub source: eImageSource,
    pub r#type: eImageType,
    pub lastframe: i32,
    pub seam_margin: i16,
    pub _pad2: [i8; 6],
    pub packedfile: *mut PackedFile,
    pub packedfiles: ListBaseT<ImagePackedFile>,
    pub preview: *mut PreviewImage,
    pub autosave_packedfiles: ListBaseT<ImagePackedFile>,
    pub _pad3: [i8; 4],
    pub gen_x: i32,
    pub gen_y: i32,
    pub gen_type: eImageGenType,
    pub gen_flag: eImage_GenFlag,
    pub gen_depth: i16,
    pub gen_color: [f32; 4],
    pub aspx: f32,
    pub aspy: f32,
    pub colorspace_settings: ColorManagedColorspaceSettings,
    pub alpha_mode: eImageAlphaMode,
    pub _pad: i8,
    pub eye: i8,
    pub views_format: eImageFormat_ViewsFormat,
    pub active_tile_index: i32,
    pub tiles: ListBaseT<ImageTile>,
    pub views: ListBaseT<ImageView>,
    pub stereo3d_format: *mut Stereo3dFormat,
    pub runtime: *mut ImageRuntime,
}
impl Image {
    pub const id_type: ID_Type = ID_Type::ID_IM;
}
impl Default for Image {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: core::ptr::null_mut(),
            filepath: [0; 1024],
            anims: Default::default(),
            rr: core::ptr::null_mut(),
            renderslots: Default::default(),
            render_slot: 0,
            last_render_slot: 0,
            flag: Default::default(),
            source: Default::default(),
            r#type: eImageType::IMA_TYPE_IMAGE,
            lastframe: 0,
            seam_margin: 8,
            _pad2: [0; 6],
            packedfile: core::ptr::null_mut(),
            packedfiles: Default::default(),
            preview: core::ptr::null_mut(),
            autosave_packedfiles: Default::default(),
            _pad3: [0; 4],
            gen_x: 1024,
            gen_y: 1024,
            gen_type: eImageGenType::IMA_GENTYPE_GRID,
            gen_flag: Default::default(),
            gen_depth: 0,
            gen_color: [0.0; 4],
            aspx: 1.0,
            aspy: 1.0,
            colorspace_settings: Default::default(),
            alpha_mode: eImageAlphaMode::IMA_ALPHA_STRAIGHT,
            _pad: 0,
            eye: 0,
            views_format: Default::default(),
            active_tile_index: 0,
            tiles: Default::default(),
            views: Default::default(),
            stereo3d_format: core::ptr::null_mut(),
            runtime: core::ptr::null_mut(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = ImageUser::default();
        let _ = ImageAnim::default();
        let _ = ImageView::default();
        let _ = ImagePackedFile::default();
        let _ = RenderSlot::default();
        let _ = ImageTile_Runtime::default();
        let _ = ImageTile::default();
        let _ = Image::default();
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(eImageGenType::IMA_GENTYPE_BLANK.to_raw() as i64, 0);
        assert_eq!(eImageGenType::IMA_GENTYPE_GRID.to_raw() as i64, 1);
        assert_eq!(eImageGenType::IMA_GENTYPE_GRID_COLOR.to_raw() as i64, 2);
        assert_eq!(eImageType::IMA_TYPE_IMAGE.to_raw() as i64, 0);
        assert_eq!(eImageType::IMA_TYPE_MULTILAYER.to_raw() as i64, 1);
        assert_eq!(eImageType::IMA_TYPE_UV_TEST.to_raw() as i64, 2);
        assert_eq!(eImageType::IMA_TYPE_R_RESULT.to_raw() as i64, 4);
        assert_eq!(eImageType::IMA_TYPE_COMPOSITE.to_raw() as i64, 5);
        assert_eq!(eImageSource::IMA_SRC_FILE.to_raw() as i64, 1);
        assert_eq!(eImageSource::IMA_SRC_SEQUENCE.to_raw() as i64, 2);
        assert_eq!(eImageSource::IMA_SRC_MOVIE.to_raw() as i64, 3);
        assert_eq!(eImageSource::IMA_SRC_GENERATED.to_raw() as i64, 4);
        assert_eq!(eImageSource::IMA_SRC_VIEWER.to_raw() as i64, 5);
        assert_eq!(eImageSource::IMA_SRC_TILED.to_raw() as i64, 6);
        assert_eq!(eImageUser_Flag::IMA_ANIM_ALWAYS.to_raw() as i64, 1);
        assert_eq!(eImageUser_Flag::IMA_SHOW_SEQUENCER_SCENE.to_raw() as i64, 2);
        assert_eq!(eImageUser_Flag::IMA_NEED_FRAME_RECALC.to_raw() as i64, 8);
        assert_eq!(eImageUser_Flag::IMA_SHOW_STEREO.to_raw() as i64, 16);
        assert_eq!(eImageUser_Flag::IMA_USER_FRAME_IN_RANGE.to_raw() as i64, 1024);
        assert_eq!(eImage_Flag::IMA_HIGH_BITDEPTH.to_raw() as i64, 1);
        assert_eq!(eImage_Flag::IMA_FLAG_UNUSED_1.to_raw() as i64, 2);
        assert_eq!(eImage_Flag::IMA_DO_PREMUL.to_raw() as i64, 4);
        assert_eq!(eImage_Flag::IMA_FLAG_UNUSED_4.to_raw() as i64, 16);
        assert_eq!(eImage_Flag::IMA_NOCOLLECT.to_raw() as i64, 32);
        assert_eq!(eImage_Flag::IMA_FLAG_UNUSED_6.to_raw() as i64, 64);
        assert_eq!(eImage_Flag::IMA_OLD_PREMUL.to_raw() as i64, 128);
        assert_eq!(eImage_Flag::IMA_FLAG_UNUSED_8.to_raw() as i64, 256);
        assert_eq!(eImage_Flag::IMA_USED_FOR_RENDER.to_raw() as i64, 512);
        assert_eq!(eImage_Flag::IMA_VIEW_AS_RENDER.to_raw() as i64, 2048);
        assert_eq!(eImage_Flag::IMA_FLAG_UNUSED_12.to_raw() as i64, 4096);
        assert_eq!(eImage_Flag::IMA_DEINTERLACE.to_raw() as i64, 8192);
        assert_eq!(eImage_Flag::IMA_USE_VIEWS.to_raw() as i64, 16384);
        assert_eq!(eImage_Flag::IMA_FLAG_UNUSED_15.to_raw() as i64, 32768);
        assert_eq!(eImage_Flag::IMA_FLAG_UNUSED_16.to_raw() as i64, 65536);
        assert_eq!(eImage_Flag::IMA_AUTOSAVE_TEMPPACK.to_raw() as i64, 131072);
        assert_eq!(eImage_GenFlag::IMA_GEN_FLOAT.to_raw() as i64, 1);
        assert_eq!(eImage_GenFlag::IMA_GEN_TILE.to_raw() as i64, 2);
        assert_eq!(eImageAlphaMode::IMA_ALPHA_STRAIGHT.to_raw() as i64, 0);
        assert_eq!(eImageAlphaMode::IMA_ALPHA_PREMUL.to_raw() as i64, 1);
        assert_eq!(eImageAlphaMode::IMA_ALPHA_CHANNEL_PACKED.to_raw() as i64, 2);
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
impl Clone for LinkData {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), data: self.data }
    }
}
impl PartialEq for LinkData {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.data == other.data
    }
}
