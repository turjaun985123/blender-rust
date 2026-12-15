//! From-collection pipeline: gather enabled object IDs from the
//! collection's bases, then build like the from-IDs pipeline.
pub const ORIGINAL_PATH: &str =
    "source/blender/depsgraph/intern/builder/pipeline_from_collection.cc";
pub const ORIGINAL_LINES: usize = 133;
pub const STATUS: &str =
    "written-partial: collection/layer object enumeration (BKE_collection_or_layer_objects) is supplied by the caller as base descriptors";

use std::collections::HashSet;

/// Base flags verified in DNA_layer_types.h.
pub const BASE_ENABLED_VIEWPORT: u32 = 1 << 6;
pub const BASE_ENABLED_RENDER: u32 = 1 << 7;
/// Evaluation mode value verified in DEG_depsgraph.hh.
pub const DAG_EVAL_RENDER: i32 = 1;

#[derive(Clone, Copy, Debug)]
pub struct Base { pub object_id: u64, pub flag: u32, pub default_accepts: bool }

#[derive(Clone, Debug)]
pub struct DepsgraphFromCollectionIDsFilter { ids: HashSet<u64> }
impl DepsgraphFromCollectionIDsFilter {
    pub fn new(ids: &HashSet<u64>) -> Self { Self { ids: ids.clone() } }
    pub fn contains(&self, id: u64) -> bool { self.ids.contains(&id) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum LinkedState { Indirectly = 0, ViaSet = 1, Directly = 2 }

pub trait IdBuilder {
    fn build_view_layer(&mut self, scene: u64, view_layer: u64, linked: LinkedState);
    fn build_id(&mut self, id: u64, force_visible: bool);
}

#[derive(Clone, Debug)]
pub struct DepsgraphFromCollectionIDsNodeBuilder { pub filter: DepsgraphFromCollectionIDsFilter }
impl DepsgraphFromCollectionIDsNodeBuilder {
    pub fn need_pull_base_into_graph(&self, base: &Base) -> bool {
        self.filter.contains(base.object_id) && base.default_accepts
    }
}
#[derive(Clone, Debug)]
pub struct DepsgraphFromCollectionIDsRelationBuilder {
    pub filter: DepsgraphFromCollectionIDsFilter,
}
impl DepsgraphFromCollectionIDsRelationBuilder {
    pub fn need_pull_base_into_graph(&self, base: &Base) -> bool {
        self.filter.contains(base.object_id) && base.default_accepts
    }
}

#[derive(Clone, Debug)]
pub struct FromCollectionBuilderPipeline {
    pub graph: u64, pub scene: u64, pub view_layer: u64, pub collection: u64,
    pub ids: HashSet<u64>,
}
impl FromCollectionBuilderPipeline {
    /// `bases` is the enumerated collection/layer object list. With the
    /// visibility optimization on, only bases enabled for the graph mode
    /// contribute their object IDs.
    pub fn new(graph: u64, scene: u64, view_layer: u64, collection: u64,
               mode: i32, use_visibility_optimization: bool, bases: &[Base]) -> Self {
        let base_flag = if mode == DAG_EVAL_RENDER {
            BASE_ENABLED_RENDER
        } else {
            BASE_ENABLED_VIEWPORT
        };
        let ids = bases.iter()
            .filter(|b| !use_visibility_optimization || b.flag & base_flag != 0)
            .map(|b| b.object_id)
            .collect();
        Self { graph, scene, view_layer, collection, ids }
    }
    pub fn construct_node_builder(&self) -> DepsgraphFromCollectionIDsNodeBuilder {
        DepsgraphFromCollectionIDsNodeBuilder {
            filter: DepsgraphFromCollectionIDsFilter::new(&self.ids),
        }
    }
    pub fn construct_relation_builder(&self) -> DepsgraphFromCollectionIDsRelationBuilder {
        DepsgraphFromCollectionIDsRelationBuilder {
            filter: DepsgraphFromCollectionIDsFilter::new(&self.ids),
        }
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
    #[test]
    fn visibility_filter_by_mode() {
        let bases = [
            Base { object_id: 1, flag: BASE_ENABLED_VIEWPORT, default_accepts: true },
            Base { object_id: 2, flag: BASE_ENABLED_RENDER, default_accepts: true },
            Base { object_id: 3, flag: 0, default_accepts: true },
        ];
        let p = FromCollectionBuilderPipeline::new(0, 0, 0, 0, DAG_EVAL_RENDER, true, &bases);
        assert_eq!(p.ids, [2].into_iter().collect::<HashSet<_>>());
        let p = FromCollectionBuilderPipeline::new(0, 0, 0, 0, DAG_EVAL_RENDER, false, &bases);
        assert_eq!(p.ids.len(), 3);
    }
}
