//! Rust equivalent of upstream Blender file `source/blender/io/common/IO_dupli_persistent_id.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/IO_dupli_persistent_id.hh";
pub const ORIGINAL_LINES: u32 = 53;
pub const STATUS: &str = "written";

/// `MAX_DUPLI_RECUR` from BKE_duplilist.hh.
pub const MAX_DUPLI_RECUR: usize = 8;
pub type PidArray = [i32; MAX_DUPLI_RECUR];

/// Stand-in for a duplicated object: only its persistent id is read here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DupliObject {
    pub persistent_id: PidArray,
}

/// Wrapper for `DupliObject::persistent_id` that can act as a map key.
/// Unused tail entries hold `i32::MAX`; the default id is all-`MAX`
/// in the first slot (not instanced). Methods are in dupli_persistent_id.cc.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PersistentId {
    pub values: PidArray,
}
impl Default for PersistentId {
    fn default() -> Self {
        let mut values = [i32::MAX; MAX_DUPLI_RECUR];
        values[0] = i32::MAX;
        Self { values }
    }
}
impl PersistentId {
    pub fn from_values(values: PidArray) -> Self { Self { values } }
    pub fn from_dupli(dupli: &DupliObject) -> Self { Self { values: dupli.persistent_id } }
    pub fn is_default(&self) -> bool { *self == Self::default() }
}
impl std::hash::Hash for PersistentId {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        // Hash only the meaningful prefix, matching equality.
        for v in self.values {
            if v == i32::MAX { break; }
            v.hash(state);
        }
    }
}
