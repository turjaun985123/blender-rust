// Rust port of Blender's `source/blender/makesdna/DNA_pointcache_types.h` (DNA data definitions).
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
pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_pointcache_types.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 175;

/// Conversion status of this file.
pub const STATUS: &str = "written";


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

/// Opaque neighbour type (runtime/forward-declared type); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct PTCacheEdit {
    _opaque: [u8; 0],
}


// ---------------------------------------------------------------------
// Definitions from source/blender/makesdna/DNA_pointcache_types.h

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ePointCache_DataType(pub i16);
#[allow(non_upper_case_globals)]
impl ePointCache_DataType {
    pub const BPHYS_DATA_INDEX: Self = Self(0);
    pub const BPHYS_DATA_LOCATION: Self = Self(1);
    pub const BPHYS_DATA_SMOKE_LOW: Self = Self(1);
    pub const BPHYS_DATA_VELOCITY: Self = Self(2);
    pub const BPHYS_DATA_SMOKE_HIGH: Self = Self(2);
    pub const BPHYS_DATA_ROTATION: Self = Self(3);
    pub const BPHYS_DATA_DYNAMICPAINT: Self = Self(3);
    pub const BPHYS_DATA_AVELOCITY: Self = Self(4);
    pub const BPHYS_DATA_XCONST: Self = Self(4);
    pub const BPHYS_DATA_SIZE: Self = Self(5);
    pub const BPHYS_DATA_TIMES: Self = Self(6);
    pub const BPHYS_DATA_BOIDS: Self = Self(7);
    pub const BPHYS_TOT_DATA: Self = Self(8);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ePointCache_DataType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ePointCache_DataType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ePointCache_DataType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ePointCache_DataType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ePointCache_DataType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ePointCache_DataType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ePointCache_DataType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for ePointCache_DataType {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ePointCache_ExtraDataType(pub i16);
#[allow(non_upper_case_globals)]
impl ePointCache_ExtraDataType {
    pub const BPHYS_EXTRA_FLUID_SPRINGS: Self = Self(1);
    pub const BPHYS_EXTRA_CLOTH_ACCELERATION: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ePointCache_ExtraDataType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ePointCache_ExtraDataType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ePointCache_ExtraDataType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ePointCache_ExtraDataType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ePointCache_ExtraDataType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ePointCache_ExtraDataType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ePointCache_ExtraDataType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for ePointCache_ExtraDataType {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct ePointCache_Flag(pub i32);
#[allow(non_upper_case_globals)]
impl ePointCache_Flag {
    pub const PTCACHE_BAKED: Self = Self(1);
    pub const PTCACHE_OUTDATED: Self = Self(2);
    pub const PTCACHE_SIMULATION_VALID: Self = Self(4);
    pub const PTCACHE_BAKING: Self = Self(8);
    pub const PTCACHE_DISK_CACHE: Self = Self(64);
    pub const PTCACHE_FRAMES_SKIPPED: Self = Self(256);
    pub const PTCACHE_EXTERNAL: Self = Self(512);
    pub const PTCACHE_READ_INFO: Self = Self(1024);
    pub const PTCACHE_IGNORE_LIBPATH: Self = Self(2048);
    pub const PTCACHE_FAKE_SMOKE: Self = Self(4096);
    pub const PTCACHE_IGNORE_CLEAR: Self = Self(8192);
    pub const PTCACHE_FLAG_INFO_DIRTY: Self = Self(16384);
    pub const PTCACHE_REDO_NEEDED: Self = Self(258);
    pub const PTCACHE_FLAGS_COPY: Self = Self(2624);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn from_bits(bits: i32) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for ePointCache_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for ePointCache_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for ePointCache_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for ePointCache_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for ePointCache_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for ePointCache_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for ePointCache_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i32> for ePointCache_Flag {
    fn from(bits: i32) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct PointCacheCompression(pub i16);
#[allow(non_upper_case_globals)]
impl PointCacheCompression {
    pub const PTCACHE_COMPRESS_NO: Self = Self(0);
    pub const PTCACHE_COMPRESS_LZO_DEPRECATED: Self = Self(1);
    pub const PTCACHE_COMPRESS_LZMA_DEPRECATED: Self = Self(2);
    pub const PTCACHE_COMPRESS_ZSTD_FILTERED: Self = Self(3);
    pub const PTCACHE_COMPRESS_ZSTD_FAST_DEPRECATED: Self = Self(4);
    pub const PTCACHE_COMPRESS_ZSTD_SLOW_DEPRECATED: Self = Self(8);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for PointCacheCompression {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for PointCacheCompression {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for PointCacheCompression {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for PointCacheCompression {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for PointCacheCompression {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for PointCacheCompression {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for PointCacheCompression {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for PointCacheCompression {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Copy, Debug)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct PTCacheExtra {
    pub next: *mut PTCacheExtra,
    pub prev: *mut PTCacheExtra,
    pub r#type: ePointCache_ExtraDataType,
    pub _pad: [i8; 2],
    pub totdata: u32,
    pub data: *mut core::ffi::c_void,
}
impl Default for PTCacheExtra {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            r#type: Default::default(),
            _pad: Default::default(),
            totdata: 0,
            data: core::ptr::null_mut(),
        }
    }
}

#[derive(Copy, Debug)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct PTCacheMem {
    pub next: *mut PTCacheMem,
    pub prev: *mut PTCacheMem,
    pub frame: u32,
    pub totpoint: u32,
    pub data_types: u32,
    pub flag: u32,
    pub data: [*mut core::ffi::c_void; 8],
    pub extradata: ListBaseT<PTCacheExtra>,
}
impl Default for PTCacheMem {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            frame: 0,
            totpoint: 0,
            data_types: 0,
            flag: 0,
            data: Default::default(),
            extradata: ListBaseT::EMPTY,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct PointCache {
    pub next: *mut PointCache,
    pub prev: *mut PointCache,
    pub flag: ePointCache_Flag,
    pub step: i32,
    pub simframe: i32,
    pub startframe: i32,
    pub endframe: i32,
    pub editframe: i32,
    pub last_exact: i32,
    pub last_valid: i32,
    pub _pad: [i8; 4],
    pub totpoint: i32,
    pub index: i32,
    pub compression: PointCacheCompression,
    pub _pad0: [i8; 2],
    pub name: [i8; 64],
    pub prev_name: [i8; 64],
    pub info: [i8; 128],
    pub path: [i8; 1024],
    pub cached_frames: *mut i8,
    pub cached_frames_len: i32,
    pub _pad1: [i8; 4],
    pub mem_cache: ListBaseT<PTCacheMem>,
    pub edit: *mut PTCacheEdit,
    pub free_edit: Option<extern "C" fn(*mut PTCacheEdit) -> ()>,
}
impl Default for PointCache {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            flag: Default::default(),
            step: 0,
            simframe: 0,
            startframe: 0,
            endframe: 0,
            editframe: 0,
            last_exact: 0,
            last_valid: 0,
            _pad: Default::default(),
            totpoint: 0,
            index: 0,
            compression: PointCacheCompression::PTCACHE_COMPRESS_NO,
            _pad0: Default::default(),
            name: [0; 64],
            prev_name: [0; 64],
            info: [0; 128],
            path: [0; 1024],
            cached_frames: core::ptr::null_mut(),
            cached_frames_len: 0,
            _pad1: Default::default(),
            mem_cache: ListBaseT::EMPTY,
            edit: core::ptr::null_mut(),
            free_edit: None,
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dna_defaults_and_values() {
        assert_eq!(ePointCache_DataType::BPHYS_DATA_INDEX.0, 0);
        assert_eq!(ePointCache_DataType::BPHYS_TOT_DATA.0, 8);
        assert_eq!(core::mem::size_of::<ePointCache_DataType>(), core::mem::size_of::<i16>());
        assert_eq!(ePointCache_ExtraDataType::BPHYS_EXTRA_FLUID_SPRINGS.0, 1);
        assert_eq!(ePointCache_ExtraDataType::BPHYS_EXTRA_CLOTH_ACCELERATION.0, 2);
        assert_eq!(core::mem::size_of::<ePointCache_ExtraDataType>(), core::mem::size_of::<i16>());
        assert_eq!(ePointCache_Flag::PTCACHE_BAKED.0, 1);
        assert_eq!(ePointCache_Flag::PTCACHE_FLAGS_COPY.0, 2624);
        assert_eq!(core::mem::size_of::<ePointCache_Flag>(), core::mem::size_of::<i32>());
        assert_eq!(PointCacheCompression::PTCACHE_COMPRESS_NO.0, 0);
        assert_eq!(PointCacheCompression::PTCACHE_COMPRESS_ZSTD_SLOW_DEPRECATED.0, 8);
        assert_eq!(core::mem::size_of::<PointCacheCompression>(), core::mem::size_of::<i16>());
        let _ = PTCacheExtra::default();
        let _ = PTCacheMem::default();
        let _ = PointCache::default();
        assert_eq!(PointCache::default().compression, PointCacheCompression::PTCACHE_COMPRESS_NO);
        assert_eq!(core::mem::size_of::<ListBaseT<u8>>(), 2 * core::mem::size_of::<usize>());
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
impl Clone for PTCacheExtra {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), r#type: self.r#type.clone(), _pad: self._pad.clone(), totdata: self.totdata.clone(), data: self.data }
    }
}
impl PartialEq for PTCacheExtra {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.r#type == other.r#type && self._pad == other._pad && self.totdata == other.totdata && self.data == other.data
    }
}
impl Clone for PTCacheMem {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), frame: self.frame.clone(), totpoint: self.totpoint.clone(), data_types: self.data_types.clone(), flag: self.flag.clone(), data: self.data, extradata: self.extradata.clone() }
    }
}
impl PartialEq for PTCacheMem {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.frame == other.frame && self.totpoint == other.totpoint && self.data_types == other.data_types && self.flag == other.flag && self.data == other.data && self.extradata == other.extradata
    }
}
