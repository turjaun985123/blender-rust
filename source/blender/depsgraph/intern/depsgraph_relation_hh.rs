//! Rust port of upstream Blender `source/blender/depsgraph/intern/depsgraph_relation.hh` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_relation.hh";
pub const ORIGINAL_LINES: usize = 51;
pub const STATUS: &str = "written";

/// Bit flags describing how a relation behaves during flushing, cycle
/// solving and visibility propagation. Values verified against the header.
pub mod relation_flag {
    pub const CYCLIC: i32 = 1 << 0;
    pub const NO_FLUSH: i32 = 1 << 1;
    pub const FLUSH_USER_EDIT_ONLY: i32 = 1 << 2;
    pub const GODMODE: i32 = 1 << 4;
    pub const CHECK_BEFORE_ADD: i32 = 1 << 5;
    pub const NO_VISIBILITY_CHANGE: i32 = 1 << 6;
}

/// Index of a node inside its owning graph (replaces a raw node pointer).
pub type NodeIndex = usize;

/// A directed dependency: `to` depends on `from` (`from -> to`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relation {
    pub from: NodeIndex,
    pub to: NodeIndex,
    /// Debug label.
    pub name: &'static str,
    pub flag: i32,
}
impl Relation {
    pub fn new(from: NodeIndex, to: NodeIndex, name: &'static str) -> Self {
        Self { from, to, name, flag: 0 }
    }
    pub fn with_flag(mut self, flag: i32) -> Self { self.flag |= flag; self }
    pub fn has_flag(&self, flag: i32) -> bool { self.flag & flag != 0 }
    pub fn is_cyclic(&self) -> bool { self.has_flag(relation_flag::CYCLIC) }
    pub fn blocks_flush(&self) -> bool { self.has_flag(relation_flag::NO_FLUSH) }
    pub fn flush_user_edit_only(&self) -> bool {
        self.has_flag(relation_flag::FLUSH_USER_EDIT_ONLY)
    }
    pub fn is_godmode(&self) -> bool { self.has_flag(relation_flag::GODMODE) }
    pub fn check_before_add(&self) -> bool {
        self.has_flag(relation_flag::CHECK_BEFORE_ADD)
    }
    pub fn participates_in_visibility(&self) -> bool {
        !self.has_flag(relation_flag::NO_VISIBILITY_CHANGE)
    }
    /// Whether an update flush may cross this relation. `from_user_edit`
    /// says whether the source node was affected by direct user input.
    pub fn allows_flush(&self, from_user_edit: bool) -> bool {
        if self.blocks_flush() { return false; }
        if self.flush_user_edit_only() && !from_user_edit { return false; }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flag_values_and_flush_rules() {
        assert_eq!(relation_flag::CYCLIC, 1);
        assert_eq!(relation_flag::GODMODE, 16);
        let r = Relation::new(0, 1, "dep");
        assert!(r.allows_flush(false));
        let r = r.with_flag(relation_flag::FLUSH_USER_EDIT_ONLY);
        assert!(!r.allows_flush(false));
        assert!(r.allows_flush(true));
        let r = Relation::new(0, 1, "x").with_flag(relation_flag::NO_FLUSH);
        assert!(!r.allows_flush(true));
    }
}
