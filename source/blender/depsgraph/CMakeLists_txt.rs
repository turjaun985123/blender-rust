//! Build manifest for the depsgraph library, as data plus queries.
//! Mirrors the upstream CMakeLists: include dirs, sources, link libs,
//! and the optional Python / gtest additions.

pub const ORIGINAL_PATH: &str = "source/blender/depsgraph/CMakeLists.txt";
pub const ORIGINAL_LINES: usize = 189;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_depsgraph";
pub const LIBRARY_ALIAS: &str = "bf::depsgraph";

/// Public include directories (the generated RNA prototypes dir is
/// represented symbolically since it only exists in a build tree).
pub const INCLUDE_DIRS: &[&str] = &[
    ".",
    "../animrig",
    "../makesrna",
    "../modifiers",
    "../nodes",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];
pub const INCLUDE_DIRS_SYS: &[&str] = &[];
pub const PYTHON_INCLUDE_DIR: &str = "../python";
pub const PYTHON_DEFINE: &str = "WITH_PYTHON";

pub const SOURCES: &[&str] = &[
    "intern/builder/deg_builder.cc",
    "intern/builder/deg_builder_cache.cc",
    "intern/builder/deg_builder_cycle.cc",
    "intern/builder/deg_builder_key.cc",
    "intern/builder/deg_builder_key.h",
    "intern/builder/deg_builder_map.cc",
    "intern/builder/deg_builder_nodes.cc",
    "intern/builder/deg_builder_nodes_rig.cc",
    "intern/builder/deg_builder_nodes_scene.cc",
    "intern/builder/deg_builder_nodes_view_layer.cc",
    "intern/builder/deg_builder_pchanmap.cc",
    "intern/builder/deg_builder_relations.cc",
    "intern/builder/deg_builder_relations_drivers.cc",
    "intern/builder/deg_builder_relations_rig.cc",
    "intern/builder/deg_builder_relations_scene.cc",
    "intern/builder/deg_builder_relations_view_layer.cc",
    "intern/builder/deg_builder_remove_noop.cc",
    "intern/builder/deg_builder_rna.cc",
    "intern/builder/deg_builder_stack.cc",
    "intern/builder/deg_builder_transitive.cc",
    "intern/builder/pipeline.cc",
    "intern/builder/pipeline_all_objects.cc",
    "intern/builder/pipeline_compositor.cc",
    "intern/builder/pipeline_from_collection.cc",
    "intern/builder/pipeline_from_ids.cc",
    "intern/builder/pipeline_render.cc",
    "intern/builder/pipeline_view_layer.cc",
    "intern/debug/deg_debug.cc",
    "intern/debug/deg_debug_relations_graphviz.cc",
    "intern/debug/deg_debug_stats_gnuplot.cc",
    "intern/eval/deg_eval.cc",
    "intern/eval/deg_eval_copy_on_write.cc",
    "intern/eval/deg_eval_flush.cc",
    "intern/eval/deg_eval_runtime_backup.cc",
    "intern/eval/deg_eval_runtime_backup_animation.cc",
    "intern/eval/deg_eval_runtime_backup_modifier.cc",
    "intern/eval/deg_eval_runtime_backup_movieclip.cc",
    "intern/eval/deg_eval_runtime_backup_object.cc",
    "intern/eval/deg_eval_runtime_backup_pose.cc",
    "intern/eval/deg_eval_runtime_backup_scene.cc",
    "intern/eval/deg_eval_runtime_backup_sequence.cc",
    "intern/eval/deg_eval_runtime_backup_sequencer.cc",
    "intern/eval/deg_eval_runtime_backup_sound.cc",
    "intern/eval/deg_eval_runtime_backup_volume.cc",
    "intern/eval/deg_eval_stats.cc",
    "intern/eval/deg_eval_visibility.cc",
    "intern/eval/deg_eval_visibility.h",
    "intern/node/deg_node.cc",
    "intern/node/deg_node_component.cc",
    "intern/node/deg_node_factory.cc",
    "intern/node/deg_node_id.cc",
    "intern/node/deg_node_operation.cc",
    "intern/node/deg_node_time.cc",
    "intern/depsgraph.cc",
    "intern/depsgraph_build.cc",
    "intern/depsgraph_debug.cc",
    "intern/depsgraph_eval.cc",
    "intern/depsgraph_light_linking.cc",
    "intern/depsgraph_light_linking.hh",
    "intern/depsgraph_physics.cc",
    "intern/depsgraph_query.cc",
    "intern/depsgraph_query_foreach.cc",
    "intern/depsgraph_query_iter.cc",
    "intern/depsgraph_registry.cc",
    "intern/depsgraph_relation.cc",
    "intern/depsgraph_tag.cc",
    "intern/depsgraph_type.cc",
    "intern/depsgraph_update.cc",
    "intern/depsgraph_writeback_sync.cc",
    "DEG_depsgraph.hh",
    "DEG_depsgraph_build.hh",
    "DEG_depsgraph_debug.hh",
    "DEG_depsgraph_light_linking.hh",
    "DEG_depsgraph_physics.hh",
    "DEG_depsgraph_query.hh",
    "DEG_depsgraph_writeback_sync.hh",
    "intern/builder/deg_builder.h",
    "intern/builder/deg_builder_cache.h",
    "intern/builder/deg_builder_cycle.h",
    "intern/builder/deg_builder_map.h",
    "intern/builder/deg_builder_nodes.h",
    "intern/builder/deg_builder_pchanmap.h",
    "intern/builder/deg_builder_relations.h",
    "intern/builder/deg_builder_relations_drivers.h",
    "intern/builder/deg_builder_relations_impl.h",
    "intern/builder/deg_builder_remove_noop.h",
    "intern/builder/deg_builder_rna.h",
    "intern/builder/deg_builder_stack.h",
    "intern/builder/deg_builder_transitive.h",
    "intern/builder/pipeline.h",
    "intern/builder/pipeline_all_objects.h",
    "intern/builder/pipeline_compositor.h",
    "intern/builder/pipeline_from_collection.h",
    "intern/builder/pipeline_from_ids.h",
    "intern/builder/pipeline_render.h",
    "intern/builder/pipeline_view_layer.h",
    "intern/debug/deg_debug.h",
    "intern/eval/deg_eval.h",
    "intern/eval/deg_eval_copy_on_write.h",
    "intern/eval/deg_eval_flush.h",
    "intern/eval/deg_eval_runtime_backup.h",
    "intern/eval/deg_eval_runtime_backup_animation.h",
    "intern/eval/deg_eval_runtime_backup_modifier.h",
    "intern/eval/deg_eval_runtime_backup_movieclip.h",
    "intern/eval/deg_eval_runtime_backup_object.h",
    "intern/eval/deg_eval_runtime_backup_pose.h",
    "intern/eval/deg_eval_runtime_backup_scene.h",
    "intern/eval/deg_eval_runtime_backup_sequence.h",
    "intern/eval/deg_eval_runtime_backup_sequencer.h",
    "intern/eval/deg_eval_runtime_backup_sound.h",
    "intern/eval/deg_eval_runtime_backup_volume.h",
    "intern/eval/deg_eval_stats.h",
    "intern/node/deg_node.hh",
    "intern/node/deg_node_component.hh",
    "intern/node/deg_node_factory.hh",
    "intern/node/deg_node_factory_impl.hh",
    "intern/node/deg_node_id.hh",
    "intern/node/deg_node_operation.hh",
    "intern/node/deg_node_time.hh",
    "intern/depsgraph.hh",
    "intern/depsgraph_physics.hh",
    "intern/depsgraph_registry.hh",
    "intern/depsgraph_relation.hh",
    "intern/depsgraph_tag.hh",
    "intern/depsgraph_type.hh",
    "intern/depsgraph_update.hh",
];

/// Private link dependencies; audaspace is the optional one.
pub const LINK_LIBRARIES: &[&str] = &[
    "bf::blenkernel",
    "bf::blenlib",
    "bf::bmesh",
    "bf::dna",
    "bf::draw",
    "bf::functions",
    "bf::imbuf",
    "bf::intern::clog",
    "bf::intern::guardedalloc",
    "bf::sequencer",
    "bf::windowmanager",
    "bf::dependencies::optional::audaspace",
];

/// The library depends on the RNA target for generated prototypes.
pub const TARGET_DEPENDENCIES: &[&str] = &["bf_rna"];

pub const TEST_SUITE_NAME: &str = "depsgraph";
pub const TEST_SOURCES: &[&str] = &[
    "intern/builder/deg_builder_rna_test.cc",
    "intern/depsgraph_query_iter_test.cc",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub with_python: bool,
    pub with_gtests: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildPlan {
    pub include_dirs: Vec<&'static str>,
    pub defines: Vec<&'static str>,
    pub sources: Vec<&'static str>,
    pub link_libraries: Vec<&'static str>,
    pub test_sources: Vec<&'static str>,
}

/// Resolve the manifest for a configuration, applying the two
/// conditional blocks exactly as the CMake file does.
pub fn build_plan(options: BuildOptions) -> BuildPlan {
    let mut include_dirs: Vec<&'static str> = INCLUDE_DIRS.to_vec();
    let mut defines = Vec::new();
    if options.with_python {
        defines.push(PYTHON_DEFINE);
        include_dirs.push(PYTHON_INCLUDE_DIR);
    }
    BuildPlan {
        include_dirs,
        defines,
        sources: SOURCES.to_vec(),
        link_libraries: LINK_LIBRARIES.to_vec(),
        test_sources: if options.with_gtests {
            TEST_SOURCES.to_vec()
        } else {
            Vec::new()
        },
    }
}

pub fn is_header(path: &str) -> bool {
    path.ends_with(".h") || path.ends_with(".hh")
}

pub fn compilation_units() -> impl Iterator<Item = &'static str> {
    SOURCES.iter().copied().filter(|p| p.ends_with(".cc"))
}

pub fn headers() -> impl Iterator<Item = &'static str> {
    SOURCES.iter().copied().filter(|p| is_header(p))
}

/// Sources grouped by top-level area under `intern/` (or `public`).
pub fn area_of(path: &str) -> &str {
    match path.strip_prefix("intern/") {
        Some(rest) => rest.split('/').next().unwrap_or("intern"),
        None => "public",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn manifest_has_no_duplicates() {
        let set: HashSet<_> = SOURCES.iter().collect();
        assert_eq!(set.len(), SOURCES.len());
        let libs: HashSet<_> = LINK_LIBRARIES.iter().collect();
        assert_eq!(libs.len(), LINK_LIBRARIES.len());
    }

    #[test]
    fn every_source_is_cc_or_header() {
        assert!(SOURCES.iter().all(|p| p.ends_with(".cc") || is_header(p)));
        assert_eq!(compilation_units().count() + headers().count(), SOURCES.len());
    }

    #[test]
    fn python_option_adds_include_and_define() {
        let plain = build_plan(BuildOptions::default());
        assert!(!plain.include_dirs.contains(&PYTHON_INCLUDE_DIR));
        assert!(plain.defines.is_empty());
        assert!(plain.test_sources.is_empty());
        let full = build_plan(BuildOptions { with_python: true, with_gtests: true });
        assert!(full.include_dirs.contains(&PYTHON_INCLUDE_DIR));
        assert_eq!(full.defines, vec![PYTHON_DEFINE]);
        assert_eq!(full.test_sources.len(), 2);
    }

    #[test]
    fn areas_cover_builder_eval_node() {
        for area in ["builder", "eval", "node", "debug", "public"] {
            assert!(SOURCES.iter().any(|p| area_of(p) == area), "{area}");
        }
    }
}
