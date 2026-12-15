// Rust port of the DNA definitions in `source/blender/makesdna/DNA_dynamicpaint_types.h`.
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_dynamicpaint_types.h";
pub const ORIGINAL_LINES: usize = 258;
pub const STATUS: &str = "written";

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Collection { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ColorBand { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct DynamicPaintModifierData { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct EffectorWeights { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct PaintSurfaceData { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ParticleSystem { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct PointCache { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Tex { pub _opaque: [usize; 0] }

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

/// DNA enumeration `eDynamicPaint_SurfaceType` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eDynamicPaint_SurfaceType(pub i16);
impl eDynamicPaint_SurfaceType {
    pub const MOD_DPAINT_SURFACE_T_PAINT: Self = Self((0) as i16);
    pub const MOD_DPAINT_SURFACE_T_DISPLACE: Self = Self((1) as i16);
    pub const MOD_DPAINT_SURFACE_T_WEIGHT: Self = Self((2) as i16);
    pub const MOD_DPAINT_SURFACE_T_WAVE: Self = Self((3) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDynamicPaint_SurfaceType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDynamicPaint_SurfaceType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDynamicPaint_SurfaceType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eDynamicPaint_SurfaceType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MOD_DPAINT_SURFACE_T_PAINT: eDynamicPaint_SurfaceType = eDynamicPaint_SurfaceType::MOD_DPAINT_SURFACE_T_PAINT;
pub const MOD_DPAINT_SURFACE_T_DISPLACE: eDynamicPaint_SurfaceType = eDynamicPaint_SurfaceType::MOD_DPAINT_SURFACE_T_DISPLACE;
pub const MOD_DPAINT_SURFACE_T_WEIGHT: eDynamicPaint_SurfaceType = eDynamicPaint_SurfaceType::MOD_DPAINT_SURFACE_T_WEIGHT;
pub const MOD_DPAINT_SURFACE_T_WAVE: eDynamicPaint_SurfaceType = eDynamicPaint_SurfaceType::MOD_DPAINT_SURFACE_T_WAVE;

/// DNA enumeration `eDynamicPaint_SurfaceFlags` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eDynamicPaint_SurfaceFlags(pub i32);
impl eDynamicPaint_SurfaceFlags {
    pub const MOD_DPAINT_ACTIVE: Self = Self((1 << 0) as i32);
    pub const MOD_DPAINT_ANTIALIAS: Self = Self((1 << 1) as i32);
    pub const MOD_DPAINT_DISSOLVE: Self = Self((1 << 2) as i32);
    pub const MOD_DPAINT_MULALPHA: Self = Self((1 << 3) as i32);
    pub const MOD_DPAINT_DISSOLVE_LOG: Self = Self((1 << 4) as i32);
    pub const MOD_DPAINT_DRY_LOG: Self = Self((1 << 5) as i32);
    pub const MOD_DPAINT_WAVE_OPEN_BORDERS: Self = Self((1 << 7) as i32);
    pub const MOD_DPAINT_DISP_INCREMENTAL: Self = Self((1 << 8) as i32);
    pub const MOD_DPAINT_USE_DRYING: Self = Self((1 << 9) as i32);
    pub const MOD_DPAINT_OUT1: Self = Self((1 << 10) as i32);
    pub const MOD_DPAINT_OUT2: Self = Self((1 << 11) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDynamicPaint_SurfaceFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDynamicPaint_SurfaceFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDynamicPaint_SurfaceFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eDynamicPaint_SurfaceFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MOD_DPAINT_ACTIVE: eDynamicPaint_SurfaceFlags = eDynamicPaint_SurfaceFlags::MOD_DPAINT_ACTIVE;
pub const MOD_DPAINT_ANTIALIAS: eDynamicPaint_SurfaceFlags = eDynamicPaint_SurfaceFlags::MOD_DPAINT_ANTIALIAS;
pub const MOD_DPAINT_DISSOLVE: eDynamicPaint_SurfaceFlags = eDynamicPaint_SurfaceFlags::MOD_DPAINT_DISSOLVE;
pub const MOD_DPAINT_MULALPHA: eDynamicPaint_SurfaceFlags = eDynamicPaint_SurfaceFlags::MOD_DPAINT_MULALPHA;
pub const MOD_DPAINT_DISSOLVE_LOG: eDynamicPaint_SurfaceFlags = eDynamicPaint_SurfaceFlags::MOD_DPAINT_DISSOLVE_LOG;
pub const MOD_DPAINT_DRY_LOG: eDynamicPaint_SurfaceFlags = eDynamicPaint_SurfaceFlags::MOD_DPAINT_DRY_LOG;
pub const MOD_DPAINT_WAVE_OPEN_BORDERS: eDynamicPaint_SurfaceFlags = eDynamicPaint_SurfaceFlags::MOD_DPAINT_WAVE_OPEN_BORDERS;
pub const MOD_DPAINT_DISP_INCREMENTAL: eDynamicPaint_SurfaceFlags = eDynamicPaint_SurfaceFlags::MOD_DPAINT_DISP_INCREMENTAL;
pub const MOD_DPAINT_USE_DRYING: eDynamicPaint_SurfaceFlags = eDynamicPaint_SurfaceFlags::MOD_DPAINT_USE_DRYING;
pub const MOD_DPAINT_OUT1: eDynamicPaint_SurfaceFlags = eDynamicPaint_SurfaceFlags::MOD_DPAINT_OUT1;
pub const MOD_DPAINT_OUT2: eDynamicPaint_SurfaceFlags = eDynamicPaint_SurfaceFlags::MOD_DPAINT_OUT2;

/// DNA enumeration `eDynamicPaint_ImageFormat` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eDynamicPaint_ImageFormat(pub i16);
impl eDynamicPaint_ImageFormat {
    pub const MOD_DPAINT_IMGFORMAT_PNG: Self = Self((0) as i16);
    pub const MOD_DPAINT_IMGFORMAT_OPENEXR: Self = Self((1) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDynamicPaint_ImageFormat { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDynamicPaint_ImageFormat { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDynamicPaint_ImageFormat { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eDynamicPaint_ImageFormat { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MOD_DPAINT_IMGFORMAT_PNG: eDynamicPaint_ImageFormat = eDynamicPaint_ImageFormat::MOD_DPAINT_IMGFORMAT_PNG;
pub const MOD_DPAINT_IMGFORMAT_OPENEXR: eDynamicPaint_ImageFormat = eDynamicPaint_ImageFormat::MOD_DPAINT_IMGFORMAT_OPENEXR;

/// DNA enumeration `eDynamicPaint_DispType` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eDynamicPaint_DispType(pub i16);
impl eDynamicPaint_DispType {
    pub const MOD_DPAINT_DISP_DISPLACE: Self = Self((0) as i16);
    pub const MOD_DPAINT_DISP_DEPTH: Self = Self((1) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDynamicPaint_DispType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDynamicPaint_DispType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDynamicPaint_DispType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eDynamicPaint_DispType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MOD_DPAINT_DISP_DISPLACE: eDynamicPaint_DispType = eDynamicPaint_DispType::MOD_DPAINT_DISP_DISPLACE;
pub const MOD_DPAINT_DISP_DEPTH: eDynamicPaint_DispType = eDynamicPaint_DispType::MOD_DPAINT_DISP_DEPTH;

/// DNA enumeration `eDynamicPaint_EffectFlags` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eDynamicPaint_EffectFlags(pub i32);
impl eDynamicPaint_EffectFlags {
    pub const MOD_DPAINT_EFFECT_DO_SPREAD: Self = Self((1 << 0) as i32);
    pub const MOD_DPAINT_EFFECT_DO_DRIP: Self = Self((1 << 1) as i32);
    pub const MOD_DPAINT_EFFECT_DO_SHRINK: Self = Self((1 << 2) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDynamicPaint_EffectFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDynamicPaint_EffectFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDynamicPaint_EffectFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eDynamicPaint_EffectFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MOD_DPAINT_EFFECT_DO_SPREAD: eDynamicPaint_EffectFlags = eDynamicPaint_EffectFlags::MOD_DPAINT_EFFECT_DO_SPREAD;
pub const MOD_DPAINT_EFFECT_DO_DRIP: eDynamicPaint_EffectFlags = eDynamicPaint_EffectFlags::MOD_DPAINT_EFFECT_DO_DRIP;
pub const MOD_DPAINT_EFFECT_DO_SHRINK: eDynamicPaint_EffectFlags = eDynamicPaint_EffectFlags::MOD_DPAINT_EFFECT_DO_SHRINK;

/// DNA enumeration `eDynamicPaint_InitColorType` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eDynamicPaint_InitColorType(pub i16);
impl eDynamicPaint_InitColorType {
    pub const MOD_DPAINT_INITIAL_NONE: Self = Self((0) as i16);
    pub const MOD_DPAINT_INITIAL_COLOR: Self = Self((1) as i16);
    pub const MOD_DPAINT_INITIAL_TEXTURE: Self = Self((2) as i16);
    pub const MOD_DPAINT_INITIAL_VERTEXCOLOR: Self = Self((3) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDynamicPaint_InitColorType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDynamicPaint_InitColorType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDynamicPaint_InitColorType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eDynamicPaint_InitColorType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MOD_DPAINT_INITIAL_NONE: eDynamicPaint_InitColorType = eDynamicPaint_InitColorType::MOD_DPAINT_INITIAL_NONE;
pub const MOD_DPAINT_INITIAL_COLOR: eDynamicPaint_InitColorType = eDynamicPaint_InitColorType::MOD_DPAINT_INITIAL_COLOR;
pub const MOD_DPAINT_INITIAL_TEXTURE: eDynamicPaint_InitColorType = eDynamicPaint_InitColorType::MOD_DPAINT_INITIAL_TEXTURE;
pub const MOD_DPAINT_INITIAL_VERTEXCOLOR: eDynamicPaint_InitColorType = eDynamicPaint_InitColorType::MOD_DPAINT_INITIAL_VERTEXCOLOR;

/// DNA enumeration `eDynamicPaint_CanvasFlags` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eDynamicPaint_CanvasFlags(pub i16);
impl eDynamicPaint_CanvasFlags {
    pub const MOD_DPAINT_BAKING: Self = Self((1 << 1) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDynamicPaint_CanvasFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDynamicPaint_CanvasFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDynamicPaint_CanvasFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eDynamicPaint_CanvasFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MOD_DPAINT_BAKING: eDynamicPaint_CanvasFlags = eDynamicPaint_CanvasFlags::MOD_DPAINT_BAKING;

/// DNA enumeration `eDynamicPaint_BrushFlags` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eDynamicPaint_BrushFlags(pub i32);
impl eDynamicPaint_BrushFlags {
    pub const MOD_DPAINT_PART_RAD: Self = Self((1 << 0) as i32);
    pub const MOD_DPAINT_ABS_ALPHA: Self = Self((1 << 2) as i32);
    pub const MOD_DPAINT_ERASE: Self = Self((1 << 3) as i32);
    pub const MOD_DPAINT_RAMP_ALPHA: Self = Self((1 << 4) as i32);
    pub const MOD_DPAINT_PROX_PROJECT: Self = Self((1 << 5) as i32);
    pub const MOD_DPAINT_INVERSE_PROX: Self = Self((1 << 6) as i32);
    pub const MOD_DPAINT_NEGATE_VOLUME: Self = Self((1 << 7) as i32);
    pub const MOD_DPAINT_DO_SMUDGE: Self = Self((1 << 8) as i32);
    pub const MOD_DPAINT_VELOCITY_ALPHA: Self = Self((1 << 9) as i32);
    pub const MOD_DPAINT_VELOCITY_COLOR: Self = Self((1 << 10) as i32);
    pub const MOD_DPAINT_VELOCITY_DEPTH: Self = Self((1 << 11) as i32);
    pub const MOD_DPAINT_USES_VELOCITY: Self = Self(((Self::MOD_DPAINT_DO_SMUDGE.0 | Self::MOD_DPAINT_VELOCITY_ALPHA.0 | Self::MOD_DPAINT_VELOCITY_COLOR.0 | Self::MOD_DPAINT_VELOCITY_DEPTH.0)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDynamicPaint_BrushFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDynamicPaint_BrushFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDynamicPaint_BrushFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eDynamicPaint_BrushFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MOD_DPAINT_PART_RAD: eDynamicPaint_BrushFlags = eDynamicPaint_BrushFlags::MOD_DPAINT_PART_RAD;
pub const MOD_DPAINT_ABS_ALPHA: eDynamicPaint_BrushFlags = eDynamicPaint_BrushFlags::MOD_DPAINT_ABS_ALPHA;
pub const MOD_DPAINT_ERASE: eDynamicPaint_BrushFlags = eDynamicPaint_BrushFlags::MOD_DPAINT_ERASE;
pub const MOD_DPAINT_RAMP_ALPHA: eDynamicPaint_BrushFlags = eDynamicPaint_BrushFlags::MOD_DPAINT_RAMP_ALPHA;
pub const MOD_DPAINT_PROX_PROJECT: eDynamicPaint_BrushFlags = eDynamicPaint_BrushFlags::MOD_DPAINT_PROX_PROJECT;
pub const MOD_DPAINT_INVERSE_PROX: eDynamicPaint_BrushFlags = eDynamicPaint_BrushFlags::MOD_DPAINT_INVERSE_PROX;
pub const MOD_DPAINT_NEGATE_VOLUME: eDynamicPaint_BrushFlags = eDynamicPaint_BrushFlags::MOD_DPAINT_NEGATE_VOLUME;
pub const MOD_DPAINT_DO_SMUDGE: eDynamicPaint_BrushFlags = eDynamicPaint_BrushFlags::MOD_DPAINT_DO_SMUDGE;
pub const MOD_DPAINT_VELOCITY_ALPHA: eDynamicPaint_BrushFlags = eDynamicPaint_BrushFlags::MOD_DPAINT_VELOCITY_ALPHA;
pub const MOD_DPAINT_VELOCITY_COLOR: eDynamicPaint_BrushFlags = eDynamicPaint_BrushFlags::MOD_DPAINT_VELOCITY_COLOR;
pub const MOD_DPAINT_VELOCITY_DEPTH: eDynamicPaint_BrushFlags = eDynamicPaint_BrushFlags::MOD_DPAINT_VELOCITY_DEPTH;
pub const MOD_DPAINT_USES_VELOCITY: eDynamicPaint_BrushFlags = eDynamicPaint_BrushFlags::MOD_DPAINT_USES_VELOCITY;

/// DNA enumeration `eDynamicPaint_CollisionType` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eDynamicPaint_CollisionType(pub i32);
impl eDynamicPaint_CollisionType {
    pub const MOD_DPAINT_COL_VOLUME: Self = Self((0) as i32);
    pub const MOD_DPAINT_COL_DIST: Self = Self((1) as i32);
    pub const MOD_DPAINT_COL_VOLDIST: Self = Self((2) as i32);
    pub const MOD_DPAINT_COL_PSYS: Self = Self((3) as i32);
    pub const MOD_DPAINT_COL_POINT: Self = Self((4) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDynamicPaint_CollisionType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDynamicPaint_CollisionType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDynamicPaint_CollisionType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eDynamicPaint_CollisionType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MOD_DPAINT_COL_VOLUME: eDynamicPaint_CollisionType = eDynamicPaint_CollisionType::MOD_DPAINT_COL_VOLUME;
pub const MOD_DPAINT_COL_DIST: eDynamicPaint_CollisionType = eDynamicPaint_CollisionType::MOD_DPAINT_COL_DIST;
pub const MOD_DPAINT_COL_VOLDIST: eDynamicPaint_CollisionType = eDynamicPaint_CollisionType::MOD_DPAINT_COL_VOLDIST;
pub const MOD_DPAINT_COL_PSYS: eDynamicPaint_CollisionType = eDynamicPaint_CollisionType::MOD_DPAINT_COL_PSYS;
pub const MOD_DPAINT_COL_POINT: eDynamicPaint_CollisionType = eDynamicPaint_CollisionType::MOD_DPAINT_COL_POINT;

/// DNA enumeration `eDynamicPaint_ProximityFalloff` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eDynamicPaint_ProximityFalloff(pub i16);
impl eDynamicPaint_ProximityFalloff {
    pub const MOD_DPAINT_PRFALL_CONSTANT: Self = Self((0) as i16);
    pub const MOD_DPAINT_PRFALL_SMOOTH: Self = Self((1) as i16);
    pub const MOD_DPAINT_PRFALL_RAMP: Self = Self((2) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDynamicPaint_ProximityFalloff { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDynamicPaint_ProximityFalloff { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDynamicPaint_ProximityFalloff { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eDynamicPaint_ProximityFalloff { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MOD_DPAINT_PRFALL_CONSTANT: eDynamicPaint_ProximityFalloff = eDynamicPaint_ProximityFalloff::MOD_DPAINT_PRFALL_CONSTANT;
pub const MOD_DPAINT_PRFALL_SMOOTH: eDynamicPaint_ProximityFalloff = eDynamicPaint_ProximityFalloff::MOD_DPAINT_PRFALL_SMOOTH;
pub const MOD_DPAINT_PRFALL_RAMP: eDynamicPaint_ProximityFalloff = eDynamicPaint_ProximityFalloff::MOD_DPAINT_PRFALL_RAMP;

/// DNA enumeration `eDynamicPaint_WaveBrushType` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eDynamicPaint_WaveBrushType(pub i16);
impl eDynamicPaint_WaveBrushType {
    pub const MOD_DPAINT_WAVEB_DEPTH: Self = Self((0) as i16);
    pub const MOD_DPAINT_WAVEB_FORCE: Self = Self((1) as i16);
    pub const MOD_DPAINT_WAVEB_REFLECT: Self = Self((2) as i16);
    pub const MOD_DPAINT_WAVEB_CHANGE: Self = Self((3) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDynamicPaint_WaveBrushType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDynamicPaint_WaveBrushType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDynamicPaint_WaveBrushType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eDynamicPaint_WaveBrushType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MOD_DPAINT_WAVEB_DEPTH: eDynamicPaint_WaveBrushType = eDynamicPaint_WaveBrushType::MOD_DPAINT_WAVEB_DEPTH;
pub const MOD_DPAINT_WAVEB_FORCE: eDynamicPaint_WaveBrushType = eDynamicPaint_WaveBrushType::MOD_DPAINT_WAVEB_FORCE;
pub const MOD_DPAINT_WAVEB_REFLECT: eDynamicPaint_WaveBrushType = eDynamicPaint_WaveBrushType::MOD_DPAINT_WAVEB_REFLECT;
pub const MOD_DPAINT_WAVEB_CHANGE: eDynamicPaint_WaveBrushType = eDynamicPaint_WaveBrushType::MOD_DPAINT_WAVEB_CHANGE;

/// DNA enumeration `eDynamicPaint_RayDir` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eDynamicPaint_RayDir(pub i16);
impl eDynamicPaint_RayDir {
    pub const MOD_DPAINT_RAY_CANVAS: Self = Self((0) as i16);
    pub const MOD_DPAINT_RAY_BRUSH_AVG: Self = Self((1) as i16);
    pub const MOD_DPAINT_RAY_ZPLUS: Self = Self((2) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDynamicPaint_RayDir { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDynamicPaint_RayDir { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDynamicPaint_RayDir { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eDynamicPaint_RayDir { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MOD_DPAINT_RAY_CANVAS: eDynamicPaint_RayDir = eDynamicPaint_RayDir::MOD_DPAINT_RAY_CANVAS;
pub const MOD_DPAINT_RAY_BRUSH_AVG: eDynamicPaint_RayDir = eDynamicPaint_RayDir::MOD_DPAINT_RAY_BRUSH_AVG;
pub const MOD_DPAINT_RAY_ZPLUS: eDynamicPaint_RayDir = eDynamicPaint_RayDir::MOD_DPAINT_RAY_ZPLUS;

/// DNA enumeration `eDynamicPaint_SurfaceFormat` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eDynamicPaint_SurfaceFormat(pub i16);
impl eDynamicPaint_SurfaceFormat {
    pub const MOD_DPAINT_SURFACE_F_PTEX: Self = Self((0) as i16);
    pub const MOD_DPAINT_SURFACE_F_VERTEX: Self = Self((1) as i16);
    pub const MOD_DPAINT_SURFACE_F_IMAGESEQ: Self = Self((2) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eDynamicPaint_SurfaceFormat { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eDynamicPaint_SurfaceFormat { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eDynamicPaint_SurfaceFormat { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eDynamicPaint_SurfaceFormat { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const MOD_DPAINT_SURFACE_F_PTEX: eDynamicPaint_SurfaceFormat = eDynamicPaint_SurfaceFormat::MOD_DPAINT_SURFACE_F_PTEX;
pub const MOD_DPAINT_SURFACE_F_VERTEX: eDynamicPaint_SurfaceFormat = eDynamicPaint_SurfaceFormat::MOD_DPAINT_SURFACE_F_VERTEX;
pub const MOD_DPAINT_SURFACE_F_IMAGESEQ: eDynamicPaint_SurfaceFormat = eDynamicPaint_SurfaceFormat::MOD_DPAINT_SURFACE_F_IMAGESEQ;

/// DNA struct `DynamicPaintSurface`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DynamicPaintSurface {
    pub next: *mut DynamicPaintSurface,
    pub prev: *mut DynamicPaintSurface,
    pub canvas: *mut DynamicPaintCanvasSettings,
    pub data: *mut PaintSurfaceData,
    pub brush_group: *mut Collection,
    pub effector_weights: *mut EffectorWeights,
    pub pointcache: *mut PointCache,
    pub ptcaches: ListBaseT<PointCache>,
    pub current_frame: i32,
    pub name: [i8; 64],
    pub format: eDynamicPaint_SurfaceFormat,
    pub r#type: eDynamicPaint_SurfaceType,
    pub disp_type: eDynamicPaint_DispType,
    pub image_fileformat: eDynamicPaint_ImageFormat,
    pub effect_ui: i16,
    pub init_color_type: eDynamicPaint_InitColorType,
    pub flags: eDynamicPaint_SurfaceFlags,
    pub effect: eDynamicPaint_EffectFlags,
    pub image_resolution: i32,
    pub substeps: i32,
    pub start_frame: i32,
    pub end_frame: i32,
    pub init_color: [f32; 4],
    pub init_texture: *mut Tex,
    pub init_layername: [i8; 68],
    pub dry_speed: i32,
    pub diss_speed: i32,
    pub color_dry_threshold: f32,
    pub depth_clamp: f32,
    pub disp_factor: f32,
    pub spread_speed: f32,
    pub color_spread_speed: f32,
    pub shrink_speed: f32,
    pub drip_vel: f32,
    pub drip_acc: f32,
    pub influence_scale: f32,
    pub radius_scale: f32,
    pub wave_damping: f32,
    pub wave_speed: f32,
    pub wave_timescale: f32,
    pub wave_spring: f32,
    pub wave_smoothness: f32,
    pub _pad2: [i8; 4],
    pub uvlayer_name: [i8; 68],
    pub image_output_path: [i8; 1024],
    pub output_name: [i8; 68],
    pub output_name2: [i8; 68],
}
impl Default for DynamicPaintSurface {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            canvas: core::ptr::null_mut(),
            data: core::ptr::null_mut(),
            brush_group: core::ptr::null_mut(),
            effector_weights: core::ptr::null_mut(),
            pointcache: core::ptr::null_mut(),
            ptcaches: Default::default(),
            current_frame: 0,
            name: [0; 64],
            format: eDynamicPaint_SurfaceFormat::MOD_DPAINT_SURFACE_F_PTEX,
            r#type: eDynamicPaint_SurfaceType::MOD_DPAINT_SURFACE_T_PAINT,
            disp_type: eDynamicPaint_DispType::MOD_DPAINT_DISP_DISPLACE,
            image_fileformat: eDynamicPaint_ImageFormat::MOD_DPAINT_IMGFORMAT_PNG,
            effect_ui: 0,
            init_color_type: eDynamicPaint_InitColorType::MOD_DPAINT_INITIAL_NONE,
            flags: Default::default(),
            effect: Default::default(),
            image_resolution: 0,
            substeps: 0,
            start_frame: 0,
            end_frame: 0,
            init_color: [0.0; 4],
            init_texture: core::ptr::null_mut(),
            init_layername: [0; 68],
            dry_speed: 0,
            diss_speed: 0,
            color_dry_threshold: 0.0,
            depth_clamp: 0.0,
            disp_factor: 0.0,
            spread_speed: 0.0,
            color_spread_speed: 0.0,
            shrink_speed: 0.0,
            drip_vel: 0.0,
            drip_acc: 0.0,
            influence_scale: 0.0,
            radius_scale: 0.0,
            wave_damping: 0.0,
            wave_speed: 0.0,
            wave_timescale: 0.0,
            wave_spring: 0.0,
            wave_smoothness: 0.0,
            _pad2: [0; 4],
            uvlayer_name: [0; 68],
            image_output_path: [0; 1024],
            output_name: [0; 68],
            output_name2: [0; 68],
        }
    }
}

/// DNA struct `DynamicPaintCanvasSettings`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DynamicPaintCanvasSettings {
    pub pmd: *mut DynamicPaintModifierData,
    pub surfaces: ListBaseT<DynamicPaintSurface>,
    pub active_sur: i16,
    pub flags: eDynamicPaint_CanvasFlags,
    pub _pad: [i8; 4],
    pub error: [i8; 64],
}
impl Default for DynamicPaintCanvasSettings {
    fn default() -> Self {
        Self {
            pmd: core::ptr::null_mut(),
            surfaces: Default::default(),
            active_sur: 0,
            flags: Default::default(),
            _pad: [0; 4],
            error: [0; 64],
        }
    }
}

/// DNA struct `DynamicPaintBrushSettings`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DynamicPaintBrushSettings {
    pub pmd: *mut DynamicPaintModifierData,
    pub psys: *mut ParticleSystem,
    pub flags: eDynamicPaint_BrushFlags,
    pub collision: eDynamicPaint_CollisionType,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub alpha: f32,
    pub wetness: f32,
    pub particle_radius: f32,
    pub particle_smooth: f32,
    pub paint_distance: f32,
    pub paint_ramp: *mut ColorBand,
    pub vel_ramp: *mut ColorBand,
    pub proximity_falloff: eDynamicPaint_ProximityFalloff,
    pub wave_type: eDynamicPaint_WaveBrushType,
    pub ray_dir: eDynamicPaint_RayDir,
    pub _pad: [i8; 2],
    pub wave_factor: f32,
    pub wave_clamp: f32,
    pub max_velocity: f32,
    pub smudge_strength: f32,
}
impl Default for DynamicPaintBrushSettings {
    fn default() -> Self {
        Self {
            pmd: core::ptr::null_mut(),
            psys: core::ptr::null_mut(),
            flags: Default::default(),
            collision: eDynamicPaint_CollisionType::MOD_DPAINT_COL_VOLUME,
            r: 0.0,
            g: 0.0,
            b: 0.0,
            alpha: 0.0,
            wetness: 0.0,
            particle_radius: 0.0,
            particle_smooth: 0.0,
            paint_distance: 0.0,
            paint_ramp: core::ptr::null_mut(),
            vel_ramp: core::ptr::null_mut(),
            proximity_falloff: eDynamicPaint_ProximityFalloff::MOD_DPAINT_PRFALL_CONSTANT,
            wave_type: eDynamicPaint_WaveBrushType::MOD_DPAINT_WAVEB_DEPTH,
            ray_dir: eDynamicPaint_RayDir::MOD_DPAINT_RAY_CANVAS,
            _pad: [0; 2],
            wave_factor: 0.0,
            wave_clamp: 0.0,
            max_velocity: 0.0,
            smudge_strength: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = DynamicPaintSurface::default();
        let _ = DynamicPaintCanvasSettings::default();
        let _ = DynamicPaintBrushSettings::default();
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(eDynamicPaint_CanvasFlags::MOD_DPAINT_BAKING.to_raw() as i64, 2);
        assert_eq!(eDynamicPaint_DispType::MOD_DPAINT_DISP_DISPLACE.to_raw() as i64, 0);
        assert_eq!(eDynamicPaint_DispType::MOD_DPAINT_DISP_DEPTH.to_raw() as i64, 1);
        assert_eq!(eDynamicPaint_RayDir::MOD_DPAINT_RAY_CANVAS.to_raw() as i64, 0);
        assert_eq!(eDynamicPaint_RayDir::MOD_DPAINT_RAY_BRUSH_AVG.to_raw() as i64, 1);
        assert_eq!(eDynamicPaint_RayDir::MOD_DPAINT_RAY_ZPLUS.to_raw() as i64, 2);
        assert_eq!(eDynamicPaint_InitColorType::MOD_DPAINT_INITIAL_NONE.to_raw() as i64, 0);
        assert_eq!(eDynamicPaint_InitColorType::MOD_DPAINT_INITIAL_COLOR.to_raw() as i64, 1);
        assert_eq!(eDynamicPaint_InitColorType::MOD_DPAINT_INITIAL_TEXTURE.to_raw() as i64, 2);
        assert_eq!(eDynamicPaint_InitColorType::MOD_DPAINT_INITIAL_VERTEXCOLOR.to_raw() as i64, 3);
        assert_eq!(eDynamicPaint_SurfaceType::MOD_DPAINT_SURFACE_T_PAINT.to_raw() as i64, 0);
        assert_eq!(eDynamicPaint_SurfaceType::MOD_DPAINT_SURFACE_T_DISPLACE.to_raw() as i64, 1);
        assert_eq!(eDynamicPaint_SurfaceType::MOD_DPAINT_SURFACE_T_WEIGHT.to_raw() as i64, 2);
        assert_eq!(eDynamicPaint_SurfaceType::MOD_DPAINT_SURFACE_T_WAVE.to_raw() as i64, 3);
        assert_eq!(eDynamicPaint_CollisionType::MOD_DPAINT_COL_VOLUME.to_raw() as i64, 0);
        assert_eq!(eDynamicPaint_CollisionType::MOD_DPAINT_COL_DIST.to_raw() as i64, 1);
        assert_eq!(eDynamicPaint_CollisionType::MOD_DPAINT_COL_VOLDIST.to_raw() as i64, 2);
        assert_eq!(eDynamicPaint_CollisionType::MOD_DPAINT_COL_PSYS.to_raw() as i64, 3);
        assert_eq!(eDynamicPaint_CollisionType::MOD_DPAINT_COL_POINT.to_raw() as i64, 4);
        assert_eq!(eDynamicPaint_EffectFlags::MOD_DPAINT_EFFECT_DO_SPREAD.to_raw() as i64, 1);
        assert_eq!(eDynamicPaint_EffectFlags::MOD_DPAINT_EFFECT_DO_DRIP.to_raw() as i64, 2);
        assert_eq!(eDynamicPaint_EffectFlags::MOD_DPAINT_EFFECT_DO_SHRINK.to_raw() as i64, 4);
        assert_eq!(eDynamicPaint_SurfaceFormat::MOD_DPAINT_SURFACE_F_PTEX.to_raw() as i64, 0);
        assert_eq!(eDynamicPaint_SurfaceFormat::MOD_DPAINT_SURFACE_F_VERTEX.to_raw() as i64, 1);
        assert_eq!(eDynamicPaint_SurfaceFormat::MOD_DPAINT_SURFACE_F_IMAGESEQ.to_raw() as i64, 2);
        assert_eq!(eDynamicPaint_BrushFlags::MOD_DPAINT_PART_RAD.to_raw() as i64, 1);
        assert_eq!(eDynamicPaint_BrushFlags::MOD_DPAINT_ABS_ALPHA.to_raw() as i64, 4);
        assert_eq!(eDynamicPaint_BrushFlags::MOD_DPAINT_ERASE.to_raw() as i64, 8);
        assert_eq!(eDynamicPaint_BrushFlags::MOD_DPAINT_RAMP_ALPHA.to_raw() as i64, 16);
        assert_eq!(eDynamicPaint_BrushFlags::MOD_DPAINT_PROX_PROJECT.to_raw() as i64, 32);
        assert_eq!(eDynamicPaint_BrushFlags::MOD_DPAINT_INVERSE_PROX.to_raw() as i64, 64);
        assert_eq!(eDynamicPaint_BrushFlags::MOD_DPAINT_NEGATE_VOLUME.to_raw() as i64, 128);
        assert_eq!(eDynamicPaint_BrushFlags::MOD_DPAINT_DO_SMUDGE.to_raw() as i64, 256);
        assert_eq!(eDynamicPaint_BrushFlags::MOD_DPAINT_VELOCITY_ALPHA.to_raw() as i64, 512);
        assert_eq!(eDynamicPaint_BrushFlags::MOD_DPAINT_VELOCITY_COLOR.to_raw() as i64, 1024);
        assert_eq!(eDynamicPaint_BrushFlags::MOD_DPAINT_VELOCITY_DEPTH.to_raw() as i64, 2048);
        assert_eq!(eDynamicPaint_ProximityFalloff::MOD_DPAINT_PRFALL_CONSTANT.to_raw() as i64, 0);
        assert_eq!(eDynamicPaint_ProximityFalloff::MOD_DPAINT_PRFALL_SMOOTH.to_raw() as i64, 1);
        assert_eq!(eDynamicPaint_ProximityFalloff::MOD_DPAINT_PRFALL_RAMP.to_raw() as i64, 2);
        assert_eq!(eDynamicPaint_SurfaceFlags::MOD_DPAINT_ACTIVE.to_raw() as i64, 1);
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
