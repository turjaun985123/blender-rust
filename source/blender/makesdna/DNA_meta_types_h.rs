//! Rust port of upstream Blender DNA header `DNA_meta_types.h` (makesdna).
//!
//! DNA structs are the on-disk `.blend` data definitions: field order and the
//! explicit `_pad` members are preserved, and `#[repr(C)]` is used so layout
//! intent (alignment/padding) matches the C++ definition. C++ pointers become
//! `Option<Box<..>>` handles (`None` for null); in a `.blend` file these are
//! stored as remapped addresses, not inline data. Enums are transparent
//! newtypes over their C++ underlying type so flag combinations and values
//! without a named variant stay representable, exactly as in C++.
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_meta_types.h";
pub const ORIGINAL_LINES: usize = 141;
pub const STATUS: &str = "written-partial: embedded neighbour struct(s) as zero-size placeholders (layout/size not reproduced): ID";

/// DNA intrusive doubly-linked list head (first/last node handles).
#[derive(Clone, Debug, Default, PartialEq)]
#[repr(C)]
pub struct ListBaseT<T> {
    pub first: Option<Box<T>>,
    pub last: Option<Box<T>>,
}
#[derive(Clone, Debug, Default, PartialEq)]
#[repr(C)]
pub struct ListBase {
    pub first: Option<Box<OpaqueListNode>>,
    pub last: Option<Box<OpaqueListNode>>,
}
/// Placeholder node type for the untyped `ListBase`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct OpaqueListNode { pub _placeholder: [u8; 0] }

// Neighbour types defined in other DNA headers, duplicated here as opaque
// placeholders so this file is self-contained (dedupe is a later phase).
// Pointer fields to them are handles; embedded ones do not reproduce the
// neighbour layout yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct AnimData { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct BoundBox { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ID { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Material { pub _placeholder: [u8; 0] }

// Constants from `#define`s in the original header.
pub fn MB_TYPE_SIZE_SQUARED(r#type: eMetaElem_Type) -> bool { r#type == eMetaElem_Type::MB_ELLIPSOID }

/// DNA enum `eMetaBall_TexSpaceFlag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eMetaBall_TexSpaceFlag(pub i8);
impl eMetaBall_TexSpaceFlag {
    pub const MB_TEXSPACE_FLAG_AUTO: Self = Self((1 << 0) as i8);
}
impl core::ops::BitOr for eMetaBall_TexSpaceFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMetaBall_TexSpaceFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMetaBall_TexSpaceFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMetaBall_TexSpaceFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eMetaBall_TexSpaceFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMetaBall_TexSpaceFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eMetaBall_Flag` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eMetaBall_Flag(pub i8);
impl eMetaBall_Flag {
    pub const MB_UPDATE_ALWAYS: Self = Self((0) as i8);
    pub const MB_UPDATE_HALFRES: Self = Self((1) as i8);
    pub const MB_UPDATE_FAST: Self = Self((2) as i8);
    pub const MB_UPDATE_NEVER: Self = Self((3) as i8);
}
impl core::ops::BitOr for eMetaBall_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMetaBall_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMetaBall_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMetaBall_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eMetaBall_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMetaBall_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eMetaBall_Flag2` (C++ underlying type `char`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eMetaBall_Flag2(pub i8);
impl eMetaBall_Flag2 {
    pub const MB_DS_EXPAND: Self = Self((1 << 0) as i8);
}
impl core::ops::BitOr for eMetaBall_Flag2 { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMetaBall_Flag2 { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMetaBall_Flag2 { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMetaBall_Flag2 { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eMetaBall_Flag2 { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMetaBall_Flag2 { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eMetaElem_Type` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eMetaElem_Type(pub i16);
impl eMetaElem_Type {
    pub const MB_BALL: Self = Self((0) as i16);
    pub const MB_TUBEX: Self = Self((1) as i16);
    pub const MB_TUBEY: Self = Self((2) as i16);
    pub const MB_TUBEZ: Self = Self((3) as i16);
    pub const MB_TUBE: Self = Self((4) as i16);
    pub const MB_PLANE: Self = Self((5) as i16);
    pub const MB_ELLIPSOID: Self = Self((6) as i16);
    pub const MB_CUBE: Self = Self((7) as i16);
}
impl core::ops::BitOr for eMetaElem_Type { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMetaElem_Type { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMetaElem_Type { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMetaElem_Type { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eMetaElem_Type { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMetaElem_Type { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eMetaElem_Flag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eMetaElem_Flag(pub i16);
impl eMetaElem_Flag {
    pub const MB_SELECT: Self = Self(((1 << 0)) as i16);
    pub const MB_NEGATIVE: Self = Self((1 << 1) as i16);
    pub const MB_HIDE: Self = Self((1 << 3) as i16);
    pub const MB_SCALE_RAD: Self = Self((1 << 4) as i16);
}
impl core::ops::BitOr for eMetaElem_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMetaElem_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMetaElem_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMetaElem_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eMetaElem_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMetaElem_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `MetaElem`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MetaElem {
    pub next: Option<Box<MetaElem>>,
    pub prev: Option<Box<MetaElem>>,
    pub bb: Option<Box<BoundBox>>,
    pub r#type: eMetaElem_Type,
    pub flag: eMetaElem_Flag,
    pub _pad: [u8; 4],
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub quat: [f32; 4],
    pub expx: f32,
    pub expy: f32,
    pub expz: f32,
    pub rad: f32,
    pub rad2: f32,
    pub s: f32,
    pub len: f32,
    pub mat: Option<Box<f32>>,
    pub imat: Option<Box<f32>>,
}
impl Default for MetaElem {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            bb: None,
            r#type: eMetaElem_Type((eMetaElem_Type::MB_BALL.0) as i16),
            flag: eMetaElem_Flag(0),
            _pad: [0; 4],
            x: 0.0,
            y: 0.0,
            z: 0.0,
            quat: [0.0; 4],
            expx: 0.0,
            expy: 0.0,
            expz: 0.0,
            rad: 0.0,
            rad2: 0.0,
            s: 0.0,
            len: 0.0,
            mat: None,
            imat: None,
        }
    }
}

/// DNA struct `MetaBall`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MetaBall {
    pub id: ID,
    pub adt: Option<Box<AnimData>>,
    pub elems: ListBaseT<MetaElem>,
    pub editelems: Option<Box<ListBaseT<MetaElem>>>,
    pub mat: Option<Box<Option<Box<Material>>>>,
    pub flag: eMetaBall_Flag,
    pub flag2: eMetaBall_Flag2,
    pub totcol: i16,
    pub texspace_flag: i8,
    pub _pad: [u8; 2],
    pub needs_flush_to_id: i8,
    pub texspace_location: [f32; 3],
    pub texspace_size: [f32; 3],
    pub wiresize: f32,
    pub rendersize: f32,
    pub thresh: f32,
    pub _pad0: [u8; 4],
    pub lastelem: Option<Box<MetaElem>>,
}
impl MetaBall {
    /// ID type code (ID_MB = MAKE_ID2 in DNA_ID_enums.h).
    pub const ID_TYPE: i32 = 16973;
}
impl Default for MetaBall {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: None,
            elems: Default::default(),
            editelems: None,
            mat: None,
            flag: eMetaBall_Flag((eMetaBall_Flag::MB_UPDATE_ALWAYS.0) as i8),
            flag2: eMetaBall_Flag2(0),
            totcol: (0) as i16,
            texspace_flag: (eMetaBall_TexSpaceFlag::MB_TEXSPACE_FLAG_AUTO.0) as i8,
            _pad: [0; 2],
            needs_flush_to_id: (0) as i8,
            texspace_location: [0.0; 3],
            texspace_size: [1.0, 1.0, 1.0],
            wiresize: 0.4,
            rendersize: 0.2,
            thresh: 0.6,
            _pad0: [0; 4],
            lastelem: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = MetaElem::default();
        let _ = MetaBall::default();
    }
    #[test]
    fn enum_values_match_original() {
        assert_eq!(eMetaBall_TexSpaceFlag::MB_TEXSPACE_FLAG_AUTO.0, 1 as i8);
        assert_eq!(eMetaBall_Flag::MB_UPDATE_ALWAYS.0, 0 as i8);
        assert_eq!(eMetaBall_Flag::MB_UPDATE_HALFRES.0, 1 as i8);
        assert_eq!(eMetaBall_Flag::MB_UPDATE_FAST.0, 2 as i8);
        assert_eq!(eMetaBall_Flag2::MB_DS_EXPAND.0, 1 as i8);
        assert_eq!(eMetaElem_Type::MB_BALL.0, 0 as i16);
        assert_eq!(eMetaElem_Type::MB_TUBEX.0, 1 as i16);
        assert_eq!(eMetaElem_Type::MB_TUBEY.0, 2 as i16);
        assert_eq!(eMetaElem_Flag::MB_SELECT.0, 1 as i16);
        assert_eq!(eMetaElem_Flag::MB_NEGATIVE.0, 2 as i16);
        assert_eq!(eMetaElem_Flag::MB_HIDE.0, 8 as i16);
    }
    #[test]
    fn macro_predicates() {
        assert!(MB_TYPE_SIZE_SQUARED(eMetaElem_Type::MB_ELLIPSOID));
        assert!(!MB_TYPE_SIZE_SQUARED(eMetaElem_Type::MB_BALL));
    }
}
