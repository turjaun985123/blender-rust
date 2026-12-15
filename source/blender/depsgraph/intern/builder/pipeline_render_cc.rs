//! Render pipeline: builder flavours that skip ID properties, and a
//! constructor that flags the graph as a render-pipeline depsgraph.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/pipeline_render.cc";
pub const ORIGINAL_LINES: usize = 63;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuilderContext { pub bmain: u64, pub graph: u64, pub cache: u64,
                            pub dynamic_override_ctx: u64 }

#[derive(Clone, Debug)]
pub struct RenderDepsgraphNodeBuilder { pub ctx: BuilderContext, pub built: Vec<(u64, u64)> }
impl RenderDepsgraphNodeBuilder {
    pub fn new(ctx: BuilderContext) -> Self { Self { ctx, built: Vec::new() } }
    pub fn build_idproperties(&mut self, _id_property: Option<u64>) {}
    pub fn build_scene_render(&mut self, scene: u64, view_layer: u64) {
        self.built.push((scene, view_layer));
    }
}

#[derive(Clone, Debug)]
pub struct RenderDepsgraphRelationBuilder { pub ctx: BuilderContext, pub built: Vec<(u64, u64)> }
impl RenderDepsgraphRelationBuilder {
    pub fn new(ctx: BuilderContext) -> Self { Self { ctx, built: Vec::new() } }
    pub fn build_idproperties(&mut self, _id_property: Option<u64>) {}
    pub fn build_scene_render(&mut self, scene: u64, view_layer: u64) {
        self.built.push((scene, view_layer));
    }
}

#[derive(Clone, Debug)]
pub struct RenderBuilderPipeline {
    pub graph: u64, pub scene: u64, pub view_layer: u64, pub bmain: u64,
    pub cache: u64, pub dynamic_override_ctx: u64,
    pub is_render_pipeline_depsgraph: bool,
}
impl RenderBuilderPipeline {
    pub fn new(graph: u64, scene: u64, view_layer: u64, bmain: u64) -> Self {
        Self { graph, scene, view_layer, bmain, cache: 0, dynamic_override_ctx: 0,
               is_render_pipeline_depsgraph: true }
    }
    fn context(&self) -> BuilderContext {
        BuilderContext { bmain: self.bmain, graph: self.graph, cache: self.cache,
                         dynamic_override_ctx: self.dynamic_override_ctx }
    }
    pub fn construct_node_builder(&self) -> RenderDepsgraphNodeBuilder {
        RenderDepsgraphNodeBuilder::new(self.context())
    }
    pub fn construct_relation_builder(&self) -> RenderDepsgraphRelationBuilder {
        RenderDepsgraphRelationBuilder::new(self.context())
    }
    pub fn build_nodes(&self, b: &mut RenderDepsgraphNodeBuilder) {
        b.build_scene_render(self.scene, self.view_layer);
    }
    pub fn build_relations(&self, b: &mut RenderDepsgraphRelationBuilder) {
        b.build_scene_render(self.scene, self.view_layer);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn idproperties_skipped_scene_built() {
        let p = RenderBuilderPipeline::new(1, 2, 3, 4);
        assert!(p.is_render_pipeline_depsgraph);
        let mut n = p.construct_node_builder();
        n.build_idproperties(Some(7));
        p.build_nodes(&mut n);
        assert_eq!(n.built, vec![(2, 3)]);
        let mut r = p.construct_relation_builder();
        r.build_idproperties(None);
        p.build_relations(&mut r);
        assert_eq!(r.built, vec![(2, 3)]);
    }
}
