// Rust port of `source/blender/makesdna/DNA_ID.h` (Blender makesdna DNA definitions).
//
// Data definitions only: struct field order, names, types, padding fields,
// default values and enum/flag values follow the original so layouts stay
// .blend-compatible on 64-bit. Pointers become owning `Option<Box<T>>`
// handles (raw pointers for `void *` / `char *`); flag enums with bitwise
// operators become transparent wrapper structs so combinations are valid
// values. Neighbour types used by value are duplicated locally; pointer-only
// neighbours are opaque handles. C++ defaulted copy/constructors from
// DNA_DEFINE_CXX_METHODS are covered by `Default`/`Clone` derives/impls.
// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_ID.h";
pub const ORIGINAL_LINES: usize = 1465;
pub const STATUS: &str = "written-partial: ID methods not ported: owner_bmain, owner_bmain_for_write; free function has_ID_as_first_member not ported; free function id_cast not ported; free function id_cast_assert not ported; function-like macros not ported: ID_BLEND_PATH, ID_BLEND_PATH_FROM_GLOBAL, ID_IS_EDITABLE, ID_IS_OVERRIDABLE_LIBRARY, ID_IS_OVERRIDABLE_LIBRARY_HIERARCHY, ID_IS_OVERRIDE_LIBRARY_HIERARCHY_ROOT, ID_NEW_REMAP, ID_NEW_SET; static_assert not reproduced: dna::is_ID_v<Dst>; static_assert not reproduced: dna::is_ID_v<Src>; static_assert not reproduced: std::is_lvalue_reference_v<Src> && std::is_lvalue_reference_v<Dst>; static_assert not reproduced: std::is_pointer_v<SrcDecay> == std::is_pointer_v<DstDecay>; static_assert not reproduced: std::is_same_v<Src, Dst>; template has_ID_member not ported";


pub const MAX_IDPROP_NAME: i32 = 64;
pub const DEFAULT_ALLOC_FOR_NULL_STRINGS: i32 = 64;
pub const MAX_ID_NAME: i32 = 258;
pub const ID_TAG_KEEP_ON_UNDO: i32 = 31;
pub const FILTER_ID_AC: u64 = (1u64 << 0);
pub const FILTER_ID_AR: u64 = (1u64 << 1);
pub const FILTER_ID_BR: u64 = (1u64 << 2);
pub const FILTER_ID_CA: u64 = (1u64 << 3);
pub const FILTER_ID_CU_LEGACY: u64 = (1u64 << 4);
pub const FILTER_ID_GD_LEGACY: u64 = (1u64 << 5);
pub const FILTER_ID_GR: u64 = (1u64 << 6);
pub const FILTER_ID_IM: u64 = (1u64 << 7);
pub const FILTER_ID_LA: u64 = (1u64 << 8);
pub const FILTER_ID_LS: u64 = (1u64 << 9);
pub const FILTER_ID_LT: u64 = (1u64 << 10);
pub const FILTER_ID_MA: u64 = (1u64 << 11);
pub const FILTER_ID_MB: u64 = (1u64 << 12);
pub const FILTER_ID_MC: u64 = (1u64 << 13);
pub const FILTER_ID_ME: u64 = (1u64 << 14);
pub const FILTER_ID_MSK: u64 = (1u64 << 15);
pub const FILTER_ID_NT: u64 = (1u64 << 16);
pub const FILTER_ID_OB: u64 = (1u64 << 17);
pub const FILTER_ID_PAL: u64 = (1u64 << 18);
pub const FILTER_ID_PC: u64 = (1u64 << 19);
pub const FILTER_ID_SCE: u64 = (1u64 << 20);
pub const FILTER_ID_SPK: u64 = (1u64 << 21);
pub const FILTER_ID_SO: u64 = (1u64 << 22);
pub const FILTER_ID_TE: u64 = (1u64 << 23);
pub const FILTER_ID_TXT: u64 = (1u64 << 24);
pub const FILTER_ID_VF: u64 = (1u64 << 25);
pub const FILTER_ID_WO: u64 = (1u64 << 26);
pub const FILTER_ID_PA: u64 = (1u64 << 27);
pub const FILTER_ID_CF: u64 = (1u64 << 28);
pub const FILTER_ID_WS: u64 = (1u64 << 29);
pub const FILTER_ID_LP: u64 = (1u64 << 31);
pub const FILTER_ID_CV: u64 = (1u64 << 32);
pub const FILTER_ID_PT: u64 = (1u64 << 33);
pub const FILTER_ID_VO: u64 = (1u64 << 34);
pub const FILTER_ID_SIM: u64 = (1u64 << 35);
pub const FILTER_ID_KE: u64 = (1u64 << 36);
pub const FILTER_ID_SCR: u64 = (1u64 << 37);
pub const FILTER_ID_WM: u64 = (1u64 << 38);
pub const FILTER_ID_LI: u64 = (1u64 << 39);
pub const FILTER_ID_GP: u64 = (1u64 << 40);
pub const FILTER_ID_IP: u64 = (1u64 << 41);
pub const FILTER_ID_OV: u64 = (1u64 << 42);
pub const FILTER_ID_ALL: i64 = 8795019280383;
pub const INDEX_ID_MAX: u64 = (eID_Index::INDEX_ID_NULL as u64 + 1);

/// Doubly-linked list head (first/last), as stored in .blend files.
#[derive(Debug, PartialEq)]
#[repr(C)]
pub struct ListBaseT<T> {
    pub first: Option<Box<T>>,
    pub last: *mut T,
}
impl<T> Default for ListBaseT<T> {
    fn default() -> Self { Self { first: None, last: core::ptr::null_mut() } }
}
impl<T: Clone> Clone for ListBaseT<T> {
    fn clone(&self) -> Self { Self { first: self.first.clone(), last: self.last } }
}
impl<T> ListBaseT<T> {
    pub fn is_empty(&self) -> bool { self.first.is_none() }
}

/// Opaque handle types: only ever referenced through pointers in
/// this file, so no layout is duplicated for them here.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct AssetMetaData { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct IDOverrideLibraryRuntime { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct IDPropertyGroupChildrenSet { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ID_Runtime { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct LibraryRuntime { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct PackedFile { pub _opaque: [u8; 0] }
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct PreviewImageRuntime { pub _opaque: [u8; 0] }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct IDPropertyUIData {
    pub description: *mut core::ffi::c_char,
    pub rna_subtype: i32,
    pub _pad: [u8; 4],
}
impl Default for IDPropertyUIData {
    fn default() -> Self {
        Self {
            description: core::ptr::null_mut(),
            rna_subtype: 0,
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct IDPropertyUIDataEnumItem {
    pub identifier: *mut core::ffi::c_char,
    pub name: *mut core::ffi::c_char,
    pub description: *mut core::ffi::c_char,
    pub value: i32,
    pub icon: i32,
}
impl Default for IDPropertyUIDataEnumItem {
    fn default() -> Self {
        Self {
            identifier: core::ptr::null_mut(),
            name: core::ptr::null_mut(),
            description: core::ptr::null_mut(),
            value: 0,
            icon: 0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct IDPropertyUIDataInt {
    pub base: IDPropertyUIData,
    pub default_array: Option<Box<i32>>,
    pub default_array_len: i32,
    pub min: i32,
    pub max: i32,
    pub soft_min: i32,
    pub soft_max: i32,
    pub step: i32,
    pub default_value: i32,
    pub enum_items_num: i32,
    pub enum_items: Option<Box<IDPropertyUIDataEnumItem>>,
}
impl Default for IDPropertyUIDataInt {
    fn default() -> Self {
        Self {
            base: Default::default(),
            default_array: None,
            default_array_len: 0,
            min: 0,
            max: 0,
            soft_min: 0,
            soft_max: 0,
            step: 0,
            default_value: 0,
            enum_items_num: 0,
            enum_items: None,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct IDPropertyUIDataBool {
    pub base: IDPropertyUIData,
    pub default_array: *mut core::ffi::c_char,
    pub default_array_len: i32,
    pub _pad: [u8; 3],
    pub default_value: i8,
}
impl Default for IDPropertyUIDataBool {
    fn default() -> Self {
        Self {
            base: Default::default(),
            default_array: core::ptr::null_mut(),
            default_array_len: 0,
            _pad: core::array::from_fn(|_| 0),
            default_value: 0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct IDPropertyUIDataFloat {
    pub base: IDPropertyUIData,
    pub default_array: Option<Box<f64>>,
    pub default_array_len: i32,
    pub _pad: [u8; 4],
    pub step: f32,
    pub precision: i32,
    pub min: f64,
    pub max: f64,
    pub soft_min: f64,
    pub soft_max: f64,
    pub default_value: f64,
}
impl Default for IDPropertyUIDataFloat {
    fn default() -> Self {
        Self {
            base: Default::default(),
            default_array: None,
            default_array_len: 0,
            _pad: core::array::from_fn(|_| 0),
            step: 0.0,
            precision: 0,
            min: 0.0,
            max: 0.0,
            soft_min: 0.0,
            soft_max: 0.0,
            default_value: 0.0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct IDPropertyUIDataString {
    pub base: IDPropertyUIData,
    pub default_value: *mut core::ffi::c_char,
}
impl Default for IDPropertyUIDataString {
    fn default() -> Self {
        Self {
            base: Default::default(),
            default_value: core::ptr::null_mut(),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct IDPropertyUIDataID {
    pub base: IDPropertyUIData,
    pub id_type: i16,
    pub _pad: [u8; 6],
}
impl Default for IDPropertyUIDataID {
    fn default() -> Self {
        Self {
            base: Default::default(),
            id_type: 0,
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug)]
#[repr(C)]
pub struct IDPropertyData {
    pub pointer: *mut core::ffi::c_void,
    pub group: ListBaseT<IDProperty>,
    pub children_map: Option<Box<IDPropertyGroupChildrenSet>>,
    pub val: i32,
    pub val2: i32,
}
impl Default for IDPropertyData {
    fn default() -> Self {
        Self {
            pointer: core::ptr::null_mut(),
            group: ListBaseT::default(),
            children_map: None,
            val: 0,
            val2: 0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct IDProperty {
    pub next: Option<Box<IDProperty>>,
    pub prev: Option<Box<IDProperty>>,
    pub r#type: eIDPropertyType,
    pub subtype: i8,
    pub flag: eIDPropertyFlag,
    pub name: [u8; 64],
    pub _pad0: [u8; 4],
    pub data: IDPropertyData,
    pub len: i32,
    pub totallen: i32,
    pub ui_data: Option<Box<IDPropertyUIData>>,
}
impl Default for IDProperty {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            r#type: eIDPropertyType::IDP_STRING,
            subtype: 0,
            flag: eIDPropertyFlag(0),
            name: [0; 64],
            _pad0: core::array::from_fn(|_| 0),
            data: Default::default(),
            len: 0,
            totallen: 0,
            ui_data: None,
        }
    }
}

/// Enumeration stored as `i16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i16)]
pub enum eID_OverrideLib_Op {
    LIBOVERRIDE_OP_NOOP = 0,
    LIBOVERRIDE_OP_REPLACE = 1,
    LIBOVERRIDE_OP_ADD = 101,
    LIBOVERRIDE_OP_SUBTRACT = 102,
    LIBOVERRIDE_OP_MULTIPLY = 103,
    LIBOVERRIDE_OP_INSERT_AFTER = 201,
    LIBOVERRIDE_OP_INSERT_BEFORE = 202,
    LIBOVERRIDE_OP_CUSTOM = 255,
}
impl Default for eID_OverrideLib_Op { fn default() -> Self { Self::LIBOVERRIDE_OP_NOOP } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eID_OverrideLib_OpFlag(pub i16);
impl eID_OverrideLib_OpFlag {
    pub const LIBOVERRIDE_OP_FLAG_MANDATORY: Self = Self(1);
    pub const LIBOVERRIDE_OP_FLAG_LOCKED: Self = Self(2);
    pub const LIBOVERRIDE_OP_FLAG_IDPOINTER_MATCH_REFERENCE: Self = Self(256);
    pub const LIBOVERRIDE_OP_FLAG_IDPOINTER_ITEM_USE_ID: Self = Self(512);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eID_OverrideLib_OpFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eID_OverrideLib_OpFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eID_OverrideLib_OpFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eID_OverrideLib_OpFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eID_OverrideLib_OpFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eID_OverrideLib_OpFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eID_OverrideLib_PropTag(pub i16);
impl eID_OverrideLib_PropTag {
    pub const LIBOVERRIDE_PROP_OP_TAG_UNUSED: Self = Self(1);
    pub const LIBOVERRIDE_PROP_TAG_NEEDS_RETORE: Self = Self(2);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eID_OverrideLib_PropTag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eID_OverrideLib_PropTag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eID_OverrideLib_PropTag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eID_OverrideLib_PropTag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eID_OverrideLib_PropTag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eID_OverrideLib_PropTag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct IDOverrideLibraryPropertyOperation {
    pub next: Option<Box<IDOverrideLibraryPropertyOperation>>,
    pub prev: Option<Box<IDOverrideLibraryPropertyOperation>>,
    pub operation: eID_OverrideLib_Op,
    pub flag: eID_OverrideLib_OpFlag,
    pub tag: eID_OverrideLib_PropTag,
    pub _pad0: [u8; 2],
    pub subitem_reference_name: *mut core::ffi::c_char,
    pub subitem_local_name: *mut core::ffi::c_char,
    pub subitem_reference_index: i32,
    pub subitem_local_index: i32,
    pub subitem_reference_id: Option<Box<ID>>,
    pub subitem_local_id: Option<Box<ID>>,
    pub label: *mut core::ffi::c_char,
    pub tooltip: *mut core::ffi::c_char,
}
impl Default for IDOverrideLibraryPropertyOperation {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            operation: eID_OverrideLib_Op::LIBOVERRIDE_OP_NOOP,
            flag: eID_OverrideLib_OpFlag(0),
            tag: eID_OverrideLib_PropTag(0),
            _pad0: core::array::from_fn(|_| 0),
            subitem_reference_name: core::ptr::null_mut(),
            subitem_local_name: core::ptr::null_mut(),
            subitem_reference_index: 0,
            subitem_local_index: 0,
            subitem_reference_id: None,
            subitem_local_id: None,
            label: core::ptr::null_mut(),
            tooltip: core::ptr::null_mut(),
        }
    }
}

/// Flag set (originally an enum with bitwise operators); stored as `u32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eID_OverrideLib_Flag(pub u32);
impl eID_OverrideLib_Flag {
    pub const LIBOVERRIDE_FLAG_NO_HIERARCHY: Self = Self(1);
    pub const LIBOVERRIDE_FLAG_SYSTEM_DEFINED: Self = Self(2);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eID_OverrideLib_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eID_OverrideLib_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eID_OverrideLib_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eID_OverrideLib_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eID_OverrideLib_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eID_OverrideLib_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct IDOverrideLibraryProperty {
    pub next: Option<Box<IDOverrideLibraryProperty>>,
    pub prev: Option<Box<IDOverrideLibraryProperty>>,
    pub rna_path: *mut core::ffi::c_char,
    pub operations: ListBaseT<IDOverrideLibraryPropertyOperation>,
    pub tag: eID_OverrideLib_PropTag,
    pub _pad: [u8; 2],
    pub rna_prop_type: u32,
}
impl Default for IDOverrideLibraryProperty {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            rna_path: core::ptr::null_mut(),
            operations: ListBaseT::default(),
            tag: eID_OverrideLib_PropTag(0),
            _pad: core::array::from_fn(|_| 0),
            rna_prop_type: 0,
        }
    }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct IDOverrideLibrary {
    pub reference: Option<Box<ID>>,
    pub properties: ListBaseT<IDOverrideLibraryProperty>,
    pub hierarchy_root: Option<Box<ID>>,
    pub runtime: Option<Box<IDOverrideLibraryRuntime>>,
    pub flag: eID_OverrideLib_Flag,
    pub _pad_1: [u8; 4],
}
impl Default for IDOverrideLibrary {
    fn default() -> Self {
        Self {
            reference: None,
            properties: ListBaseT::default(),
            hierarchy_root: None,
            runtime: None,
            flag: eID_OverrideLib_Flag(0),
            _pad_1: core::array::from_fn(|_| 0),
        }
    }
}

/// Flag set (originally an enum with bitwise operators); stored as `i8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eID_RemapStatus(pub i8);
impl eID_RemapStatus {
    pub const ID_REMAP_IS_LINKED_DIRECT: Self = Self(1);
    pub const ID_REMAP_IS_USER_ONE_SKIPPED: Self = Self(2);
    pub const fn bits(self) -> i8 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eID_RemapStatus { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eID_RemapStatus { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eID_RemapStatus { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eID_RemapStatus { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eID_RemapStatus { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eID_RemapStatus { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct IDHash {
    pub data: [u8; 16],
}
impl Default for IDHash {
    fn default() -> Self {
        Self {
            data: Default::default(),
        }
    }
}
impl IDHash {
    pub fn hash(&self) -> u64 { u64::from_le_bytes(self.data[..8].try_into().unwrap()) }
    pub fn get_null() -> Self { Self::default() }
    pub fn is_null(&self) -> bool { *self == Self::get_null() }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug)]
#[repr(C)]
pub struct ID {
    pub next: *mut core::ffi::c_void,
    pub prev: *mut core::ffi::c_void,
    pub newid: Option<Box<ID>>,
    pub lib: Option<Box<Library>>,
    pub asset_data: Option<Box<AssetMetaData>>,
    pub name: [u8; 258],
    pub flag: i16,
    pub tag: i32,
    pub us: i32,
    pub icon_id: i32,
    pub recalc: u32,
    pub recalc_up_to_undo_push: u32,
    pub recalc_after_undo_push: u32,
    pub session_uid: u32,
    pub deep_hash: IDHash,
    pub properties: Option<Box<IDProperty>>,
    pub system_properties: Option<Box<IDProperty>>,
    pub _pad1: *mut core::ffi::c_void,
    pub override_library: Option<Box<IDOverrideLibrary>>,
    pub orig_id: Option<Box<ID>>,
    pub py_instance: *mut core::ffi::c_void,
    pub library_weak_reference: Option<Box<LibraryWeakReference>>,
    pub runtime: Option<Box<ID_Runtime>>,
}
impl Default for ID {
    fn default() -> Self {
        Self {
            next: core::ptr::null_mut(),
            prev: core::ptr::null_mut(),
            newid: None,
            lib: None,
            asset_data: None,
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
            properties: None,
            system_properties: None,
            _pad1: core::ptr::null_mut(),
            override_library: None,
            orig_id: None,
            py_instance: core::ptr::null_mut(),
            library_weak_reference: None,
            runtime: None,
        }
    }
}
impl ID {
    /// Two-character type code packed from the first name bytes.
    pub fn id_type(&self) -> i16 { i16::from_le_bytes([self.name[0], self.name[1]]) }
}

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug)]
#[repr(C)]
pub struct Library {
    pub id: ID,
    pub filepath: [u8; 1024],
    pub flag: u16,
    pub undo_runtime_tag: u16,
    pub _pad: [u8; 4],
    pub archive_parent_library: Option<Box<Library>>,
    pub packedfile: Option<Box<PackedFile>>,
    pub runtime: Option<Box<LibraryRuntime>>,
    pub _pad2: *mut core::ffi::c_void,
}
impl Default for Library {
    fn default() -> Self {
        Self {
            id: Default::default(),
            filepath: core::array::from_fn(|_| Default::default()),
            flag: 0,
            undo_runtime_tag: 0,
            _pad: core::array::from_fn(|_| 0),
            archive_parent_library: None,
            packedfile: None,
            runtime: None,
            _pad2: core::ptr::null_mut(),
        }
    }
}
impl Library { pub const ID_TYPE: ID_Type = ID_Type::ID_LI; }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct LibraryWeakReference {
    pub library_filepath: [u8; 1024],
    pub library_id_name: [u8; 258],
    pub _pad: [u8; 2],
}
impl Default for LibraryWeakReference {
    fn default() -> Self {
        Self {
            library_filepath: core::array::from_fn(|_| Default::default()),
            library_id_name: core::array::from_fn(|_| Default::default()),
            _pad: core::array::from_fn(|_| 0),
        }
    }
}

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ePreviewImage_Flag {
    PRV_CHANGED = 1,
    PRV_USER_EDITED = 2,
    PRV_RENDERING = 4,
}
impl Default for ePreviewImage_Flag { fn default() -> Self { Self::PRV_CHANGED } }

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct ePreviewImage_Tag(pub i16);
impl ePreviewImage_Tag {
    pub const PRV_TAG_DEFERRED_RENDERING: Self = Self(2);
    pub const PRV_TAG_DEFERRED_DELETE: Self = Self(4);
    pub const PRV_TAG_DEFERRED_INVALID: Self = Self(8);
    pub const PRV_TAG_RESTART_RENDERING: Self = Self(16);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for ePreviewImage_Tag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for ePreviewImage_Tag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for ePreviewImage_Tag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for ePreviewImage_Tag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for ePreviewImage_Tag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for ePreviewImage_Tag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Data-block / DNA struct; field order and padding fields match the
/// original so the in-memory layout stays .blend-compatible on 64-bit.
#[derive(Debug, Clone, PartialEq)]
#[repr(C)]
pub struct PreviewImage {
    pub h: [u32; 2],
    pub flag: [i16; 2],
    pub changed_timestamp: [i16; 2],
    pub rect: [Option<Box<u32>>; 2],
    pub runtime: Option<Box<PreviewImageRuntime>>,
}
impl Default for PreviewImage {
    fn default() -> Self {
        Self {
            h: core::array::from_fn(|_| 0),
            flag: core::array::from_fn(|_| 0),
            changed_timestamp: core::array::from_fn(|_| 0),
            rect: core::array::from_fn(|_| None),
            runtime: None,
        }
    }
}

/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eID_Flag(pub i16);
impl eID_Flag {
    pub const ID_FLAG_LIB_OVERRIDE_REAL: Self = Self(256);
    pub const ID_FLAG_FAKEUSER: Self = Self(512);
    pub const ID_FLAG_EMBEDDED_DATA: Self = Self(1024);
    pub const ID_FLAG_INDIRECT_WEAK_LINK: Self = Self(2048);
    pub const ID_FLAG_EMBEDDED_DATA_LIB_OVERRIDE: Self = Self(4096);
    pub const ID_FLAG_LIB_OVERRIDE_RESYNC_LEFTOVER: Self = Self(8192);
    pub const ID_FLAG_CLIPBOARD_MARK: Self = Self(16384);
    pub const ID_FLAG_LINKED_AND_PACKED: Self = Self(16385);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eID_Flag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eID_Flag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eID_Flag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eID_Flag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eID_Flag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eID_Flag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `i32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eID_Tag(pub i32);
impl eID_Tag {
    pub const ID_TAG_LOCAL: Self = Self(0);
    pub const ID_TAG_EXTERN: Self = Self(1);
    pub const ID_TAG_INDIRECT: Self = Self(2);
    pub const ID_TAG_RUNTIME: Self = Self(4);
    pub const ID_TAG_MISSING: Self = Self(8);
    pub const ID_TAG_EXTRAUSER: Self = Self(16);
    pub const ID_TAG_EXTRAUSER_SET: Self = Self(32);
    pub const ID_TAG_LIBOVERRIDE_REFOK: Self = Self(64);
    pub const ID_TAG_LIBOVERRIDE_AUTOREFRESH: Self = Self(128);
    pub const ID_TAG_LIBOVERRIDE_NEED_RESYNC: Self = Self(256);
    pub const ID_TAG_NEW: Self = Self(4096);
    pub const ID_TAG_PRE_EXISTING: Self = Self(8192);
    pub const ID_TAG_UNDO_OLD_ID_REUSED_UNCHANGED: Self = Self(131072);
    pub const ID_TAG_UNDO_OLD_ID_REUSED_NOUNDO: Self = Self(262144);
    pub const ID_TAG_UNDO_OLD_ID_REREAD_IN_PLACE: Self = Self(524288);
    pub const ID_TAG_TEMP_MAIN: Self = Self(1048576);
    pub const ID_TAG_NO_MAIN: Self = Self(2097152);
    pub const ID_TAG_LOCALIZED: Self = Self(4194304);
    pub const ID_TAG_COPIED_ON_EVAL: Self = Self(8388608);
    pub const ID_TAG_NO_USER_REFCOUNT: Self = Self(33554432);
    pub const ID_TAG_NOT_ALLOCATED: Self = Self(67108864);
    pub const ID_TAG_DOIT: Self = Self(67108865);
    pub const fn bits(self) -> i32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eID_Tag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eID_Tag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eID_Tag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eID_Tag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eID_Tag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eID_Tag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Flag set (originally an enum with bitwise operators); stored as `u32`
/// (the `ID.recalc*` fields). Alias/aggregate enumerators upstream
/// (`ID_RECALC_ANIMATION_NO_FLUSH = ID_RECALC_SYNC_TO_EVAL`,
/// `ID_RECALC_GEOMETRY_ALL_MODES`, `ID_RECALC_ALL = 0xffffffff`,
/// `ID_RECALC_PSYS_ALL`) are associated consts with the same values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct IDRecalcFlag(pub u32);
impl IDRecalcFlag {
    pub const ID_RECALC_TRANSFORM: Self = Self(1);
    pub const ID_RECALC_GEOMETRY: Self = Self(2);
    pub const ID_RECALC_ANIMATION: Self = Self(4);
    pub const ID_RECALC_PSYS_REDO: Self = Self(8);
    pub const ID_RECALC_PSYS_RESET: Self = Self(16);
    pub const ID_RECALC_PSYS_CHILD: Self = Self(32);
    pub const ID_RECALC_PSYS_PHYS: Self = Self(64);
    pub const ID_RECALC_SHADING: Self = Self(128);
    pub const ID_RECALC_SELECT: Self = Self(512);
    pub const ID_RECALC_BASE_FLAGS: Self = Self(1024);
    pub const ID_RECALC_POINT_CACHE: Self = Self(2048);
    pub const ID_RECALC_EDITORS: Self = Self(4096);
    pub const ID_RECALC_SYNC_TO_EVAL: Self = Self(8192);
    pub const ID_RECALC_SEQUENCER_STRIPS: Self = Self(16384);
    pub const ID_RECALC_FRAME_CHANGE: Self = Self(32768);
    pub const ID_RECALC_AUDIO_FPS: Self = Self(65536);
    pub const ID_RECALC_AUDIO_VOLUME: Self = Self(131072);
    pub const ID_RECALC_AUDIO_MUTE: Self = Self(262144);
    pub const ID_RECALC_AUDIO_LISTENER: Self = Self(524288);
    pub const ID_RECALC_AUDIO: Self = Self(1048576);
    pub const ID_RECALC_PARAMETERS: Self = Self(2097152);
    pub const ID_RECALC_SOURCE: Self = Self(8388608);
    pub const ID_RECALC_TAG_FOR_UNDO: Self = Self(16777216);
    pub const ID_RECALC_NTREE_OUTPUT: Self = Self(33554432);
    pub const ID_RECALC_HIERARCHY: Self = Self(67108864);
    pub const ID_RECALC_COMPOSITOR: Self = Self(134217728);
    pub const ID_RECALC_DYNAMIC_OVERRIDE: Self = Self(268435456);
    pub const ID_RECALC_PROVISION_29: Self = Self(536870912);
    pub const ID_RECALC_PROVISION_30: Self = Self(1073741824);
    pub const ID_RECALC_PROVISION_31: Self = Self(2147483648);
    pub const ID_RECALC_ANIMATION_NO_FLUSH: Self = Self::ID_RECALC_SYNC_TO_EVAL;
    pub const ID_RECALC_GEOMETRY_ALL_MODES: Self = Self(Self::ID_RECALC_GEOMETRY.0 | Self::ID_RECALC_SYNC_TO_EVAL.0);
    pub const ID_RECALC_ALL: Self = Self(0xffffffff);
    pub const ID_RECALC_PSYS_ALL: Self = Self(Self::ID_RECALC_PSYS_REDO.0 | Self::ID_RECALC_PSYS_RESET.0 | Self::ID_RECALC_PSYS_CHILD.0 | Self::ID_RECALC_PSYS_PHYS.0);
    pub const fn bits(self) -> u32 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl Default for IDRecalcFlag { fn default() -> Self { Self::ID_RECALC_TRANSFORM } }
impl core::ops::BitOr for IDRecalcFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for IDRecalcFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for IDRecalcFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for IDRecalcFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for IDRecalcFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for IDRecalcFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

/// Enumeration stored as `i32` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum eID_Index {
    INDEX_ID_LI = 0,
    INDEX_ID_AC = 1,
    INDEX_ID_GD_LEGACY = 2,
    INDEX_ID_NT = 3,
    INDEX_ID_VF = 4,
    INDEX_ID_TXT = 5,
    INDEX_ID_SO = 6,
    INDEX_ID_MSK = 7,
    INDEX_ID_IM = 8,
    INDEX_ID_MC = 9,
    INDEX_ID_TE = 10,
    INDEX_ID_MA = 11,
    INDEX_ID_LS = 12,
    INDEX_ID_WO = 13,
    INDEX_ID_CF = 14,
    INDEX_ID_PA = 15,
    INDEX_ID_KE = 16,
    INDEX_ID_AR = 17,
    INDEX_ID_ME = 18,
    INDEX_ID_CU_LEGACY = 19,
    INDEX_ID_MB = 20,
    INDEX_ID_CV = 21,
    INDEX_ID_PT = 22,
    INDEX_ID_VO = 23,
    INDEX_ID_LT = 24,
    INDEX_ID_LA = 25,
    INDEX_ID_CA = 26,
    INDEX_ID_SPK = 27,
    INDEX_ID_LP = 28,
    INDEX_ID_GP = 29,
    INDEX_ID_OV = 30,
    INDEX_ID_OB = 31,
    INDEX_ID_GR = 32,
    INDEX_ID_PAL = 33,
    INDEX_ID_PC = 34,
    INDEX_ID_BR = 35,
    INDEX_ID_SCE = 36,
    INDEX_ID_SCR = 37,
    INDEX_ID_WS = 38,
    INDEX_ID_WM = 39,
    INDEX_ID_NULL = 40,
}
impl Default for eID_Index { fn default() -> Self { Self::INDEX_ID_LI } }


/// Type code packed in the first two bytes of an ID name (the GS helper).
pub fn gs(name: &[u8]) -> i16 {
    if name.len() < 2 { return 0; }
    i16::from_le_bytes([name[0], name[1]])
}
pub fn id_fake_users(id: &ID) -> i32 {
    if id.flag & eID_Flag::ID_FLAG_FAKEUSER.bits() != 0 { 1 } else { 0 }
}
pub fn id_extra_users(id: &ID) -> i32 {
    if id.tag & eID_Tag::ID_TAG_EXTRAUSER.bits() != 0 { 1 } else { 0 }
}
pub fn id_extra_real_users(id: &ID) -> i32 {
    if id.tag & eID_Tag::ID_TAG_EXTRAUSER_SET.bits() != 0 { 1 } else { 0 }
}
pub fn id_real_users(id: &ID) -> i32 { id.us - id_fake_users(id) }
pub fn id_refcounting_users(id: &ID) -> i32 { id_real_users(id) - id_extra_real_users(id) }
pub fn id_check_undo(id: &ID) -> bool {
    !matches!(gs(&id.name), x if x == ID_Type::ID_SCR as i16 || x == ID_Type::ID_WM as i16
        || x == ID_Type::ID_WS as i16 || x == ID_Type::ID_BR as i16)
}
pub fn id_missing(id: &ID) -> bool { id.tag & eID_Tag::ID_TAG_MISSING.bits() != 0 }
pub fn id_is_linked(id: &ID) -> bool { id.lib.is_some() }
pub fn id_is_packed(id: &ID) -> bool {
    id_is_linked(id) && id.flag & eID_Flag::ID_FLAG_LINKED_AND_PACKED.bits() != 0
}
pub fn id_type_supports_asset_editable(id_type: ID_Type) -> bool {
    matches!(id_type, ID_Type::ID_BR | ID_Type::ID_TE | ID_Type::ID_NT | ID_Type::ID_IM
        | ID_Type::ID_PC | ID_Type::ID_MA)
}
pub fn id_is_override_library_real(id: &ID) -> bool {
    id.flag & eID_Flag::ID_FLAG_LIB_OVERRIDE_REAL.bits() != 0
        && id.override_library.as_ref().is_some_and(|o| o.reference.is_some())
}
pub fn id_is_override_library_virtual(id: &ID) -> bool {
    id.flag & eID_Flag::ID_FLAG_EMBEDDED_DATA_LIB_OVERRIDE.bits() != 0
        && id.override_library.is_none()
}
pub fn id_is_override_library(id: &ID) -> bool {
    id_is_override_library_real(id) || id_is_override_library_virtual(id)
}
pub fn id_is_asset(id: &ID) -> bool { id.asset_data.is_some() }
pub fn id_type_use_copy_on_eval(id_type: ID_Type) -> bool {
    !matches!(id_type, ID_Type::ID_LI | ID_Type::ID_SCR | ID_Type::ID_VF | ID_Type::ID_BR
        | ID_Type::ID_WM | ID_Type::ID_PAL | ID_Type::ID_PC | ID_Type::ID_WS | ID_Type::ID_IM)
}
pub fn id_type_supports_params_without_cow(id_type: ID_Type) -> bool {
    id_type == ID_Type::ID_ME
}
pub fn id_type_is_deprecated(_id_type: ID_Type) -> bool { false }


// ---- Duplicated neighbour types (used by value in this file) ----

// From DNA_ID_enums.h:
/// Enumeration stored as `i8` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum eIDPropertyType {
    IDP_STRING = 0,
    IDP_INT = 1,
    IDP_FLOAT = 2,
    IDP_ARRAY = 5,
    IDP_GROUP = 6,
    IDP_ID = 7,
    IDP_DOUBLE = 8,
    IDP_IDPARRAY = 9,
    IDP_BOOLEAN = 10,
    IDP_CURVE_MAPPING = 64,
    IDP_COLOR_BAND = 65,
    IDP_CURVE_PROFILE = 66,
}
impl Default for eIDPropertyType { fn default() -> Self { Self::IDP_STRING } }

// From DNA_ID_enums.h:
/// Flag set (originally an enum with bitwise operators); stored as `i16`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(transparent)]
pub struct eIDPropertyFlag(pub i16);
impl eIDPropertyFlag {
    pub const IDP_FLAG_OVERRIDABLE_LIBRARY: Self = Self(1);
    pub const IDP_FLAG_OVERRIDELIBRARY_LOCAL: Self = Self(2);
    pub const IDP_FLAG_STATIC_TYPE: Self = Self(16);
    pub const IDP_FLAG_GHOST: Self = Self(128);
    pub const fn bits(self) -> i16 { self.0 }
    pub const fn contains(self, other: Self) -> bool { self.0 & other.0 == other.0 }
}
impl core::ops::BitOr for eIDPropertyFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eIDPropertyFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eIDPropertyFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::BitOrAssign for eIDPropertyFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eIDPropertyFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }
impl core::ops::Not for eIDPropertyFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }

// From DNA_ID_enums.h:
/// Enumeration stored as `u16` in the original layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum ID_Type {
    ID_SCE = 17235,
    ID_LI = 18764,
    ID_OB = 16975,
    ID_ME = 17741,
    ID_CU_LEGACY = 21827,
    ID_MB = 16973,
    ID_MA = 16717,
    ID_TE = 17748,
    ID_IM = 19785,
    ID_LT = 21580,
    ID_LA = 16716,
    ID_CA = 16707,
    ID_KE = 17739,
    ID_WO = 20311,
    ID_SCR = 21075,
    ID_VF = 18006,
    ID_TXT = 22612,
    ID_SPK = 19283,
    ID_SO = 20307,
    ID_GR = 21063,
    ID_AR = 21057,
    ID_AC = 17217,
    ID_NT = 21582,
    ID_BR = 21058,
    ID_PA = 16720,
    ID_GD_LEGACY = 17479,
    ID_WM = 19799,
    ID_MC = 17229,
    ID_MSK = 21325,
    ID_LS = 21324,
    ID_PAL = 19536,
    ID_PC = 17232,
    ID_CF = 17987,
    ID_WS = 21335,
    ID_LP = 20556,
    ID_CV = 22083,
    ID_PT = 21584,
    ID_VO = 20310,
    ID_GP = 20551,
    ID_OV = 22095,
}
impl Default for ID_Type { fn default() -> Self { Self::ID_SCE } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn enum_eid_overridelib_op_values() {
        assert_eq!(eID_OverrideLib_Op::LIBOVERRIDE_OP_NOOP as i64, 0);
        assert_eq!(eID_OverrideLib_Op::LIBOVERRIDE_OP_REPLACE as i64, 1);
        assert_eq!(eID_OverrideLib_Op::LIBOVERRIDE_OP_ADD as i64, 101);
    }
    #[test] fn enum_eid_overridelib_opflag_values() {
        assert_eq!(eID_OverrideLib_OpFlag::LIBOVERRIDE_OP_FLAG_MANDATORY.bits(), 1);
        assert_eq!(eID_OverrideLib_OpFlag::LIBOVERRIDE_OP_FLAG_LOCKED.bits(), 2);
        assert_eq!(eID_OverrideLib_OpFlag::LIBOVERRIDE_OP_FLAG_IDPOINTER_MATCH_REFERENCE.bits(), 256);
    }
    #[test] fn enum_eid_overridelib_proptag_values() {
        assert_eq!(eID_OverrideLib_PropTag::LIBOVERRIDE_PROP_OP_TAG_UNUSED.bits(), 1);
        assert_eq!(eID_OverrideLib_PropTag::LIBOVERRIDE_PROP_TAG_NEEDS_RETORE.bits(), 2);
    }
    #[test] fn enum_eid_overridelib_flag_values() {
        assert_eq!(eID_OverrideLib_Flag::LIBOVERRIDE_FLAG_NO_HIERARCHY.bits(), 1);
        assert_eq!(eID_OverrideLib_Flag::LIBOVERRIDE_FLAG_SYSTEM_DEFINED.bits(), 2);
    }
    #[test] fn enum_eid_remapstatus_values() {
        assert_eq!(eID_RemapStatus::ID_REMAP_IS_LINKED_DIRECT.bits(), 1);
        assert_eq!(eID_RemapStatus::ID_REMAP_IS_USER_ONE_SKIPPED.bits(), 2);
    }
    #[test] fn enum_epreviewimage_flag_values() {
        assert_eq!(ePreviewImage_Flag::PRV_CHANGED as i64, 1);
        assert_eq!(ePreviewImage_Flag::PRV_USER_EDITED as i64, 2);
        assert_eq!(ePreviewImage_Flag::PRV_RENDERING as i64, 4);
    }
    #[test] fn enum_epreviewimage_tag_values() {
        assert_eq!(ePreviewImage_Tag::PRV_TAG_DEFERRED_RENDERING.bits(), 2);
        assert_eq!(ePreviewImage_Tag::PRV_TAG_DEFERRED_DELETE.bits(), 4);
        assert_eq!(ePreviewImage_Tag::PRV_TAG_DEFERRED_INVALID.bits(), 8);
    }
    #[test] fn enum_eid_flag_values() {
        assert_eq!(eID_Flag::ID_FLAG_LIB_OVERRIDE_REAL.bits(), 256);
        assert_eq!(eID_Flag::ID_FLAG_FAKEUSER.bits(), 512);
        assert_eq!(eID_Flag::ID_FLAG_EMBEDDED_DATA.bits(), 1024);
    }
    #[test] fn struct_layout_sizes() {
        assert_eq!(core::mem::size_of::<IDPropertyUIData>(), 16, "IDPropertyUIData");
        assert_eq!(core::mem::size_of::<IDPropertyUIDataEnumItem>(), 32, "IDPropertyUIDataEnumItem");
        assert_eq!(core::mem::size_of::<IDPropertyUIDataInt>(), 64, "IDPropertyUIDataInt");
        assert_eq!(core::mem::size_of::<IDPropertyUIDataBool>(), 32, "IDPropertyUIDataBool");
        assert_eq!(core::mem::size_of::<IDPropertyUIDataFloat>(), 80, "IDPropertyUIDataFloat");
        assert_eq!(core::mem::size_of::<IDPropertyUIDataString>(), 24, "IDPropertyUIDataString");
        assert_eq!(core::mem::size_of::<IDPropertyUIDataID>(), 24, "IDPropertyUIDataID");
        assert_eq!(core::mem::size_of::<IDPropertyData>(), 40, "IDPropertyData");
        assert_eq!(core::mem::size_of::<IDProperty>(), 144, "IDProperty");
        assert_eq!(core::mem::size_of::<IDOverrideLibraryPropertyOperation>(), 80, "IDOverrideLibraryPropertyOperation");
        assert_eq!(core::mem::size_of::<IDOverrideLibraryProperty>(), 48, "IDOverrideLibraryProperty");
        assert_eq!(core::mem::size_of::<IDOverrideLibrary>(), 48, "IDOverrideLibrary");
        assert_eq!(core::mem::size_of::<IDHash>(), 16, "IDHash");
        assert_eq!(core::mem::size_of::<ID>(), 408, "ID");
        assert_eq!(core::mem::size_of::<Library>(), 1472, "Library");
        assert_eq!(core::mem::size_of::<LibraryWeakReference>(), 1284, "LibraryWeakReference");
        assert_eq!(core::mem::size_of::<PreviewImage>(), 40, "PreviewImage");
    }
    #[test] fn struct_defaults() {
        assert_eq!(IDPropertyUIData::default().rna_subtype, 0);
        assert_eq!(IDPropertyUIDataEnumItem::default().value, 0);
        assert_eq!(IDPropertyUIDataInt::default().default_array_len, 0);
        assert_eq!(IDPropertyUIDataBool::default().default_array_len, 0);
        assert_eq!(IDPropertyUIDataFloat::default().default_array_len, 0);
        assert_eq!(IDPropertyUIDataID::default().id_type, 0);
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for IDPropertyData {
    fn clone(&self) -> Self {
        Self { pointer: self.pointer, group: self.group.clone(), children_map: self.children_map.clone(), val: self.val.clone(), val2: self.val2.clone() }
    }
}
impl PartialEq for IDPropertyData {
    fn eq(&self, other: &Self) -> bool {
        self.pointer == other.pointer && self.group == other.group && self.children_map == other.children_map && self.val == other.val && self.val2 == other.val2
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
impl Clone for Library {
    fn clone(&self) -> Self {
        Self { id: self.id.clone(), filepath: self.filepath.clone(), flag: self.flag.clone(), undo_runtime_tag: self.undo_runtime_tag.clone(), _pad: self._pad.clone(), archive_parent_library: self.archive_parent_library.clone(), packedfile: self.packedfile.clone(), runtime: self.runtime.clone(), _pad2: self._pad2 }
    }
}
impl PartialEq for Library {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.filepath == other.filepath && self.flag == other.flag && self.undo_runtime_tag == other.undo_runtime_tag && self._pad == other._pad && self.archive_parent_library == other.archive_parent_library && self.packedfile == other.packedfile && self.runtime == other.runtime && self._pad2 == other._pad2
    }
}
