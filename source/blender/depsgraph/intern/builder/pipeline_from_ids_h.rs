//! From-IDs pipeline declaration: graph built from a given ID set; bases
//! whose objects are outside the set are ignored entirely.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/pipeline_from_ids.h";
pub const ORIGINAL_LINES: usize = 39;
pub const STATUS: &str = "written";

use std::collections::HashSet;

#[derive(Clone, Debug)]
pub struct FromIDsBuilderPipeline {
    pub graph: u64, pub scene: u64, pub view_layer: u64,
    pub ids: Vec<u64>,
}
impl FromIDsBuilderPipeline {
    pub fn new(graph: u64, scene: u64, view_layer: u64, ids: Vec<u64>) -> Self {
        Self { graph, scene, view_layer, ids }
    }
    pub fn id_set(&self) -> HashSet<u64> { self.ids.iter().copied().collect() }
    /// A base enters only when its object is in the set and the default
    /// visibility rule also accepts it.
    pub fn need_pull_base_into_graph(&self, object_id: u64, default_accepts: bool) -> bool {
        self.ids.contains(&object_id) && default_accepts
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filter_requires_membership() {
        let p = FromIDsBuilderPipeline::new(1, 2, 3, vec![10, 11]);
        assert!(p.need_pull_base_into_graph(10, true));
        assert!(!p.need_pull_base_into_graph(12, true));
        assert!(!p.need_pull_base_into_graph(10, false));
    }
}
