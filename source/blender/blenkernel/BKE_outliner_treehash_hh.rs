//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_outliner_treehash_hh.rs`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Outliner tree-store hash: reuse of TreeStoreElems across rebuilds
//! keyed by (type, nr, id).
! Omissions: mempool storage; elements are records in groups.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_outliner_treehash_hh.rs";
pub const ORIGINAL_LINES: u32 = 81;
pub const STATUS: &str = "written-partial";


use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TreeStoreElemKey { pub elem_type: i16, pub nr: i16, pub id: i64 }
impl TreeStoreElemKey {
    pub fn new(elem_type: i16, nr: i16, id: i64) -> Self { Self { elem_type, nr, id } }
    pub fn hash(&self) -> u64 {
        ((self.id as u64).wrapping_mul(0x9e3779b97f4a7c15))
            ^ ((self.elem_type as u64) << 16) ^ (self.nr as u64)
    }
}
#[derive(Clone, Debug)]
pub struct TreeStoreElem {
    pub key: TreeStoreElemKey,
    pub used: bool,
    pub flag: i32,
}
impl TreeStoreElem {
    pub fn new(elem_type: i16, nr: i16, id: i64) -> Self {
        Self { key: TreeStoreElemKey::new(elem_type, nr, id), used: false, flag: 0 }
    }
}
#[derive(Default)]
pub struct TreeHash {
    groups: HashMap<TreeStoreElemKey, Vec<TreeStoreElem>>,
}
impl TreeHash {
    pub fn new() -> Self { Self::default() }
    pub fn create_from_treestore(elems: Vec<TreeStoreElem>) -> Self {
        let mut h = Self::new(); h.fill(elems); h
    }
    pub fn rebuild_from_treestore(&mut self, elems: Vec<TreeStoreElem>) {
        self.groups.clear(); self.fill(elems);
    }
    fn fill(&mut self, elems: Vec<TreeStoreElem>) {
        for e in elems { self.add_element(e); }
    }
    pub fn clear_used(&mut self) {
        for g in self.groups.values_mut() { for e in g { e.used = false; } }
    }
    pub fn add_element(&mut self, elem: TreeStoreElem) {
        self.groups.entry(elem.key).or_default().push(elem);
    }
    pub fn remove_element(&mut self, key: TreeStoreElemKey) -> bool {
        match self.groups.get_mut(&key) {
            Some(g) if !g.is_empty() => { g.pop(); true }
            _ => false,
        }
    }
    fn lookup_group(&self, key: &TreeStoreElemKey) -> Option<&Vec<TreeStoreElem>> {
        self.groups.get(key)
    }
    pub fn lookup_unused(&self, elem_type: i16, nr: i16, id: i64) -> Option<&TreeStoreElem> {
        self.lookup_group(&TreeStoreElemKey::new(elem_type, nr, id))?
            .iter().find(|e| !e.used)
    }
    pub fn lookup_any(&self, elem_type: i16, nr: i16, id: i64) -> Option<&TreeStoreElem> {
        self.lookup_group(&TreeStoreElemKey::new(elem_type, nr, id))?.first()
    }
    pub fn mark_used(&mut self, elem_type: i16, nr: i16, id: i64) -> bool {
        let key = TreeStoreElemKey::new(elem_type, nr, id);
        match self.groups.get_mut(&key).and_then(|g| g.iter_mut().find(|e| !e.used)) {
            Some(e) => { e.used = true; true }
            None => false,
        }
    }
    pub fn len(&self) -> usize { self.groups.values().map(|g| g.len()).sum() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn reuse_cycle() {
    let mut h = TreeHash::create_from_treestore(vec![TreeStoreElem::new(1, 0, 42)]);
    assert!(h.lookup_unused(1, 0, 42).is_some());
    assert!(h.mark_used(1, 0, 42));
    assert!(h.lookup_unused(1, 0, 42).is_none());
    assert!(h.lookup_any(1, 0, 42).is_some());
    h.clear_used();
    assert!(h.lookup_unused(1, 0, 42).is_some());
} }
