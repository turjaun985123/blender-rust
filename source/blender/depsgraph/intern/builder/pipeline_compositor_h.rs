//! Compositor pipeline declaration.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/pipeline_compositor.h";
pub const ORIGINAL_LINES: usize = 32;
pub const STATUS: &str = "written";

pub trait CompositorBuilder {
    fn build_scene_render(&mut self, scene: u64, view_layer: u64);
    fn build_scene_compositor(&mut self, scene: u64);
    fn build_idproperties(&mut self, _id_property: Option<u64>) {}
}

#[derive(Clone, Debug)]
pub struct CompositorBuilderPipeline {
    pub graph: u64, pub scene: u64, pub view_layer: u64,
    pub is_render_pipeline_depsgraph: bool,
}
impl CompositorBuilderPipeline {
    pub fn new(graph: u64, scene: u64, view_layer: u64) -> Self {
        Self { graph, scene, view_layer, is_render_pipeline_depsgraph: true }
    }
    pub fn build_nodes<B: CompositorBuilder>(&self, b: &mut B) {
        b.build_scene_render(self.scene, self.view_layer);
        b.build_scene_compositor(self.scene);
    }
    pub fn build_relations<B: CompositorBuilder>(&self, b: &mut B) {
        b.build_scene_render(self.scene, self.view_layer);
        b.build_scene_compositor(self.scene);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)] struct Rec(Vec<&'static str>);
    impl CompositorBuilder for Rec {
        fn build_scene_render(&mut self, _s: u64, _v: u64) { self.0.push("render"); }
        fn build_scene_compositor(&mut self, _s: u64) { self.0.push("compositor"); }
    }
    #[test]
    fn render_then_compositor() {
        let p = CompositorBuilderPipeline::new(1, 2, 3);
        let mut r = Rec::default();
        p.build_nodes(&mut r); p.build_relations(&mut r);
        assert_eq!(r.0, vec!["render", "compositor", "render", "compositor"]);
    }
}
