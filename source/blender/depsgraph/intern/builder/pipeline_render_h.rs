//! Render pipeline declaration.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/pipeline_render.h";
pub const ORIGINAL_LINES: usize = 27;
pub const STATUS: &str = "written";

pub trait SceneRenderBuilder {
    fn build_scene_render(&mut self, scene: u64, view_layer: u64);
    /// Render builders ignore ID properties.
    fn build_idproperties(&mut self, _id_property: Option<u64>) {}
}

#[derive(Clone, Debug)]
pub struct RenderBuilderPipeline {
    pub graph: u64, pub scene: u64, pub view_layer: u64,
    pub is_render_pipeline_depsgraph: bool,
}
impl RenderBuilderPipeline {
    pub fn new(graph: u64, scene: u64, view_layer: u64) -> Self {
        Self { graph, scene, view_layer, is_render_pipeline_depsgraph: true }
    }
    pub fn build_nodes<B: SceneRenderBuilder>(&self, b: &mut B) {
        b.build_scene_render(self.scene, self.view_layer);
    }
    pub fn build_relations<B: SceneRenderBuilder>(&self, b: &mut B) {
        b.build_scene_render(self.scene, self.view_layer);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)] struct Rec(Vec<(u64, u64)>);
    impl SceneRenderBuilder for Rec {
        fn build_scene_render(&mut self, s: u64, v: u64) { self.0.push((s, v)); }
    }
    #[test]
    fn marks_and_builds() {
        let p = RenderBuilderPipeline::new(1, 2, 3);
        assert!(p.is_render_pipeline_depsgraph);
        let mut r = Rec::default();
        p.build_nodes(&mut r); r.build_idproperties(Some(9)); p.build_relations(&mut r);
        assert_eq!(r.0, vec![(2, 3), (2, 3)]);
    }
}
