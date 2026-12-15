//! Rust port of upstream Blender `source/blender/depsgraph/intern/depsgraph_relation.cc` (write-only phase).
//! Self-contained: neighbour types are duplicated locally; module wiring
//! and deduplication belong to a later phase. No upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/depsgraph_relation.cc";
pub const ORIGINAL_LINES: usize = 23;
pub const STATUS: &str = "written";

pub type NodeIndex = usize;
pub type RelationIndex = usize;

/// Minimal node link lists, enough to model unlinking a relation from
/// both of its endpoint nodes.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct NodeLinks {
    pub inlinks: Vec<RelationIndex>,
    pub outlinks: Vec<RelationIndex>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relation {
    pub from: NodeIndex,
    pub to: NodeIndex,
    pub name: &'static str,
    pub flag: i32,
}
impl Relation {
    pub fn new(from: NodeIndex, to: NodeIndex, name: &'static str) -> Self {
        Self { from, to, name, flag: 0 }
    }

    /// Remove this relation from the source node's outlinks and the target
    /// node's inlinks. Upstream removes the first occurrence and reorders
    /// (swap-with-last); the same is done here. Returns false if either
    /// side did not actually contain the relation.
    pub fn unlink(&self, index: RelationIndex, nodes: &mut [NodeLinks]) -> bool {
        assert!(self.from < nodes.len() && self.to < nodes.len());
        fn remove_first(list: &mut Vec<RelationIndex>, value: RelationIndex) -> bool {
            match list.iter().position(|v| *v == value) {
                Some(pos) => { list.swap_remove(pos); true }
                None => false,
            }
        }
        // Split the borrow when both endpoints are the same node.
        if self.from == self.to {
            let node = &mut nodes[self.from];
            let a = remove_first(&mut node.outlinks, index);
            let b = remove_first(&mut node.inlinks, index);
            return a && b;
        }
        let (lo, hi) = if self.from < self.to {
            let (a, b) = nodes.split_at_mut(self.to);
            (&mut a[self.from], &mut b[0])
        } else {
            let (a, b) = nodes.split_at_mut(self.from);
            (&mut b[0], &mut a[self.to])
        };
        let a = remove_first(&mut lo.outlinks, index);
        let b = remove_first(&mut hi.inlinks, index);
        a && b
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unlink_removes_both_sides() {
        let mut nodes = vec![NodeLinks::default(), NodeLinks::default()];
        nodes[0].outlinks = vec![7, 8];
        nodes[1].inlinks = vec![9, 7];
        let rel = Relation::new(0, 1, "dep");
        assert!(rel.unlink(7, &mut nodes));
        assert_eq!(nodes[0].outlinks, vec![8]);
        assert_eq!(nodes[1].inlinks, vec![9]);
        assert!(!rel.unlink(7, &mut nodes));
    }
    #[test]
    fn self_relation_unlinks() {
        let mut nodes = vec![NodeLinks { inlinks: vec![3], outlinks: vec![3] }];
        assert!(Relation::new(0, 0, "self").unlink(3, &mut nodes));
        assert!(nodes[0].inlinks.is_empty() && nodes[0].outlinks.is_empty());
    }
}
