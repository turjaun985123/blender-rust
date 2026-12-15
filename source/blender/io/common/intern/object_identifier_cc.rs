//! Rust equivalent of upstream Blender file `source/blender/io/common/intern/object_identifier.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/intern/object_identifier.cc";
pub const ORIGINAL_LINES: u32 = 74;
pub const STATUS: &str = "written";

pub const MAX_DUPLI_RECUR: usize = 8;
pub type ObjectId = u64;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PersistentId(pub [i32; MAX_DUPLI_RECUR]);
impl Default for PersistentId {
    fn default() -> Self { Self([i32::MAX; MAX_DUPLI_RECUR]) }
}
impl PersistentId {
    pub fn from_slice(prefix: &[i32]) -> Self {
        let mut v = [i32::MAX; MAX_DUPLI_RECUR];
        let n = prefix.len().min(MAX_DUPLI_RECUR);
        v[..n].copy_from_slice(&prefix[..n]);
        Self(v)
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
/// Minimal context view needed to derive an identifier.
#[derive(Clone, Copy, Debug, Default)]
pub struct HierarchyContextView {
    pub object: Option<ObjectId>,
    pub duplicator: Option<ObjectId>,
    pub persistent_id: PersistentId,
}
#[derive(Clone, Copy, Debug)]
pub struct DupliObjectView {
    pub object: ObjectId,
    pub persistent_id: [i32; MAX_DUPLI_RECUR],
}

/// Unique identifier for a (potentially duplicated) object; key in
/// the export graph. Invariant: no duplicator means default
/// persistent id, and vice versa.
#[derive(Clone, Copy, Debug)]
pub struct ObjectIdentifier {
    pub object: Option<ObjectId>,
    pub duplicated_by: Option<ObjectId>,
    pub persistent_id: PersistentId,
}
impl ObjectIdentifier {
    pub fn new(object: Option<ObjectId>, duplicated_by: Option<ObjectId>, pid: PersistentId) -> Self {
        debug_assert!(if duplicated_by.is_none() {
            pid == PersistentId::default()
        } else {
            pid != PersistentId::default()
        });
        Self { object, duplicated_by, persistent_id: pid }
    }
    pub fn for_graph_root() -> Self { Self::new(None, None, PersistentId::default()) }
    pub fn for_real_object(object: Option<ObjectId>) -> Self {
        Self::new(object, None, PersistentId::default())
    }
    pub fn for_hierarchy_context(context: Option<&HierarchyContextView>) -> Self {
        match context {
            None => Self::for_graph_root(),
            Some(ctx) => match ctx.duplicator {
                Some(dup) => Self::new(ctx.object, Some(dup), ctx.persistent_id),
                None => Self::for_real_object(ctx.object),
            },
        }
    }
    pub fn for_duplicated_object(dupli: &DupliObjectView, duplicated_by: ObjectId) -> Self {
        Self::new(Some(dupli.object), Some(duplicated_by), PersistentId(dupli.persistent_id))
    }
    pub fn is_root(&self) -> bool { self.object.is_none() }
    pub fn hash_value(&self) -> u64 {
        // Stand-in for the default hash of the three fields.
        let mut hash = self.persistent_id.hash_value();
        hash = hash.wrapping_mul(33) ^ self.object.unwrap_or(0);
        hash = hash.wrapping_mul(33) ^ self.duplicated_by.unwrap_or(0);
        hash
    }
}
impl PartialEq for ObjectIdentifier {
    fn eq(&self, other: &Self) -> bool {
        if self.object != other.object || self.duplicated_by != other.duplicated_by {
            return false;
        }
        // Real objects: no need for the persistent-id check.
        if self.duplicated_by.is_none() { return true; }
        self.persistent_id == other.persistent_id
    }
}
impl Eq for ObjectIdentifier {}
impl std::hash::Hash for ObjectIdentifier {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.object.hash(state);
        self.duplicated_by.hash(state);
        if self.duplicated_by.is_some() { self.persistent_id.hash(state); }
    }
}
