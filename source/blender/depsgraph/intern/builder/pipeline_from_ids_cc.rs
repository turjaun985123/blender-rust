//! From-IDs pipeline: filtered builders plus view-layer then per-ID build.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/pipeline_from_ids.cc";
pub const ORIGINAL_LINES: usize = 119;
pub const STATUS: &str = "written";

use std::collections::HashSet;

#[derive(Clone, Debug)]
pub struct DepsgraphFromIDsFilter { ids: HashSet<u64> }
impl DepsgraphFromIDsFilter {
    pub fn new(ids: &[u64]) -> Self { Self { ids: ids.iter().copied().collect() } }
    pub fn contains(&self, id: u64) -> bool { self.ids.contains(&id) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum LinkedState { Indirectly = 0, ViaSet = 1, Directly = 2 }

/// Base descriptor: object ID plus the default builder's verdict.
#[derive(Clone, Copy, Debug)]
pub struct Base { pub object_id: u64, pub default_accepts: bool }

pub trait IdBuilder {
    fn build_view_layer(&mut self, scene: u64, view_layer: u64, linked: LinkedState);
    fn build_id(&mut self, id: u64, force_visible: bool);
}

#[derive(Clone, Debug)]
pub struct DepsgraphFromIDsNodeBuilder { pub filter: DepsgraphFromIDsFilter }
impl DepsgraphFromIDsNodeBuilder {
    pub fn need_pull_base_into_graph(&self, base: &Base) -> bool {
        self.filter.contains(base.object_id) && base.default_accepts
    }
}
#[derive(Clone, Debug)]
pub struct DepsgraphFromIDsRelationBuilder { pub filter: DepsgraphFromIDsFilter }
impl DepsgraphFromIDsRelationBuilder {
    pub fn need_pull_base_into_graph(&self, base: &Base) -> bool {
        self.filter.contains(base.object_id) && base.default_accepts
    }
}

#[derive(Clone, Debug)]
pub struct FromIDsBuilderPipeline {
    pub graph: u64, pub scene: u64, pub view_layer: u64, pub ids: Vec<u64>,
}
impl FromIDsBuilderPipeline {
    pub fn new(graph: u64, scene: u64, view_layer: u64, ids: Vec<u64>) -> Self {
        Self { graph, scene, view_layer, ids }
    }
    pub fn construct_node_builder(&self) -> DepsgraphFromIDsNodeBuilder {
        DepsgraphFromIDsNodeBuilder { filter: DepsgraphFromIDsFilter::new(&self.ids) }
    }
    pub fn construct_relation_builder(&self) -> DepsgraphFromIDsRelationBuilder {
        DepsgraphFromIDsRelationBuilder { filter: DepsgraphFromIDsFilter::new(&self.ids) }
    }
    pub fn build_nodes<B: IdBuilder>(&self, b: &mut B) {
        b.build_view_layer(self.scene, self.view_layer, LinkedState::Directly);
        for id in &self.ids { b.build_id(*id, true); }
    }
    pub fn build_relations<B: IdBuilder>(&self, b: &mut B) {
        b.build_view_layer(self.scene, self.view_layer, LinkedState::Directly);
        for id in &self.ids { b.build_id(*id, false); }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)] struct Rec(Vec<String>);
    impl IdBuilder for Rec {
        fn build_view_layer(&mut self, _s: u64, _v: u64, _l: LinkedState) {
            self.0.push("layer".into());
        }
        fn build_id(&mut self, id: u64, force: bool) { self.0.push(format!("{id}:{force}")); }
    }
    #[test]
    fn layer_then_ids_force_only_for_nodes() {
        let p = FromIDsBuilderPipeline::new(1, 2, 3, vec![10, 11]);
        let mut r = Rec::default();
        p.build_nodes(&mut r);
        assert_eq!(r.0, vec!["layer", "10:true", "11:true"]);
        let mut r = Rec::default();
        p.build_relations(&mut r);
        assert_eq!(r.0, vec!["layer", "10:false", "11:false"]);
        let nb = p.construct_node_builder();
        assert!(!nb.need_pull_base_into_graph(&Base { object_id: 12, default_accepts: true }));
    }
}
