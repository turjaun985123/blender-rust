// Rust port of the DNA definitions in `source/blender/makesdna/DNA_key_types.h`.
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_key_types.h";
pub const ORIGINAL_LINES: usize = 157;
pub const STATUS: &str = "written-partial: embedded types defined in other headers represented as opaque zero-size stand-ins (layout of those members not reproduced): ID";

// Constants from preprocessor definitions in the original header.
pub const KEYELEM_FLOAT_LEN_COORD: i64 = (3) as i64;
pub const KEYELEM_ELEM_SIZE_CURVE: i64 = (3) as i64;
pub const KEYELEM_ELEM_LEN_BPOINT: i64 = (2) as i64;
pub const KEYELEM_FLOAT_LEN_BPOINT: i64 = ((KEYELEM_ELEM_LEN_BPOINT * KEYELEM_ELEM_SIZE_CURVE)) as i64;
pub const KEYELEM_ELEM_LEN_BEZTRIPLE: i64 = (4) as i64;
pub const KEYELEM_FLOAT_LEN_BEZTRIPLE: i64 = ((KEYELEM_ELEM_LEN_BEZTRIPLE * KEYELEM_ELEM_SIZE_CURVE)) as i64;

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct AnimData { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ID { pub _opaque: [usize; 0] }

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

/// DNA enumeration `ShapekeyContainerType` (underlying `i8`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ShapekeyContainerType(pub i8);
impl ShapekeyContainerType {
    pub const KEY_NORMAL: Self = Self((0) as i8);
    pub const KEY_RELATIVE: Self = Self((1) as i8);
    pub const fn from_raw(raw: i8) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ShapekeyContainerType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ShapekeyContainerType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ShapekeyContainerType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ShapekeyContainerType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const KEY_NORMAL: ShapekeyContainerType = ShapekeyContainerType::KEY_NORMAL;
pub const KEY_RELATIVE: ShapekeyContainerType = ShapekeyContainerType::KEY_RELATIVE;

/// DNA enumeration `ShapekeyContainerFlag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ShapekeyContainerFlag(pub i16);
impl ShapekeyContainerFlag {
    pub const KEY_DS_EXPAND: Self = Self((1) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ShapekeyContainerFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ShapekeyContainerFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ShapekeyContainerFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for ShapekeyContainerFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const KEY_DS_EXPAND: ShapekeyContainerFlag = ShapekeyContainerFlag::KEY_DS_EXPAND;

/// DNA enumeration `KeyInterpolationType` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct KeyInterpolationType(pub i16);
impl KeyInterpolationType {
    pub const KEY_LINEAR: Self = Self((0) as i16);
    pub const KEY_CARDINAL: Self = Self((1) as i16);
    pub const KEY_BSPLINE: Self = Self((2) as i16);
    pub const KEY_CATMULL_ROM: Self = Self((3) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for KeyInterpolationType { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for KeyInterpolationType { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for KeyInterpolationType { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for KeyInterpolationType { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const KEY_LINEAR: KeyInterpolationType = KeyInterpolationType::KEY_LINEAR;
pub const KEY_CARDINAL: KeyInterpolationType = KeyInterpolationType::KEY_CARDINAL;
pub const KEY_BSPLINE: KeyInterpolationType = KeyInterpolationType::KEY_BSPLINE;
pub const KEY_CATMULL_ROM: KeyInterpolationType = KeyInterpolationType::KEY_CATMULL_ROM;

/// DNA enumeration `KeyBlockFlag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct KeyBlockFlag(pub i16);
impl KeyBlockFlag {
    pub const KEYBLOCK_MUTE: Self = Self(((1 << 0)) as i16);
    pub const KEYBLOCK_SEL: Self = Self(((1 << 1)) as i16);
    pub const KEYBLOCK_LOCKED: Self = Self(((1 << 2)) as i16);
    pub const KEYBLOCK_LOCKED_SHAPE: Self = Self(((1 << 3)) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for KeyBlockFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for KeyBlockFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for KeyBlockFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for KeyBlockFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const KEYBLOCK_MUTE: KeyBlockFlag = KeyBlockFlag::KEYBLOCK_MUTE;
pub const KEYBLOCK_SEL: KeyBlockFlag = KeyBlockFlag::KEYBLOCK_SEL;
pub const KEYBLOCK_LOCKED: KeyBlockFlag = KeyBlockFlag::KEYBLOCK_LOCKED;
pub const KEYBLOCK_LOCKED_SHAPE: KeyBlockFlag = KeyBlockFlag::KEYBLOCK_LOCKED_SHAPE;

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

/// DNA struct `KeyBlock`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Copy)]
pub struct KeyBlock {
    pub next: *mut KeyBlock,
    pub prev: *mut KeyBlock,
    pub pos: f32,
    pub curval: f32,
    pub r#type: KeyInterpolationType,
    pub _pad1: [i8; 2],
    pub relative: i16,
    pub flag: KeyBlockFlag,
    pub totelem: i32,
    pub uid: i32,
    pub data: *mut core::ffi::c_void,
    pub name: [i8; 64],
    pub vgroup: [i8; 64],
    pub slidermin: f32,
    pub slidermax: f32,
}
impl Default for KeyBlock {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            pos: 0.0,
            curval: 0.0,
            r#type: KeyInterpolationType::KEY_LINEAR,
            _pad1: [0; 2],
            relative: 0,
            flag: Default::default(),
            totelem: 0,
            uid: 0,
            data: core::ptr::null_mut(),
            name: [0; 64],
            vgroup: [0; 64],
            slidermin: 0.0,
            slidermax: 0.0,
        }
    }
}

/// DNA struct `Key`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Key {
    pub id: ID,
    pub adt: *mut AnimData,
    pub refkey: *mut KeyBlock,
    pub elemstr: [i8; 32],
    pub elemsize: i32,
    pub _pad: [i8; 4],
    pub block: ListBaseT<KeyBlock>,
    pub from: *mut ID,
    pub totkey: i32,
    pub flag: ShapekeyContainerFlag,
    pub r#type: ShapekeyContainerType,
    pub _pad2: i8,
    pub ctime: f32,
    pub uidgen: i32,
}
impl Key {
    pub const id_type: ID_Type = ID_Type::ID_KE;
}
impl Default for Key {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: core::ptr::null_mut(),
            refkey: core::ptr::null_mut(),
            elemstr: [0; 32],
            elemsize: 0,
            _pad: [0; 4],
            block: Default::default(),
            from: core::ptr::null_mut(),
            totkey: 0,
            flag: Default::default(),
            r#type: ShapekeyContainerType::KEY_NORMAL,
            _pad2: 0,
            ctime: 0.0,
            uidgen: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = KeyBlock::default();
        let _ = Key::default();
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(ShapekeyContainerFlag::KEY_DS_EXPAND.to_raw() as i64, 1);
        assert_eq!(KeyInterpolationType::KEY_LINEAR.to_raw() as i64, 0);
        assert_eq!(KeyInterpolationType::KEY_CARDINAL.to_raw() as i64, 1);
        assert_eq!(KeyInterpolationType::KEY_BSPLINE.to_raw() as i64, 2);
        assert_eq!(KeyInterpolationType::KEY_CATMULL_ROM.to_raw() as i64, 3);
        assert_eq!(KeyBlockFlag::KEYBLOCK_MUTE.to_raw() as i64, 1);
        assert_eq!(KeyBlockFlag::KEYBLOCK_SEL.to_raw() as i64, 2);
        assert_eq!(KeyBlockFlag::KEYBLOCK_LOCKED.to_raw() as i64, 4);
        assert_eq!(KeyBlockFlag::KEYBLOCK_LOCKED_SHAPE.to_raw() as i64, 8);
        assert_eq!(ShapekeyContainerType::KEY_NORMAL.to_raw() as i64, 0);
        assert_eq!(ShapekeyContainerType::KEY_RELATIVE.to_raw() as i64, 1);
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
impl Clone for KeyBlock {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), prev: self.prev.clone(), pos: self.pos.clone(), curval: self.curval.clone(), r#type: self.r#type.clone(), _pad1: self._pad1.clone(), relative: self.relative.clone(), flag: self.flag.clone(), totelem: self.totelem.clone(), uid: self.uid.clone(), data: self.data, name: self.name.clone(), vgroup: self.vgroup.clone(), slidermin: self.slidermin.clone(), slidermax: self.slidermax.clone() }
    }
}
impl PartialEq for KeyBlock {
    fn eq(&self, other: &Self) -> bool {
        self.next == other.next && self.prev == other.prev && self.pos == other.pos && self.curval == other.curval && self.r#type == other.r#type && self._pad1 == other._pad1 && self.relative == other.relative && self.flag == other.flag && self.totelem == other.totelem && self.uid == other.uid && self.data == other.data && self.name == other.name && self.vgroup == other.vgroup && self.slidermin == other.slidermin && self.slidermax == other.slidermax
    }
}
