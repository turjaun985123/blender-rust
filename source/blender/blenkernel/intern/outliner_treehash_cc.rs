//! Outliner tree hash: groups saved tree-store elements by identity so a
//! rebuilt outliner tree can reclaim its previous elements (and their
//! open/selected flags) instead of starting fresh.
//!
//! Elements are owned values identified by an opaque id handle (`u64`, 0 =
//! none) standing in for the upstream `ID*`. Groups keep a scan cursor so
//! repeated "find an unused element" lookups stay near-linear, with the
//! upstream throttling of cursor resets preserved.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/outliner_treehash.cc";
pub const ORIGINAL_LINES: u32 = 206;
pub const STATUS: &str = "written-partial: mempool iteration replaced by slice/iterator \
    input; ID pointer replaced by opaque u64 handle";

/// Element type meaning "some ID"; its `nr` is ignored when grouping.
/// Value verified against `DNA_outliner_types.h`.
pub const TSE_SOME_ID: i16 = 0;

/// Only allow resetting a group's scan cursor once per this many searches.
const LASTUSED_RESET_VALUE: i32 = 10_000;

/// One saved outliner tree element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TreeStoreElem {
    pub elem_type: i16,
    pub nr: i16,
    pub flag: i16,
    pub used: bool,
    /// Opaque identity handle (0 = none).
    pub id: u64,
}

impl TreeStoreElem {
    pub fn new(id: u64, elem_type: i16, nr: i16) -> Self {
        Self {
            elem_type,
            nr,
            flag: 0,
            used: false,
            id,
        }
    }
    fn key(&self) -> TreeStoreElemKey {
        TreeStoreElemKey {
            id: self.id,
            elem_type: self.elem_type,
            nr: self.nr,
        }
    }
}

/// Grouping key: identity + element type + sub-index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TreeStoreElemKey {
    pub id: u64,
    pub elem_type: i16,
    pub nr: i16,
}

impl TreeStoreElemKey {
    pub fn new(id: u64, elem_type: i16, nr: i16) -> Self {
        Self { id, elem_type, nr }
    }
    pub fn from_elem(elem: &TreeStoreElem) -> Self {
        elem.key()
    }
    /// Combined hash of the three fields (upstream `get_default_hash`).
    pub fn hash(&self) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.hash(&mut hasher);
        hasher.finish()
    }
}

/// All elements sharing one key, plus the unused-scan cursor.
#[derive(Debug)]
struct TseGroup {
    elems: Vec<TreeStoreElem>,
    lastused: usize,
    lastused_reset_count: i32,
}

impl Default for TseGroup {
    fn default() -> Self {
        Self {
            elems: Vec::new(),
            lastused: 0,
            lastused_reset_count: -1,
        }
    }
}

impl TseGroup {
    fn add_element(&mut self, elem: TreeStoreElem) {
        self.elems.push(elem);
        self.lastused = self.elems.len() - 1;
    }
    /// Remove the first element equal to `elem`; returns whether one went.
    fn remove_element(&mut self, elem: &TreeStoreElem) -> bool {
        match self.elems.iter().position(|e| e == elem) {
            Some(idx) => {
                self.elems.remove(idx);
                if self.lastused >= self.elems.len() && self.lastused > 0 {
                    self.lastused -= 1;
                }
                true
            }
            None => false,
        }
    }
}

/// Hash from element key to its group.
#[derive(Debug, Default)]
pub struct TreeHash {
    groups: HashMap<TreeStoreElemKey, TseGroup>,
}

impl TreeHash {
    pub fn new() -> Self {
        Self::default()
    }

    /// Build a hash from a saved tree store (upstream mempool contents).
    pub fn create_from_treestore<'a>(elems: impl IntoIterator<Item = &'a TreeStoreElem>) -> Self {
        let mut hash = Self::new();
        hash.fill_treehash(elems);
        hash
    }

    pub fn fill_treehash<'a>(&mut self, elems: impl IntoIterator<Item = &'a TreeStoreElem>) {
        for elem in elems {
            self.add_element(*elem);
        }
    }

    /// Reset every group's scan cursor (called before a tree rebuild).
    pub fn clear_used(&mut self) {
        for group in self.groups.values_mut() {
            group.lastused = 0;
            group.lastused_reset_count = 0;
        }
    }

    pub fn rebuild_from_treestore<'a>(
        &mut self,
        elems: impl IntoIterator<Item = &'a TreeStoreElem>,
    ) {
        self.groups.clear();
        self.fill_treehash(elems);
    }

    pub fn add_element(&mut self, elem: TreeStoreElem) {
        self.groups.entry(elem.key()).or_default().add_element(elem);
    }

    pub fn remove_element(&mut self, elem: &TreeStoreElem) {
        let key = elem.key();
        let remove_group = match self.groups.get_mut(&key) {
            Some(group) if group.elems.len() > 1 => {
                group.remove_element(elem);
                false
            }
            Some(_) => true,
            None => false,
        };
        if remove_group {
            self.groups.remove(&key);
        }
    }

    fn lookup_group(&self, key: TreeStoreElemKey) -> Option<&TseGroup> {
        self.groups.get(&key)
    }

    fn group_key(elem_type: i16, nr: i16, id: u64) -> TreeStoreElemKey {
        // Plain-ID elements ignore the sub-index when grouping.
        let nr = if elem_type == TSE_SOME_ID { 0 } else { nr };
        TreeStoreElemKey::new(id, elem_type, nr)
    }

    /// Find an unused element for `(type, nr, id)`, scanning from the
    /// group's cursor. The cursor/reset throttling mirrors upstream: once
    /// the scan runs off the end, a full rescan is only allowed once every
    /// `LASTUSED_RESET_VALUE` searches. Interior cursor state means this
    /// takes `&mut self` where upstream mutated through a const pointer.
    pub fn lookup_unused(
        &mut self,
        elem_type: i16,
        nr: i16,
        id: u64,
    ) -> Option<&mut TreeStoreElem> {
        let key = Self::group_key(elem_type, nr, id);
        let group = self.groups.get_mut(&key)?;
        let size = group.elems.len();
        let mut offset = group.lastused;
        for _ in 0..size {
            if offset >= size {
                if group.lastused_reset_count <= LASTUSED_RESET_VALUE {
                    group.lastused_reset_count += 1;
                    group.lastused = size - 1;
                    return None;
                }
                group.lastused_reset_count = 0;
                offset = 0;
            }
            if !group.elems[offset].used {
                group.lastused = offset;
                return Some(&mut group.elems[offset]);
            }
            offset += 1;
        }
        None
    }

    /// First element of the group, used or not.
    pub fn lookup_any(&self, elem_type: i16, nr: i16, id: u64) -> Option<&TreeStoreElem> {
        self.lookup_group(Self::group_key(elem_type, nr, id))
            .and_then(|g| g.elems.first())
    }

    pub fn group_count(&self) -> usize {
        self.groups.len()
    }

    pub fn elem_count(&self) -> usize {
        self.groups.values().map(|g| g.elems.len()).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn elem(id: u64, ty: i16, nr: i16, used: bool) -> TreeStoreElem {
        TreeStoreElem {
            used,
            ..TreeStoreElem::new(id, ty, nr)
        }
    }

    #[test]
    fn grouping_and_any_lookup() {
        let elems = [elem(1, 3, 0, false), elem(1, 3, 0, true), elem(2, 3, 0, false)];
        let hash = TreeHash::create_from_treestore(elems.iter());
        assert_eq!(hash.group_count(), 2);
        assert_eq!(hash.elem_count(), 3);
        assert_eq!(hash.lookup_any(3, 0, 1).map(|e| e.id), Some(1));
        assert!(hash.lookup_any(3, 0, 99).is_none());
    }

    #[test]
    fn some_id_ignores_nr() {
        let elems = [elem(7, TSE_SOME_ID, 0, false)];
        let hash = TreeHash::create_from_treestore(elems.iter());
        assert!(hash.lookup_any(TSE_SOME_ID, 42, 7).is_some());
    }

    #[test]
    fn lookup_unused_skips_used_and_advances() {
        let elems = [elem(1, 3, 0, true), elem(1, 3, 0, false), elem(1, 3, 0, false)];
        let mut hash = TreeHash::create_from_treestore(elems.iter());
        hash.clear_used();
        let first = hash.lookup_unused(3, 0, 1).expect("unused exists");
        first.used = true;
        let second = hash.lookup_unused(3, 0, 1).expect("second unused");
        second.used = true;
        // Cursor is at the end; throttled rescan returns nothing for now.
        assert!(hash.lookup_unused(3, 0, 1).is_none());
    }

    #[test]
    fn remove_element_drops_empty_group() {
        let e = elem(5, 2, 1, false);
        let mut hash = TreeHash::new();
        hash.add_element(e);
        hash.add_element(e);
        hash.remove_element(&e);
        assert_eq!(hash.elem_count(), 1);
        hash.remove_element(&e);
        assert_eq!(hash.group_count(), 0);
    }

    #[test]
    fn key_hash_distinguishes_fields() {
        assert_ne!(
            TreeStoreElemKey::new(1, 2, 3).hash(),
            TreeStoreElemKey::new(1, 2, 4).hash()
        );
    }
}
