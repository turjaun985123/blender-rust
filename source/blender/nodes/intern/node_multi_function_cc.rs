//! Rust port of `source/blender/nodes/intern/node_multi_function.cc`: building per-node multi-functions for a tree.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/node_multi_function.cc";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written-partial: multi-function bodies and shared-tree lifetime represented by builder callbacks returning function ids";
use std::collections::HashMap;

/// Stand-in node: identifier plus whether its type builds a multi-function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeInfo { pub identifier: i32, pub has_builder: bool }
/// Builder handed to a node's `build_multi_function` callback.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodeMultiFunctionBuilder {
    pub node: i32,
    pub tree: u64,
    pub shared_tree: Option<u64>,
    pub built_fn: Option<u64>,
    pub owned_built_fn: Option<u64>,
}
impl NodeMultiFunctionBuilder {
    pub fn new(node: i32, tree: u64, shared_tree: Option<u64>) -> Self {
        Self { node, tree, shared_tree, built_fn: None, owned_built_fn: None }
    }
    pub fn set_function(&mut self, fn_id: u64, owned: bool) {
        self.built_fn = Some(fn_id);
        if owned { self.owned_built_fn = Some(fn_id); }
    }
}
/// Stored entry: function plus owned copy when the builder owned it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MultiFunctionEntry { pub function: u64, pub owned: Option<u64> }

/// `NodeMultiFunctions`: map from node identifier to built multi-function.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodeMultiFunctions { map: HashMap<i32, MultiFunctionEntry> }
impl NodeMultiFunctions {
    /// Mirror of the constructor: visit every node, skip types without a builder,
    /// keep only nodes whose builder actually produced a function.
    pub fn build<F>(tree: u64, shared_tree: Option<u64>, nodes: &[NodeInfo], mut build_fn: F) -> Self
    where F: FnMut(&NodeInfo, &mut NodeMultiFunctionBuilder) {
        let mut map = HashMap::new();
        for node in nodes {
            if !node.has_builder { continue; }
            let mut builder = NodeMultiFunctionBuilder::new(node.identifier, tree, shared_tree);
            build_fn(node, &mut builder);
            if let Some(function) = builder.built_fn {
                map.insert(node.identifier, MultiFunctionEntry { function, owned: builder.owned_built_fn });
            }
        }
        Self { map }
    }
    pub fn get(&self, node: i32) -> Option<&MultiFunctionEntry> { self.map.get(&node) }
    pub fn len(&self) -> usize { self.map.len() }
    pub fn is_empty(&self) -> bool { self.map.is_empty() }
    pub fn contains(&self, node: i32) -> bool { self.map.contains_key(&node) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn skips_no_builder_and_no_function() {
        let nodes = vec![NodeInfo{identifier:1,has_builder:true},
                         NodeInfo{identifier:2,has_builder:false},
                         NodeInfo{identifier:3,has_builder:true}];
        let fns = NodeMultiFunctions::build(9, Some(9), &nodes, |n, b| {
            if n.identifier == 1 { b.set_function(100, true); }
        });
        assert_eq!(fns.len(), 1);
        assert_eq!(fns.get(1).unwrap().owned, Some(100));
        assert!(!fns.contains(2) && !fns.contains(3));
    }
}
