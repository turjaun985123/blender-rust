//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_operator_api_inline.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Inline tool-flag access and mapping-slot insert/get helpers. Tool
//! code must never put junk in header flags; it uses these per-operator
//! flag layers instead. Upstream packs scalar map values into a
//! pointer-sized union; here values are typed. Original behaviour
//! reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_operator_api_inline.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 227;
/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::collections::HashMap;

/// One tool-flag layer entry (`BMFlagLayer`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BmFlagLayer {
    pub f: i16,
}

/// Tool-flag state of a mesh: one flag value per element per nesting
/// level. `toolflag_index` selects the current operator's layer;
/// upstream asserts `use_toolflags` on every access.
#[derive(Clone, Debug, Default)]
pub struct BmToolFlags {
    pub use_toolflags: bool,
    pub toolflag_index: usize,
    /// Layers per element: `oflags[element][layer]`.
    pub oflags: Vec<Vec<BmFlagLayer>>,
}

impl BmToolFlags {
    pub fn new(tot_elem: usize, tot_layers: usize) -> Self {
        Self {
            use_toolflags: true,
            toolflag_index: 0,
            oflags: vec![vec![BmFlagLayer::default(); tot_layers]; tot_elem],
        }
    }
    fn layer(&self, ele: usize) -> &BmFlagLayer {
        debug_assert!(self.use_toolflags);
        &self.oflags[ele][self.toolflag_index]
    }
    fn layer_mut(&mut self, ele: usize) -> &mut BmFlagLayer {
        debug_assert!(self.use_toolflags);
        let idx = self.toolflag_index;
        &mut self.oflags[ele][idx]
    }
}

/// `_bmo_elem_flag_test`: raw masked bits.
pub fn bmo_elem_flag_test(bm: &BmToolFlags, ele: usize, oflag: i16) -> i16 {
    bm.layer(ele).f & oflag
}
pub fn bmo_elem_flag_test_bool(bm: &BmToolFlags, ele: usize, oflag: i16) -> bool {
    bm.layer(ele).f & oflag != 0
}
pub fn bmo_elem_flag_enable(bm: &mut BmToolFlags, ele: usize, oflag: i16) {
    bm.layer_mut(ele).f |= oflag;
}
pub fn bmo_elem_flag_disable(bm: &mut BmToolFlags, ele: usize, oflag: i16) {
    bm.layer_mut(ele).f &= !oflag;
}
pub fn bmo_elem_flag_set(bm: &mut BmToolFlags, ele: usize, oflag: i16, val: bool) {
    if val {
        bmo_elem_flag_enable(bm, ele, oflag);
    } else {
        bmo_elem_flag_disable(bm, ele, oflag);
    }
}
pub fn bmo_elem_flag_toggle(bm: &mut BmToolFlags, ele: usize, oflag: i16) {
    bm.layer_mut(ele).f ^= oflag;
}

/// Mapping-slot subtypes (values match the operator API header).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BmOpSlotSubTypeMap {
    Empty = 64,
    Elem = 65,
    Flt = 66,
    Int = 67,
    Bool = 68,
    Internal = 69,
}

/// Typed mapping value (upstream stores these in a pointer-sized union
/// or copies them into the hash).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BmOpMapValue {
    Empty,
    Elem(u64),
    Flt(f32),
    Int(i32),
    Bool(bool),
    Ptr(u64),
}

/// A mapping slot: element id -> value, with its declared subtype.
/// Insert helpers assert the subtype, as upstream.
#[derive(Clone, Debug, Default)]
pub struct BmOpMapSlot {
    pub subtype: Option<BmOpSlotSubTypeMap>,
    pub map: HashMap<u64, BmOpMapValue>,
}

impl BmOpMapSlot {
    pub fn new(subtype: BmOpSlotSubTypeMap) -> Self {
        Self { subtype: Some(subtype), map: HashMap::new() }
    }
    fn insert(&mut self, subtype: BmOpSlotSubTypeMap, ele: u64, val: BmOpMapValue) {
        debug_assert_eq!(self.subtype, Some(subtype));
        self.map.insert(ele, val);
    }
    pub fn contains(&self, ele: u64) -> bool {
        self.map.contains_key(&ele)
    }
    pub fn data_get(&self, ele: u64) -> Option<&BmOpMapValue> {
        self.map.get(&ele)
    }
    pub fn len(&self) -> usize {
        self.map.len()
    }
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}

pub fn bmo_slot_map_int_insert(slot: &mut BmOpMapSlot, ele: u64, val: i32) {
    slot.insert(BmOpSlotSubTypeMap::Int, ele, BmOpMapValue::Int(val));
}
pub fn bmo_slot_map_bool_insert(slot: &mut BmOpMapSlot, ele: u64, val: bool) {
    slot.insert(BmOpSlotSubTypeMap::Bool, ele, BmOpMapValue::Bool(val));
}
pub fn bmo_slot_map_float_insert(slot: &mut BmOpMapSlot, ele: u64, val: f32) {
    slot.insert(BmOpSlotSubTypeMap::Flt, ele, BmOpMapValue::Flt(val));
}
/// Internal-pointer insert: do not use for non-operator-api memory.
pub fn bmo_slot_map_ptr_insert(slot: &mut BmOpMapSlot, ele: u64, val: u64) {
    slot.insert(BmOpSlotSubTypeMap::Internal, ele, BmOpMapValue::Ptr(val));
}
pub fn bmo_slot_map_elem_insert(slot: &mut BmOpMapSlot, ele: u64, val: u64) {
    slot.insert(BmOpSlotSubTypeMap::Elem, ele, BmOpMapValue::Elem(val));
}
/// Set-style insert with no value.
pub fn bmo_slot_map_empty_insert(slot: &mut BmOpMapSlot, ele: u64) {
    slot.insert(BmOpSlotSubTypeMap::Empty, ele, BmOpMapValue::Empty);
}

pub fn bmo_slot_map_contains(slot: &BmOpMapSlot, ele: u64) -> bool {
    slot.contains(ele)
}
/// Missing keys read as the zero value, as upstream.
pub fn bmo_slot_map_float_get(slot: &BmOpMapSlot, ele: u64) -> f32 {
    debug_assert_eq!(slot.subtype, Some(BmOpSlotSubTypeMap::Flt));
    match slot.data_get(ele) {
        Some(BmOpMapValue::Flt(f)) => *f,
        _ => 0.0,
    }
}
pub fn bmo_slot_map_int_get(slot: &BmOpMapSlot, ele: u64) -> i32 {
    debug_assert_eq!(slot.subtype, Some(BmOpSlotSubTypeMap::Int));
    match slot.data_get(ele) {
        Some(BmOpMapValue::Int(i)) => *i,
        _ => 0,
    }
}
pub fn bmo_slot_map_bool_get(slot: &BmOpMapSlot, ele: u64) -> bool {
    debug_assert_eq!(slot.subtype, Some(BmOpSlotSubTypeMap::Bool));
    match slot.data_get(ele) {
        Some(BmOpMapValue::Bool(b)) => *b,
        _ => false,
    }
}
pub fn bmo_slot_map_ptr_get(slot: &BmOpMapSlot, ele: u64) -> Option<u64> {
    debug_assert_eq!(slot.subtype, Some(BmOpSlotSubTypeMap::Internal));
    match slot.data_get(ele) {
        Some(BmOpMapValue::Ptr(p)) => Some(*p),
        _ => None,
    }
}
pub fn bmo_slot_map_elem_get(slot: &BmOpMapSlot, ele: u64) -> Option<u64> {
    debug_assert_eq!(slot.subtype, Some(BmOpSlotSubTypeMap::Elem));
    match slot.data_get(ele) {
        Some(BmOpMapValue::Elem(e)) => Some(*e),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tool_flags() {
        let mut bm = BmToolFlags::new(3, 2);
        bmo_elem_flag_enable(&mut bm, 1, 0b101);
        assert_eq!(bmo_elem_flag_test(&bm, 1, 0b111), 0b101);
        assert!(bmo_elem_flag_test_bool(&bm, 1, 0b100));
        bmo_elem_flag_toggle(&mut bm, 1, 0b100);
        assert!(!bmo_elem_flag_test_bool(&bm, 1, 0b100));
        bmo_elem_flag_set(&mut bm, 1, 0b010, true);
        bmo_elem_flag_disable(&mut bm, 1, 0b001);
        assert_eq!(bmo_elem_flag_test(&bm, 1, 0b111), 0b010);
        // Other layer untouched.
        bm.toolflag_index = 1;
        assert_eq!(bmo_elem_flag_test(&bm, 1, 0b111), 0);
    }
    #[test]
    fn map_slots() {
        let mut slot = BmOpMapSlot::new(BmOpSlotSubTypeMap::Flt);
        bmo_slot_map_float_insert(&mut slot, 7, 1.5);
        assert!(bmo_slot_map_contains(&slot, 7));
        assert_eq!(bmo_slot_map_float_get(&slot, 7), 1.5);
        assert_eq!(bmo_slot_map_float_get(&slot, 8), 0.0);
        let mut set = BmOpMapSlot::new(BmOpSlotSubTypeMap::Empty);
        bmo_slot_map_empty_insert(&mut set, 1);
        assert_eq!(set.len(), 1);
    }
}
