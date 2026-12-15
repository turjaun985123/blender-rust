//! Rust equivalent of upstream Blender file `source/blender/io/common/intern/object_identifier_test.cc`.
//! Test cases preserved with stand-in identifier/persistent-id types.
//! Tests written, not run.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/intern/object_identifier_test.cc";
pub const ORIGINAL_LINES: u32 = 209;
pub const STATUS: &str = "written";

use std::collections::{HashMap, HashSet};

pub const MAX_DUPLI_RECUR: usize = 8;
#[derive(Clone, Copy, Debug)]
pub struct PersistentId(pub [i32; MAX_DUPLI_RECUR]);
impl Default for PersistentId {
    fn default() -> Self { Self([i32::MAX; MAX_DUPLI_RECUR]) }
}
impl PartialEq for PersistentId {
    fn eq(&self, other: &Self) -> bool {
        for i in 0..MAX_DUPLI_RECUR {
            if self.0[i] != other.0[i] { return false; }
            if self.0[i] == i32::MAX { break; }
        }
        true
    }
}
impl Eq for PersistentId {}
impl PersistentId {
    pub fn from_slice(prefix: &[i32]) -> Self {
        let mut v = [i32::MAX; MAX_DUPLI_RECUR];
        v[..prefix.len()].copy_from_slice(prefix);
        Self(v)
    }
    pub fn is_from_same_instancer_as(&self, other: &Self) -> bool {
        if self.0[0] == i32::MAX || other.0[0] == i32::MAX { return false; }
        for i in 1..MAX_DUPLI_RECUR {
            if self.0[i] != other.0[i] { return false; }
            if self.0[i] == i32::MAX { break; }
        }
        true
    }
    pub fn instancer_pid(&self) -> Self {
        if self.0[0] == i32::MAX { return Self::default(); }
        let mut v = [i32::MAX; MAX_DUPLI_RECUR];
        v[..MAX_DUPLI_RECUR - 1].copy_from_slice(&self.0[1..]);
        Self(v)
    }
    pub fn as_object_name_suffix(&self) -> String {
        let mut end = 0;
        while end < MAX_DUPLI_RECUR && self.0[end] < i32::MAX { end += 1; }
        (0..end).rev().map(|i| self.0[i].to_string()).collect::<Vec<_>>().join("-")
    }
    pub fn hash_value(&self) -> u64 {
        let mut hash: u64 = 5381;
        for v in self.0 {
            if v == i32::MAX { break; }
            hash = hash.wrapping_mul(33) ^ (v as i64 as u64);
        }
        hash
    }
}
#[derive(Clone, Copy, Debug)]
pub struct ObjectIdentifier {
    pub object: Option<u64>,
    pub duplicated_by: Option<u64>,
    pub persistent_id: PersistentId,
}
impl ObjectIdentifier {
    pub fn new(object: Option<u64>, duplicated_by: Option<u64>, pid: PersistentId) -> Self {
        Self { object, duplicated_by, persistent_id: pid }
    }
    pub fn for_graph_root() -> Self { Self::new(None, None, PersistentId::default()) }
    pub fn for_real_object(object: Option<u64>) -> Self {
        Self::new(object, None, PersistentId::default())
    }
    pub fn hash_value(&self) -> u64 {
        let mut hash = self.persistent_id.hash_value();
        hash = hash.wrapping_mul(33) ^ self.object.unwrap_or(0);
        hash.wrapping_mul(33) ^ self.duplicated_by.unwrap_or(0)
    }
}
impl PartialEq for ObjectIdentifier {
    fn eq(&self, other: &Self) -> bool {
        self.object == other.object
            && self.duplicated_by == other.duplicated_by
            && (self.duplicated_by.is_none() || self.persistent_id == other.persistent_id)
    }
}
impl Eq for ObjectIdentifier {}
impl std::hash::Hash for ObjectIdentifier {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.object.hash(state);
        self.duplicated_by.hash(state);
        if self.duplicated_by.is_some() {
            for v in self.persistent_id.0 {
                if v == i32::MAX { break; }
                v.hash(state);
            }
        }
    }
}
/// Export graph stand-in: identifier -> set of child context objects.
pub type ExportGraph = HashMap<ObjectIdentifier, HashSet<u64>>;

#[cfg(test)]
mod tests {
    use super::*;
    fn fake(value: u64) -> Option<u64> { Some(value) }
    fn dupli(object: u64, by: u64, pid: &[i32]) -> ObjectIdentifier {
        ObjectIdentifier::new(fake(object), fake(by), PersistentId::from_slice(pid))
    }

    #[test]
    fn graph_root() {
        let root1 = ObjectIdentifier::for_graph_root();
        let root2 = ObjectIdentifier::for_graph_root();
        assert_eq!(root1, root2);
        assert_eq!(root1.hash_value(), root2.hash_value());
        let a = ObjectIdentifier::for_real_object(fake(1));
        assert_ne!(root1, a);
        let accidental = ObjectIdentifier::for_real_object(None);
        assert_eq!(root1, accidental);
        assert_eq!(root1.hash_value(), accidental.hash_value());
    }
    #[test]
    fn real_objects() {
        let a = ObjectIdentifier::for_real_object(fake(1));
        let b = ObjectIdentifier::for_real_object(fake(2));
        assert_ne!(a, b);
        let c = ObjectIdentifier::for_real_object(fake(1));
        assert_eq!(a, c);
        assert_eq!(a.hash_value(), c.hash_value());
    }
    #[test]
    fn duplicated_objects() {
        let real_a = ObjectIdentifier::for_real_object(fake(1));
        let dupli_a = dupli(1, 2, &[0]);
        let dupli_b = dupli(1, 3, &[0]);
        let same_a = dupli(1, 2, &[0]);
        let different_b = dupli(1, 3, &[1]);
        assert_ne!(real_a, dupli_a);
        assert_ne!(dupli_a, dupli_b);
        assert_ne!(dupli_b, different_b);
        assert_ne!(dupli_a, different_b);
        assert_eq!(dupli_a, same_a);
        assert_eq!(dupli_a.hash_value(), same_a.hash_value());
    }
    #[test]
    fn behavior_as_map_keys() {
        let root = ObjectIdentifier::for_graph_root();
        let another_root = ObjectIdentifier::for_graph_root();
        let real_a = ObjectIdentifier::for_real_object(fake(1));
        let dupli_a = dupli(1, 2, &[0]);
        let dupli_b = dupli(1, 3, &[0]);
        let mut graph = ExportGraph::new();
        graph.insert(root, HashSet::new());
        graph.insert(real_a, HashSet::new());
        graph.insert(dupli_a, HashSet::new());
        graph.insert(dupli_b, HashSet::new());
        graph.entry(another_root).or_default();
        assert_eq!(4, graph.len());
        graph.remove(&another_root);
        assert_eq!(3, graph.len());
        graph.remove(&dupli(1, 3, &[0]));
        assert_eq!(2, graph.len());
    }
    #[test]
    fn map_copy_and_update() {
        let root = ObjectIdentifier::for_graph_root();
        let real_a = ObjectIdentifier::for_real_object(fake(1));
        let mut graph = ExportGraph::new();
        for key in [root, real_a, dupli(1, 2, &[0]), dupli(1, 3, &[0]), dupli(1, 3, &[1])] {
            graph.insert(key, HashSet::new());
        }
        assert_eq!(5, graph.len());
        let mut graph_copy = graph.clone();
        assert_eq!(5, graph_copy.len());
        // Updating a value in a copy does not update the original.
        graph_copy.get_mut(&root).unwrap().insert(1);
        assert_eq!(0, graph.get(&root).unwrap().len());
        // Deleting a key in the copy does not update the original.
        graph_copy.remove(&dupli(1, 3, &[1]));
        assert_eq!(4, graph_copy.len());
        assert_eq!(5, graph.len());
    }
    #[test]
    fn persistent_id_is_from_same_instancer() {
        let a = PersistentId::from_slice(&[42, 327]);
        let b = PersistentId::from_slice(&[17, 327]);
        let c = PersistentId::from_slice(&[17]);
        assert!(a.is_from_same_instancer_as(&b));
        assert!(!a.is_from_same_instancer_as(&c));
    }
    #[test]
    fn persistent_id_instancer_id() {
        let child = PersistentId::from_slice(&[42, 327]);
        let expected = PersistentId::from_slice(&[327]);
        assert_eq!(expected, child.instancer_pid());
        assert_eq!(expected.hash_value(), child.instancer_pid().hash_value());
        let empty = PersistentId::default();
        assert_eq!(empty, child.instancer_pid().instancer_pid());
        assert_eq!(empty.hash_value(), child.instancer_pid().instancer_pid().hash_value());
    }
    #[test]
    fn persistent_id_as_object_name_suffix() {
        assert_eq!("", PersistentId::default().as_object_name_suffix());
        assert_eq!("47", PersistentId::from_slice(&[47]).as_object_name_suffix());
        assert_eq!("327-47", PersistentId::from_slice(&[47, 327]).as_object_name_suffix());
        assert_eq!("42-327-47", PersistentId::from_slice(&[47, 327, 42]).as_object_name_suffix());
        assert_eq!(
            "7-6-5-4-3-2-1-0",
            PersistentId::from_slice(&[0, 1, 2, 3, 4, 5, 6, 7]).as_object_name_suffix()
        );
        assert_eq!("0-0-0", PersistentId::from_slice(&[0, 0, 0]).as_object_name_suffix());
        assert_eq!("0-0", PersistentId::from_slice(&[0, 0]).as_object_name_suffix());
        assert_eq!("-3--2--1", PersistentId::from_slice(&[-1, -2, -3]).as_object_name_suffix());
    }
}
