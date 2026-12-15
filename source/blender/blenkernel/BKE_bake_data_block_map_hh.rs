//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_bake_data_block_map.hh` (commit 7d892b4e).
//! Maps bake data-block IDs to actual data-blocks during evaluation.
use std::collections::HashMap;
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_bake_data_block_map.hh";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written-partial: ID reduced to name+type key; BakeDataBlockID duplicated in minimal form (full form in BKE_bake_data_block_id.hh)";

/// Data-block identity (duplicated minimal form).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Id { pub name: String, pub id_type: u16 }

/// Weak reference to a data-block stored in baked data (minimal form).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BakeDataBlockId { pub name: String, pub id_type: u16 }
impl From<&Id> for BakeDataBlockId {
    fn from(id: &Id) -> Self { Self { name: id.name.clone(), id_type: id.id_type } }
}

/// Maps `BakeDataBlockId` to the corresponding data-blocks. Used during
/// depsgraph evaluation to remap weak references in baked data to the
/// actual data-blocks at run-time; also tracks missing data-blocks so
/// they can be added later.
pub trait BakeDataBlockMap {
    /// Retrieve the data-block for `key`. If not explicitly mapped it
    /// might be added to the mapping; if still not found, `None`.
    fn lookup_or_remember_missing(&mut self, key: &BakeDataBlockId) -> Option<Id>;
    /// Try to add the data-block to the map; may not succeed in all
    /// implementations (e.g. insertion not allowed).
    fn try_add(&mut self, id: &Id);
}

/// In-memory map implementation tracking missing keys.
#[derive(Clone, Debug, Default)]
pub struct MemoryBakeDataBlockMap {
    pub map: HashMap<BakeDataBlockId, Id>,
    pub missing: Vec<BakeDataBlockId>,
    pub allow_insert: bool,
}
impl BakeDataBlockMap for MemoryBakeDataBlockMap {
    fn lookup_or_remember_missing(&mut self, key: &BakeDataBlockId) -> Option<Id> {
        if let Some(id) = self.map.get(key) { return Some(id.clone()); }
        if !self.missing.contains(key) { self.missing.push(key.clone()); }
        None
    }
    fn try_add(&mut self, id: &Id) {
        if !self.allow_insert { return; }
        let key = BakeDataBlockId::from(id);
        self.missing.retain(|k| k != &key);
        self.map.insert(key, id.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_then_added() {
        let mut m = MemoryBakeDataBlockMap { allow_insert: true, ..Default::default() };
        let key = BakeDataBlockId { name: "Cube".into(), id_type: 1 };
        assert!(m.lookup_or_remember_missing(&key).is_none());
        assert_eq!(m.missing.len(), 1);
        m.try_add(&Id { name: "Cube".into(), id_type: 1 });
        assert!(m.lookup_or_remember_missing(&key).is_some());
        assert!(m.missing.is_empty());
    }
}
