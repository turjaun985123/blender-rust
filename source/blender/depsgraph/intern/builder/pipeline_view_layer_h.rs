//! View-layer pipeline: builds for the visible contents of one view layer.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/pipeline_view_layer.h";
pub const ORIGINAL_LINES: usize = 24;
pub const STATUS: &str = "written";

/// Values verified in deg_node_id.hh; ordering matters (max wins upstream).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i32)]
pub enum LinkedState { Indirectly = 0, ViaSet = 1, Directly = 2 }

pub trait ViewLayerBuilder {
    fn build_view_layer(&mut self, scene: u64, view_layer: u64, linked: LinkedState);
}

#[derive(Clone, Debug)]
pub struct ViewLayerBuilderPipeline { pub graph: u64, pub scene: u64, pub view_layer: u64 }
impl ViewLayerBuilderPipeline {
    pub fn new(graph: u64, scene: u64, view_layer: u64) -> Self {
        Self { graph, scene, view_layer }
    }
    pub fn build_nodes<B: ViewLayerBuilder>(&self, b: &mut B) {
        b.build_view_layer(self.scene, self.view_layer, LinkedState::Directly);
    }
    pub fn build_relations<B: ViewLayerBuilder>(&self, b: &mut B) {
        b.build_view_layer(self.scene, self.view_layer, LinkedState::Directly);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)] struct Rec(Vec<(u64, u64, LinkedState)>);
    impl ViewLayerBuilder for Rec {
        fn build_view_layer(&mut self, s: u64, v: u64, l: LinkedState) { self.0.push((s, v, l)); }
    }
    #[test]
    fn both_phases_direct() {
        let p = ViewLayerBuilderPipeline::new(1, 2, 3);
        let mut r = Rec::default();
        p.build_nodes(&mut r); p.build_relations(&mut r);
        assert_eq!(r.0, vec![(2, 3, LinkedState::Directly); 2]);
    }
}
