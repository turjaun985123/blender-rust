//! All-objects pipeline: every object in the layer, visible or not.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/pipeline_all_objects.h";
pub const ORIGINAL_LINES: usize = 27;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuilderKind { Default, AllObjects }
impl BuilderKind {
    pub fn need_pull_base_into_graph(self, base_visible: bool) -> bool {
        match self { BuilderKind::AllObjects => true, BuilderKind::Default => base_visible }
    }
}

#[derive(Clone, Debug)]
pub struct AllObjectsBuilderPipeline { pub graph: u64, pub scene: u64, pub view_layer: u64 }
impl AllObjectsBuilderPipeline {
    pub fn new(graph: u64, scene: u64, view_layer: u64) -> Self {
        Self { graph, scene, view_layer }
    }
    pub fn construct_node_builder(&self) -> BuilderKind { BuilderKind::AllObjects }
    pub fn construct_relation_builder(&self) -> BuilderKind { BuilderKind::AllObjects }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hidden_bases_accepted() {
        let p = AllObjectsBuilderPipeline::new(1, 2, 3);
        assert!(p.construct_node_builder().need_pull_base_into_graph(false));
        assert!(p.construct_relation_builder().need_pull_base_into_graph(false));
        assert!(!BuilderKind::Default.need_pull_base_into_graph(false));
    }
}
