//! Rust equivalent of upstream Blender file `source/blender/io/common/intern/dupli_parent_finder.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/intern/dupli_parent_finder.cc";
pub const ORIGINAL_LINES: u32 = 81;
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DupliObject {
    pub object: ObjectId,
    pub object_parent: Option<ObjectId>,
    pub persistent_id: [i32; MAX_DUPLI_RECUR],
}

#[derive(Clone, Debug, Default)]
pub struct DupliParentFinder {
    pub dupli_set: HashSet<ObjectId>,
    pub pid_to_dupli: HashMap<PersistentId, usize>,
    pub instancer_pid_to_duplis: HashMap<PersistentId, Vec<usize>>,
    pub duplis: Vec<DupliObject>,
}
impl DupliParentFinder {
    pub fn insert(&mut self, dupli: DupliObject) {
        self.dupli_set.insert(dupli.object);
        let pid = PersistentId(dupli.persistent_id);
        let index = self.duplis.len();
        self.duplis.push(dupli);
        self.pid_to_dupli.insert(pid, index);
        self.instancer_pid_to_duplis.entry(pid.instancer_pid()).or_default().push(index);
    }
    pub fn is_duplicated(&self, object: ObjectId) -> bool {
        self.dupli_set.contains(&object)
    }
    /// Export parent for a dupli: its duplicated parent object if that
    /// parent was also duplicated by the same instancer, else the
    /// instancer dupli itself.
    pub fn find_suitable_export_parent(&self, dupli: &DupliObject) -> Option<&DupliObject> {
        if dupli.object_parent.is_some() {
            if let Some(parent) = self.find_duplicated_parent(dupli) {
                return Some(parent);
            }
        }
        self.find_instancer(dupli)
    }
    fn find_duplicated_parent(&self, dupli: &DupliObject) -> Option<&DupliObject> {
        let dupli_pid = PersistentId(dupli.persistent_id);
        let parent_pid = dupli_pid.instancer_pid();
        let parent_object = dupli.object_parent.expect("parent checked by caller");
        // Unexpected if missing: the dupli itself should be listed.
        let candidates = self.instancer_pid_to_duplis.get(&parent_pid)?;
        for &index in candidates {
            let candidate = &self.duplis[index];
            if candidate.object != parent_object { continue; }
            if PersistentId(candidate.persistent_id).is_from_same_instancer_as(&dupli_pid) {
                return Some(candidate);
            }
        }
        None
    }
    fn find_instancer(&self, dupli: &DupliObject) -> Option<&DupliObject> {
        let parent_pid = PersistentId(dupli.persistent_id).instancer_pid();
        self.pid_to_dupli.get(&parent_pid).map(|&i| &self.duplis[i])
    }
}
