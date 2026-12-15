//! Compositor pipeline implementation.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/pipeline_compositor.cc";
pub const ORIGINAL_LINES: usize = 65;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuilderContext { pub bmain: u64, pub graph: u64, pub cache: u64,
                            pub dynamic_override_ctx: u64 }

macro_rules! compositor_builder {
    ($name:ident) => {
        #[derive(Clone, Debug)]
        pub struct $name { pub ctx: BuilderContext, pub calls: Vec<&'static str> }
        impl $name {
            pub fn new(ctx: BuilderContext) -> Self { Self { ctx, calls: Vec::new() } }
            pub fn build_idproperties(&mut self, _id_property: Option<u64>) {}
            pub fn build_scene_render(&mut self, _scene: u64, _view_layer: u64) {
                self.calls.push("scene_render");
            }
            pub fn build_scene_compositor(&mut self, _scene: u64) {
                self.calls.push("scene_compositor");
            }
        }
    };
}
compositor_builder!(CompositorDepsgraphNodeBuilder);
compositor_builder!(CompositorDepsgraphRelationBuilder);

#[derive(Clone, Debug)]
pub struct CompositorBuilderPipeline {
    pub graph: u64, pub scene: u64, pub view_layer: u64, pub bmain: u64,
    pub cache: u64, pub dynamic_override_ctx: u64,
    pub is_render_pipeline_depsgraph: bool,
}
impl CompositorBuilderPipeline {
    pub fn new(graph: u64, scene: u64, view_layer: u64, bmain: u64) -> Self {
        Self { graph, scene, view_layer, bmain, cache: 0, dynamic_override_ctx: 0,
               is_render_pipeline_depsgraph: true }
    }
    fn context(&self) -> BuilderContext {
        BuilderContext { bmain: self.bmain, graph: self.graph, cache: self.cache,
                         dynamic_override_ctx: self.dynamic_override_ctx }
    }
    pub fn construct_node_builder(&self) -> CompositorDepsgraphNodeBuilder {
        CompositorDepsgraphNodeBuilder::new(self.context())
    }
    pub fn construct_relation_builder(&self) -> CompositorDepsgraphRelationBuilder {
        CompositorDepsgraphRelationBuilder::new(self.context())
    }
    pub fn build_nodes(&self, b: &mut CompositorDepsgraphNodeBuilder) {
        b.build_scene_render(self.scene, self.view_layer);
        b.build_scene_compositor(self.scene);
    }
    pub fn build_relations(&self, b: &mut CompositorDepsgraphRelationBuilder) {
        b.build_scene_render(self.scene, self.view_layer);
        b.build_scene_compositor(self.scene);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_phases_render_and_compositor() {
        let p = CompositorBuilderPipeline::new(1, 2, 3, 4);
        assert!(p.is_render_pipeline_depsgraph);
        let mut n = p.construct_node_builder();
        n.build_idproperties(Some(1));
        p.build_nodes(&mut n);
        assert_eq!(n.calls, vec!["scene_render", "scene_compositor"]);
        let mut r = p.construct_relation_builder();
        p.build_relations(&mut r);
        assert_eq!(r.calls, n.calls);
    }
}
