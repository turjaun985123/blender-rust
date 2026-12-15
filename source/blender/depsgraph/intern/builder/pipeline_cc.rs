// Abstract pipeline orchestration and post-build sanity checks.
pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/intern/builder/pipeline.cc";
pub const ORIGINAL_LINES: usize = 197;
pub const STATUS: &str =
    "written-partial: cycle detection, transitive reduction, COW scene lookup and visibility tagging are injected callbacks (neighbour subsystems)";

use std::collections::HashSet;
use std::time::Instant;

/// Debug flag bits verified in BKE_global.hh.
pub const G_DEBUG_DEPSGRAPH_BUILD: u64 = 1 << 8;
pub const G_DEBUG_DEPSGRAPH_TIME: u64 = 1 << 11;

pub fn need_sanity_checks(debug_flags: u64, debug_build: bool) -> bool {
    debug_build || debug_flags & G_DEBUG_DEPSGRAPH_BUILD != 0
}

/// One sanity problem, rendered as a log line by the caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SanityProblem {
    NotBuiltForRelations(String),
    NotBuiltForNodes(String),
    InGraphNotBuiltForNodes(String),
    InGraphNotBuiltForRelations(String),
    BuiltForNodesNotInGraph(String),
    BuiltForRelationsNotInGraph(String),
}

/// Compare node-builder, relation-builder and graph ID sets, naming IDs
/// through `name_of`. Mirrors the upstream cross-checks exactly.
pub fn do_sanity_checks(
    graph_ids: &[u64],
    ids_by_node_builder: &HashSet<u64>,
    ids_by_relations_builder: &HashSet<u64>,
    name_of: impl Fn(u64) -> String,
) -> Vec<SanityProblem> {
    let mut problems = Vec::new();
    if ids_by_node_builder != ids_by_relations_builder {
        for id in ids_by_node_builder {
            if !ids_by_relations_builder.contains(id) {
                problems.push(SanityProblem::NotBuiltForRelations(name_of(*id)));
            }
        }
        for id in ids_by_relations_builder {
            if !ids_by_node_builder.contains(id) {
                problems.push(SanityProblem::NotBuiltForNodes(name_of(*id)));
            }
        }
    }
    for id in graph_ids {
        if !ids_by_node_builder.contains(id) {
            problems.push(SanityProblem::InGraphNotBuiltForNodes(name_of(*id)));
        }
        if !ids_by_relations_builder.contains(id) {
            problems.push(SanityProblem::InGraphNotBuiltForRelations(name_of(*id)));
        }
    }
    let graph_set: HashSet<u64> = graph_ids.iter().copied().collect();
    for id in ids_by_node_builder {
        if !graph_set.contains(id) {
            problems.push(SanityProblem::BuiltForNodesNotInGraph(name_of(*id)));
        }
    }
    for id in ids_by_relations_builder {
        if !graph_set.contains(id) {
            problems.push(SanityProblem::BuiltForRelationsNotInGraph(name_of(*id)));
        }
    }
    problems
}

pub trait NodeBuilder {
    fn begin_build(&mut self);
    fn end_build(&mut self);
    fn get_built_ids(&self) -> HashSet<u64>;
}
pub trait RelationBuilder {
    fn begin_build(&mut self);
    fn build_copy_on_write_relations(&mut self);
    fn build_driver_relations(&mut self);
    fn build_scene_audio_cache_invalidation_relations(&mut self);
    fn get_built_ids(&self) -> HashSet<u64>;
}

/// Finalize hooks supplied by neighbour subsystems.
pub struct FinalizeHooks<'a> {
    pub detect_cycles: &'a mut dyn FnMut(),
    pub transitive_reduction: &'a mut dyn FnMut(),
    pub store_scene_cow: &'a mut dyn FnMut(),
    pub build_finalize: &'a mut dyn FnMut(),
    pub tag_on_visible_update: &'a mut dyn FnMut(),
}

pub struct AbstractBuilderPipeline {
    pub deg_graph: u64, pub bmain: u64, pub scene: u64, pub view_layer: u64,
    pub scene_view_layers: Vec<u64>,
    pub debug_flags: u64, pub debug_value: i32, pub debug_build: bool,
    pub need_update_relations: bool,
    pub ids_built_by_node_builder: HashSet<u64>,
    pub ids_built_by_relations_builder: HashSet<u64>,
    pub graph_ids: Vec<u64>,
    pub id_names: Vec<(u64, String)>,
    pub last_build_seconds: Option<f64>,
}
impl AbstractBuilderPipeline {
    pub fn new(deg_graph: u64, bmain: u64, scene: u64, view_layer: u64) -> Self {
        Self { deg_graph, bmain, scene, view_layer, scene_view_layers: vec![view_layer],
               debug_flags: 0, debug_value: 0, debug_build: cfg!(debug_assertions),
               need_update_relations: true, ids_built_by_node_builder: HashSet::new(),
               ids_built_by_relations_builder: HashSet::new(), graph_ids: Vec::new(),
               id_names: Vec::new(), last_build_seconds: None }
    }
    fn timing_enabled(&self) -> bool {
        self.debug_flags & (G_DEBUG_DEPSGRAPH_BUILD | G_DEBUG_DEPSGRAPH_TIME) != 0
    }
    pub fn build_step_sanity_check(&self) {
        assert!(self.scene_view_layers.contains(&self.view_layer),
                "view layer must belong to the scene");
    }
    pub fn build_step_dynamic_overrides(&mut self, gather: &mut dyn FnMut(bool)) {
        gather(true);
    }
    pub fn build_step_nodes<N: NodeBuilder>(&mut self, builder: &mut N,
                                            build_nodes: &mut dyn FnMut(&mut N)) {
        builder.begin_build();
        build_nodes(builder);
        builder.end_build();
        if need_sanity_checks(self.debug_flags, self.debug_build) {
            self.ids_built_by_node_builder = builder.get_built_ids();
        }
    }
    pub fn build_step_relations<R: RelationBuilder>(&mut self, builder: &mut R,
                                                    build_relations: &mut dyn FnMut(&mut R)) {
        builder.begin_build();
        build_relations(builder);
        builder.build_copy_on_write_relations();
        builder.build_driver_relations();
        builder.build_scene_audio_cache_invalidation_relations();
        if need_sanity_checks(self.debug_flags, self.debug_build) {
            self.ids_built_by_relations_builder = builder.get_built_ids();
        }
    }
    pub fn build_step_finalize(&mut self, hooks: &mut FinalizeHooks) {
        (hooks.detect_cycles)();
        // Upstream gates transitive reduction behind debug value 799.
        if self.debug_value == 799 { (hooks.transitive_reduction)(); }
        (hooks.store_scene_cow)();
        (hooks.build_finalize)();
        (hooks.tag_on_visible_update)();
        self.need_update_relations = false;
    }
    /// Full build; returns sanity problems (empty when checks are off/pass).
    pub fn build<N: NodeBuilder, R: RelationBuilder>(
        &mut self, node_builder: &mut N, relation_builder: &mut R,
        gather: &mut dyn FnMut(bool), build_nodes: &mut dyn FnMut(&mut N),
        build_relations: &mut dyn FnMut(&mut R), hooks: &mut FinalizeHooks,
    ) -> Vec<SanityProblem> {
        let start = self.timing_enabled().then(Instant::now);
        self.build_step_sanity_check();
        self.build_step_dynamic_overrides(gather);
        self.build_step_nodes(node_builder, build_nodes);
        self.build_step_relations(relation_builder, build_relations);
        self.build_step_finalize(hooks);
        let problems = if need_sanity_checks(self.debug_flags, self.debug_build) {
            let names = self.id_names.clone();
            do_sanity_checks(&self.graph_ids, &self.ids_built_by_node_builder,
                             &self.ids_built_by_relations_builder, |id| {
                                 names.iter().find(|(i, _)| *i == id)
                                     .map(|(_, n)| n.clone()).unwrap_or_else(|| id.to_string())
                             })
        } else { Vec::new() };
        if let Some(start) = start {
            self.last_build_seconds = Some(start.elapsed().as_secs_f64());
        }
        problems
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    struct Nodes(HashSet<u64>, Vec<&'static str>);
    impl NodeBuilder for Nodes {
        fn begin_build(&mut self) { self.1.push("begin"); }
        fn end_build(&mut self) { self.1.push("end"); }
        fn get_built_ids(&self) -> HashSet<u64> { self.0.clone() }
    }
    struct Rels(HashSet<u64>, Vec<&'static str>);
    impl RelationBuilder for Rels {
        fn begin_build(&mut self) { self.1.push("begin"); }
        fn build_copy_on_write_relations(&mut self) { self.1.push("cow"); }
        fn build_driver_relations(&mut self) { self.1.push("drivers"); }
        fn build_scene_audio_cache_invalidation_relations(&mut self) { self.1.push("audio"); }
        fn get_built_ids(&self) -> HashSet<u64> { self.0.clone() }
    }
    #[test]
    fn sanity_flags_mismatch() {
        let a: HashSet<u64> = [1, 2].into_iter().collect();
        let b: HashSet<u64> = [1].into_iter().collect();
        let problems = do_sanity_checks(&[1, 2], &a, &b, |id| format!("ID{id}"));
        assert!(problems.contains(&SanityProblem::NotBuiltForRelations("ID2".into())));
        assert!(problems.contains(&SanityProblem::InGraphNotBuiltForRelations("ID2".into())));
    }
    #[test]
    fn full_build_order_and_finalize() {
        let mut p = AbstractBuilderPipeline::new(1, 2, 3, 4);
        p.debug_build = true;
        p.graph_ids = vec![7];
        let mut nodes = Nodes([7].into_iter().collect(), Vec::new());
        let mut rels = Rels([7].into_iter().collect(), Vec::new());
        let log: RefCell<Vec<&str>> = RefCell::new(Vec::new());
        let problems = {
            let mut hooks = FinalizeHooks {
                detect_cycles: &mut || log.borrow_mut().push("cycles"),
                transitive_reduction: &mut || log.borrow_mut().push("transitive"),
                store_scene_cow: &mut || log.borrow_mut().push("cow"),
                build_finalize: &mut || log.borrow_mut().push("finalize"),
                tag_on_visible_update: &mut || log.borrow_mut().push("tag"),
            };
            p.build(&mut nodes, &mut rels, &mut |_| {}, &mut |_| {}, &mut |_| {}, &mut hooks)
        };
        assert!(problems.is_empty());
        assert_eq!(*log.borrow(), vec!["cycles", "cow", "finalize", "tag"]);
        assert_eq!(rels.1, vec!["begin", "cow", "drivers", "audio"]);
        assert!(!p.need_update_relations);
    }
}
