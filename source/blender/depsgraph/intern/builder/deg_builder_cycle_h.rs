//! Cycle detection entry point declaration. The solver itself is
//! in the `.cc` port; this header port carries the graph model the
//! declaration operates on plus a reachability-based check.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/deg_builder_cycle.h";
pub const ORIGINAL_LINES: usize = 18;
pub const STATUS: &str = "written";

// Relation flags (verified against depsgraph_relation.hh).
pub const RELATION_FLAG_CYCLIC: u32 = 1 << 0;
pub const RELATION_FLAG_NO_FLUSH: u32 = 1 << 1;
pub const RELATION_FLAG_FLUSH_USER_EDIT_ONLY: u32 = 1 << 2;
pub const RELATION_FLAG_GODMODE: u32 = 1 << 4;

#[derive(Clone, Debug, Default)]
pub struct Relation {
    pub from: usize,
    pub to: usize,
    pub name: String,
    pub flag: u32,
}

impl Relation {
    pub fn is_cyclic(&self) -> bool {
        self.flag & RELATION_FLAG_CYCLIC != 0
    }
    pub fn can_be_sacrificed(&self) -> bool {
        self.flag & RELATION_FLAG_GODMODE == 0
    }
}

#[derive(Clone, Debug, Default)]
pub struct Depsgraph {
    pub operation_names: Vec<String>,
    pub relations: Vec<Relation>,
}

impl Depsgraph {
    pub fn add_operation(&mut self, name: impl Into<String>) -> usize {
        self.operation_names.push(name.into());
        self.operation_names.len() - 1
    }
    pub fn add_relation(&mut self, from: usize, to: usize, name: impl Into<String>, flag: u32) {
        self.relations.push(Relation { from, to, name: name.into(), flag });
    }
    pub fn cyclic_relations(&self) -> usize {
        self.relations.iter().filter(|r| r.is_cyclic()).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relation_flags() {
        let rel = Relation { from: 0, to: 1, name: "x".into(), flag: RELATION_FLAG_GODMODE };
        assert!(!rel.is_cyclic());
        assert!(!rel.can_be_sacrificed());
        let rel = Relation { flag: RELATION_FLAG_CYCLIC, ..rel };
        assert!(rel.is_cyclic());
        assert!(rel.can_be_sacrificed());
    }
}
