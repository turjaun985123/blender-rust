//! Rust equivalent of upstream Blender file `source/blender/io/common/intern/dupli_persistent_id.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/intern/dupli_persistent_id.cc";
pub const ORIGINAL_LINES: u32 = 126;
pub const STATUS: &str = "written";

pub const MAX_DUPLI_RECUR: usize = 8;
pub type PidArray = [i32; MAX_DUPLI_RECUR];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DupliObject { pub persistent_id: PidArray }

/// See IO_dupli_persistent_id.hh. Equality stops at the first `i32::MAX`.
#[derive(Clone, Copy, Debug)]
pub struct PersistentId { pub values: PidArray }
impl Default for PersistentId {
    fn default() -> Self { Self { values: [i32::MAX; MAX_DUPLI_RECUR] } }
}
impl PartialEq for PersistentId {
    fn eq(&self, other: &Self) -> bool {
        for i in 0..MAX_DUPLI_RECUR {
            if self.values[i] != other.values[i] { return false; }
            if self.values[i] == i32::MAX { break; }
        }
        true
    }
}
impl Eq for PersistentId {}
impl std::hash::Hash for PersistentId {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) { self.hash_value().hash(state); }
}
impl PersistentId {
    pub fn from_values(values: PidArray) -> Self { Self { values } }
    pub fn from_dupli(dupli: &DupliObject) -> Self { Self { values: dupli.persistent_id } }
    /// Test helper mirroring the upstream test subclass constructors.
    pub fn from_slice(prefix: &[i32]) -> Self {
        let mut values = [i32::MAX; MAX_DUPLI_RECUR];
        values[..prefix.len().min(MAX_DUPLI_RECUR)]
            .copy_from_slice(&prefix[..prefix.len().min(MAX_DUPLI_RECUR)]);
        Self { values }
    }
    /// True if the ids agree ignoring the first digit. Either side
    /// uninstanced (first digit `i32::MAX`) is never from the same instancer.
    pub fn is_from_same_instancer_as(&self, other: &Self) -> bool {
        if self.values[0] == i32::MAX || other.values[0] == i32::MAX { return false; }
        for i in 1..MAX_DUPLI_RECUR {
            if self.values[i] != other.values[i] { return false; }
            if self.values[i] == i32::MAX { break; }
        }
        true
    }
    /// Id of this instance's instancer: the array shifted left by one,
    /// tail refilled with `i32::MAX`. Default stays default.
    pub fn instancer_pid(&self) -> Self {
        if self.values[0] == i32::MAX { return Self::default(); }
        let mut values = [i32::MAX; MAX_DUPLI_RECUR];
        values[..MAX_DUPLI_RECUR - 1].copy_from_slice(&self.values[1..]);
        Self { values }
    }
    /// Reversed id joined by '-': a duplicated duplicator is "3", its
    /// duplis "3-0", "3-1", ... Default gives the empty string.
    pub fn as_object_name_suffix(&self) -> String {
        let mut end = 0;
        while end < MAX_DUPLI_RECUR && self.values[end] < i32::MAX { end += 1; }
        let mut out = String::new();
        for i in (0..end).rev() {
            if !out.is_empty() { out.push('-'); }
            out.push_str(&self.values[i].to_string());
        }
        out
    }
    /// djb2-style hash over the meaningful prefix.
    pub fn hash_value(&self) -> u64 {
        let mut hash: u64 = 5381;
        for v in self.values {
            if v == i32::MAX { break; }
            hash = hash.wrapping_mul(33) ^ (v as i64 as u64);
        }
        hash
    }
}
