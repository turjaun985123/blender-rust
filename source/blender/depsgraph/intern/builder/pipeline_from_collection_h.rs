//! From-collection pipeline declaration.
pub const ORIGINAL_PATH: &str =
    "source/blender/depsgraph/intern/builder/pipeline_from_collection.h";
pub const ORIGINAL_LINES: usize = 45;
pub const STATUS: &str = "written";

use std::collections::HashSet;

#[derive(Clone, Debug)]
pub struct FromCollectionBuilderPipeline {
    pub graph: u64, pub scene: u64, pub view_layer: u64,
    pub collection: u64,
    /// Object IDs gathered from the collection at construction time.
    pub ids: HashSet<u64>,
}
impl FromCollectionBuilderPipeline {
    pub fn new(graph: u64, scene: u64, view_layer: u64, collection: u64,
               ids: HashSet<u64>) -> Self {
        Self { graph, scene, view_layer, collection, ids }
    }
    pub fn need_pull_base_into_graph(&self, object_id: u64, default_accepts: bool) -> bool {
        self.ids.contains(&object_id) && default_accepts
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn membership_gates_bases() {
        let p = FromCollectionBuilderPipeline::new(1, 2, 3, 4, [10].into_iter().collect());
        assert!(p.need_pull_base_into_graph(10, true));
        assert!(!p.need_pull_base_into_graph(11, true));
    }
}
