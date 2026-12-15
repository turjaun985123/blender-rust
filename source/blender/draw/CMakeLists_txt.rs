//! Rust mirror of `source/blender/draw/CMakeLists.txt` (draw module build).
//! CPU-mirror: build description as descriptors/tables; lists by group,
//! count and representative entries plus expansion rules. No build is run.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/CMakeLists.txt";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 814;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: full 276-entry SRC and 269-entry shader lists summarised by group/count; CMake execution omitted";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListGroup {
    pub variable: &'static str,
    pub entry_count: usize,
    pub purpose: &'static str,
    pub representative: &'static [&'static str],
}

pub const INC: &[&str] = &[
    "PUBLIC .", "intern", "../editors/include", "../editors/space_view3d",
    "../gpu/intern", "../makesrna", "../render/intern", "../compositor",
    "../compositor/algorithms", "../compositor/cached_resources",
    "../compositor/derived_resources", "../compositor/utilities",
];

pub const GLSL_INC: &[&str] = &[
    "../gpu", "../gpu/intern", "../gpu/shaders", "../gpu/shaders/common",
    "../gpu/shaders/compat", "../gpu/shaders/infos", "../gpu/shaders/nodes",
    "engines/gpencil", "engines/gpencil/shaders", "engines/workbench",
    "engines/workbench/shaders", "engines/eevee", "engines/eevee/shaders",
    "engines/overlay", "engines/overlay/shaders", "engines/select",
    "engines/select/shaders", "engines/image", "engines/image/shaders",
    "intern", "intern/shaders",
];

/// LIB entries (PRIVATE; bf_draw_shaders and bf::animrig appended later).
pub const LIB: &[&str] = &[
    "bf::blenfont", "bf::blenkernel", "bf::blenlib", "bf::blenloader",
    "bf::blentranslation", "bf::bmesh", "bf::depsgraph", "bf::dna",
    "bf::functions", "bf::gpu", "bf::imbuf", "bf::intern::clog",
    "bf::animrig", "bf_draw_shaders",
];

pub const LIST_GROUPS: &[ListGroup] = &[
    ListGroup { variable: "SRC", entry_count: 276,
        purpose: "draw intern + engines (eevee/overlay/workbench/gpencil/image/select/compositor)",
        representative: &["intern/attribute_convert.cc", "intern/draw_cache.cc",
            "intern/draw_cache_extract_mesh.cc", "intern/mesh_extractors/extract_mesh.cc"] },
    ListGroup { variable: "SHADER_SRC_DRAW", entry_count: 46,
        purpose: "core draw GLSL / create-infos",
        representative: &["intern/shaders/draw_curves_infos.hh",
            "intern/shaders/draw_view_infos.hh",
            "intern/shaders/subdiv_patch_evaluation.bsl.hh"] },
    ListGroup { variable: "SHADER_SRC_EEVEE", entry_count: 149,
        purpose: "Eevee GLSL libraries and passes",
        representative: &["engines/eevee/shaders/eevee_bxdf.bsl.hh",
            "engines/eevee/shaders/eevee_attributes_mesh_lib.bsl.hh"] },
    ListGroup { variable: "SHADER_SRC_OVERLAY", entry_count: 39,
        purpose: "overlay GLSL",
        representative: &["engines/overlay/shaders/overlay_common.bsl.hh"] },
    ListGroup { variable: "SHADER_SRC_IMAGE", entry_count: 2,
        purpose: "image engine GLSL + shared header",
        representative: &["engines/image/shaders/image_engine.bsl.hh",
            "engines/image/image_shader_shared.hh"] },
    ListGroup { variable: "SHADER_SRC_GPENCIL", entry_count: 8,
        purpose: "grease-pencil GLSL + defines/shared",
        representative: &["engines/gpencil/gpencil_defines.hh"] },
    ListGroup { variable: "SHADER_SRC_SELECT_ID", entry_count: 4,
        purpose: "selection-id GLSL + defines/shared",
        representative: &["engines/select/select_defines.hh"] },
    ListGroup { variable: "SHADER_SRC_WORKBENCH", entry_count: 21,
        purpose: "workbench GLSL",
        representative: &["engines/workbench/shaders/workbench_common.bsl.hh"] },
    ListGroup { variable: "GLSL_TEST_SRC", entry_count: 5,
        purpose: "Eevee GLSL tests; appended only with gtests + GPU backend tests",
        representative: &["engines/eevee/shaders/eevee_test_shadow.bsl.hh"] },
];

/// Shader groups in glsl_to_c / generate_glsl_headers order, with suffix.
pub const SHADER_GROUPS: &[(&str, &str)] = &[
    ("SHADER_SRC_DRAW", "draw"), ("SHADER_SRC_EEVEE", "eevee"),
    ("SHADER_SRC_OVERLAY", "overlay"), ("SHADER_SRC_IMAGE", "image"),
    ("SHADER_SRC_GPENCIL", "gpencil"), ("SHADER_SRC_SELECT_ID", "select_id"),
    ("SHADER_SRC_WORKBENCH", "workbench"),
];

pub fn generated_header_names(suffix: &str) -> [String; 3] {
    [format!("glsl_{suffix}_source_list.h"),
     format!("glsl_{suffix}_metadata_list.hh"),
     format!("glsl_{suffix}_infos_list.hh")]
}

/// Source-list symbol: dots to underscores, `_tmp` appended.
pub fn glsl_source_symbol(file_name: &str) -> String {
    format!("{}_tmp", file_name.replace('.', "_"))
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub with_gtests: bool,
    pub with_gpu_backend_tests: bool,
    pub with_draw_debug: bool,
    pub with_mod_fluid: bool,
    pub with_freestyle: bool,
    pub with_xr_openxr: bool,
    pub with_gpu_draw_tests: bool,
    pub with_opengl_backend: bool,
    pub with_metal_backend: bool,
    pub with_vulkan_backend: bool,
    pub with_tests_single_binary: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConditionalAdditions {
    pub extra_src: Vec<&'static str>,
    pub extra_inc: Vec<&'static str>,
    pub extra_lib: Vec<&'static str>,
    pub definitions: Vec<&'static str>,
    pub append_glsl_tests: bool,
    pub build_test_suite: bool,
    pub test_common_src: Vec<&'static str>,
    pub test_extra_lib: Vec<&'static str>,
}

pub fn conditional_additions(o: &BuildOptions) -> ConditionalAdditions {
    let mut a = ConditionalAdditions {
        append_glsl_tests: o.with_gtests && o.with_gpu_backend_tests,
        ..Default::default()
    };
    if o.with_draw_debug {
        a.extra_src.push("engines/select/select_debug_engine.cc");
        a.definitions.push("WITH_DRAW_DEBUG");
    }
    if o.with_mod_fluid {
        a.extra_inc.push("../../../intern/mantaflow/extern");
        a.definitions.push("WITH_FLUID");
    }
    if o.with_freestyle { a.definitions.push("WITH_FREESTYLE"); }
    if o.with_xr_openxr { a.definitions.push("WITH_XR_OPENXR"); }
    if o.with_gtests && o.with_gpu_draw_tests {
        a.definitions.push("WITH_GPU_DRAW_TESTS");
        if o.with_opengl_backend { a.definitions.push("WITH_OPENGL_BACKEND"); }
        if o.with_metal_backend { a.definitions.push("WITH_METAL_BACKEND"); }
        if o.with_vulkan_backend {
            a.definitions.push("WITH_VULKAN_BACKEND");
            a.extra_lib.push("bf::dependencies::optional::vulkan");
        }
        a.build_test_suite = true;
        a.test_common_src.push("tests/draw_testing.cc");
        if o.with_tests_single_binary {
            a.test_extra_lib.push("gpu_tests");
        } else {
            a.test_common_src.push("../gpu/tests/gpu_testing.cc");
            a.test_common_src.push("../gpu/tests/gpu_testing.hh");
        }
    }
    a
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    pub name: &'static str,
    pub alias: Option<&'static str>,
    pub unity_build_batch: Option<u32>,
    pub note: &'static str,
}

pub const TARGETS: &[Target] = &[
    Target { name: "bf_draw_shaders", alias: None, unity_build_batch: Some(10),
        note: "generated GLSL C; PUBLIC binary-dir include" },
    Target { name: "bf_draw", alias: Some("bf::draw"), unity_build_batch: None,
        note: "blender_add_lib(bf_draw SRC INC INC_SYS LIB)" },
];

pub const TEST_SRC: &[&str] = &[
    "tests/draw_curves_test.cc", "tests/draw_pass_test.cc",
    "tests/eevee_test.cc", "tests/draw_testing.hh",
];

pub fn total_shader_entries() -> usize {
    LIST_GROUPS.iter()
        .filter(|g| g.variable.starts_with("SHADER_SRC_"))
        .map(|g| g.entry_count).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_and_names() {
        assert_eq!(total_shader_entries(), 46 + 149 + 39 + 2 + 8 + 4 + 21);
        assert_eq!(glsl_source_symbol("eevee_bxdf.bsl.hh"), "eevee_bxdf_bsl_hh_tmp");
        assert_eq!(generated_header_names("eevee")[0], "glsl_eevee_source_list.h");
        assert_eq!(SHADER_GROUPS.len(), 7);
    }
    #[test]
    fn conditionals() {
        let o = BuildOptions { with_gtests: true, with_gpu_backend_tests: true,
            with_gpu_draw_tests: true, with_vulkan_backend: true,
            with_draw_debug: true, ..Default::default() };
        let a = conditional_additions(&o);
        assert!(a.append_glsl_tests && a.build_test_suite);
        assert!(a.definitions.contains(&"WITH_VULKAN_BACKEND"));
        assert_eq!(a.test_common_src.len(), 3);
    }
}
