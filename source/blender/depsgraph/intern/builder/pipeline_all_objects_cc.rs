//! All-objects builders: node and relation flavours whose only override
//! is unconditionally pulling bases into the graph.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/pipeline_all_objects.cc";
pub const ORIGINAL_LINES: usize = 72;
pub const STATUS: &str = "written";

/// Shared construction context handed to both builder flavours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuilderContext {
    pub bmain: u64,
    pub graph: u64,
    pub cache: u64,
    pub dynamic_override_ctx: u64,
}

#[derive(Clone, Debug)]
pub struct AllObjectsNodeBuilder { pub ctx: BuilderContext }
impl AllObjectsNodeBuilder {
    pub fn new(ctx: BuilderContext) -> Self { Self { ctx } }
    pub fn need_pull_base_into_graph(&self, _base: u64) -> bool { true }
}

#[derive(Clone, Debug)]
pub struct AllObjectsRelationBuilder { pub ctx: BuilderContext }
impl AllObjectsRelationBuilder {
    pub fn new(ctx: BuilderContext) -> Self { Self { ctx } }
    pub fn need_pull_base_into_graph(&self, _base: u64) -> bool { true }
}

#[derive(Clone, Debug)]
pub struct AllObjectsBuilderPipeline {
    pub graph: u64, pub scene: u64, pub view_layer: u64,
    pub bmain: u64, pub cache: u64, pub dynamic_override_ctx: u64,
}
impl AllObjectsBuilderPipeline {
    pub fn new(graph: u64, scene: u64, view_layer: u64, bmain: u64) -> Self {
        Self { graph, scene, view_layer, bmain, cache: 0, dynamic_override_ctx: 0 }
    }
    fn context(&self) -> BuilderContext {
        BuilderContext { bmain: self.bmain, graph: self.graph, cache: self.cache,
                         dynamic_override_ctx: self.dynamic_override_ctx }
    }
    pub fn construct_node_builder(&self) -> AllObjectsNodeBuilder {
        AllObjectsNodeBuilder::new(self.context())
    }
    pub fn construct_relation_builder(&self) -> AllObjectsRelationBuilder {
        AllObjectsRelationBuilder::new(self.context())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builders_share_context_and_accept_all() {
        let p = AllObjectsBuilderPipeline::new(1, 2, 3, 4);
        let n = p.construct_node_builder();
        let r = p.construct_relation_builder();
        assert_eq!(n.ctx, r.ctx);
        assert!(n.need_pull_base_into_graph(99) && r.need_pull_base_into_graph(99));
    }
}
