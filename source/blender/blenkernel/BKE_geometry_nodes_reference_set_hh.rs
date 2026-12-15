//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_geometry_nodes_reference_set.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Cheap-to-copy set of anonymous attribute names passed through geometry nodes.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_geometry_nodes_reference_set.hh";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written";

use std::collections::HashSet;
use std::sync::Arc;

/// Shared name set: cloning is an `Arc` bump, mirroring the upstream
/// `shared_ptr` member that keeps by-value passing cheap.
#[derive(Clone, Debug, Default)]
pub struct GeometryNodesReferenceSet {
    pub names: Option<Arc<HashSet<String>>>,
}
impl GeometryNodesReferenceSet {
    pub fn new() -> Self { Self { names: None } }
    pub fn from_names<I: IntoIterator<Item = String>>(names: I) -> Self {
        let set: HashSet<String> = names.into_iter().collect();
        Self { names: if set.is_empty() { None } else { Some(Arc::new(set)) } }
    }
    pub fn is_empty(&self) -> bool { self.names.as_ref().map(|n| n.is_empty()).unwrap_or(true) }
    pub fn len(&self) -> usize { self.names.as_ref().map(|n| n.len()).unwrap_or(0) }
    pub fn contains(&self, name: &str) -> bool {
        self.names.as_ref().map(|n| n.contains(name)).unwrap_or(false)
    }
    pub fn insert(&mut self, name: impl Into<String>) -> bool {
        let set = Arc::make_mut(self.names.get_or_insert_with(|| Arc::new(HashSet::new())));
        set.insert(name.into())
    }
    pub fn remove(&mut self, name: &str) -> bool {
        match &mut self.names {
            Some(set) => Arc::make_mut(set).remove(name),
            None => false,
        }
    }
    pub fn union(&self, other: &Self) -> Self {
        let mut names: HashSet<String> = self.iter().cloned().collect();
        names.extend(other.iter().cloned());
        Self::from_names(names)
    }
    pub fn iter(&self) -> impl Iterator<Item = &String> {
        self.names.iter().flat_map(|set| set.iter())
    }
    /// Whether two sets share storage (no deep copy happened).
    pub fn shares_storage_with(&self, other: &Self) -> bool {
        match (&self.names, &other.names) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shared_until_mutated() {
        let mut a = GeometryNodesReferenceSet::from_names([".a".to_string()]);
        let b = a.clone();
        assert!(a.shares_storage_with(&b));
        a.insert(".b");
        assert!(!a.shares_storage_with(&b));
        assert!(a.contains(".b") && !b.contains(".b"));
        assert_eq!(a.union(&b).len(), 2);
    }
}
