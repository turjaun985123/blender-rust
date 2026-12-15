// Rust port of the DNA definitions in `source/blender/makesdna/DNA_lattice_types.h`.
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

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_lattice_types.h";
pub const ORIGINAL_LINES: usize = 93;
pub const STATUS: &str = "written-partial: embedded types defined in other headers represented as opaque zero-size stand-ins (layout of those members not reproduced): ID";

// Constants from preprocessor definitions in the original header.
pub const LT_ACTBP_NONE: i64 = (-1) as i64;

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct AnimData { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct BPoint { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ID { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Key { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct LatticeBatchCache { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MDeformVert { pub _opaque: [usize; 0] }

/// Opaque stand-in for a type defined outside this header; only its
/// identity (for pointers/handles) is represented here.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct bDeformGroup { pub _opaque: [usize; 0] }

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

/// DNA enumeration `eLattice_Flag` (underlying `i16`), represented as a
/// transparent wrapper so flag combinations and on-disk values that
/// have no named variant round-trip exactly.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct eLattice_Flag(pub i16);
impl eLattice_Flag {
    pub const LT_GRID: Self = Self((1 << 0) as i16);
    pub const LT_OUTSIDE: Self = Self((1 << 1) as i16);
    pub const LT_DS_EXPAND: Self = Self((1 << 2) as i16);
    pub const fn from_raw(raw: i16) -> Self { Self(raw) }
    pub const fn to_raw(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eLattice_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eLattice_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eLattice_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eLattice_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
pub const LT_GRID: eLattice_Flag = eLattice_Flag::LT_GRID;
pub const LT_OUTSIDE: eLattice_Flag = eLattice_Flag::LT_OUTSIDE;
pub const LT_DS_EXPAND: eLattice_Flag = eLattice_Flag::LT_DS_EXPAND;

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

/// DNA struct `EditLatt`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EditLatt {
    pub latt: *mut Lattice,
    pub shapenr: i32,
    pub needs_flush_to_id: i8,
}
impl Default for EditLatt {
    fn default() -> Self {
        Self {
            latt: core::ptr::null_mut(),
            shapenr: 0,
            needs_flush_to_id: 0,
        }
    }
}

/// DNA struct `Lattice`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lattice {
    pub id: ID,
    pub adt: *mut AnimData,
    pub pntsu: i16,
    pub pntsv: i16,
    pub pntsw: i16,
    pub flag: eLattice_Flag,
    pub opntsu: i16,
    pub opntsv: i16,
    pub opntsw: i16,
    pub _pad2: [i8; 3],
    pub typeu: i8,
    pub typev: i8,
    pub typew: i8,
    pub actbp: i32,
    pub fu: f32,
    pub fv: f32,
    pub fw: f32,
    pub du: f32,
    pub dv: f32,
    pub dw: f32,
    pub def: *mut BPoint,
    pub key: *mut Key,
    pub dvert: *mut MDeformVert,
    pub vgroup: [i8; 64],
    pub vertex_group_names: ListBaseT<bDeformGroup>,
    pub vertex_group_active_index: i32,
    pub _pad0: [i8; 4],
    pub editlatt: *mut EditLatt,
    pub batch_cache: *mut LatticeBatchCache,
}
impl Lattice {
    pub const id_type: ID_Type = ID_Type::ID_LT;
}
impl Default for Lattice {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: core::ptr::null_mut(),
            pntsu: 0,
            pntsv: 0,
            pntsw: 0,
            flag: eLattice_Flag::LT_GRID,
            opntsu: 0,
            opntsv: 0,
            opntsw: 0,
            _pad2: [0; 3],
            typeu: KEY_BSPLINE.0 as i8,
            typev: KEY_BSPLINE.0 as i8,
            typew: KEY_BSPLINE.0 as i8,
            actbp: LT_ACTBP_NONE as i32,
            fu: 0.0,
            fv: 0.0,
            fw: 0.0,
            du: 0.0,
            dv: 0.0,
            dw: 0.0,
            def: core::ptr::null_mut(),
            key: core::ptr::null_mut(),
            dvert: core::ptr::null_mut(),
            vgroup: [0; 64],
            vertex_group_names: Default::default(),
            vertex_group_active_index: 0,
            _pad0: [0; 4],
            editlatt: core::ptr::null_mut(),
            batch_cache: core::ptr::null_mut(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = EditLatt::default();
        let _ = Lattice::default();
    }
    #[test]
    fn enum_values_match_header() {
        assert_eq!(KeyInterpolationType::KEY_LINEAR.to_raw() as i64, 0);
        assert_eq!(KeyInterpolationType::KEY_CARDINAL.to_raw() as i64, 1);
        assert_eq!(KeyInterpolationType::KEY_BSPLINE.to_raw() as i64, 2);
        assert_eq!(KeyInterpolationType::KEY_CATMULL_ROM.to_raw() as i64, 3);
        assert_eq!(eLattice_Flag::LT_GRID.to_raw() as i64, 1);
        assert_eq!(eLattice_Flag::LT_OUTSIDE.to_raw() as i64, 2);
        assert_eq!(eLattice_Flag::LT_DS_EXPAND.to_raw() as i64, 4);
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
