//! Rust port of Blender's `source/blender/makesdna/DNA_outliner_types.h` (DNA data definitions).
//!
//! Field order and the explicit `_pad*` members mirror the C++ structs
//! exactly: DNA layout is part of the .blend file format, so these types
//! are `#[repr(C)]` and padding is preserved rather than recomputed.
//! Pointer fields stay raw pointers (non-owning, as in DNA; null by
//! default), char buffers stay fixed-size `[i8; N]` arrays, and C++
//! flag/plain enums become transparent newtypes over their DNA integer
//! type so flag combinations and values read from older files remain
//! representable. Neighbour types used by value are duplicated locally
//! (marked as such) until module wiring dedupes them; pointer-only
//! neighbours are opaque. Deprecated DNA members kept under
//! `DNA_DEPRECATED_ALLOW` in C++ are included so old files can be read.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_outliner_types.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 146;

/// Conversion status of this file.
pub const STATUS: &str = "written";


// ---------------------------------------------------------------------
// Neighbour types (duplicated/opaque for self-containment)

/// Opaque neighbour type (defined in DNA_ID.h); only ever used
/// through pointers in this header, so no layout is assumed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub struct ID {
    _opaque: [u8; 0],
}


// ---------------------------------------------------------------------
// Definitions from source/blender/makesdna/DNA_outliner_types.h

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eTreeStoreElem_Flag(pub i16);
#[allow(non_upper_case_globals)]
impl eTreeStoreElem_Flag {
    pub const TSE_CLOSED: Self = Self(1);
    pub const TSE_SELECTED: Self = Self(2);
    pub const TSE_TEXTBUT: Self = Self(4);
    pub const TSE_CHILDSEARCH: Self = Self(8);
    pub const TSE_SEARCHMATCH: Self = Self(16);
    pub const TSE_HIGHLIGHTED: Self = Self(32);
    pub const TSE_DRAG_INTO: Self = Self(64);
    pub const TSE_DRAG_BEFORE: Self = Self(128);
    pub const TSE_DRAG_AFTER: Self = Self(256);
    pub const TSE_ACTIVE: Self = Self(512);
    pub const TSE_HIGHLIGHTED_ICON: Self = Self(2048);
    pub const TSE_DRAG_ANY: Self = Self(448);
    pub const TSE_HIGHLIGHTED_ANY: Self = Self(2080);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eTreeStoreElem_Flag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eTreeStoreElem_Flag {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eTreeStoreElem_Flag {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eTreeStoreElem_Flag {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eTreeStoreElem_Flag {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eTreeStoreElem_Flag {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eTreeStoreElem_Flag {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eTreeStoreElem_Flag {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
#[allow(non_camel_case_types)]
pub struct eTreeStoreElemType(pub i16);
#[allow(non_upper_case_globals)]
impl eTreeStoreElemType {
    pub const TSE_SOME_ID: Self = Self(0);
    pub const TSE_NLA: Self = Self(1);
    pub const TSE_NLA_ACTION: Self = Self(2);
    pub const TSE_DEFGROUP_BASE: Self = Self(3);
    pub const TSE_DEFGROUP: Self = Self(4);
    pub const TSE_BONE: Self = Self(5);
    pub const TSE_EBONE: Self = Self(6);
    pub const TSE_CONSTRAINT_BASE: Self = Self(7);
    pub const TSE_CONSTRAINT: Self = Self(8);
    pub const TSE_MODIFIER_BASE: Self = Self(9);
    pub const TSE_MODIFIER: Self = Self(10);
    pub const TSE_LINKED_OB: Self = Self(11);
    pub const TSE_POSE_BASE: Self = Self(13);
    pub const TSE_POSE_CHANNEL: Self = Self(14);
    pub const TSE_ANIM_DATA: Self = Self(15);
    pub const TSE_DRIVER_BASE: Self = Self(16);
    pub const TSE_R_LAYER_BASE: Self = Self(19);
    pub const TSE_R_LAYER: Self = Self(20);
    pub const TSE_BONE_COLLECTION_BASE: Self = Self(24);
    pub const TSE_BONE_COLLECTION: Self = Self(25);
    pub const TSE_STRIP: Self = Self(26);
    pub const TSE_STRIP_DATA: Self = Self(27);
    pub const TSE_STRIP_DUP: Self = Self(28);
    pub const TSE_LINKED_PSYS: Self = Self(29);
    pub const TSE_RNA_STRUCT: Self = Self(30);
    pub const TSE_RNA_PROPERTY: Self = Self(31);
    pub const TSE_RNA_ARRAY_ELEM: Self = Self(32);
    pub const TSE_NLA_TRACK: Self = Self(33);
    pub const TSE_ID_BASE: Self = Self(36);
    pub const TSE_GP_LAYER: Self = Self(37);
    pub const TSE_LAYER_COLLECTION: Self = Self(38);
    pub const TSE_SCENE_COLLECTION_BASE: Self = Self(39);
    pub const TSE_VIEW_COLLECTION_BASE: Self = Self(40);
    pub const TSE_SCENE_OBJECTS_BASE: Self = Self(41);
    pub const TSE_GPENCIL_EFFECT_BASE: Self = Self(42);
    pub const TSE_GPENCIL_EFFECT: Self = Self(43);
    pub const TSE_LIBRARY_OVERRIDE_BASE: Self = Self(44);
    pub const TSE_LIBRARY_OVERRIDE: Self = Self(45);
    pub const TSE_LIBRARY_OVERRIDE_OPERATION: Self = Self(46);
    pub const TSE_GENERIC_LABEL: Self = Self(47);
    pub const TSE_GREASE_PENCIL_NODE: Self = Self(48);
    pub const TSE_LINKED_NODE_TREE: Self = Self(49);
    pub const TSE_ACTION_SLOT: Self = Self(50);
    pub const TSE_SHAPE_KEY_BLOCK: Self = Self(51);
    pub const TSE_SHAPE_KEY_BASE: Self = Self(52);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn from_bits(bits: i16) -> Self { Self(bits) }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
    pub const fn intersects(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl core::ops::BitOr for eTreeStoreElemType {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
impl core::ops::BitOrAssign for eTreeStoreElemType {
    fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; }
}
impl core::ops::BitAnd for eTreeStoreElemType {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) }
}
impl core::ops::BitAndAssign for eTreeStoreElemType {
    fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; }
}
impl core::ops::BitXor for eTreeStoreElemType {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) }
}
impl core::ops::BitXorAssign for eTreeStoreElemType {
    fn bitxor_assign(&mut self, rhs: Self) { self.0 ^= rhs.0; }
}
impl core::ops::Not for eTreeStoreElemType {
    type Output = Self;
    fn not(self) -> Self { Self(!self.0) }
}
impl From<i16> for eTreeStoreElemType {
    fn from(bits: i16) -> Self { Self(bits) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct TreeStoreElem {
    pub r#type: eTreeStoreElemType,
    pub nr: i16,
    pub flag: eTreeStoreElem_Flag,
    pub used: i16,
    pub id: *mut ID,
}
impl Default for TreeStoreElem {
    fn default() -> Self {
        Self {
            r#type: eTreeStoreElemType::TSE_SOME_ID,
            nr: 0,
            flag: Default::default(),
            used: 0,
            id: core::ptr::null_mut(),
        }
    }
}

/// `TSE_IS_REAL_ID` from the original header.
pub fn tse_is_real_id(tse: &TreeStoreElem) -> bool {
    !matches!(
        tse.r#type,
        eTreeStoreElemType::TSE_NLA
            | eTreeStoreElemType::TSE_NLA_TRACK
            | eTreeStoreElemType::TSE_DRIVER_BASE
            | eTreeStoreElemType::TSE_STRIP
            | eTreeStoreElemType::TSE_STRIP_DATA
            | eTreeStoreElemType::TSE_STRIP_DUP
            | eTreeStoreElemType::TSE_RNA_STRUCT
            | eTreeStoreElemType::TSE_RNA_PROPERTY
            | eTreeStoreElemType::TSE_RNA_ARRAY_ELEM
            | eTreeStoreElemType::TSE_ID_BASE
            | eTreeStoreElemType::TSE_GP_LAYER
            | eTreeStoreElemType::TSE_GENERIC_LABEL
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
#[allow(non_camel_case_types, non_snake_case)]
pub struct TreeStore {
    pub totelem: i32,
    pub usedelem: i32,
    pub data: *mut TreeStoreElem,
}
impl Default for TreeStore {
    fn default() -> Self {
        Self {
            totelem: 0,
            usedelem: 0,
            data: core::ptr::null_mut(),
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dna_defaults_and_values() {
        assert_eq!(eTreeStoreElem_Flag::TSE_CLOSED.0, 1);
        assert_eq!(eTreeStoreElem_Flag::TSE_HIGHLIGHTED_ANY.0, 2080);
        assert_eq!(core::mem::size_of::<eTreeStoreElem_Flag>(), core::mem::size_of::<i16>());
        assert_eq!(eTreeStoreElemType::TSE_SOME_ID.0, 0);
        assert_eq!(eTreeStoreElemType::TSE_SHAPE_KEY_BASE.0, 52);
        assert_eq!(core::mem::size_of::<eTreeStoreElemType>(), core::mem::size_of::<i16>());
        let _ = TreeStoreElem::default();
        assert_eq!(TreeStoreElem::default().r#type, eTreeStoreElemType::TSE_SOME_ID);
        let _ = TreeStore::default();

        let tse = TreeStoreElem::default();
        assert!(tse_is_real_id(&tse));
    }
}
