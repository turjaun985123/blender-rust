//! View-layer pipeline implementation: both phases delegate to the
//! builder's view-layer entry point with directly-linked state.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/pipeline_view_layer.cc";
pub const ORIGINAL_LINES: usize = 31;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum LinkedState { Indirectly = 0, ViaSet = 1, Directly = 2 }

/// The two builder flavours share the view-layer entry point signature.
pub trait Builder {
    fn build_view_layer(&mut self, scene: u64, view_layer: u64, linked: LinkedState);
}

#[derive(Clone, Debug)]
pub struct ViewLayerBuilderPipeline { pub graph: u64, pub scene: u64, pub view_layer: u64 }
impl ViewLayerBuilderPipeline {
    pub fn new(graph: u64, scene: u64, view_layer: u64) -> Self {
        Self { graph, scene, view_layer }
    }
    pub fn build_nodes<B: Builder>(&self, node_builder: &mut B) {
        node_builder.build_view_layer(self.scene, self.view_layer, LinkedState::Directly);
    }
    pub fn build_relations<B: Builder>(&self, relation_builder: &mut B) {
        relation_builder.build_view_layer(self.scene, self.view_layer, LinkedState::Directly);
    }
    /// Convenience: run both phases in pipeline order.
    pub fn build<B: Builder, C: Builder>(&self, nodes: &mut B, relations: &mut C) {
        self.build_nodes(nodes);
        self.build_relations(relations);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)] struct Rec(Vec<LinkedState>);
    impl Builder for Rec {
        fn build_view_layer(&mut self, _s: u64, _v: u64, l: LinkedState) { self.0.push(l); }
    }
    #[test]
    fn order_and_state() {
        let p = ViewLayerBuilderPipeline::new(0, 1, 2);
        let (mut a, mut b) = (Rec::default(), Rec::default());
        p.build(&mut a, &mut b);
        assert_eq!(a.0, vec![LinkedState::Directly]);
        assert_eq!(b.0, vec![LinkedState::Directly]);
    }
}
