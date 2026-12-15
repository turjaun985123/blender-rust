//! Rust equivalent of upstream Blender file `source/blender/io/common/intern/dupli_parent_finder.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/intern/dupli_parent_finder.hh";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written";

use std::collections::{HashMap, HashSet};

pub const MAX_DUPLI_RECUR: usize = 8;
pub type ObjectId = u64;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PersistentId(pub [i32; MAX_DUPLI_RECUR]);
impl PersistentId {
    pub fn instancer_pid(&self) -> Self {
        if self.0[0] == i32::MAX { return Self([i32::MAX; MAX_DUPLI_RECUR]); }
        let mut v = [i32::MAX; MAX_DUPLI_RECUR];
        v[..MAX_DUPLI_RECUR - 1].copy_from_slice(&self.0[1..]);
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
}
/// Stand-in duplicated object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DupliObject {
    pub object: ObjectId,
    pub object_parent: Option<ObjectId>,
    pub persistent_id: [i32; MAX_DUPLI_RECUR],
}

/// Finds relations between duplicated objects. Instanced for a single
/// real object and fed its dupli-objects. Methods in dupli_parent_finder.cc.
#[derive(Clone, Debug, Default)]
pub struct DupliParentFinder {
    /// Objects instanced by this duplicator.
    pub dupli_set: HashSet<ObjectId>,
    /// Persistent id -> index into `duplis`.
    pub pid_to_dupli: HashMap<PersistentId, usize>,
    /// Instancer persistent id -> indices of duplis it instances.
    pub instancer_pid_to_duplis: HashMap<PersistentId, Vec<usize>>,
    pub duplis: Vec<DupliObject>,
}
