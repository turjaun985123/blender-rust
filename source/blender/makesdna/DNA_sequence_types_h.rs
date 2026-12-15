// Rust port of Blender's `source/blender/makesdna/DNA_sequence_types.h` (DNA data definitions).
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
pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_sequence_types.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1060;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Strip methods is_effect, effect_num_inputs_get, is_effect_with_inputs, content_start, content_start_set, content_end, content_duration, source_duration, source_duration_set, left_handle, right_handle, left_handle_set, right_handle_set, handles_set, end_offset, end_offset_set, intersects_frame, source_playback_rate_factor, source_fps, rounded_sound_offset (declared in header, bodies live outside it; zero-initialisation is covered by Default); Editing methods Editing, ~Editing, edit_point, edit_point_set (declared in header, bodies live outside it; zero-initialisation is covered by Default)";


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

/// Neighbour type duplicated from `DNA_screen_types.h` for self-containment;
/// the canonical definition lives in that file's Rust module.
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

/// Opaque neighbour type (defined in DNA_color_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct CurveMapPoint {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct EditingRuntime {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_ID.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct IDProperty {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_mask_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Mask {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_movieclip_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct MovieClip {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct MovieReader {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_object_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Object {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_scene_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Scene {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_scene_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct Stereo3dFormat {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct StripModifierDataRuntime {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct StripRuntime {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct TextVarsRuntime {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_vfont_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct VFont {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_node_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct bNodeTree {
    _opaque: [u8; 0],
}

/// Opaque neighbour type (defined in DNA_sound_types.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct bSound {
    _opaque: [u8; 0],
}


// ---------------------------------------------------------------------
// Definitions from source/blender/makesdna/DNA_sequence_types.h

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eStripFlag(pub u32);
#[allow(non_upper_case_globals)]
impl eStripFlag {
    pub const SEQ_FLAG_NONE: Self = Self(0);
    pub const SEQ_SELECT: Self = Self(1);
    pub const SEQ_LEFTSEL: Self = Self(2);
    pub const SEQ_RIGHTSEL: Self = Self(4);
    pub const SEQ_DEINTERLACE: Self = Self(16);
    pub const SEQ_MUTE: Self = Self(32);
    pub const SEQ_FLAG_TEXT_EDITING_ACTIVE: Self = Self(64);
    pub const SEQ_REVERSE_FRAMES: Self = Self(128);
    pub const SEQ_FLIPX: Self = Self(2048);
    pub const SEQ_FLIPY: Self = Self(4096);
    pub const SEQ_MAKE_FLOAT: Self = Self(8192);
    pub const SEQ_LOCK: Self = Self(16384);
    pub const SEQ_USE_PROXY: Self = Self(32768);
    pub const SEQ_AUTO_PLAYBACK_RATE: Self = Self(131072);
    pub const SEQ_SINGLE_FRAME_CONTENT: Self = Self(262144);
    pub const SEQ_SHOW_RETIMING: Self = Self(524288);
    pub const SEQ_MULTIPLY_ALPHA: Self = Self(2097152);
    pub const SEQ_USE_EFFECT_DEFAULT_FADE: Self = Self(4194304);
    pub const SEQ_AUDIO_VOLUME_ANIMATED: Self = Self(16777216);
    pub const SEQ_AUDIO_PITCH_ANIMATED: Self = Self(33554432);
    pub const SEQ_AUDIO_PAN_ANIMATED: Self = Self(67108864);
    pub const SEQ_AUDIO_DRAW_WAVEFORM: Self = Self(134217728);
    pub const SEQ_SCENE_NO_ANNOTATION: Self = Self(268435456);
    pub const SEQ_USE_VIEWS: Self = Self(536870912);
    pub const SEQ_SCENE_STRIPS: Self = Self(1073741824);
    pub const SEQ_AUDIO_PITCH_CORRECTION: Self = Self(2147483648);
    pub const STRIP_ALLSEL: Self = Self(7);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eStripFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eStripFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eStripFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eStripFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eStripFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eStripFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eStripFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for eStripFlag {
    fn from(bits: u32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eStripProxyStorageFlag(pub u8);
#[allow(non_upper_case_globals)]
impl eStripProxyStorageFlag {
    pub const SEQ_STORAGE_PROXY_NONE: Self = Self(0);
    pub const SEQ_STORAGE_PROXY_CUSTOM_FILE: Self = Self(2);
    pub const SEQ_STORAGE_PROXY_CUSTOM_DIR: Self = Self(4);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn from_bits(bits: u8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eStripProxyStorageFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eStripProxyStorageFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eStripProxyStorageFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eStripProxyStorageFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eStripProxyStorageFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eStripProxyStorageFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eStripProxyStorageFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u8> for eStripProxyStorageFlag {
    fn from(bits: u8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eStripProxyBuildSize(pub u16);
#[allow(non_upper_case_globals)]
impl eStripProxyBuildSize {
    pub const SEQ_PROXY_IMAGE_SIZE_NONE: Self = Self(0);
    pub const SEQ_PROXY_IMAGE_SIZE_25: Self = Self(1);
    pub const SEQ_PROXY_IMAGE_SIZE_50: Self = Self(2);
    pub const SEQ_PROXY_IMAGE_SIZE_75: Self = Self(4);
    pub const SEQ_PROXY_IMAGE_SIZE_100: Self = Self(8);
    pub const fn bits(self) -> u16 { self.0 }
    pub const fn from_bits(bits: u16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eStripProxyBuildSize {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eStripProxyBuildSize {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eStripProxyBuildSize {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eStripProxyBuildSize {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eStripProxyBuildSize {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eStripProxyBuildSize {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eStripProxyBuildSize {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u16> for eStripProxyBuildSize {
    fn from(bits: u16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eStripProxyBuildFlag(pub u16);
#[allow(non_upper_case_globals)]
impl eStripProxyBuildFlag {
    pub const SEQ_PROXY_BUILD_FLAG_NONE: Self = Self(0);
    pub const SEQ_PROXY_SKIP_EXISTING: Self = Self(1);
    pub const fn bits(self) -> u16 { self.0 }
    pub const fn from_bits(bits: u16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eStripProxyBuildFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eStripProxyBuildFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eStripProxyBuildFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eStripProxyBuildFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eStripProxyBuildFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eStripProxyBuildFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eStripProxyBuildFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u16> for eStripProxyBuildFlag {
    fn from(bits: u16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eStripAlphaMode(pub u8);
#[allow(non_upper_case_globals)]
impl eStripAlphaMode {
    pub const SEQ_ALPHA_STRAIGHT: Self = Self(0);
    pub const SEQ_ALPHA_PREMUL: Self = Self(1);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn from_bits(bits: u8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eStripAlphaMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eStripAlphaMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eStripAlphaMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eStripAlphaMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eStripAlphaMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eStripAlphaMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eStripAlphaMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u8> for eStripAlphaMode {
    fn from(bits: u8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct StripType(pub u32);
#[allow(non_upper_case_globals)]
impl StripType {
    pub const STRIP_TYPE_IMAGE: Self = Self(0);
    pub const STRIP_TYPE_META: Self = Self(1);
    pub const STRIP_TYPE_SCENE: Self = Self(2);
    pub const STRIP_TYPE_MOVIE: Self = Self(3);
    pub const STRIP_TYPE_SOUND: Self = Self(4);
    pub const STRIP_TYPE_SOUND_HD: Self = Self(5);
    pub const STRIP_TYPE_MOVIECLIP: Self = Self(6);
    pub const STRIP_TYPE_MASK: Self = Self(7);
    pub const STRIP_TYPE_CROSS: Self = Self(8);
    pub const STRIP_TYPE_ADD: Self = Self(9);
    pub const STRIP_TYPE_SUB: Self = Self(10);
    pub const STRIP_TYPE_ALPHAOVER: Self = Self(11);
    pub const STRIP_TYPE_ALPHAUNDER: Self = Self(12);
    pub const STRIP_TYPE_GAMCROSS: Self = Self(13);
    pub const STRIP_TYPE_MUL: Self = Self(14);
    pub const STRIP_TYPE_OVERDROP_REMOVED: Self = Self(15);
    pub const STRIP_TYPE_COMPOSITOR: Self = Self(16);
    pub const STRIP_TYPE_WIPE: Self = Self(25);
    pub const STRIP_TYPE_GLOW: Self = Self(26);
    pub const STRIP_TYPE_TRANSFORM_LEGACY: Self = Self(27);
    pub const STRIP_TYPE_COLOR: Self = Self(28);
    pub const STRIP_TYPE_SPEED: Self = Self(29);
    pub const STRIP_TYPE_MULTICAM: Self = Self(30);
    pub const STRIP_TYPE_ADJUSTMENT: Self = Self(31);
    pub const STRIP_TYPE_GAUSSIAN_BLUR: Self = Self(40);
    pub const STRIP_TYPE_TEXT: Self = Self(41);
    pub const STRIP_TYPE_COLORMIX: Self = Self(42);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for StripType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for StripType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for StripType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for StripType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for StripType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for StripType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for StripType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for StripType {
    fn from(bits: u32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eStripMovieClipFlag(pub u32);
#[allow(non_upper_case_globals)]
impl eStripMovieClipFlag {
    pub const SEQ_MOVIECLIP_NONE: Self = Self(0);
    pub const SEQ_MOVIECLIP_RENDER_UNDISTORTED: Self = Self(1);
    pub const SEQ_MOVIECLIP_RENDER_STABILIZED: Self = Self(2);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eStripMovieClipFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eStripMovieClipFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eStripMovieClipFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eStripMovieClipFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eStripMovieClipFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eStripMovieClipFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eStripMovieClipFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for eStripMovieClipFlag {
    fn from(bits: u32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct StripBlendMode(pub u32);
#[allow(non_upper_case_globals)]
impl StripBlendMode {
    pub const STRIP_BLEND_REPLACE: Self = Self(0);
    pub const STRIP_BLEND_CROSS: Self = Self(8);
    pub const STRIP_BLEND_ADD: Self = Self(9);
    pub const STRIP_BLEND_SUB: Self = Self(10);
    pub const STRIP_BLEND_ALPHAOVER: Self = Self(11);
    pub const STRIP_BLEND_ALPHAUNDER: Self = Self(12);
    pub const STRIP_BLEND_GAMCROSS: Self = Self(13);
    pub const STRIP_BLEND_MUL: Self = Self(14);
    pub const STRIP_BLEND_OVERDROP_REMOVED: Self = Self(15);
    pub const STRIP_BLEND_SCREEN: Self = Self(43);
    pub const STRIP_BLEND_LIGHTEN: Self = Self(44);
    pub const STRIP_BLEND_DODGE: Self = Self(45);
    pub const STRIP_BLEND_DARKEN: Self = Self(46);
    pub const STRIP_BLEND_COLOR_BURN: Self = Self(47);
    pub const STRIP_BLEND_LINEAR_BURN: Self = Self(48);
    pub const STRIP_BLEND_OVERLAY: Self = Self(49);
    pub const STRIP_BLEND_HARD_LIGHT: Self = Self(50);
    pub const STRIP_BLEND_SOFT_LIGHT: Self = Self(51);
    pub const STRIP_BLEND_PIN_LIGHT: Self = Self(52);
    pub const STRIP_BLEND_LIN_LIGHT: Self = Self(53);
    pub const STRIP_BLEND_VIVID_LIGHT: Self = Self(54);
    pub const STRIP_BLEND_HUE: Self = Self(55);
    pub const STRIP_BLEND_SATURATION: Self = Self(56);
    pub const STRIP_BLEND_VALUE: Self = Self(57);
    pub const STRIP_BLEND_BLEND_COLOR: Self = Self(58);
    pub const STRIP_BLEND_DIFFERENCE: Self = Self(59);
    pub const STRIP_BLEND_EXCLUSION: Self = Self(60);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for StripBlendMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for StripBlendMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for StripBlendMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for StripBlendMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for StripBlendMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for StripBlendMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for StripBlendMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for StripBlendMode {
    fn from(bits: u32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct StripColorTag(pub i8);
#[allow(non_upper_case_globals)]
impl StripColorTag {
    pub const STRIP_COLOR_NONE: Self = Self(-1);
    pub const STRIP_COLOR_01: Self = Self(0);
    pub const STRIP_COLOR_02: Self = Self(1);
    pub const STRIP_COLOR_03: Self = Self(2);
    pub const STRIP_COLOR_04: Self = Self(3);
    pub const STRIP_COLOR_05: Self = Self(4);
    pub const STRIP_COLOR_06: Self = Self(5);
    pub const STRIP_COLOR_07: Self = Self(6);
    pub const STRIP_COLOR_08: Self = Self(7);
    pub const STRIP_COLOR_09: Self = Self(8);
    pub const STRIP_COLOR_TOT: Self = Self(9);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn from_bits(bits: i8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for StripColorTag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for StripColorTag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for StripColorTag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for StripColorTag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for StripColorTag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for StripColorTag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for StripColorTag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i8> for StripColorTag {
    fn from(bits: i8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eStripTransformFilter(pub i32);
#[allow(non_upper_case_globals)]
impl eStripTransformFilter {
    pub const SEQ_TRANSFORM_FILTER_AUTO: Self = Self(-1);
    pub const SEQ_TRANSFORM_FILTER_NEAREST: Self = Self(0);
    pub const SEQ_TRANSFORM_FILTER_BILINEAR: Self = Self(1);
    pub const SEQ_TRANSFORM_FILTER_BOX: Self = Self(2);
    pub const SEQ_TRANSFORM_FILTER_CUBIC_BSPLINE: Self = Self(3);
    pub const SEQ_TRANSFORM_FILTER_CUBIC_MITCHELL: Self = Self(4);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eStripTransformFilter {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eStripTransformFilter {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eStripTransformFilter {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eStripTransformFilter {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eStripTransformFilter {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eStripTransformFilter {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eStripTransformFilter {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for eStripTransformFilter {
    fn from(bits: i32) -> Self { Self(bits) }
}

/// `STRIP_HAS_PATH` from the original header.
pub fn strip_has_path(strip: &Strip) -> bool {
    matches!(
        strip.r#type,
        StripType::STRIP_TYPE_MOVIE
            | StripType::STRIP_TYPE_IMAGE
            | StripType::STRIP_TYPE_SOUND
            | StripType::STRIP_TYPE_SOUND_HD
    )
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSeqChannelFlag(pub u32);
#[allow(non_upper_case_globals)]
impl eSeqChannelFlag {
    pub const SEQ_CHANNEL_NONE: Self = Self(0);
    pub const SEQ_CHANNEL_LOCK: Self = Self(1);
    pub const SEQ_CHANNEL_MUTE: Self = Self(2);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSeqChannelFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSeqChannelFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSeqChannelFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSeqChannelFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSeqChannelFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSeqChannelFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSeqChannelFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for eSeqChannelFlag {
    fn from(bits: u32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eModColorBalanceMethod(pub u32);
#[allow(non_upper_case_globals)]
impl eModColorBalanceMethod {
    pub const SEQ_COLOR_BALANCE_METHOD_LIFTGAMMAGAIN: Self = Self(0);
    pub const SEQ_COLOR_BALANCE_METHOD_SLOPEOFFSETPOWER: Self = Self(1);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eModColorBalanceMethod {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eModColorBalanceMethod {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eModColorBalanceMethod {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eModColorBalanceMethod {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eModColorBalanceMethod {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eModColorBalanceMethod {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eModColorBalanceMethod {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for eModColorBalanceMethod {
    fn from(bits: u32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eModColorBalanceInverseFlag(pub u32);
#[allow(non_upper_case_globals)]
impl eModColorBalanceInverseFlag {
    pub const SEQ_COLOR_BALANCE_INVERSE_NONE: Self = Self(0);
    pub const SEQ_COLOR_BALANCE_INVERSE_GAIN: Self = Self(1);
    pub const SEQ_COLOR_BALANCE_INVERSE_GAMMA: Self = Self(2);
    pub const SEQ_COLOR_BALANCE_INVERSE_LIFT: Self = Self(4);
    pub const SEQ_COLOR_BALANCE_INVERSE_SLOPE: Self = Self(8);
    pub const SEQ_COLOR_BALANCE_INVERSE_OFFSET: Self = Self(16);
    pub const SEQ_COLOR_BALANCE_INVERSE_POWER: Self = Self(32);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eModColorBalanceInverseFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eModColorBalanceInverseFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eModColorBalanceInverseFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eModColorBalanceInverseFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eModColorBalanceInverseFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eModColorBalanceInverseFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eModColorBalanceInverseFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for eModColorBalanceInverseFlag {
    fn from(bits: u32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct StripElem {
    pub filename: [i8; 256],
    pub orig_width: i32,
    pub orig_height: i32,
    pub orig_fps: f32,
}
impl Default for StripElem {
    fn default() -> Self {
        Self {
            filename: [0; 256],
            orig_width: 0,
            orig_height: 0,
            orig_fps: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct StripCrop {
    pub top: i32,
    pub bottom: i32,
    pub left: i32,
    pub right: i32,
}
impl Default for StripCrop {
    fn default() -> Self {
        Self {
            top: 0,
            bottom: 0,
            left: 0,
            right: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct StripTransform {
    pub xofs: f32,
    pub yofs: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub rotation: f32,
    pub origin: [f32; 2],
    pub filter: eStripTransformFilter,
}
impl Default for StripTransform {
    fn default() -> Self {
        Self {
            xofs: 0.0,
            yofs: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            rotation: 0.0,
            origin: [0.5, 0.5],
            filter: eStripTransformFilter::SEQ_TRANSFORM_FILTER_AUTO,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct StripColorBalance {
    pub method: eModColorBalanceMethod,
    pub lift: [f32; 3],
    pub gamma: [f32; 3],
    pub gain: [f32; 3],
    pub slope: [f32; 3],
    pub offset: [f32; 3],
    pub power: [f32; 3],
    pub flag: eModColorBalanceInverseFlag,
    pub _pad: [i8; 4],
}
impl Default for StripColorBalance {
    fn default() -> Self {
        Self {
            method: eModColorBalanceMethod::SEQ_COLOR_BALANCE_METHOD_LIFTGAMMAGAIN,
            lift: [1.0, 1.0, 1.0],
            gamma: [1.0, 1.0, 1.0],
            gain: [1.0, 1.0, 1.0],
            slope: [1.0, 1.0, 1.0],
            offset: [1.0, 1.0, 1.0],
            power: [1.0, 1.0, 1.0],
            flag: eModColorBalanceInverseFlag::SEQ_COLOR_BALANCE_INVERSE_NONE,
            _pad: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct StripProxy {
    pub dirpath: [i8; 768],
    pub filename: [i8; 256],
    pub anim: *mut MovieReader,
    pub quality: i16,
    pub build_size_flags: eStripProxyBuildSize,
    pub build_flags: eStripProxyBuildFlag,
    pub storage: eStripProxyStorageFlag,
    pub _pad: i8,
}
impl Default for StripProxy {
    fn default() -> Self {
        Self {
            dirpath: [0; 768],
            filename: [0; 256],
            anim: core::ptr::null_mut(),
            quality: 50,
            build_size_flags: eStripProxyBuildSize::SEQ_PROXY_IMAGE_SIZE_NONE,
            build_flags: eStripProxyBuildFlag::SEQ_PROXY_BUILD_FLAG_NONE,
            storage: eStripProxyStorageFlag::SEQ_STORAGE_PROXY_NONE,
            _pad: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct StripData {
    pub next: *mut StripData,
    pub prev: *mut StripData,
    pub stripdata: *mut StripElem,
    pub stripdata_num: i32,
    pub _pad: [i8; 4],
    pub dirpath: [i8; 768],
    pub proxy: *mut StripProxy,
    pub crop: *mut StripCrop,
    pub transform: *mut StripTransform,
    pub color_balance_legacy: *mut StripColorBalance,
    pub colorspace_settings: ColorManagedColorspaceSettings,
}
impl Default for StripData {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            stripdata: core::ptr::null_mut(),
            stripdata_num: 0,
            _pad: Default::default(),
            dirpath: [0; 768],
            proxy: core::ptr::null_mut(),
            crop: core::ptr::null_mut(),
            transform: core::ptr::null_mut(),
            color_balance_legacy: core::ptr::null_mut(),
            colorspace_settings: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eSeqRetimingKeyFlag(pub u32);
#[allow(non_upper_case_globals)]
impl eSeqRetimingKeyFlag {
    pub const SEQ_RETIMING_FLAG_NONE: Self = Self(0);
    pub const SEQ_SPEED_TRANSITION_IN: Self = Self(1);
    pub const SEQ_SPEED_TRANSITION_OUT: Self = Self(2);
    pub const SEQ_FREEZE_FRAME_IN: Self = Self(4);
    pub const SEQ_FREEZE_FRAME_OUT: Self = Self(8);
    pub const SEQ_KEY_SELECTED: Self = Self(16);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eSeqRetimingKeyFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eSeqRetimingKeyFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eSeqRetimingKeyFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eSeqRetimingKeyFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eSeqRetimingKeyFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eSeqRetimingKeyFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eSeqRetimingKeyFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for eSeqRetimingKeyFlag {
    fn from(bits: u32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct SeqRetimingKey {
    pub strip_frame_index: f64,
    pub flag: eSeqRetimingKeyFlag,
    pub retiming_factor: f32,
    pub original_strip_frame_index: f64,
    pub original_retiming_factor: f32,
    pub _pad: [i8; 4],
}
impl Default for SeqRetimingKey {
    fn default() -> Self {
        Self {
            strip_frame_index: 0.0,
            flag: eSeqRetimingKeyFlag::SEQ_RETIMING_FLAG_NONE,
            retiming_factor: 0.0,
            original_strip_frame_index: 0.0,
            original_retiming_factor: 0.0,
            _pad: Default::default(),
        }
    }
}

#[derive(Copy, Debug)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct Strip {
    pub next: *mut Strip,
    pub prev: *mut Strip,
    pub name: [i8; 64],
    pub flag: eStripFlag,
    pub r#type: StripType,
    pub len: i32,
    pub start: f32,
    pub startofs: f32,
    pub endofs: f32,
    pub startstill_legacy: f32,
    pub endstill_legacy: f32,
    pub channel: i32,
    pub startdisp: i32,
    pub enddisp: i32,
    pub sat: f32,
    pub mul: f32,
    pub streamindex: i16,
    pub _pad1: i16,
    pub multicam_source: i32,
    pub clip_flag: eStripMovieClipFlag,
    pub data: *mut StripData,
    pub scene: *mut Scene,
    pub scene_camera: *mut Object,
    pub scene_view_layer_name: *mut i8,
    pub clip: *mut MovieClip,
    pub mask: *mut Mask,
    pub effect_fader: f32,
    pub speed_fader_legacy: f32,
    pub input1: *mut Strip,
    pub input2: *mut Strip,
    pub seqbase: ListBaseT<Strip>,
    pub channels: ListBaseT<SeqTimelineChannel>,
    pub connections: ListBaseT<StripConnection>,
    pub sound: *mut bSound,
    pub volume: f32,
    pub pitch_legacy: f32,
    pub pan: f32,
    pub strobe: f32,
    pub sound_offset: f32,
    pub _pad4: [i8; 4],
    pub effectdata: *mut core::ffi::c_void,
    pub anim_startofs: i32,
    pub anim_endofs: i32,
    pub blend_mode: StripBlendMode,
    pub blend_opacity: f32,
    pub color_tag: StripColorTag,
    pub alpha_mode: eStripAlphaMode,
    pub _pad2: [i8; 2],
    pub _pad9: i32,
    pub sfra: i32,
    pub views_format: eImageFormat_ViewsFormat,
    pub _pad3: [i8; 3],
    pub stereo3d_format: *mut Stereo3dFormat,
    pub prop: *mut IDProperty,
    pub system_properties: *mut IDProperty,
    pub modifiers: ListBaseT<StripModifierData>,
    pub media_playback_rate: f32,
    pub speed_factor: f32,
    pub retiming_keys: *mut SeqRetimingKey,
    pub retiming_keys_num: i32,
    pub _pad6: [i8; 4],
    pub runtime: *mut StripRuntime,
}
impl Strip {

    /// Highest channel index a strip may occupy (sequencer limit).
    pub const MAX_CHANNELS: i32 = 128;
    pub fn channel_set(&mut self, channel: i32) {
        self.channel = channel.clamp(1, Self::MAX_CHANNELS);
    }
}
impl Default for Strip {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            name: [0; 64],
            flag: eStripFlag::SEQ_FLAG_NONE,
            r#type: StripType::STRIP_TYPE_IMAGE,
            len: 0,
            start: 0.0,
            startofs: 0.0,
            endofs: 0.0,
            startstill_legacy: 0.0,
            endstill_legacy: 0.0,
            channel: 0,
            startdisp: 0,
            enddisp: 0,
            sat: 1.0,
            mul: 1.0,
            streamindex: 0,
            _pad1: Default::default(),
            multicam_source: 0,
            clip_flag: eStripMovieClipFlag::SEQ_MOVIECLIP_NONE,
            data: core::ptr::null_mut(),
            scene: core::ptr::null_mut(),
            scene_camera: core::ptr::null_mut(),
            scene_view_layer_name: core::ptr::null_mut(),
            clip: core::ptr::null_mut(),
            mask: core::ptr::null_mut(),
            effect_fader: 0.0,
            speed_fader_legacy: 0.0,
            input1: core::ptr::null_mut(),
            input2: core::ptr::null_mut(),
            seqbase: ListBaseT::EMPTY,
            channels: ListBaseT::EMPTY,
            connections: ListBaseT::EMPTY,
            sound: core::ptr::null_mut(),
            volume: 1.0,
            pitch_legacy: 0.0,
            pan: 0.0,
            strobe: 1.0,
            sound_offset: 0.0,
            _pad4: Default::default(),
            effectdata: core::ptr::null_mut(),
            anim_startofs: 0,
            anim_endofs: 0,
            blend_mode: StripBlendMode::STRIP_BLEND_ALPHAOVER,
            blend_opacity: 100.0,
            color_tag: StripColorTag::STRIP_COLOR_NONE,
            alpha_mode: eStripAlphaMode::SEQ_ALPHA_STRAIGHT,
            _pad2: Default::default(),
            _pad9: Default::default(),
            sfra: 0,
            views_format: Default::default(),
            _pad3: Default::default(),
            stereo3d_format: core::ptr::null_mut(),
            prop: core::ptr::null_mut(),
            system_properties: core::ptr::null_mut(),
            modifiers: ListBaseT::EMPTY,
            media_playback_rate: 0.0,
            speed_factor: 1.0,
            retiming_keys: core::ptr::null_mut(),
            retiming_keys_num: 0,
            _pad6: Default::default(),
            runtime: core::ptr::null_mut(),
        }
    }
}

pub const STRIP_NAME_MAXSTR: i32 = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct MetaStack {
    pub next: *mut MetaStack,
    pub prev: *mut MetaStack,
    pub old_strip: *mut Strip,
    pub parent_strip: *mut Strip,
    pub disp_range: [i32; 2],
}
impl Default for MetaStack {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            old_strip: core::ptr::null_mut(),
            parent_strip: core::ptr::null_mut(),
            disp_range: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct SeqTimelineChannel {
    pub next: *mut SeqTimelineChannel,
    pub prev: *mut SeqTimelineChannel,
    pub name: [i8; 64],
    pub index: i32,
    pub flag: eSeqChannelFlag,
}
impl SeqTimelineChannel {

    pub fn is_locked(&self) -> bool {
        self.flag.contains(eSeqChannelFlag::SEQ_CHANNEL_LOCK)
    }
    pub fn is_muted(&self) -> bool {
        self.flag.contains(eSeqChannelFlag::SEQ_CHANNEL_MUTE)
    }
}
impl Default for SeqTimelineChannel {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            name: [0; 64],
            index: 0,
            flag: eSeqChannelFlag::SEQ_CHANNEL_NONE,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct StripConnection {
    pub next: *mut StripConnection,
    pub prev: *mut StripConnection,
    pub strip_ref: *mut Strip,
}
impl Default for StripConnection {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            strip_ref: core::ptr::null_mut(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eEditingOverlayFrameFlag(pub u32);
#[allow(non_upper_case_globals)]
impl eEditingOverlayFrameFlag {
    pub const SEQ_EDIT_OVERLAY_FRAME_NONE: Self = Self(0);
    pub const SEQ_EDIT_OVERLAY_FRAME_SHOW: Self = Self(1);
    pub const SEQ_EDIT_OVERLAY_FRAME_ABS: Self = Self(2);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eEditingOverlayFrameFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eEditingOverlayFrameFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eEditingOverlayFrameFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eEditingOverlayFrameFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eEditingOverlayFrameFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eEditingOverlayFrameFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eEditingOverlayFrameFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for eEditingOverlayFrameFlag {
    fn from(bits: u32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eEditingShowMissingMediaFlag(pub u32);
#[allow(non_upper_case_globals)]
impl eEditingShowMissingMediaFlag {
    pub const SEQ_EDIT_SHOW_NONE: Self = Self(0);
    pub const SEQ_EDIT_SHOW_MISSING_MEDIA: Self = Self(1);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eEditingShowMissingMediaFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eEditingShowMissingMediaFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eEditingShowMissingMediaFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eEditingShowMissingMediaFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eEditingShowMissingMediaFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eEditingShowMissingMediaFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eEditingShowMissingMediaFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for eEditingShowMissingMediaFlag {
    fn from(bits: u32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eEditingProxyStorageMode(pub u32);
#[allow(non_upper_case_globals)]
impl eEditingProxyStorageMode {
    pub const SEQ_EDIT_PROXY_NONE: Self = Self(0);
    pub const SEQ_EDIT_PROXY_DIR_STORAGE: Self = Self(1);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eEditingProxyStorageMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eEditingProxyStorageMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eEditingProxyStorageMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eEditingProxyStorageMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eEditingProxyStorageMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eEditingProxyStorageMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eEditingProxyStorageMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for eEditingProxyStorageMode {
    fn from(bits: u32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eEditingCacheFlag(pub u32);
#[allow(non_upper_case_globals)]
impl eEditingCacheFlag {
    pub const SEQ_CACHE_NONE: Self = Self(0);
    pub const SEQ_CACHE_STORE_RAW: Self = Self(1);
    pub const SEQ_CACHE_UNUSED_1: Self = Self(2);
    pub const SEQ_CACHE_UNUSED_2: Self = Self(4);
    pub const SEQ_CACHE_STORE_FINAL_OUT: Self = Self(8);
    pub const SEQ_CACHE_ALL_TYPES: Self = Self(9);
    pub const SEQ_CACHE_UNUSED_4: Self = Self(16);
    pub const SEQ_CACHE_UNUSED_5: Self = Self(32);
    pub const SEQ_CACHE_UNUSED_6: Self = Self(64);
    pub const SEQ_CACHE_UNUSED_7: Self = Self(128);
    pub const SEQ_CACHE_UNUSED_8: Self = Self(256);
    pub const SEQ_CACHE_UNUSED_9: Self = Self(512);
    pub const SEQ_CACHE_PREFETCH_ENABLE: Self = Self(1024);
    pub const SEQ_CACHE_UNUSED_11: Self = Self(2048);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eEditingCacheFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eEditingCacheFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eEditingCacheFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eEditingCacheFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eEditingCacheFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eEditingCacheFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eEditingCacheFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for eEditingCacheFlag {
    fn from(bits: u32) -> Self { Self(bits) }
}

pub const STRIP_OFSBOTTOM: f32 = 0.05;

pub const STRIP_OFSTOP: f32 = 0.95;

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct Editing {
    pub current_meta_strip: *mut Strip,
    pub seqbase: ListBaseT<Strip>,
    pub metastack: ListBaseT<MetaStack>,
    pub channels: ListBaseT<SeqTimelineChannel>,
    pub act_strip: *mut Strip,
    pub proxy_dir: [i8; 1024],
    pub proxy_storage: eEditingProxyStorageMode,
    pub overlay_frame_ofs: i32,
    pub overlay_frame_abs: i32,
    pub overlay_frame_flag: eEditingOverlayFrameFlag,
    pub overlay_frame_rect: rctf,
    pub show_missing_media_flag: eEditingShowMissingMediaFlag,
    pub cache_flag: eEditingCacheFlag,
    pub runtime: *mut EditingRuntime,
}
impl Editing {

    pub fn current_strips(&mut self) -> &mut ListBaseT<Strip> {
        if self.current_meta_strip.is_null() {
            &mut self.seqbase
        } else {
            // SAFETY: mirrors the C++ accessor; a non-null current_meta_strip
            // must point to a live Strip owned by this Editing (caller contract,
            // exactly as in Blender where the pointer is non-owning).
            unsafe { &mut (*self.current_meta_strip).seqbase }
        }
    }
    pub fn current_channels(&mut self) -> &mut ListBaseT<SeqTimelineChannel> {
        if self.current_meta_strip.is_null() {
            &mut self.channels
        } else {
            // SAFETY: same non-owning-pointer contract as current_strips.
            unsafe { &mut (*self.current_meta_strip).channels }
        }
    }
}
impl Default for Editing {
    fn default() -> Self {
        Self {
            current_meta_strip: core::ptr::null_mut(),
            seqbase: ListBaseT::EMPTY,
            metastack: ListBaseT::EMPTY,
            channels: ListBaseT::EMPTY,
            act_strip: core::ptr::null_mut(),
            proxy_dir: [0; 1024],
            proxy_storage: eEditingProxyStorageMode::SEQ_EDIT_PROXY_NONE,
            overlay_frame_ofs: 0,
            overlay_frame_abs: 0,
            overlay_frame_flag: eEditingOverlayFrameFlag::SEQ_EDIT_OVERLAY_FRAME_NONE,
            overlay_frame_rect: Default::default(),
            show_missing_media_flag: eEditingShowMissingMediaFlag::SEQ_EDIT_SHOW_MISSING_MEDIA,
            cache_flag: eEditingCacheFlag::SEQ_CACHE_PREFETCH_ENABLE | eEditingCacheFlag::SEQ_CACHE_STORE_FINAL_OUT | eEditingCacheFlag::SEQ_CACHE_STORE_RAW,
            runtime: core::ptr::null_mut(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eEffectWipeType(pub u16);
#[allow(non_upper_case_globals)]
impl eEffectWipeType {
    pub const SEQ_WIPE_SINGLE: Self = Self(0);
    pub const SEQ_WIPE_DOUBLE: Self = Self(1);
    pub const SEQ_WIPE_IRIS: Self = Self(2);
    pub const SEQ_WIPE_CLOCK: Self = Self(3);
    pub const fn bits(self) -> u16 { self.0 }
    pub const fn from_bits(bits: u16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eEffectWipeType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eEffectWipeType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eEffectWipeType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eEffectWipeType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eEffectWipeType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eEffectWipeType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eEffectWipeType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u16> for eEffectWipeType {
    fn from(bits: u16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eEffectSpeedControlFlags(pub u32);
#[allow(non_upper_case_globals)]
impl eEffectSpeedControlFlags {
    pub const SEQ_SPEED_NONE: Self = Self(0);
    pub const SEQ_SPEED_UNUSED_2: Self = Self(1);
    pub const SEQ_SPEED_UNUSED_1: Self = Self(2);
    pub const SEQ_SPEED_UNUSED_3: Self = Self(4);
    pub const SEQ_SPEED_USE_INTERPOLATION: Self = Self(8);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eEffectSpeedControlFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eEffectSpeedControlFlags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eEffectSpeedControlFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eEffectSpeedControlFlags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eEffectSpeedControlFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eEffectSpeedControlFlags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eEffectSpeedControlFlags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for eEffectSpeedControlFlags {
    fn from(bits: u32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eEffectSpeedControlType(pub u32);
#[allow(non_upper_case_globals)]
impl eEffectSpeedControlType {
    pub const SEQ_SPEED_STRETCH: Self = Self(0);
    pub const SEQ_SPEED_MULTIPLY: Self = Self(1);
    pub const SEQ_SPEED_LENGTH: Self = Self(2);
    pub const SEQ_SPEED_FRAME_NUMBER: Self = Self(3);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eEffectSpeedControlType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eEffectSpeedControlType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eEffectSpeedControlType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eEffectSpeedControlType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eEffectSpeedControlType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eEffectSpeedControlType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eEffectSpeedControlType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for eEffectSpeedControlType {
    fn from(bits: u32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eEffectTextFlags(pub u8);
#[allow(non_upper_case_globals)]
impl eEffectTextFlags {
    pub const SEQ_TEXT_NONE: Self = Self(0);
    pub const SEQ_TEXT_SHADOW: Self = Self(1);
    pub const SEQ_TEXT_BOX: Self = Self(2);
    pub const SEQ_TEXT_BOLD: Self = Self(4);
    pub const SEQ_TEXT_ITALIC: Self = Self(8);
    pub const SEQ_TEXT_OUTLINE: Self = Self(16);
    pub const SEQ_TEXT_USE_ABSOLUTE_LINE_SPACING: Self = Self(32);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn from_bits(bits: u8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eEffectTextFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eEffectTextFlags {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eEffectTextFlags {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eEffectTextFlags {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eEffectTextFlags {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eEffectTextFlags {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eEffectTextFlags {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u8> for eEffectTextFlags {
    fn from(bits: u8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eEffectTextAlignX(pub u8);
#[allow(non_upper_case_globals)]
impl eEffectTextAlignX {
    pub const SEQ_TEXT_ALIGN_X_LEFT: Self = Self(0);
    pub const SEQ_TEXT_ALIGN_X_CENTER: Self = Self(1);
    pub const SEQ_TEXT_ALIGN_X_RIGHT: Self = Self(2);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn from_bits(bits: u8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eEffectTextAlignX {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eEffectTextAlignX {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eEffectTextAlignX {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eEffectTextAlignX {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eEffectTextAlignX {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eEffectTextAlignX {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eEffectTextAlignX {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u8> for eEffectTextAlignX {
    fn from(bits: u8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eEffectTextAnchorX(pub u8);
#[allow(non_upper_case_globals)]
impl eEffectTextAnchorX {
    pub const SEQ_TEXT_ANCHOR_X_LEFT: Self = Self(0);
    pub const SEQ_TEXT_ANCHOR_X_CENTER: Self = Self(1);
    pub const SEQ_TEXT_ANCHOR_X_RIGHT: Self = Self(2);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn from_bits(bits: u8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eEffectTextAnchorX {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eEffectTextAnchorX {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eEffectTextAnchorX {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eEffectTextAnchorX {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eEffectTextAnchorX {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eEffectTextAnchorX {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eEffectTextAnchorX {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u8> for eEffectTextAnchorX {
    fn from(bits: u8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eEffectTextAnchorY(pub u8);
#[allow(non_upper_case_globals)]
impl eEffectTextAnchorY {
    pub const SEQ_TEXT_ANCHOR_Y_TOP: Self = Self(0);
    pub const SEQ_TEXT_ANCHOR_Y_CENTER: Self = Self(1);
    pub const SEQ_TEXT_ANCHOR_Y_BOTTOM: Self = Self(2);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn from_bits(bits: u8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eEffectTextAnchorY {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eEffectTextAnchorY {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eEffectTextAnchorY {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eEffectTextAnchorY {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eEffectTextAnchorY {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eEffectTextAnchorY {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eEffectTextAnchorY {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u8> for eEffectTextAnchorY {
    fn from(bits: u8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eModTonemapType(pub u32);
#[allow(non_upper_case_globals)]
impl eModTonemapType {
    pub const SEQ_TONEMAP_RH_SIMPLE: Self = Self(0);
    pub const SEQ_TONEMAP_RD_PHOTORECEPTOR: Self = Self(1);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eModTonemapType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eModTonemapType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eModTonemapType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eModTonemapType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eModTonemapType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eModTonemapType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eModTonemapType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for eModTonemapType {
    fn from(bits: u32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ePitchMode(pub u32);
#[allow(non_upper_case_globals)]
impl ePitchMode {
    pub const PITCH_MODE_SEMITONES: Self = Self(0);
    pub const PITCH_MODE_RATIO: Self = Self(1);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ePitchMode {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ePitchMode {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ePitchMode {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ePitchMode {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ePitchMode {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ePitchMode {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ePitchMode {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for ePitchMode {
    fn from(bits: u32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ePitchQuality(pub u32);
#[allow(non_upper_case_globals)]
impl ePitchQuality {
    pub const PITCH_QUALITY_HIGH: Self = Self(0);
    pub const PITCH_QUALITY_FAST: Self = Self(1);
    pub const PITCH_QUALITY_CONSISTENT: Self = Self(2);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ePitchQuality {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ePitchQuality {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ePitchQuality {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ePitchQuality {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ePitchQuality {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ePitchQuality {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ePitchQuality {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for ePitchQuality {
    fn from(bits: u32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct WipeVars {
    pub edgeWidth: f32,
    pub angle: f32,
    pub forward: i16,
    pub wipetype: eEffectWipeType,
}
impl Default for WipeVars {
    fn default() -> Self {
        Self {
            edgeWidth: 0.0,
            angle: 0.0,
            forward: 0,
            wipetype: eEffectWipeType::SEQ_WIPE_SINGLE,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct GlowVars {
    pub fMini: f32,
    pub fClamp: f32,
    pub fBoost: f32,
    pub dDist: f32,
    pub dQuality: i32,
    pub bNoComp: i32,
}
impl Default for GlowVars {
    fn default() -> Self {
        Self {
            fMini: 0.25,
            fClamp: 1.0,
            fBoost: 0.5,
            dDist: 3.0,
            dQuality: 3,
            bNoComp: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct TransformVarsLegacy {
    pub ScalexIni: f32,
    pub ScaleyIni: f32,
    pub xIni: f32,
    pub yIni: f32,
    pub rotIni: f32,
    pub percent: i32,
    pub interpolation: i32,
    pub uniform_scale: i32,
}
impl Default for TransformVarsLegacy {
    fn default() -> Self {
        Self {
            ScalexIni: Default::default(),
            ScaleyIni: Default::default(),
            xIni: 0.0,
            yIni: 0.0,
            rotIni: 0.0,
            percent: 0,
            interpolation: 0,
            uniform_scale: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct SolidColorVars {
    pub col: [f32; 3],
    pub width: i32,
    pub height: i32,
}
impl Default for SolidColorVars {
    fn default() -> Self {
        Self {
            col: [0.5, 0.5, 0.5],
            width: 1,
            height: 1,
        }
    }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct SpeedControlVars {
    pub frameMap: *mut f32,
    pub globalSpeed_legacy: f32,
    pub flags: eEffectSpeedControlFlags,
    pub speed_control_type: eEffectSpeedControlType,
    pub speed_fader: f32,
    pub speed_fader_length: f32,
    pub speed_fader_frame_number: f32,
}
impl SpeedControlVars {
    /// Bitwise shallow copy, mirroring the C++ DNA shallow-copy
    /// constructor: pointer fields are duplicated, not owned twice
    /// in any ownership sense (these are raw non-owning pointers).
    pub fn shallow_copy(&self) -> Self {
        // SAFETY: Self is repr(C) plain data with raw-pointer fields;
        // a bitwise copy is exactly the documented C++ semantics.
        unsafe { core::ptr::read(self) }
    }
}
impl Default for SpeedControlVars {
    fn default() -> Self {
        Self {
            frameMap: core::ptr::null_mut(),
            globalSpeed_legacy: 0.0,
            flags: eEffectSpeedControlFlags::SEQ_SPEED_NONE,
            speed_control_type: eEffectSpeedControlType::SEQ_SPEED_STRETCH,
            speed_fader: 1.0,
            speed_fader_length: 0.0,
            speed_fader_frame_number: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct GaussianBlurVars {
    pub size_x: f32,
    pub size_y: f32,
}
impl Default for GaussianBlurVars {
    fn default() -> Self {
        Self {
            size_x: 9.0,
            size_y: 9.0,
        }
    }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct TextVars {
    pub text_ptr: *mut i8,
    pub text_len_bytes: i32,
    pub _pad2: [i8; 4],
    pub text_font: *mut VFont,
    pub text_blf_id: i32,
    pub text_size: f32,
    pub space_line: f32,
    pub abs_space_line: f32,
    pub color: [f32; 4],
    pub shadow_color: [f32; 4],
    pub box_color: [f32; 4],
    pub outline_color: [f32; 4],
    pub loc: [f32; 2],
    pub wrap_width: f32,
    pub box_margin: f32,
    pub box_roundness: f32,
    pub shadow_angle: f32,
    pub shadow_offset: f32,
    pub shadow_blur: f32,
    pub outline_width: f32,
    pub flag: eEffectTextFlags,
    pub align: eEffectTextAlignX,
    pub _pad: [i8; 2],
    pub cursor_offset: i32,
    pub selection_start_offset: i32,
    pub selection_end_offset: i32,
    pub align_y_legacy: i8,
    pub anchor_x: eEffectTextAnchorX,
    pub anchor_y: eEffectTextAnchorY,
    pub _pad1: [i8; 1],
    pub runtime: *mut TextVarsRuntime,
    pub text_legacy: [i8; 512],
    pub textbox_state: TextboxState,
}
impl TextVars {
    /// Bitwise shallow copy, mirroring the C++ DNA shallow-copy
    /// constructor: pointer fields are duplicated, not owned twice
    /// in any ownership sense (these are raw non-owning pointers).
    pub fn shallow_copy(&self) -> Self {
        // SAFETY: Self is repr(C) plain data with raw-pointer fields;
        // a bitwise copy is exactly the documented C++ semantics.
        unsafe { core::ptr::read(self) }
    }
}
impl Default for TextVars {
    fn default() -> Self {
        Self {
            text_ptr: core::ptr::null_mut(),
            text_len_bytes: 0,
            _pad2: Default::default(),
            text_font: core::ptr::null_mut(),
            text_blf_id: -1,
            text_size: 60.0,
            space_line: 1.0,
            abs_space_line: 60.0,
            color: [1.0, 1.0, 1.0, 1.0],
            shadow_color: [0.0, 0.0, 0.0, 0.7],
            box_color: [0.2, 0.2, 0.2, 0.7],
            outline_color: [0.0, 0.0, 0.0, 0.7],
            loc: [0.5, 0.5],
            wrap_width: 1.0,
            box_margin: 0.01,
            box_roundness: 0.0,
            shadow_angle: 1.1344640137963142,
            shadow_offset: 0.04,
            shadow_blur: 0.0,
            outline_width: 0.05,
            flag: eEffectTextFlags::SEQ_TEXT_NONE,
            align: eEffectTextAlignX::SEQ_TEXT_ALIGN_X_CENTER,
            _pad: Default::default(),
            cursor_offset: 0,
            selection_start_offset: 0,
            selection_end_offset: 0,
            align_y_legacy: 0,
            anchor_x: eEffectTextAnchorX::SEQ_TEXT_ANCHOR_X_CENTER,
            anchor_y: eEffectTextAnchorY::SEQ_TEXT_ANCHOR_Y_CENTER,
            _pad1: Default::default(),
            runtime: core::ptr::null_mut(),
            text_legacy: [0; 512],
            textbox_state: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ColorMixVars {
    pub blend_effect: StripBlendMode,
    pub factor: f32,
}
impl Default for ColorMixVars {
    fn default() -> Self {
        Self {
            blend_effect: StripBlendMode::STRIP_BLEND_OVERLAY,
            factor: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct CompositorEffectVars {
    pub node_group: *mut bNodeTree,
    pub system_properties: *mut IDProperty,
}
impl Default for CompositorEffectVars {
    fn default() -> Self {
        Self {
            node_group: core::ptr::null_mut(),
            system_properties: core::ptr::null_mut(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eStripModifierType(pub u32);
#[allow(non_upper_case_globals)]
impl eStripModifierType {
    pub const eSeqModifierType_None: Self = Self(0);
    pub const eSeqModifierType_ColorBalance: Self = Self(1);
    pub const eSeqModifierType_Curves: Self = Self(2);
    pub const eSeqModifierType_HueCorrect: Self = Self(3);
    pub const eSeqModifierType_BrightContrast: Self = Self(4);
    pub const eSeqModifierType_Mask: Self = Self(5);
    pub const eSeqModifierType_WhiteBalance: Self = Self(6);
    pub const eSeqModifierType_Tonemap: Self = Self(7);
    pub const eSeqModifierType_SoundEqualizer: Self = Self(8);
    pub const eSeqModifierType_Compositor: Self = Self(9);
    pub const eSeqModifierType_Pitch: Self = Self(10);
    pub const eSeqModifierType_Echo: Self = Self(11);
    pub const eSeqModifierType_Compressor: Self = Self(12);
    pub const NUM_STRIP_MODIFIER_TYPES: Self = Self(13);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eStripModifierType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eStripModifierType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eStripModifierType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eStripModifierType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eStripModifierType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eStripModifierType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eStripModifierType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for eStripModifierType {
    fn from(bits: u32) -> Self { Self(bits) }
}

pub const STRIP_FONT_NOT_LOADED: i32 = -2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eStripModifierFlag(pub u32);
#[allow(non_upper_case_globals)]
impl eStripModifierFlag {
    pub const STRIP_MODIFIER_FLAG_NONE: Self = Self(0);
    pub const STRIP_MODIFIER_FLAG_MUTE: Self = Self(1);
    pub const STRIP_MODIFIER_FLAG_EXPANDED: Self = Self(2);
    pub const STRIP_MODIFIER_FLAG_ACTIVE: Self = Self(4);
    pub const STRIP_MODIFIER_FLAG_SHOW_PREVIEW: Self = Self(8);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eStripModifierFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eStripModifierFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eStripModifierFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eStripModifierFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eStripModifierFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eStripModifierFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eStripModifierFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for eStripModifierFlag {
    fn from(bits: u32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eModMaskInput(pub u32);
#[allow(non_upper_case_globals)]
impl eModMaskInput {
    pub const STRIP_MASK_INPUT_STRIP: Self = Self(0);
    pub const STRIP_MASK_INPUT_ID: Self = Self(1);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eModMaskInput {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eModMaskInput {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eModMaskInput {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eModMaskInput {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eModMaskInput {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eModMaskInput {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eModMaskInput {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for eModMaskInput {
    fn from(bits: u32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eModMaskTime(pub u32);
#[allow(non_upper_case_globals)]
impl eModMaskTime {
    pub const STRIP_MASK_TIME_RELATIVE: Self = Self(0);
    pub const STRIP_MASK_TIME_ABSOLUTE: Self = Self(1);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn from_bits(bits: u32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eModMaskTime {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eModMaskTime {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eModMaskTime {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eModMaskTime {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eModMaskTime {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eModMaskTime {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eModMaskTime {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u32> for eModMaskTime {
    fn from(bits: u32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct SequencerCompositorModifierFlag(pub u8);
#[allow(non_upper_case_globals)]
impl SequencerCompositorModifierFlag {
    pub const SEQ_COMP_MOD_NONE: Self = Self(0);
    pub const SEQ_COMP_MOD_HIDE_DATABLOCK_SELECTOR: Self = Self(1);
    pub const fn bits(self) -> u8 { self.0 }
    pub const fn from_bits(bits: u8) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for SequencerCompositorModifierFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for SequencerCompositorModifierFlag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for SequencerCompositorModifierFlag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for SequencerCompositorModifierFlag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for SequencerCompositorModifierFlag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for SequencerCompositorModifierFlag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for SequencerCompositorModifierFlag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<u8> for SequencerCompositorModifierFlag {
    fn from(bits: u8) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct StripModifierData {
    pub next: *mut StripModifierData,
    pub prev: *mut StripModifierData,
    pub r#type: eStripModifierType,
    pub flag: eStripModifierFlag,
    pub name: [i8; 64],
    pub mask_input_type: eModMaskInput,
    pub mask_time: eModMaskTime,
    pub mask_strip: *mut Strip,
    pub mask_id: *mut Mask,
    pub persistent_uid: i32,
    pub layout_panel_open_flag: u16,
    pub ui_expand_flag: u16,
    pub system_properties: *mut IDProperty,
    pub runtime: *mut StripModifierDataRuntime,
}
impl StripModifierData {

    pub fn is_type_sound(&self) -> bool {
        matches!(
            self.r#type,
            eStripModifierType::eSeqModifierType_SoundEqualizer
                | eStripModifierType::eSeqModifierType_Echo
                | eStripModifierType::eSeqModifierType_Pitch
                | eStripModifierType::eSeqModifierType_Compressor
        )
    }
}
impl Default for StripModifierData {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            r#type: eStripModifierType::eSeqModifierType_None,
            flag: eStripModifierFlag::STRIP_MODIFIER_FLAG_NONE,
            name: [0; 64],
            mask_input_type: eModMaskInput::STRIP_MASK_INPUT_STRIP,
            mask_time: eModMaskTime::STRIP_MASK_TIME_RELATIVE,
            mask_strip: core::ptr::null_mut(),
            mask_id: core::ptr::null_mut(),
            persistent_uid: 0,
            layout_panel_open_flag: 0,
            ui_expand_flag: 0,
            system_properties: core::ptr::null_mut(),
            runtime: core::ptr::null_mut(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct ColorBalanceModifierData {
    pub modifier: StripModifierData,
    pub color_balance: StripColorBalance,
    pub color_multiply: f32,
}
impl Default for ColorBalanceModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            color_balance: Default::default(),
            color_multiply: 1.0,
        }
    }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct CurvesModifierData {
    pub modifier: StripModifierData,
    pub curve_mapping: CurveMapping,
}
impl Default for CurvesModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            curve_mapping: Default::default(),
        }
    }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct HueCorrectModifierData {
    pub modifier: StripModifierData,
    pub curve_mapping: CurveMapping,
}
impl Default for HueCorrectModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            curve_mapping: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct BrightContrastModifierData {
    pub modifier: StripModifierData,
    pub bright: f32,
    pub contrast: f32,
}
impl Default for BrightContrastModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            bright: 0.0,
            contrast: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct SequencerMaskModifierData {
    pub modifier: StripModifierData,
}
impl Default for SequencerMaskModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct WhiteBalanceModifierData {
    pub modifier: StripModifierData,
    pub white_value: [f32; 3],
    pub _pad: [i8; 4],
}
impl Default for WhiteBalanceModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            white_value: [1.0, 1.0, 1.0],
            _pad: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct SequencerTonemapModifierData {
    pub modifier: StripModifierData,
    pub key: f32,
    pub offset: f32,
    pub gamma: f32,
    pub intensity: f32,
    pub contrast: f32,
    pub adaptation: f32,
    pub correction: f32,
    pub r#type: eModTonemapType,
}
impl Default for SequencerTonemapModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            key: 0.18,
            offset: 1.0,
            gamma: 1.0,
            intensity: 0.0,
            contrast: 0.0,
            adaptation: 1.0,
            correction: 0.0,
            r#type: eModTonemapType::SEQ_TONEMAP_RD_PHOTORECEPTOR,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct SequencerCompositorModifierData {
    pub modifier: StripModifierData,
    pub flag: SequencerCompositorModifierFlag,
    pub _pad: [i8; 7],
    pub node_group: *mut bNodeTree,
}
impl Default for SequencerCompositorModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            flag: SequencerCompositorModifierFlag::SEQ_COMP_MOD_NONE,
            _pad: Default::default(),
            node_group: core::ptr::null_mut(),
        }
    }
}

#[derive(Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct EQCurveMappingData {
    pub next: *mut EQCurveMappingData,
    pub prev: *mut EQCurveMappingData,
    pub curve_mapping: CurveMapping,
}
impl Default for EQCurveMappingData {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            curve_mapping: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct SoundEqualizerModifierData {
    pub modifier: StripModifierData,
    pub graphics: ListBaseT<EQCurveMappingData>,
}
impl Default for SoundEqualizerModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            graphics: ListBaseT::EMPTY,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct PitchModifierData {
    pub modifier: StripModifierData,
    pub mode: ePitchMode,
    pub semitones: i32,
    pub cents: i32,
    pub ratio: f32,
    pub preserve_formant: i8,
    pub _pad: [i8; 3],
    pub quality: ePitchQuality,
}
impl Default for PitchModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            mode: ePitchMode::PITCH_MODE_SEMITONES,
            semitones: 0,
            cents: 0,
            ratio: 1.0,
            preserve_formant: 0,
            _pad: Default::default(),
            quality: ePitchQuality::PITCH_QUALITY_HIGH,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct EchoModifierData {
    pub modifier: StripModifierData,
    pub delay: f32,
    pub feedback: f32,
    pub mix: f32,
    pub _pad: [i8; 4],
}
impl Default for EchoModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            delay: 1.0,
            feedback: 0.5,
            mix: 0.5,
            _pad: Default::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct CompressorModifierData {
    pub modifier: StripModifierData,
    pub threshold: f32,
    pub ratio: f32,
    pub knee: f32,
    pub attack: f32,
    pub release: f32,
    pub makeup_gain: f32,
}
impl Default for CompressorModifierData {
    fn default() -> Self {
        Self {
            modifier: Default::default(),
            threshold: -16.0,
            ratio: 3.0,
            knee: 15.0,
            attack: 0.006,
            release: 0.44,
            makeup_gain: 0.0,
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dna_defaults_and_values() {
        assert_eq!(eStripFlag::SEQ_FLAG_NONE.0, 0);
        assert_eq!(eStripFlag::STRIP_ALLSEL.0, 7);
        assert_eq!(core::mem::size_of::<eStripFlag>(), core::mem::size_of::<u32>());
        assert_eq!(eStripProxyStorageFlag::SEQ_STORAGE_PROXY_NONE.0, 0);
        assert_eq!(eStripProxyStorageFlag::SEQ_STORAGE_PROXY_CUSTOM_DIR.0, 4);
        assert_eq!(core::mem::size_of::<eStripProxyStorageFlag>(), core::mem::size_of::<u8>());
        assert_eq!(eStripProxyBuildSize::SEQ_PROXY_IMAGE_SIZE_NONE.0, 0);
        assert_eq!(eStripProxyBuildSize::SEQ_PROXY_IMAGE_SIZE_100.0, 8);
        assert_eq!(core::mem::size_of::<eStripProxyBuildSize>(), core::mem::size_of::<u16>());
        assert_eq!(eStripProxyBuildFlag::SEQ_PROXY_BUILD_FLAG_NONE.0, 0);
        assert_eq!(eStripProxyBuildFlag::SEQ_PROXY_SKIP_EXISTING.0, 1);
        assert_eq!(core::mem::size_of::<eStripProxyBuildFlag>(), core::mem::size_of::<u16>());
        assert_eq!(eStripAlphaMode::SEQ_ALPHA_STRAIGHT.0, 0);
        assert_eq!(eStripAlphaMode::SEQ_ALPHA_PREMUL.0, 1);
        assert_eq!(core::mem::size_of::<eStripAlphaMode>(), core::mem::size_of::<u8>());
        assert_eq!(StripType::STRIP_TYPE_IMAGE.0, 0);
        assert_eq!(StripType::STRIP_TYPE_COLORMIX.0, 42);
        assert_eq!(core::mem::size_of::<StripType>(), core::mem::size_of::<u32>());
        assert_eq!(eStripMovieClipFlag::SEQ_MOVIECLIP_NONE.0, 0);
        assert_eq!(eStripMovieClipFlag::SEQ_MOVIECLIP_RENDER_STABILIZED.0, 2);
        assert_eq!(core::mem::size_of::<eStripMovieClipFlag>(), core::mem::size_of::<u32>());
        assert_eq!(StripBlendMode::STRIP_BLEND_REPLACE.0, 0);
        assert_eq!(StripBlendMode::STRIP_BLEND_EXCLUSION.0, 60);
        assert_eq!(core::mem::size_of::<StripBlendMode>(), core::mem::size_of::<u32>());
        assert_eq!(StripColorTag::STRIP_COLOR_NONE.0, -1);
        assert_eq!(StripColorTag::STRIP_COLOR_TOT.0, 9);
        assert_eq!(core::mem::size_of::<StripColorTag>(), core::mem::size_of::<i8>());
        assert_eq!(eStripTransformFilter::SEQ_TRANSFORM_FILTER_AUTO.0, -1);
        assert_eq!(eStripTransformFilter::SEQ_TRANSFORM_FILTER_CUBIC_MITCHELL.0, 4);
        assert_eq!(core::mem::size_of::<eStripTransformFilter>(), core::mem::size_of::<i32>());
        assert_eq!(eSeqChannelFlag::SEQ_CHANNEL_NONE.0, 0);
        assert_eq!(eSeqChannelFlag::SEQ_CHANNEL_MUTE.0, 2);
        assert_eq!(core::mem::size_of::<eSeqChannelFlag>(), core::mem::size_of::<u32>());
        assert_eq!(eModColorBalanceMethod::SEQ_COLOR_BALANCE_METHOD_LIFTGAMMAGAIN.0, 0);
        assert_eq!(eModColorBalanceMethod::SEQ_COLOR_BALANCE_METHOD_SLOPEOFFSETPOWER.0, 1);
        assert_eq!(core::mem::size_of::<eModColorBalanceMethod>(), core::mem::size_of::<u32>());
        assert_eq!(eModColorBalanceInverseFlag::SEQ_COLOR_BALANCE_INVERSE_NONE.0, 0);
        assert_eq!(eModColorBalanceInverseFlag::SEQ_COLOR_BALANCE_INVERSE_POWER.0, 32);
        assert_eq!(core::mem::size_of::<eModColorBalanceInverseFlag>(), core::mem::size_of::<u32>());
        assert_eq!(eSeqRetimingKeyFlag::SEQ_RETIMING_FLAG_NONE.0, 0);
        assert_eq!(eSeqRetimingKeyFlag::SEQ_KEY_SELECTED.0, 16);
        assert_eq!(core::mem::size_of::<eSeqRetimingKeyFlag>(), core::mem::size_of::<u32>());
        assert_eq!(eEditingOverlayFrameFlag::SEQ_EDIT_OVERLAY_FRAME_NONE.0, 0);
        assert_eq!(eEditingOverlayFrameFlag::SEQ_EDIT_OVERLAY_FRAME_ABS.0, 2);
        assert_eq!(core::mem::size_of::<eEditingOverlayFrameFlag>(), core::mem::size_of::<u32>());
        assert_eq!(eEditingShowMissingMediaFlag::SEQ_EDIT_SHOW_NONE.0, 0);
        assert_eq!(eEditingShowMissingMediaFlag::SEQ_EDIT_SHOW_MISSING_MEDIA.0, 1);
        assert_eq!(core::mem::size_of::<eEditingShowMissingMediaFlag>(), core::mem::size_of::<u32>());
        assert_eq!(eEditingProxyStorageMode::SEQ_EDIT_PROXY_NONE.0, 0);
        assert_eq!(eEditingProxyStorageMode::SEQ_EDIT_PROXY_DIR_STORAGE.0, 1);
        assert_eq!(core::mem::size_of::<eEditingProxyStorageMode>(), core::mem::size_of::<u32>());
        assert_eq!(eEditingCacheFlag::SEQ_CACHE_NONE.0, 0);
        assert_eq!(eEditingCacheFlag::SEQ_CACHE_UNUSED_11.0, 2048);
        assert_eq!(core::mem::size_of::<eEditingCacheFlag>(), core::mem::size_of::<u32>());
        assert_eq!(eEffectWipeType::SEQ_WIPE_SINGLE.0, 0);
        assert_eq!(eEffectWipeType::SEQ_WIPE_CLOCK.0, 3);
        assert_eq!(core::mem::size_of::<eEffectWipeType>(), core::mem::size_of::<u16>());
        assert_eq!(eEffectSpeedControlFlags::SEQ_SPEED_NONE.0, 0);
        assert_eq!(eEffectSpeedControlFlags::SEQ_SPEED_USE_INTERPOLATION.0, 8);
        assert_eq!(core::mem::size_of::<eEffectSpeedControlFlags>(), core::mem::size_of::<u32>());
        assert_eq!(eEffectSpeedControlType::SEQ_SPEED_STRETCH.0, 0);
        assert_eq!(eEffectSpeedControlType::SEQ_SPEED_FRAME_NUMBER.0, 3);
        assert_eq!(core::mem::size_of::<eEffectSpeedControlType>(), core::mem::size_of::<u32>());
        assert_eq!(eEffectTextFlags::SEQ_TEXT_NONE.0, 0);
        assert_eq!(eEffectTextFlags::SEQ_TEXT_USE_ABSOLUTE_LINE_SPACING.0, 32);
        assert_eq!(core::mem::size_of::<eEffectTextFlags>(), core::mem::size_of::<u8>());
        assert_eq!(eEffectTextAlignX::SEQ_TEXT_ALIGN_X_LEFT.0, 0);
        assert_eq!(eEffectTextAlignX::SEQ_TEXT_ALIGN_X_RIGHT.0, 2);
        assert_eq!(core::mem::size_of::<eEffectTextAlignX>(), core::mem::size_of::<u8>());
        assert_eq!(eEffectTextAnchorX::SEQ_TEXT_ANCHOR_X_LEFT.0, 0);
        assert_eq!(eEffectTextAnchorX::SEQ_TEXT_ANCHOR_X_RIGHT.0, 2);
        assert_eq!(core::mem::size_of::<eEffectTextAnchorX>(), core::mem::size_of::<u8>());
        assert_eq!(eEffectTextAnchorY::SEQ_TEXT_ANCHOR_Y_TOP.0, 0);
        assert_eq!(eEffectTextAnchorY::SEQ_TEXT_ANCHOR_Y_BOTTOM.0, 2);
        assert_eq!(core::mem::size_of::<eEffectTextAnchorY>(), core::mem::size_of::<u8>());
        assert_eq!(eModTonemapType::SEQ_TONEMAP_RH_SIMPLE.0, 0);
        assert_eq!(eModTonemapType::SEQ_TONEMAP_RD_PHOTORECEPTOR.0, 1);
        assert_eq!(core::mem::size_of::<eModTonemapType>(), core::mem::size_of::<u32>());
        assert_eq!(ePitchMode::PITCH_MODE_SEMITONES.0, 0);
        assert_eq!(ePitchMode::PITCH_MODE_RATIO.0, 1);
        assert_eq!(core::mem::size_of::<ePitchMode>(), core::mem::size_of::<u32>());
        assert_eq!(ePitchQuality::PITCH_QUALITY_HIGH.0, 0);
        assert_eq!(ePitchQuality::PITCH_QUALITY_CONSISTENT.0, 2);
        assert_eq!(core::mem::size_of::<ePitchQuality>(), core::mem::size_of::<u32>());
        assert_eq!(eStripModifierType::eSeqModifierType_None.0, 0);
        assert_eq!(eStripModifierType::NUM_STRIP_MODIFIER_TYPES.0, 13);
        assert_eq!(core::mem::size_of::<eStripModifierType>(), core::mem::size_of::<u32>());
        assert_eq!(eStripModifierFlag::STRIP_MODIFIER_FLAG_NONE.0, 0);
        assert_eq!(eStripModifierFlag::STRIP_MODIFIER_FLAG_SHOW_PREVIEW.0, 8);
        assert_eq!(core::mem::size_of::<eStripModifierFlag>(), core::mem::size_of::<u32>());
        assert_eq!(eModMaskInput::STRIP_MASK_INPUT_STRIP.0, 0);
        assert_eq!(eModMaskInput::STRIP_MASK_INPUT_ID.0, 1);
        assert_eq!(core::mem::size_of::<eModMaskInput>(), core::mem::size_of::<u32>());
        assert_eq!(eModMaskTime::STRIP_MASK_TIME_RELATIVE.0, 0);
        assert_eq!(eModMaskTime::STRIP_MASK_TIME_ABSOLUTE.0, 1);
        assert_eq!(core::mem::size_of::<eModMaskTime>(), core::mem::size_of::<u32>());
        assert_eq!(SequencerCompositorModifierFlag::SEQ_COMP_MOD_NONE.0, 0);
        assert_eq!(SequencerCompositorModifierFlag::SEQ_COMP_MOD_HIDE_DATABLOCK_SELECTOR.0, 1);
        assert_eq!(core::mem::size_of::<SequencerCompositorModifierFlag>(), core::mem::size_of::<u8>());
        let _ = StripElem::default();
        let _ = StripCrop::default();
        let _ = StripTransform::default();
        assert_eq!(StripTransform::default().filter, eStripTransformFilter::SEQ_TRANSFORM_FILTER_AUTO);
        let _ = StripColorBalance::default();
        assert_eq!(StripColorBalance::default().method, eModColorBalanceMethod::SEQ_COLOR_BALANCE_METHOD_LIFTGAMMAGAIN);
        assert_eq!(StripColorBalance::default().flag, eModColorBalanceInverseFlag::SEQ_COLOR_BALANCE_INVERSE_NONE);
        let _ = StripProxy::default();
        assert_eq!(StripProxy::default().quality, 50);
        assert_eq!(StripProxy::default().build_size_flags, eStripProxyBuildSize::SEQ_PROXY_IMAGE_SIZE_NONE);
        let _ = StripData::default();
        let _ = SeqRetimingKey::default();
        assert_eq!(SeqRetimingKey::default().flag, eSeqRetimingKeyFlag::SEQ_RETIMING_FLAG_NONE);
        let _ = Strip::default();
        assert_eq!(Strip::default().flag, eStripFlag::SEQ_FLAG_NONE);
        assert_eq!(Strip::default().r#type, StripType::STRIP_TYPE_IMAGE);
        let _ = MetaStack::default();
        let _ = SeqTimelineChannel::default();
        assert_eq!(SeqTimelineChannel::default().flag, eSeqChannelFlag::SEQ_CHANNEL_NONE);
        let _ = StripConnection::default();
        let _ = Editing::default();
        assert_eq!(Editing::default().proxy_storage, eEditingProxyStorageMode::SEQ_EDIT_PROXY_NONE);
        assert_eq!(Editing::default().overlay_frame_flag, eEditingOverlayFrameFlag::SEQ_EDIT_OVERLAY_FRAME_NONE);
        let _ = WipeVars::default();
        assert_eq!(WipeVars::default().wipetype, eEffectWipeType::SEQ_WIPE_SINGLE);
        let _ = GlowVars::default();
        assert_eq!(GlowVars::default().dQuality, 3);
        let _ = TransformVarsLegacy::default();
        let _ = SolidColorVars::default();
        assert_eq!(SolidColorVars::default().width, 1);
        assert_eq!(SolidColorVars::default().height, 1);
        let _ = SpeedControlVars::default();
        assert_eq!(SpeedControlVars::default().flags, eEffectSpeedControlFlags::SEQ_SPEED_NONE);
        assert_eq!(SpeedControlVars::default().speed_control_type, eEffectSpeedControlType::SEQ_SPEED_STRETCH);
        let _ = GaussianBlurVars::default();
        let _ = TextVars::default();
        assert_eq!(TextVars::default().text_blf_id, -1);
        assert_eq!(TextVars::default().flag, eEffectTextFlags::SEQ_TEXT_NONE);
        let _ = ColorMixVars::default();
        assert_eq!(ColorMixVars::default().blend_effect, StripBlendMode::STRIP_BLEND_OVERLAY);
        let _ = CompositorEffectVars::default();
        let _ = StripModifierData::default();
        assert_eq!(StripModifierData::default().r#type, eStripModifierType::eSeqModifierType_None);
        assert_eq!(StripModifierData::default().flag, eStripModifierFlag::STRIP_MODIFIER_FLAG_NONE);
        let _ = ColorBalanceModifierData::default();
        let _ = CurvesModifierData::default();
        let _ = HueCorrectModifierData::default();
        let _ = BrightContrastModifierData::default();
        let _ = SequencerMaskModifierData::default();
        let _ = WhiteBalanceModifierData::default();
        let _ = SequencerTonemapModifierData::default();
        assert_eq!(SequencerTonemapModifierData::default().r#type, eModTonemapType::SEQ_TONEMAP_RD_PHOTORECEPTOR);
        let _ = SequencerCompositorModifierData::default();
        assert_eq!(SequencerCompositorModifierData::default().flag, SequencerCompositorModifierFlag::SEQ_COMP_MOD_NONE);
        let _ = EQCurveMappingData::default();
        let _ = SoundEqualizerModifierData::default();
        let _ = PitchModifierData::default();
        assert_eq!(PitchModifierData::default().mode, ePitchMode::PITCH_MODE_SEMITONES);
        assert_eq!(PitchModifierData::default().quality, ePitchQuality::PITCH_QUALITY_HIGH);
        let _ = EchoModifierData::default();
        let _ = CompressorModifierData::default();
        assert_eq!(core::mem::size_of::<ListBaseT<u8>>(), 2 * core::mem::size_of::<usize>());

        let mut strip = Strip::default();
        strip.channel_set(0);
        assert_eq!(strip.channel, 1);
        strip.channel_set(10_000);
        assert_eq!(strip.channel, Strip::MAX_CHANNELS);
        assert!(strip_has_path(&strip));
        let channel = SeqTimelineChannel::default();
        assert!(!channel.is_locked());
        assert!(!channel.is_muted());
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
impl Clone for Strip {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), name: self.name.clone(), flag: self.flag.clone(), r#type: self.r#type.clone(), len: self.len.clone(), start: self.start.clone(), startofs: self.startofs.clone(), endofs: self.endofs.clone(), startstill_legacy: self.startstill_legacy.clone(), endstill_legacy: self.endstill_legacy.clone(), channel: self.channel.clone(), startdisp: self.startdisp.clone(), enddisp: self.enddisp.clone(), sat: self.sat.clone(), mul: self.mul.clone(), streamindex: self.streamindex.clone(), _pad1: self._pad1.clone(), multicam_source: self.multicam_source.clone(), clip_flag: self.clip_flag.clone(), data: self.data.clone(), scene: self.scene.clone(), scene_camera: self.scene_camera.clone(), scene_view_layer_name: self.scene_view_layer_name.clone(), clip: self.clip.clone(), mask: self.mask.clone(), effect_fader: self.effect_fader.clone(), speed_fader_legacy: self.speed_fader_legacy.clone(), input1: self.input1.clone(), input2: self.input2.clone(), seqbase: self.seqbase.clone(), channels: self.channels.clone(), connections: self.connections.clone(), sound: self.sound.clone(), volume: self.volume.clone(), pitch_legacy: self.pitch_legacy.clone(), pan: self.pan.clone(), strobe: self.strobe.clone(), sound_offset: self.sound_offset.clone(), _pad4: self._pad4.clone(), effectdata: self.effectdata, anim_startofs: self.anim_startofs.clone(), anim_endofs: self.anim_endofs.clone(), blend_mode: self.blend_mode.clone(), blend_opacity: self.blend_opacity.clone(), color_tag: self.color_tag.clone(), alpha_mode: self.alpha_mode.clone(), _pad2: self._pad2.clone(), _pad9: self._pad9.clone(), sfra: self.sfra.clone(), views_format: self.views_format.clone(), _pad3: self._pad3.clone(), stereo3d_format: self.stereo3d_format.clone(), prop: self.prop.clone(), system_properties: self.system_properties.clone(), modifiers: self.modifiers.clone(), media_playback_rate: self.media_playback_rate.clone(), speed_factor: self.speed_factor.clone(), retiming_keys: self.retiming_keys.clone(), retiming_keys_num: self.retiming_keys_num.clone(), _pad6: self._pad6.clone(), runtime: self.runtime.clone() }
    }
}
impl PartialEq for Strip {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.name == other.name && self.flag == other.flag && self.r#type == other.r#type && self.len == other.len && self.start == other.start && self.startofs == other.startofs && self.endofs == other.endofs && self.startstill_legacy == other.startstill_legacy && self.endstill_legacy == other.endstill_legacy && self.channel == other.channel && self.startdisp == other.startdisp && self.enddisp == other.enddisp && self.sat == other.sat && self.mul == other.mul && self.streamindex == other.streamindex && self._pad1 == other._pad1 && self.multicam_source == other.multicam_source && self.clip_flag == other.clip_flag && self.data == other.data && self.scene == other.scene && self.scene_camera == other.scene_camera && self.scene_view_layer_name == other.scene_view_layer_name && self.clip == other.clip && self.mask == other.mask && self.effect_fader == other.effect_fader && self.speed_fader_legacy == other.speed_fader_legacy && self.input1 == other.input1 && self.input2 == other.input2 && self.seqbase == other.seqbase && self.channels == other.channels && self.connections == other.connections && self.sound == other.sound && self.volume == other.volume && self.pitch_legacy == other.pitch_legacy && self.pan == other.pan && self.strobe == other.strobe && self.sound_offset == other.sound_offset && self._pad4 == other._pad4 && self.effectdata == other.effectdata && self.anim_startofs == other.anim_startofs && self.anim_endofs == other.anim_endofs && self.blend_mode == other.blend_mode && self.blend_opacity == other.blend_opacity && self.color_tag == other.color_tag && self.alpha_mode == other.alpha_mode && self._pad2 == other._pad2 && self._pad9 == other._pad9 && self.sfra == other.sfra && self.views_format == other.views_format && self._pad3 == other._pad3 && self.stereo3d_format == other.stereo3d_format && self.prop == other.prop && self.system_properties == other.system_properties && self.modifiers == other.modifiers && self.media_playback_rate == other.media_playback_rate && self.speed_factor == other.speed_factor && self.retiming_keys == other.retiming_keys && self.retiming_keys_num == other.retiming_keys_num && self._pad6 == other._pad6 && self.runtime == other.runtime
    }
}
