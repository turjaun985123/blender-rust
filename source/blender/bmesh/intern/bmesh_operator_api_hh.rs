// Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_operator_api.hh`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Operator/slot type system: operators are logical, executable mesh
// modules; each has named input/output slots (numbers, element
// buffers, mappings, pointers, vectors, matrices) and private tool-flag
// layers. Operators must never read header flags directly — selected
// elements are fed in through slots.
// Omission: C union slot storage, `void *` payloads and the MemArena
// become the typed `BmOpSlotData` enum (pointers are opaque ids);
// format-string call/init (`BMO_op_callf` etc.) is implemented in the
// `bmesh_operators.cc` port over typed arguments instead of varargs.
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_operator_api.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 848;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

/// Element type bits (`BMHeader.htype`).
pub const BM_VERT: u8 = 1;
pub const BM_EDGE: u8 = 2;
pub const BM_LOOP: u8 = 4;
pub const BM_FACE: u8 = 8;
pub const BM_ALL: u8 = BM_VERT | BM_EDGE | BM_LOOP | BM_FACE;
pub const BM_ALL_NOLOOP: u8 = BM_VERT | BM_EDGE | BM_FACE;

/// A mesh element reference (loops cannot be put in slots).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BmElem {
    Vert(usize),
    Edge(usize),
    Face(usize),
}

impl BmElem {
    pub fn htype(self) -> u8 {
        match self {
            Self::Vert(_) => BM_VERT,
            Self::Edge(_) => BM_EDGE,
            Self::Face(_) => BM_FACE,
        }
    }
    pub fn index(self) -> usize {
        match self {
            Self::Vert(i) | Self::Edge(i) | Self::Face(i) => i,
        }
    }
}

/// One tool-flag layer entry for an element (`BMFlagLayer`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BmFlagLayer {
    pub f: i16,
}

/// Slot types. Values are ABI (slot type arrays are sentinel-terminated
/// upstream; here `Option`/slices carry the length). After `Vec`,
/// everything is a dynamically allocated array; the gap is for growth
/// and the buffer/mapping values must stay as they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum BmOpSlotType {
    Bool = 1,
    Int = 2,
    Flt = 3,
    /// Pointer to object/scene/etc. Never element arrays.
    Ptr = 4,
    Mat = 5,
    Vec = 8,
    ElementBuf = 9,
    Mapping = 10,
}

pub const BMO_OP_SLOT_TOTAL_TYPES: usize = 11;

impl BmOpSlotType {
    pub fn from_i32(v: i32) -> Option<Self> {
        Some(match v {
            1 => Self::Bool,
            2 => Self::Int,
            3 => Self::Flt,
            4 => Self::Ptr,
            5 => Self::Mat,
            8 => Self::Vec,
            9 => Self::ElementBuf,
            10 => Self::Mapping,
            _ => return None,
        })
    }
    pub fn is_dynamic(self) -> bool {
        matches!(self, Self::ElementBuf | Self::Mapping)
    }
}

/// Element-buffer subtype: element type mask, plus single-element mark.
pub mod elem_subtype {
    use super::{BM_EDGE, BM_FACE, BM_VERT};
    pub const VERT: i32 = BM_VERT as i32;
    pub const EDGE: i32 = BM_EDGE as i32;
    pub const FACE: i32 = BM_FACE as i32;
    pub const IS_SINGLE: i32 = (BM_FACE as i32) << 1;
}
/// Mapping subtype values (non-overlapping with other subtypes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BmOpSlotSubTypeMap {
    Empty = 64, // used as a set; value unused
    Elem = 65,
    Flt = 66,
    Int = 67,
    Bool = 68,
    Internal = 69, // not convertible from Python
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BmOpSlotSubTypePtr {
    BMesh = 100,
    Scene = 101,
    Object = 102,
    Mesh = 103,
    Struct = 104,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BmOpSlotSubTypeInt {
    Enum = 200,
    Flag = 201,
}

/// Typed replacement for the subtype union.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BmOpSlotSubType {
    None,
    Elem(i32),
    Map(BmOpSlotSubTypeMap),
    Ptr(BmOpSlotSubTypePtr),
    Int(BmOpSlotSubTypeInt),
}

impl BmOpSlotSubType {
    pub fn as_i32(self) -> i32 {
        match self {
            Self::None => 0,
            Self::Elem(v) => v,
            Self::Map(v) => v as i32,
            Self::Ptr(v) => v as i32,
            Self::Int(v) => v as i32,
        }
    }
}

/// One named enum/flag value for an int slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BmoFlagSet {
    pub value: i32,
    pub identifier: &'static str,
}

/// Values stored in mapping slots (upstream copies the value bytes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BmOpMapValue {
    Empty,
    Elem(BmElem),
    Flt(f32),
    Int(i32),
    Bool(bool),
    /// Opaque internal pointer id.
    Ptr(u64),
}

/// Typed slot payload (upstream `BMOpSlot.data` union).
#[derive(Clone, Debug, PartialEq)]
pub enum BmOpSlotData {
    Bool(bool),
    Int(i32),
    Flt(f32),
    /// Opaque pointer id (scene/object/mesh/bmesh/struct).
    Ptr(Option<u64>),
    /// Always stored 4x4, even when set from a 3x3.
    Mat(Option<[[f32; 4]; 4]>),
    Vec([f32; 3]),
    ElementBuf(Vec<BmElem>),
    Mapping(HashMap<BmElem, BmOpMapValue>),
}

impl BmOpSlotData {
    pub fn default_for(slot_type: BmOpSlotType) -> Self {
        match slot_type {
            BmOpSlotType::Bool => Self::Bool(false),
            BmOpSlotType::Int => Self::Int(0),
            BmOpSlotType::Flt => Self::Flt(0.0),
            BmOpSlotType::Ptr => Self::Ptr(None),
            BmOpSlotType::Mat => Self::Mat(None),
            BmOpSlotType::Vec => Self::Vec([0.0; 3]),
            BmOpSlotType::ElementBuf => Self::ElementBuf(Vec::new()),
            BmOpSlotType::Mapping => Self::Mapping(HashMap::new()),
        }
    }
    /// Element/mapping length; 0 for scalar slots (upstream `len`).
    pub fn len(&self) -> usize {
        match self {
            Self::ElementBuf(v) => v.len(),
            Self::Mapping(m) => m.len(),
            Self::Mat(Some(_)) => 4,
            _ => 0,
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BmOpSlot {
    pub slot_name: &'static str,
    pub slot_type: BmOpSlotType,
    pub slot_subtype: BmOpSlotSubType,
    pub data: BmOpSlotData,
    /// Enum/flag values for int slots with an int subtype.
    pub enum_flags: &'static [BmoFlagSet],
}

impl BmOpSlot {
    pub fn new(
        slot_name: &'static str,
        slot_type: BmOpSlotType,
        slot_subtype: BmOpSlotSubType,
        enum_flags: &'static [BmoFlagSet],
    ) -> Self {
        let mut data = BmOpSlotData::default_for(slot_type);
        // Enum/flag int slots default to the first enum value.
        if slot_type == BmOpSlotType::Int
            && matches!(slot_subtype, BmOpSlotSubType::Int(_))
            && !enum_flags.is_empty()
        {
            data = BmOpSlotData::Int(enum_flags[0].value);
        }
        Self { slot_name, slot_type, slot_subtype, data, enum_flags }
    }
    pub fn as_bool(&self) -> bool {
        matches!(self.data, BmOpSlotData::Bool(true))
    }
    pub fn as_int(&self) -> i32 {
        match self.data {
            BmOpSlotData::Int(i) => i,
            BmOpSlotData::Bool(b) => b as i32,
            _ => 0,
        }
    }
    pub fn as_float(&self) -> f32 {
        match self.data {
            BmOpSlotData::Flt(f) => f,
            _ => 0.0,
        }
    }
    pub fn as_vec(&self) -> [f32; 3] {
        match self.data {
            BmOpSlotData::Vec(v) => v,
            _ => [0.0; 3],
        }
    }
    pub fn as_buffer(&self) -> &[BmElem] {
        match &self.data {
            BmOpSlotData::ElementBuf(v) => v,
            _ => &[],
        }
    }
}

/// Maximum slots per direction (expanded for the bevel operator).
pub const BMO_OP_MAX_SLOTS: usize = 21;
pub const MAX_SLOTNAME: usize = 32;

/// `BMOpDefine.type_flag` bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BmOpTypeFlag(pub i32);
impl BmOpTypeFlag {
    pub const NOP: Self = Self(0);
    /// Switch from multires tangent space to absolute coordinates.
    pub const UNTAN_MULTIRES: Self = Self(1 << 0);
    pub const NORMALS_CALC: Self = Self(1 << 1);
    pub const SELECT_FLUSH: Self = Self(1 << 2);
    pub const SELECT_VALIDATE: Self = Self(1 << 3);
    pub const INVALIDATE_CLNOR_ALL: Self = Self(1 << 4);
    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl std::ops::BitOr for BmOpTypeFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

/// Runtime operator flags.
pub const BMO_FLAG_RESPECT_HIDE: i32 = 1;
pub const BMO_FLAG_DEFAULTS: i32 = BMO_FLAG_RESPECT_HIDE;

/// Static slot declaration inside an operator definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BmoSlotType {
    pub name: &'static str,
    pub slot_type: BmOpSlotType,
    pub subtype: BmOpSlotSubType,
    pub enum_flags: &'static [BmoFlagSet],
}

impl BmoSlotType {
    pub const fn new(name: &'static str, slot_type: BmOpSlotType) -> Self {
        Self { name, slot_type, subtype: BmOpSlotSubType::None, enum_flags: &[] }
    }
    pub const fn elem(name: &'static str, elem_mask: i32) -> Self {
        Self {
            name,
            slot_type: BmOpSlotType::ElementBuf,
            subtype: BmOpSlotSubType::Elem(elem_mask),
            enum_flags: &[],
        }
    }
}

/// Static operator definition. Exec/init are identified by callback
/// name (see `bmesh_operators_private.hh` port); the runtime port binds
/// them to functions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BmOpDefine {
    pub opname: &'static str,
    pub slot_types_in: &'static [BmoSlotType],
    pub slot_types_out: &'static [BmoSlotType],
    pub init: Option<&'static str>,
    pub exec: &'static str,
    pub type_flag: BmOpTypeFlag,
}

/// A live operator instance.
#[derive(Clone, Debug, PartialEq)]
pub struct BmOperator {
    pub slots_in: Vec<BmOpSlot>,
    pub slots_out: Vec<BmOpSlot>,
    pub exec: &'static str,
    /// Index into the operator definitions table.
    pub opcode: usize,
    pub type_flag: BmOpTypeFlag,
    /// Runtime options (`BMO_FLAG_*`).
    pub flag: i32,
}

impl BmOperator {
    pub fn slot_in(&self, name: &str) -> Option<&BmOpSlot> {
        self.slots_in.iter().find(|s| s.slot_name == name)
    }
    pub fn slot_in_mut(&mut self, name: &str) -> Option<&mut BmOpSlot> {
        self.slots_in.iter_mut().find(|s| s.slot_name == name)
    }
    pub fn slot_out(&self, name: &str) -> Option<&BmOpSlot> {
        self.slots_out.iter().find(|s| s.slot_name == name)
    }
    pub fn slot_out_mut(&mut self, name: &str) -> Option<&mut BmOpSlot> {
        self.slots_out.iter_mut().find(|s| s.slot_name == name)
    }
}

/// Delete-operator `context` slot values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BmoDeleteContext {
    Verts = 1,
    Edges = 2,
    OnlyFaces = 3,
    EdgesFaces = 4,
    Faces = 5,
    /// Like `Faces`, but keeps edges on face boundaries.
    FacesKeepBoundary = 6,
    OnlyTagged = 7,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BmoSymmDirection {
    NegativeX = 0,
    NegativeY = 1,
    NegativeZ = 2,
    PositiveX = 3,
    PositiveY = 4,
    PositiveZ = 5,
}

/// Dissolve-limit delimiters (bitmask).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BmoDelimit(pub i32);
impl BmoDelimit {
    pub const NORMAL: Self = Self(1 << 0);
    pub const MATERIAL: Self = Self(1 << 1);
    pub const SEAM: Self = Self(1 << 2);
    pub const SHARP: Self = Self(1 << 3);
    pub const UV: Self = Self(1 << 4);
    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl std::ops::BitOr for BmoDelimit {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

/// Iterator over an element-buffer or mapping slot (`BMOIter`); contents
/// are private upstream, here it is a plain Rust iterator state.
#[derive(Clone, Debug)]
pub struct BmoIter {
    pub items: Vec<(BmElem, Option<BmOpMapValue>)>,
    pub cur: usize,
    /// Bitwise `&` with element htype; 0 means unrestricted (mappings).
    pub restrictmask: u8,
}

impl Iterator for BmoIter {
    type Item = BmElem;
    fn next(&mut self) -> Option<BmElem> {
        while self.cur < self.items.len() {
            let (ele, _) = self.items[self.cur];
            self.cur += 1;
            if self.restrictmask == 0 || ele.htype() & self.restrictmask != 0 {
                return Some(ele);
            }
        }
        None
    }
}

impl BmoIter {
    pub fn new(slot: &BmOpSlot, restrictmask: u8) -> Self {
        let items = match &slot.data {
            BmOpSlotData::ElementBuf(v) => v.iter().map(|&e| (e, None)).collect(),
            BmOpSlotData::Mapping(m) => m.iter().map(|(&k, &v)| (k, Some(v))).collect(),
            _ => Vec::new(),
        };
        Self { items, cur: 0, restrictmask }
    }
    /// Value paired with the most recently yielded mapping key.
    pub fn map_value(&self) -> Option<BmOpMapValue> {
        if self.cur == 0 {
            None
        } else {
            self.items[self.cur - 1].1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slot_types_and_defaults() {
        assert_eq!(BmOpSlotType::from_i32(9), Some(BmOpSlotType::ElementBuf));
        assert_eq!(BmOpSlotType::from_i32(6), None);
        assert!(BmOpSlotType::Mapping.is_dynamic());
        assert_eq!(elem_subtype::IS_SINGLE, 16);
        assert_eq!(BmOpSlotSubType::Map(BmOpSlotSubTypeMap::Flt).as_i32(), 66);
        static FLAGS: &[BmoFlagSet] = &[BmoFlagSet { value: 5, identifier: "FACES" }];
        let slot = BmOpSlot::new(
            "context",
            BmOpSlotType::Int,
            BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum),
            FLAGS,
        );
        assert_eq!(slot.as_int(), 5, "enum slot defaults to first value");
        assert_eq!(BmElem::Face(3).htype(), BM_FACE);
    }
    #[test]
    fn iter_restricts() {
        let mut slot = BmOpSlot::new(
            "geom",
            BmOpSlotType::ElementBuf,
            BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::FACE),
            &[],
        );
        slot.data = BmOpSlotData::ElementBuf(vec![BmElem::Vert(0), BmElem::Face(1), BmElem::Vert(2)]);
        let got: Vec<_> = BmoIter::new(&slot, BM_VERT).collect();
        assert_eq!(got, vec![BmElem::Vert(0), BmElem::Vert(2)]);
    }
}
