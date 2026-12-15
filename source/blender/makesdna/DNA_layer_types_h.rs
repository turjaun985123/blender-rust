// Rust port of the DNA definitions in `source/blender/makesdna/DNA_layer_types.h`.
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_layer_types.h";
pub const ORIGINAL_LINES: usize = 316;
pub const STATUS: &str = "written-partial: embedded types defined in other headers represented as opaque zero-size stand-ins (layout of those members not reproduced): FreestyleConfig; C++ member functions not ported: ViewLayer::object_bases_array";

// Constants from preprocessor definitions in the original header.
pub const EEVEE_RENDER_PASS_MAX_BIT: i64 = (28) as i64;
pub const VIEW_LAYER_CRYPTOMATTE_ALL: i64 = ((VIEW_LAYER_CRYPTOMATTE_OBJECT.0 | VIEW_LAYER_CRYPTOMATTE_MATERIAL.0 | VIEW_LAYER_CRYPTOMATTE_ASSET.0)) as i64;

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Collection { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct FreestyleConfig { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct IDProperty { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Material { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Object { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SceneStats { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ViewLayerRuntime { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct World { pub _opaque: [usize; 0] }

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

/// DNA enumeration `eViewLayerEEVEEPassType` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eViewLayerEEVEEPassType(pub i32);
impl eViewLayerEEVEEPassType {
    pub const EEVEE_RENDER_PASS_COMBINED: Self = Self(((1 << 0)) as i32);
    pub const EEVEE_RENDER_PASS_DEPTH: Self = Self(((1 << 1)) as i32);
    pub const EEVEE_RENDER_PASS_MIST: Self = Self(((1 << 2)) as i32);
    pub const EEVEE_RENDER_PASS_NORMAL: Self = Self(((1 << 3)) as i32);
    pub const EEVEE_RENDER_PASS_DIFFUSE_LIGHT: Self = Self(((1 << 4)) as i32);
    pub const EEVEE_RENDER_PASS_DIFFUSE_COLOR: Self = Self(((1 << 5)) as i32);
    pub const EEVEE_RENDER_PASS_SPECULAR_LIGHT: Self = Self(((1 << 6)) as i32);
    pub const EEVEE_RENDER_PASS_SPECULAR_COLOR: Self = Self(((1 << 7)) as i32);
    pub const EEVEE_RENDER_PASS_UNUSED_8: Self = Self(((1 << 8)) as i32);
    pub const EEVEE_RENDER_PASS_VOLUME_LIGHT: Self = Self(((1 << 9)) as i32);
    pub const EEVEE_RENDER_PASS_EMIT: Self = Self(((1 << 10)) as i32);
    pub const EEVEE_RENDER_PASS_ENVIRONMENT: Self = Self(((1 << 11)) as i32);
    pub const EEVEE_RENDER_PASS_SHADOW: Self = Self(((1 << 12)) as i32);
    pub const EEVEE_RENDER_PASS_AO: Self = Self(((1 << 13)) as i32);
    pub const EEVEE_RENDER_PASS_UNUSED_14: Self = Self(((1 << 14)) as i32);
    pub const EEVEE_RENDER_PASS_AOV: Self = Self(((1 << 15)) as i32);
    pub const EEVEE_RENDER_PASS_CRYPTOMATTE: Self = Self(((1 << 16)) as i32);
    pub const EEVEE_RENDER_PASS_CRYPTOMATTE_OBJECT: Self = Self(((1 << 16)) as i32);
    pub const EEVEE_RENDER_PASS_CRYPTOMATTE_ASSET: Self = Self(((1 << 17)) as i32);
    pub const EEVEE_RENDER_PASS_CRYPTOMATTE_MATERIAL: Self = Self(((1 << 18)) as i32);
    pub const EEVEE_RENDER_PASS_VECTOR: Self = Self(((1 << 19)) as i32);
    pub const EEVEE_RENDER_PASS_TRANSPARENT: Self = Self(((1 << 20)) as i32);
    pub const EEVEE_RENDER_PASS_POSITION: Self = Self(((1 << 21)) as i32);
    pub const EEVEE_RENDER_PASS_DENOISING_DEPTH: Self = Self(((1 << 22)) as i32);
    pub const EEVEE_RENDER_PASS_DENOISING_NORMAL: Self = Self(((1 << 23)) as i32);
    pub const EEVEE_RENDER_PASS_DENOISING_ROUGHNESS: Self = Self(((1 << 24)) as i32);
    pub const EEVEE_RENDER_PASS_DENOISING_DIFFUSE_ALBEDO: Self = Self(((1 << 25)) as i32);
    pub const EEVEE_RENDER_PASS_DENOISING_SPECULAR_ALBEDO: Self = Self(((1 << 26)) as i32);
    pub const EEVEE_RENDER_PASS_TRANSMISSION_LIGHT: Self = Self(((1 << 27)) as i32);
    pub const EEVEE_RENDER_PASS_TRANSMISSION_COLOR: Self = Self(((1 << 28)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eViewLayerEEVEEPassType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eViewLayerEEVEEPassType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eViewLayerEEVEEPassType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eViewLayerEEVEEPassType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const EEVEE_RENDER_PASS_COMBINED: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_COMBINED;
pub const EEVEE_RENDER_PASS_DEPTH: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_DEPTH;
pub const EEVEE_RENDER_PASS_MIST: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_MIST;
pub const EEVEE_RENDER_PASS_NORMAL: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_NORMAL;
pub const EEVEE_RENDER_PASS_DIFFUSE_LIGHT: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_DIFFUSE_LIGHT;
pub const EEVEE_RENDER_PASS_DIFFUSE_COLOR: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_DIFFUSE_COLOR;
pub const EEVEE_RENDER_PASS_SPECULAR_LIGHT: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_SPECULAR_LIGHT;
pub const EEVEE_RENDER_PASS_SPECULAR_COLOR: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_SPECULAR_COLOR;
pub const EEVEE_RENDER_PASS_UNUSED_8: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_UNUSED_8;
pub const EEVEE_RENDER_PASS_VOLUME_LIGHT: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_VOLUME_LIGHT;
pub const EEVEE_RENDER_PASS_EMIT: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_EMIT;
pub const EEVEE_RENDER_PASS_ENVIRONMENT: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_ENVIRONMENT;
pub const EEVEE_RENDER_PASS_SHADOW: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_SHADOW;
pub const EEVEE_RENDER_PASS_AO: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_AO;
pub const EEVEE_RENDER_PASS_UNUSED_14: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_UNUSED_14;
pub const EEVEE_RENDER_PASS_AOV: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_AOV;
pub const EEVEE_RENDER_PASS_CRYPTOMATTE: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_CRYPTOMATTE;
pub const EEVEE_RENDER_PASS_CRYPTOMATTE_OBJECT: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_CRYPTOMATTE_OBJECT;
pub const EEVEE_RENDER_PASS_CRYPTOMATTE_ASSET: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_CRYPTOMATTE_ASSET;
pub const EEVEE_RENDER_PASS_CRYPTOMATTE_MATERIAL: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_CRYPTOMATTE_MATERIAL;
pub const EEVEE_RENDER_PASS_VECTOR: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_VECTOR;
pub const EEVEE_RENDER_PASS_TRANSPARENT: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_TRANSPARENT;
pub const EEVEE_RENDER_PASS_POSITION: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_POSITION;
pub const EEVEE_RENDER_PASS_DENOISING_DEPTH: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_DENOISING_DEPTH;
pub const EEVEE_RENDER_PASS_DENOISING_NORMAL: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_DENOISING_NORMAL;
pub const EEVEE_RENDER_PASS_DENOISING_ROUGHNESS: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_DENOISING_ROUGHNESS;
pub const EEVEE_RENDER_PASS_DENOISING_DIFFUSE_ALBEDO: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_DENOISING_DIFFUSE_ALBEDO;
pub const EEVEE_RENDER_PASS_DENOISING_SPECULAR_ALBEDO: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_DENOISING_SPECULAR_ALBEDO;
pub const EEVEE_RENDER_PASS_TRANSMISSION_LIGHT: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_TRANSMISSION_LIGHT;
pub const EEVEE_RENDER_PASS_TRANSMISSION_COLOR: eViewLayerEEVEEPassType = eViewLayerEEVEEPassType::EEVEE_RENDER_PASS_TRANSMISSION_COLOR;

/// DNA enumeration `eViewLayerEEVEEDenoisingPassFlag` (underlying `u32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eViewLayerEEVEEDenoisingPassFlag(pub u32);
impl eViewLayerEEVEEDenoisingPassFlag {
    pub const EEVEE_DENOISING_PASS_STORE: Self = Self(((1 << 0)) as u32);
    pub const EEVEE_DENOISING_PASS_USE_ALBEDO_ROUGHNESS_WEIGHTING: Self = Self(((1 << 1)) as u32);
    pub const fn from_raw(raw: u32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> u32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eViewLayerEEVEEDenoisingPassFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eViewLayerEEVEEDenoisingPassFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eViewLayerEEVEEDenoisingPassFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eViewLayerEEVEEDenoisingPassFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const EEVEE_DENOISING_PASS_STORE: eViewLayerEEVEEDenoisingPassFlag = eViewLayerEEVEEDenoisingPassFlag::EEVEE_DENOISING_PASS_STORE;
pub const EEVEE_DENOISING_PASS_USE_ALBEDO_ROUGHNESS_WEIGHTING: eViewLayerEEVEEDenoisingPassFlag = eViewLayerEEVEEDenoisingPassFlag::EEVEE_DENOISING_PASS_USE_ALBEDO_ROUGHNESS_WEIGHTING;

/// DNA enumeration `eViewLayerGreasePencilFlags` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eViewLayerGreasePencilFlags(pub i32);
impl eViewLayerGreasePencilFlags {
    pub const GREASE_PENCIL_AS_SEPARATE_PASS: Self = Self(((1 << 0)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eViewLayerGreasePencilFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eViewLayerGreasePencilFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eViewLayerGreasePencilFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eViewLayerGreasePencilFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const GREASE_PENCIL_AS_SEPARATE_PASS: eViewLayerGreasePencilFlags = eViewLayerGreasePencilFlags::GREASE_PENCIL_AS_SEPARATE_PASS;

/// DNA enumeration `eViewLayerAOVType` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eViewLayerAOVType(pub i32);
impl eViewLayerAOVType {
    pub const AOV_TYPE_VALUE: Self = Self((0) as i32);
    pub const AOV_TYPE_COLOR: Self = Self((1) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eViewLayerAOVType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eViewLayerAOVType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eViewLayerAOVType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eViewLayerAOVType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const AOV_TYPE_VALUE: eViewLayerAOVType = eViewLayerAOVType::AOV_TYPE_VALUE;
pub const AOV_TYPE_COLOR: eViewLayerAOVType = eViewLayerAOVType::AOV_TYPE_COLOR;

/// DNA enumeration `eViewLayerAOVFlag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eViewLayerAOVFlag(pub i32);
impl eViewLayerAOVFlag {
    pub const AOV_CONFLICT: Self = Self(((1 << 0)) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eViewLayerAOVFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eViewLayerAOVFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eViewLayerAOVFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eViewLayerAOVFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const AOV_CONFLICT: eViewLayerAOVFlag = eViewLayerAOVFlag::AOV_CONFLICT;

/// DNA enumeration `eViewLayerCryptomatteFlags` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eViewLayerCryptomatteFlags(pub i16);
impl eViewLayerCryptomatteFlags {
    pub const VIEW_LAYER_CRYPTOMATTE_OBJECT: Self = Self(((1 << 0)) as i16);
    pub const VIEW_LAYER_CRYPTOMATTE_MATERIAL: Self = Self(((1 << 1)) as i16);
    pub const VIEW_LAYER_CRYPTOMATTE_ASSET: Self = Self(((1 << 2)) as i16);
    pub const VIEW_LAYER_CRYPTOMATTE_ACCURATE: Self = Self(((1 << 3)) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eViewLayerCryptomatteFlags { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eViewLayerCryptomatteFlags { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eViewLayerCryptomatteFlags { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eViewLayerCryptomatteFlags { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const VIEW_LAYER_CRYPTOMATTE_OBJECT: eViewLayerCryptomatteFlags = eViewLayerCryptomatteFlags::VIEW_LAYER_CRYPTOMATTE_OBJECT;
pub const VIEW_LAYER_CRYPTOMATTE_MATERIAL: eViewLayerCryptomatteFlags = eViewLayerCryptomatteFlags::VIEW_LAYER_CRYPTOMATTE_MATERIAL;
pub const VIEW_LAYER_CRYPTOMATTE_ASSET: eViewLayerCryptomatteFlags = eViewLayerCryptomatteFlags::VIEW_LAYER_CRYPTOMATTE_ASSET;
pub const VIEW_LAYER_CRYPTOMATTE_ACCURATE: eViewLayerCryptomatteFlags = eViewLayerCryptomatteFlags::VIEW_LAYER_CRYPTOMATTE_ACCURATE;

/// DNA enumeration `eBase_Flag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eBase_Flag(pub i16);
impl eBase_Flag {
    pub const BASE_SELECTED: Self = Self(((1 << 0)) as i16);
    pub const BASE_HIDDEN: Self = Self(((1 << 8)) as i16);
    pub const BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT: Self = Self(((1 << 1)) as i16);
    pub const BASE_SELECTABLE: Self = Self(((1 << 2)) as i16);
    pub const BASE_FROM_DUPLI: Self = Self(((1 << 3)) as i16);
    pub const BASE_ENABLED_AND_VISIBLE_IN_DEFAULT_VIEWPORT: Self = Self(((1 << 4)) as i16);
    pub const BASE_FROM_SET: Self = Self(((1 << 5)) as i16);
    pub const BASE_ENABLED_VIEWPORT: Self = Self(((1 << 6)) as i16);
    pub const BASE_ENABLED_RENDER: Self = Self(((1 << 7)) as i16);
    pub const BASE_HOLDOUT: Self = Self(((1 << 10)) as i16);
    pub const BASE_INDIRECT_ONLY: Self = Self(((1 << 11)) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eBase_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eBase_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eBase_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eBase_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const BASE_SELECTED: eBase_Flag = eBase_Flag::BASE_SELECTED;
pub const BASE_HIDDEN: eBase_Flag = eBase_Flag::BASE_HIDDEN;
pub const BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT: eBase_Flag = eBase_Flag::BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT;
pub const BASE_SELECTABLE: eBase_Flag = eBase_Flag::BASE_SELECTABLE;
pub const BASE_FROM_DUPLI: eBase_Flag = eBase_Flag::BASE_FROM_DUPLI;
pub const BASE_ENABLED_AND_VISIBLE_IN_DEFAULT_VIEWPORT: eBase_Flag = eBase_Flag::BASE_ENABLED_AND_VISIBLE_IN_DEFAULT_VIEWPORT;
pub const BASE_FROM_SET: eBase_Flag = eBase_Flag::BASE_FROM_SET;
pub const BASE_ENABLED_VIEWPORT: eBase_Flag = eBase_Flag::BASE_ENABLED_VIEWPORT;
pub const BASE_ENABLED_RENDER: eBase_Flag = eBase_Flag::BASE_ENABLED_RENDER;
pub const BASE_HOLDOUT: eBase_Flag = eBase_Flag::BASE_HOLDOUT;
pub const BASE_INDIRECT_ONLY: eBase_Flag = eBase_Flag::BASE_INDIRECT_ONLY;

/// DNA enumeration `eLayerCollection_Flag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLayerCollection_Flag(pub i16);
impl eLayerCollection_Flag {
    pub const LAYER_COLLECTION_EXCLUDE: Self = Self(((1 << 4)) as i16);
    pub const LAYER_COLLECTION_HOLDOUT: Self = Self(((1 << 5)) as i16);
    pub const LAYER_COLLECTION_INDIRECT_ONLY: Self = Self(((1 << 6)) as i16);
    pub const LAYER_COLLECTION_HIDE: Self = Self(((1 << 7)) as i16);
    pub const LAYER_COLLECTION_PREVIOUSLY_EXCLUDED: Self = Self(((1 << 8)) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLayerCollection_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLayerCollection_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLayerCollection_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLayerCollection_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LAYER_COLLECTION_EXCLUDE: eLayerCollection_Flag = eLayerCollection_Flag::LAYER_COLLECTION_EXCLUDE;
pub const LAYER_COLLECTION_HOLDOUT: eLayerCollection_Flag = eLayerCollection_Flag::LAYER_COLLECTION_HOLDOUT;
pub const LAYER_COLLECTION_INDIRECT_ONLY: eLayerCollection_Flag = eLayerCollection_Flag::LAYER_COLLECTION_INDIRECT_ONLY;
pub const LAYER_COLLECTION_HIDE: eLayerCollection_Flag = eLayerCollection_Flag::LAYER_COLLECTION_HIDE;
pub const LAYER_COLLECTION_PREVIOUSLY_EXCLUDED: eLayerCollection_Flag = eLayerCollection_Flag::LAYER_COLLECTION_PREVIOUSLY_EXCLUDED;

/// DNA enumeration `eLayerCollection_RuntimeFlag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLayerCollection_RuntimeFlag(pub i16);
impl eLayerCollection_RuntimeFlag {
    pub const LAYER_COLLECTION_HAS_OBJECTS: Self = Self(((1 << 0)) as i16);
    pub const LAYER_COLLECTION_HIDE_VIEWPORT: Self = Self(((1 << 2)) as i16);
    pub const LAYER_COLLECTION_VISIBLE_VIEW_LAYER: Self = Self(((1 << 4)) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLayerCollection_RuntimeFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLayerCollection_RuntimeFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLayerCollection_RuntimeFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLayerCollection_RuntimeFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LAYER_COLLECTION_HAS_OBJECTS: eLayerCollection_RuntimeFlag = eLayerCollection_RuntimeFlag::LAYER_COLLECTION_HAS_OBJECTS;
pub const LAYER_COLLECTION_HIDE_VIEWPORT: eLayerCollection_RuntimeFlag = eLayerCollection_RuntimeFlag::LAYER_COLLECTION_HIDE_VIEWPORT;
pub const LAYER_COLLECTION_VISIBLE_VIEW_LAYER: eLayerCollection_RuntimeFlag = eLayerCollection_RuntimeFlag::LAYER_COLLECTION_VISIBLE_VIEW_LAYER;

/// DNA enumeration `eViewLayer_Flag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eViewLayer_Flag(pub i16);
impl eViewLayer_Flag {
    pub const VIEW_LAYER_RENDER: Self = Self(((1 << 0)) as i16);
    pub const VIEW_LAYER_FREESTYLE: Self = Self(((1 << 2)) as i16);
    pub const VIEW_LAYER_OUT_OF_SYNC: Self = Self(((1 << 3)) as i16);
    pub const VIEW_LAYER_HAS_EXPORT_COLLECTIONS: Self = Self(((1 << 4)) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eViewLayer_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eViewLayer_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eViewLayer_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eViewLayer_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const VIEW_LAYER_RENDER: eViewLayer_Flag = eViewLayer_Flag::VIEW_LAYER_RENDER;
pub const VIEW_LAYER_FREESTYLE: eViewLayer_Flag = eViewLayer_Flag::VIEW_LAYER_FREESTYLE;
pub const VIEW_LAYER_OUT_OF_SYNC: eViewLayer_Flag = eViewLayer_Flag::VIEW_LAYER_OUT_OF_SYNC;
pub const VIEW_LAYER_HAS_EXPORT_COLLECTIONS: eViewLayer_Flag = eViewLayer_Flag::VIEW_LAYER_HAS_EXPORT_COLLECTIONS;

/// DNA enumeration `eSceneLayer_Flag` (underlying `i32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eSceneLayer_Flag(pub i32);
impl eSceneLayer_Flag {
    pub const SCE_LAY_SOLID: Self = Self((1 << 0) as i32);
    pub const SCE_LAY_UNUSED_1: Self = Self((1 << 1) as i32);
    pub const SCE_LAY_UNUSED_2: Self = Self((1 << 2) as i32);
    pub const SCE_LAY_UNUSED_3: Self = Self((1 << 3) as i32);
    pub const SCE_LAY_SKY: Self = Self((1 << 4) as i32);
    pub const SCE_LAY_STRAND: Self = Self((1 << 5) as i32);
    pub const SCE_LAY_FRS: Self = Self((1 << 6) as i32);
    pub const SCE_LAY_AO: Self = Self((1 << 7) as i32);
    pub const SCE_LAY_VOLUMES: Self = Self((1 << 8) as i32);
    pub const SCE_LAY_MOTION_BLUR: Self = Self((1 << 9) as i32);
    pub const SCE_LAY_GREASE_PENCIL: Self = Self((1 << 10) as i32);
    pub const SCE_LAY_FLAG_DEFAULT: Self = Self((((1 << 15) - 1)) as i32);
    pub const SCE_LAY_UNUSED_4: Self = Self((1 << 15) as i32);
    pub const SCE_LAY_UNUSED_5: Self = Self((1 << 16) as i32);
    pub const SCE_LAY_DISABLE: Self = Self((1 << 17) as i32);
    pub const SCE_LAY_UNUSED_6: Self = Self((1 << 18) as i32);
    pub const SCE_LAY_UNUSED_7: Self = Self((1 << 19) as i32);
    pub const fn from_raw(raw: i32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eSceneLayer_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eSceneLayer_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eSceneLayer_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eSceneLayer_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const SCE_LAY_SOLID: eSceneLayer_Flag = eSceneLayer_Flag::SCE_LAY_SOLID;
pub const SCE_LAY_UNUSED_1: eSceneLayer_Flag = eSceneLayer_Flag::SCE_LAY_UNUSED_1;
pub const SCE_LAY_UNUSED_2: eSceneLayer_Flag = eSceneLayer_Flag::SCE_LAY_UNUSED_2;
pub const SCE_LAY_UNUSED_3: eSceneLayer_Flag = eSceneLayer_Flag::SCE_LAY_UNUSED_3;
pub const SCE_LAY_SKY: eSceneLayer_Flag = eSceneLayer_Flag::SCE_LAY_SKY;
pub const SCE_LAY_STRAND: eSceneLayer_Flag = eSceneLayer_Flag::SCE_LAY_STRAND;
pub const SCE_LAY_FRS: eSceneLayer_Flag = eSceneLayer_Flag::SCE_LAY_FRS;
pub const SCE_LAY_AO: eSceneLayer_Flag = eSceneLayer_Flag::SCE_LAY_AO;
pub const SCE_LAY_VOLUMES: eSceneLayer_Flag = eSceneLayer_Flag::SCE_LAY_VOLUMES;
pub const SCE_LAY_MOTION_BLUR: eSceneLayer_Flag = eSceneLayer_Flag::SCE_LAY_MOTION_BLUR;
pub const SCE_LAY_GREASE_PENCIL: eSceneLayer_Flag = eSceneLayer_Flag::SCE_LAY_GREASE_PENCIL;
pub const SCE_LAY_FLAG_DEFAULT: eSceneLayer_Flag = eSceneLayer_Flag::SCE_LAY_FLAG_DEFAULT;
pub const SCE_LAY_UNUSED_4: eSceneLayer_Flag = eSceneLayer_Flag::SCE_LAY_UNUSED_4;
pub const SCE_LAY_UNUSED_5: eSceneLayer_Flag = eSceneLayer_Flag::SCE_LAY_UNUSED_5;
pub const SCE_LAY_DISABLE: eSceneLayer_Flag = eSceneLayer_Flag::SCE_LAY_DISABLE;
pub const SCE_LAY_UNUSED_6: eSceneLayer_Flag = eSceneLayer_Flag::SCE_LAY_UNUSED_6;
pub const SCE_LAY_UNUSED_7: eSceneLayer_Flag = eSceneLayer_Flag::SCE_LAY_UNUSED_7;

/// DNA enumeration `eScenePassType` (underlying `u32`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eScenePassType(pub u32);
impl eScenePassType {
    pub const SCE_PASS_COMBINED: Self = Self(((1 << 0)) as u32);
    pub const SCE_PASS_DEPTH: Self = Self(((1 << 1)) as u32);
    pub const SCE_PASS_UNUSED_1: Self = Self(((1 << 2)) as u32);
    pub const SCE_PASS_UNUSED_2: Self = Self(((1 << 3)) as u32);
    pub const SCE_PASS_UNUSED_3: Self = Self(((1 << 4)) as u32);
    pub const SCE_PASS_SHADOW: Self = Self(((1 << 5)) as u32);
    pub const SCE_PASS_AO: Self = Self(((1 << 6)) as u32);
    pub const SCE_PASS_POSITION: Self = Self(((1 << 7)) as u32);
    pub const SCE_PASS_NORMAL: Self = Self(((1 << 8)) as u32);
    pub const SCE_PASS_VECTOR: Self = Self(((1 << 9)) as u32);
    pub const SCE_PASS_UNUSED_5: Self = Self(((1 << 10)) as u32);
    pub const SCE_PASS_INDEXOB: Self = Self(((1 << 11)) as u32);
    pub const SCE_PASS_UV: Self = Self(((1 << 12)) as u32);
    pub const SCE_PASS_UNUSED_6: Self = Self(((1 << 13)) as u32);
    pub const SCE_PASS_MIST: Self = Self(((1 << 14)) as u32);
    pub const SCE_PASS_UNUSED_7: Self = Self(((1 << 15)) as u32);
    pub const SCE_PASS_EMIT: Self = Self(((1 << 16)) as u32);
    pub const SCE_PASS_ENVIRONMENT: Self = Self(((1 << 17)) as u32);
    pub const SCE_PASS_INDEXMA: Self = Self(((1 << 18)) as u32);
    pub const SCE_PASS_DIFFUSE_DIRECT: Self = Self(((1 << 19)) as u32);
    pub const SCE_PASS_DIFFUSE_INDIRECT: Self = Self(((1 << 20)) as u32);
    pub const SCE_PASS_DIFFUSE_COLOR: Self = Self(((1 << 21)) as u32);
    pub const SCE_PASS_GLOSSY_DIRECT: Self = Self(((1 << 22)) as u32);
    pub const SCE_PASS_GLOSSY_INDIRECT: Self = Self(((1 << 23)) as u32);
    pub const SCE_PASS_GLOSSY_COLOR: Self = Self(((1 << 24)) as u32);
    pub const SCE_PASS_TRANSM_DIRECT: Self = Self(((1 << 25)) as u32);
    pub const SCE_PASS_TRANSM_INDIRECT: Self = Self(((1 << 26)) as u32);
    pub const SCE_PASS_TRANSM_COLOR: Self = Self(((1 << 27)) as u32);
    pub const SCE_PASS_SUBSURFACE_DIRECT: Self = Self(((1 << 28)) as u32);
    pub const SCE_PASS_SUBSURFACE_INDIRECT: Self = Self(((1 << 29)) as u32);
    pub const SCE_PASS_SUBSURFACE_COLOR: Self = Self(((1 << 30)) as u32);
    pub const SCE_PASS_ROUGHNESS: Self = Self(1u32 << 31);
    pub const fn from_raw(raw: u32) -> Self { Self(raw) }
    pub const fn to_raw(self) -> u32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eScenePassType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eScenePassType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eScenePassType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eScenePassType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const SCE_PASS_COMBINED: eScenePassType = eScenePassType::SCE_PASS_COMBINED;
pub const SCE_PASS_DEPTH: eScenePassType = eScenePassType::SCE_PASS_DEPTH;
pub const SCE_PASS_UNUSED_1: eScenePassType = eScenePassType::SCE_PASS_UNUSED_1;
pub const SCE_PASS_UNUSED_2: eScenePassType = eScenePassType::SCE_PASS_UNUSED_2;
pub const SCE_PASS_UNUSED_3: eScenePassType = eScenePassType::SCE_PASS_UNUSED_3;
pub const SCE_PASS_SHADOW: eScenePassType = eScenePassType::SCE_PASS_SHADOW;
pub const SCE_PASS_AO: eScenePassType = eScenePassType::SCE_PASS_AO;
pub const SCE_PASS_POSITION: eScenePassType = eScenePassType::SCE_PASS_POSITION;
pub const SCE_PASS_NORMAL: eScenePassType = eScenePassType::SCE_PASS_NORMAL;
pub const SCE_PASS_VECTOR: eScenePassType = eScenePassType::SCE_PASS_VECTOR;
pub const SCE_PASS_UNUSED_5: eScenePassType = eScenePassType::SCE_PASS_UNUSED_5;
pub const SCE_PASS_INDEXOB: eScenePassType = eScenePassType::SCE_PASS_INDEXOB;
pub const SCE_PASS_UV: eScenePassType = eScenePassType::SCE_PASS_UV;
pub const SCE_PASS_UNUSED_6: eScenePassType = eScenePassType::SCE_PASS_UNUSED_6;
pub const SCE_PASS_MIST: eScenePassType = eScenePassType::SCE_PASS_MIST;
pub const SCE_PASS_UNUSED_7: eScenePassType = eScenePassType::SCE_PASS_UNUSED_7;
pub const SCE_PASS_EMIT: eScenePassType = eScenePassType::SCE_PASS_EMIT;
pub const SCE_PASS_ENVIRONMENT: eScenePassType = eScenePassType::SCE_PASS_ENVIRONMENT;
pub const SCE_PASS_INDEXMA: eScenePassType = eScenePassType::SCE_PASS_INDEXMA;
pub const SCE_PASS_DIFFUSE_DIRECT: eScenePassType = eScenePassType::SCE_PASS_DIFFUSE_DIRECT;
pub const SCE_PASS_DIFFUSE_INDIRECT: eScenePassType = eScenePassType::SCE_PASS_DIFFUSE_INDIRECT;
pub const SCE_PASS_DIFFUSE_COLOR: eScenePassType = eScenePassType::SCE_PASS_DIFFUSE_COLOR;
pub const SCE_PASS_GLOSSY_DIRECT: eScenePassType = eScenePassType::SCE_PASS_GLOSSY_DIRECT;
pub const SCE_PASS_GLOSSY_INDIRECT: eScenePassType = eScenePassType::SCE_PASS_GLOSSY_INDIRECT;
pub const SCE_PASS_GLOSSY_COLOR: eScenePassType = eScenePassType::SCE_PASS_GLOSSY_COLOR;
pub const SCE_PASS_TRANSM_DIRECT: eScenePassType = eScenePassType::SCE_PASS_TRANSM_DIRECT;
pub const SCE_PASS_TRANSM_INDIRECT: eScenePassType = eScenePassType::SCE_PASS_TRANSM_INDIRECT;
pub const SCE_PASS_TRANSM_COLOR: eScenePassType = eScenePassType::SCE_PASS_TRANSM_COLOR;
pub const SCE_PASS_SUBSURFACE_DIRECT: eScenePassType = eScenePassType::SCE_PASS_SUBSURFACE_DIRECT;
pub const SCE_PASS_SUBSURFACE_INDIRECT: eScenePassType = eScenePassType::SCE_PASS_SUBSURFACE_INDIRECT;
pub const SCE_PASS_SUBSURFACE_COLOR: eScenePassType = eScenePassType::SCE_PASS_SUBSURFACE_COLOR;
pub const SCE_PASS_ROUGHNESS: eScenePassType = eScenePassType::SCE_PASS_ROUGHNESS;

/// DNA struct `Base`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Base {
    pub next: *mut Base,
    pub prev: *mut Base,
    pub object: *mut Object,
    pub base_orig: *mut Base,
    pub lay: u32,
    pub flag: eBase_Flag,
    pub flag_from_collection: eBase_Flag,
    pub flag_legacy: i16,
    pub local_view_bits: u16,
    pub local_collections_bits: u16,
    pub _pad1: [i8; 2],
}
impl Default for Base {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            object: core::ptr::null_mut(),
            base_orig: core::ptr::null_mut(),
            lay: 0,
            flag: Default::default(),
            flag_from_collection: Default::default(),
            flag_legacy: 0,
            local_view_bits: 0,
            local_collections_bits: 0,
            _pad1: [0; 2],
        }
    }
}

/// DNA struct `LayerCollection`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Copy)]
pub struct LayerCollection {
    pub next: *mut LayerCollection,
    pub prev: *mut LayerCollection,
    pub collection: *mut Collection,
    pub _pad1: *mut core::ffi::c_void,
    pub flag: eLayerCollection_Flag,
    pub runtime_flag: eLayerCollection_RuntimeFlag,
    pub _pad: [i8; 4],
    pub layer_collections: ListBaseT<LayerCollection>,
    pub local_collections_bits: u16,
    pub _pad2: [i16; 3],
}
impl Default for LayerCollection {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            collection: core::ptr::null_mut(),
            _pad1: core::ptr::null_mut(),
            flag: Default::default(),
            runtime_flag: Default::default(),
            _pad: [0; 4],
            layer_collections: Default::default(),
            local_collections_bits: 0,
            _pad2: [0; 3],
        }
    }
}

/// DNA struct `ViewLayerEEVEE`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewLayerEEVEE {
    pub render_passes: eViewLayerEEVEEPassType,
    pub ambient_occlusion_distance: f32,
    pub denoising_pass_flags: i32,
    pub _pad: [i8; 4],
}
impl Default for ViewLayerEEVEE {
    fn default() -> Self {
        Self {
            render_passes: Default::default(),
            ambient_occlusion_distance: 10.0f32,
            denoising_pass_flags: EEVEE_DENOISING_PASS_USE_ALBEDO_ROUGHNESS_WEIGHTING.0 as i32,
            _pad: [0; 4],
        }
    }
}

/// DNA struct `ViewLayerAOV`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewLayerAOV {
    pub next: *mut ViewLayerAOV,
    pub prev: *mut ViewLayerAOV,
    pub name: [i8; 64],
    pub flag: eViewLayerAOVFlag,
    pub r#type: eViewLayerAOVType,
}
impl Default for ViewLayerAOV {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            name: [0; 64],
            flag: Default::default(),
            r#type: eViewLayerAOVType::AOV_TYPE_VALUE,
        }
    }
}

/// DNA struct `ViewLayerLightgroup`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewLayerLightgroup {
    pub next: *mut ViewLayerLightgroup,
    pub prev: *mut ViewLayerLightgroup,
    pub name: [i8; 64],
}
impl Default for ViewLayerLightgroup {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            name: [0; 64],
        }
    }
}

/// DNA struct `LightgroupMembership`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightgroupMembership {
    pub name: [i8; 64],
}
impl Default for LightgroupMembership {
    fn default() -> Self {
        Self {
            name: [0; 64],
        }
    }
}

/// DNA struct `ViewLayer`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewLayer {
    pub next: *mut ViewLayer,
    pub prev: *mut ViewLayer,
    pub name: [i8; 64],
    pub flag: eViewLayer_Flag,
    pub _pad: [i8; 6],
    pub object_bases: ListBaseT<Base>,
    pub stats: *mut SceneStats,
    pub basact: *mut Base,
    pub layer_collections: ListBaseT<LayerCollection>,
    pub active_collection: *mut LayerCollection,
    pub layflag: i32,
    pub passflag: i32,
    pub pass_alpha_threshold: f32,
    pub cryptomatte_flag: eViewLayerCryptomatteFlags,
    pub cryptomatte_levels: i16,
    pub grease_pencil_flags: eViewLayerGreasePencilFlags,
    pub samples: i32,
    pub mat_override: *mut Material,
    pub world_override: *mut World,
    pub id_properties: *mut IDProperty,
    pub system_properties: *mut IDProperty,
    pub freestyle_config: FreestyleConfig,
    pub eevee: ViewLayerEEVEE,
    pub aovs: ListBaseT<ViewLayerAOV>,
    pub active_aov: *mut ViewLayerAOV,
    pub lightgroups: ListBaseT<ViewLayerLightgroup>,
    pub active_lightgroup: *mut ViewLayerLightgroup,
    pub runtime: *mut ViewLayerRuntime,
}
impl Default for ViewLayer {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            name: [0; 64],
            flag: eViewLayer_Flag((VIEW_LAYER_RENDER.0 | VIEW_LAYER_FREESTYLE.0) as i16),
            _pad: [0; 6],
            object_bases: Default::default(),
            stats: core::ptr::null_mut(),
            basact: core::ptr::null_mut(),
            layer_collections: Default::default(),
            active_collection: core::ptr::null_mut(),
            layflag: SCE_LAY_FLAG_DEFAULT.0,
            passflag: SCE_PASS_COMBINED.0 as i32,
            pass_alpha_threshold: 0.5f32,
            cryptomatte_flag: eViewLayerCryptomatteFlags::VIEW_LAYER_CRYPTOMATTE_ACCURATE,
            cryptomatte_levels: 6,
            grease_pencil_flags: Default::default(),
            samples: 0,
            mat_override: core::ptr::null_mut(),
            world_override: core::ptr::null_mut(),
            id_properties: core::ptr::null_mut(),
            system_properties: core::ptr::null_mut(),
            freestyle_config: Default::default(),
            eevee: Default::default(),
            aovs: Default::default(),
            active_aov: core::ptr::null_mut(),
            lightgroups: Default::default(),
            active_lightgroup: core::ptr::null_mut(),
            runtime: core::ptr::null_mut(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = Base::default();
        let _ = LayerCollection::default();
        let _ = ViewLayerEEVEE::default();
        let _ = ViewLayerAOV::default();
        let _ = ViewLayerLightgroup::default();
        let _ = LightgroupMembership::default();
        let _ = ViewLayer::default();
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(eLayerCollection_RuntimeFlag::LAYER_COLLECTION_HAS_OBJECTS.to_raw() as i64, 1);
        assert_eq!(eLayerCollection_RuntimeFlag::LAYER_COLLECTION_HIDE_VIEWPORT.to_raw() as i64, 4);
        assert_eq!(eLayerCollection_RuntimeFlag::LAYER_COLLECTION_VISIBLE_VIEW_LAYER.to_raw() as i64, 16);
        assert_eq!(eViewLayerCryptomatteFlags::VIEW_LAYER_CRYPTOMATTE_OBJECT.to_raw() as i64, 1);
        assert_eq!(eViewLayerCryptomatteFlags::VIEW_LAYER_CRYPTOMATTE_MATERIAL.to_raw() as i64, 2);
        assert_eq!(eViewLayerCryptomatteFlags::VIEW_LAYER_CRYPTOMATTE_ASSET.to_raw() as i64, 4);
        assert_eq!(eViewLayerCryptomatteFlags::VIEW_LAYER_CRYPTOMATTE_ACCURATE.to_raw() as i64, 8);
        assert_eq!(eScenePassType::SCE_PASS_COMBINED.to_raw() as i64, 1);
        assert_eq!(eScenePassType::SCE_PASS_DEPTH.to_raw() as i64, 2);
        assert_eq!(eScenePassType::SCE_PASS_UNUSED_1.to_raw() as i64, 4);
        assert_eq!(eScenePassType::SCE_PASS_UNUSED_2.to_raw() as i64, 8);
        assert_eq!(eScenePassType::SCE_PASS_UNUSED_3.to_raw() as i64, 16);
        assert_eq!(eScenePassType::SCE_PASS_SHADOW.to_raw() as i64, 32);
        assert_eq!(eScenePassType::SCE_PASS_AO.to_raw() as i64, 64);
        assert_eq!(eScenePassType::SCE_PASS_POSITION.to_raw() as i64, 128);
        assert_eq!(eScenePassType::SCE_PASS_NORMAL.to_raw() as i64, 256);
        assert_eq!(eScenePassType::SCE_PASS_VECTOR.to_raw() as i64, 512);
        assert_eq!(eScenePassType::SCE_PASS_UNUSED_5.to_raw() as i64, 1024);
        assert_eq!(eScenePassType::SCE_PASS_INDEXOB.to_raw() as i64, 2048);
        assert_eq!(eScenePassType::SCE_PASS_UV.to_raw() as i64, 4096);
        assert_eq!(eScenePassType::SCE_PASS_UNUSED_6.to_raw() as i64, 8192);
        assert_eq!(eScenePassType::SCE_PASS_MIST.to_raw() as i64, 16384);
        assert_eq!(eScenePassType::SCE_PASS_UNUSED_7.to_raw() as i64, 32768);
        assert_eq!(eScenePassType::SCE_PASS_EMIT.to_raw() as i64, 65536);
        assert_eq!(eScenePassType::SCE_PASS_ENVIRONMENT.to_raw() as i64, 131072);
        assert_eq!(eScenePassType::SCE_PASS_INDEXMA.to_raw() as i64, 262144);
        assert_eq!(eScenePassType::SCE_PASS_DIFFUSE_DIRECT.to_raw() as i64, 524288);
        assert_eq!(eScenePassType::SCE_PASS_DIFFUSE_INDIRECT.to_raw() as i64, 1048576);
        assert_eq!(eScenePassType::SCE_PASS_DIFFUSE_COLOR.to_raw() as i64, 2097152);
        assert_eq!(eScenePassType::SCE_PASS_GLOSSY_DIRECT.to_raw() as i64, 4194304);
        assert_eq!(eScenePassType::SCE_PASS_GLOSSY_INDIRECT.to_raw() as i64, 8388608);
        assert_eq!(eScenePassType::SCE_PASS_GLOSSY_COLOR.to_raw() as i64, 16777216);
        assert_eq!(eScenePassType::SCE_PASS_TRANSM_DIRECT.to_raw() as i64, 33554432);
        assert_eq!(eScenePassType::SCE_PASS_TRANSM_INDIRECT.to_raw() as i64, 67108864);
        assert_eq!(eScenePassType::SCE_PASS_TRANSM_COLOR.to_raw() as i64, 134217728);
        assert_eq!(eScenePassType::SCE_PASS_SUBSURFACE_DIRECT.to_raw() as i64, 268435456);
        assert_eq!(eScenePassType::SCE_PASS_SUBSURFACE_INDIRECT.to_raw() as i64, 536870912);
        assert_eq!(eScenePassType::SCE_PASS_SUBSURFACE_COLOR.to_raw() as i64, 1073741824);
        assert_eq!(eScenePassType::SCE_PASS_ROUGHNESS.to_raw() as i64, 2147483648);
        assert_eq!(eViewLayerAOVType::AOV_TYPE_VALUE.to_raw() as i64, 0);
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
impl Clone for LayerCollection {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), collection: self.collection.clone(), _pad1: self._pad1, flag: self.flag.clone(), runtime_flag: self.runtime_flag.clone(), _pad: self._pad.clone(), layer_collections: self.layer_collections.clone(), local_collections_bits: self.local_collections_bits.clone(), _pad2: self._pad2.clone() }
    }
}
impl PartialEq for LayerCollection {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.collection == other.collection && self._pad1 == other._pad1 && self.flag == other.flag && self.runtime_flag == other.runtime_flag && self._pad == other._pad && self.layer_collections == other.layer_collections && self.local_collections_bits == other.local_collections_bits && self._pad2 == other._pad2
    }
}
