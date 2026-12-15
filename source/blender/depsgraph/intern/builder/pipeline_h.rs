//! Abstract builder pipeline: sanity check, dynamic overrides, nodes,
//! relations, finalize. Concrete pipelines supply the middle two steps.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/pipeline.h";
pub const ORIGINAL_LINES: usize = 77;
pub const STATUS: &str = "written";

use std::collections::HashSet;
use std::sync::Arc;

/// Shared dynamic-override context (opaque handle plus gathered targets).
#[derive(Debug, Default)]
pub struct DynOverrideCtx { pub targets: Vec<u64> }
impl DynOverrideCtx {
    pub fn gather_id_targets(&self, _from_build: bool) -> Vec<u64> { self.targets.clone() }
}

/// Builder surface the abstract pipeline drives.
pub trait PipelineBuilder {
    fn begin_build(&mut self) {}
    fn end_build(&mut self) {}
    fn get_built_ids(&self) -> HashSet<u64>;
    fn build_copy_on_write_relations(&mut self) {}
    fn build_driver_relations(&mut self) {}
    fn build_scene_audio_cache_invalidation_relations(&mut self) {}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildStep { SanityCheck, DynamicOverrides, Nodes, Relations, Finalize }

pub struct AbstractBuilderPipeline {
    pub deg_graph: u64,
    pub bmain: u64,
    pub scene: u64,
    pub view_layer: u64,
    pub builder_cache: u64,
    pub dynamic_override_ctx: Arc<DynOverrideCtx>,
    pub ids_built_by_node_builder: HashSet<u64>,
    pub ids_built_by_relations_builder: HashSet<u64>,
    pub steps_run: Vec<BuildStep>,
}
impl AbstractBuilderPipeline {
    pub fn new(deg_graph: u64, bmain: u64, scene: u64, view_layer: u64,
               dynamic_override_ctx: Arc<DynOverrideCtx>) -> Self {
        Self { deg_graph, bmain, scene, view_layer, builder_cache: 0, dynamic_override_ctx,
               ids_built_by_node_builder: HashSet::new(),
               ids_built_by_relations_builder: HashSet::new(), steps_run: Vec::new() }
    }
    pub fn record(&mut self, step: BuildStep) { self.steps_run.push(step); }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn context_shared_and_steps_recorded() {
        let ctx = Arc::new(DynOverrideCtx { targets: vec![5] });
        let mut p = AbstractBuilderPipeline::new(1, 2, 3, 4, Arc::clone(&ctx));
        assert!(Arc::ptr_eq(&p.dynamic_override_ctx, &ctx));
        p.record(BuildStep::Nodes);
        assert_eq!(p.steps_run, vec![BuildStep::Nodes]);
        assert_eq!(ctx.gather_id_targets(true), vec![5]);
    }
}
