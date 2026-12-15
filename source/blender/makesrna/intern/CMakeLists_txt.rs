//! Build definition for the makesrna generator executable and the bf_rna
//! library: source lists, include paths, feature defines, generated-file
//! naming and link libraries, with the conditional logic as functions.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/CMakeLists.txt";
pub const ORIGINAL_LINES: usize = 509;
pub const STATUS: &str = "written";

/// RNA definition sources fed to the generator (rna_access/rna_define/makesrna excluded).
pub const DEFSRC: &[&str] = &[
    "rna_ID.cc",
    "rna_action.cc",
    "rna_animation.cc",
    "rna_animviz.cc",
    "rna_annotations.cc",
    "rna_armature.cc",
    "rna_asset.cc",
    "rna_attribute.cc",
    "rna_blender_project.cc",
    "rna_blendfile_import.cc",
    "rna_boid.cc",
    "rna_brush.cc",
    "rna_cachefile.cc",
    "rna_camera.cc",
    "rna_cloth.cc",
    "rna_collection.cc",
    "rna_color.cc",
    "rna_constraint.cc",
    "rna_context.cc",
    "rna_curve.cc",
    "rna_curveprofile.cc",
    "rna_curves.cc",
    "rna_depsgraph.cc",
    "rna_dynamic_override.cc",
    "rna_dynamicpaint.cc",
    "rna_fcurve.cc",
    "rna_fluid.cc",
    "rna_grease_pencil.cc",
    "rna_image.cc",
    "rna_key.cc",
    "rna_lattice.cc",
    "rna_layer.cc",
    "rna_light.cc",
    "rna_lightprobe.cc",
    "rna_linestyle.cc",
    "rna_main.cc",
    "rna_mask.cc",
    "rna_material.cc",
    "rna_mesh.cc",
    "rna_meta.cc",
    "rna_modifier.cc",
    "rna_movieclip.cc",
    "rna_nla.cc",
    "rna_node_socket.cc",
    "rna_node_tree_interface.cc",
    "rna_nodes_compositor.cc",
    "rna_nodes_function.cc",
    "rna_nodes_geometry.cc",
    "rna_nodes_shader.cc",
    "rna_nodes_texture.cc",
    "rna_nodetree.cc",
    "rna_object.cc",
    "rna_object_force.cc",
    "rna_packedfile.cc",
    "rna_palette.cc",
    "rna_particle.cc",
    "rna_pointcloud.cc",
    "rna_pose.cc",
    "rna_render.cc",
    "rna_rigidbody.cc",
    "rna_rna.cc",
    "rna_scene.cc",
    "rna_screen.cc",
    "rna_sculpt_paint.cc",
    "rna_sequencer.cc",
    "rna_shader_fx.cc",
    "rna_sound.cc",
    "rna_space.cc",
    "rna_speaker.cc",
    "rna_test.cc",
    "rna_text.cc",
    "rna_texture.cc",
    "rna_timeline.cc",
    "rna_tracking.cc",
    "rna_ui.cc",
    "rna_userdef.cc",
    "rna_vfont.cc",
    "rna_volume.cc",
    "rna_wm.cc",
    "rna_wm_gizmo.cc",
    "rna_wm_undo.cc",
    "rna_workspace.cc",
    "rna_world.cc",
    "rna_xr.cc",
];

/// Hand-written RNA API sources compiled alongside generated code.
pub const APISRC: &[&str] = &[
    "rna_action_api.cc",
    "rna_animation_api.cc",
    "rna_armature_api.cc",
    "rna_camera_api.cc",
    "rna_curve_api.cc",
    "rna_curves_api.cc",
    "rna_fcurve_api.cc",
    "rna_grease_pencil_api.cc",
    "rna_image_api.cc",
    "rna_lattice_api.cc",
    "rna_main_api.cc",
    "rna_material_api.cc",
    "rna_mesh_api.cc",
    "rna_meta_api.cc",
    "rna_object_api.cc",
    "rna_pose_api.cc",
    "rna_scene_api.cc",
    "rna_sequencer_api.cc",
    "rna_sound_api.cc",
    "rna_space_api.cc",
    "rna_text_api.cc",
    "rna_texture_api.cc",
    "rna_ui_api.cc",
    "rna_vfont_api.cc",
    "rna_wm_api.cc",
    "rna_wm_gizmo_api.cc",
    "rna_workspace_api.cc",
];

/// Public RNA headers tracked as sources.
pub const SRC_RNA_INC: &[&str] = &[
    "../RNA_access.hh",
    "../RNA_builder.hh",
    "../RNA_define.hh",
    "../RNA_documentation.hh",
    "../RNA_enum_items.hh",
    "../RNA_enum_types.hh",
    "../RNA_path.hh",
    "../RNA_path_fwd.hh",
    "../RNA_types.hh",
    "rna_action_tools.hh",
];

/// Include directories for both targets (before feature additions).
pub const INC: &[&str] = &[
    ".",
    "..",
    "../../animrig",
    "../../asset_system",
    "../../blenfont",
    "../../blenkernel",
    "../../blenlib",
    "../../blenloader",
    "../../blentranslation",
    "../../bmesh",
    "../../depsgraph",
    "../../draw",
    "../../functions",
    "../../gpu",
    "../../ikplugin",
    "../../imbuf",
    "../../imbuf/movie",
    "../../io/usd",
    "../../makesdna/intern",
    "../../modifiers",
    "../../nodes",
    "../../nodes/composite/include",
    "../../nodes/function/include",
    "../../nodes/geometry/include",
    "../../sequencer",
    "../../simulation",
    "../../windowmanager",
    "../../editors/asset",
    "../../editors/include",
    "../../render",
    "../../../../intern/clog",
    "../../../../intern/cycles/blender",
    "../../../../intern/memutil",
    "../../../../intern/mantaflow/extern",
];

/// bf_rna link libraries with their visibility prefixes.
pub const LIB: &[&str] = &[
    "PRIVATE bf::animrig",
    "PRIVATE bf::blenlib",
    "PRIVATE bf::dna",
    "bf_editor_space_api",
    "bf_editor_animation",
    "bf_editor_armature",
    "bf_editor_asset",
    "bf_editor_curve",
    "bf_editor_curves",
    "bf_editor_gizmo_library",
    "bf_editor_gpencil_legacy",
    "bf_editor_io",
    "bf_editor_mesh",
    "bf_editor_object",
    "bf_editor_physics",
    "bf_editor_pointcloud",
    "bf_editor_render",
    "bf_editor_scene",
    "bf_editor_sculpt_paint",
    "bf_editor_sound",
    "bf_editor_transform",
    "bf_editor_undo",
    "PRIVATE bf::intern::guardedalloc",
    "PRIVATE bf::dependencies::optional::openvdb",
    "PRIVATE bf::dependencies::optional::tbb",
    "PRIVATE bf::dependencies::optional::audaspace",
    "PUBLIC bf::dependencies::fmt",
    "PRIVATE bf::nodes::shader",
];


/// makesrna executable link libraries.
pub const MAKESRNA_LINK_LIBS: &[&str] = &[
    "bf_dna",
    "bf::intern::guardedalloc",
    "bf::intern::profile",
    "bf_dna_blenlib",
    "bf_dna_defaults",
    "bf::dependencies::optional::openvdb",
    "bf::dependencies::optional::tbb",
    "bf::dependencies::pthreads",
    "bf::dependencies::fmt",
];

/// Extra generated outputs appended to the per-file generated sources.
pub const GENSRC_EXTRA: &[&str] = &[
    "${CMAKE_CURRENT_BINARY_DIR}/rna_prototypes_gen.hh",
    "${CMAKE_CURRENT_BINARY_DIR}/../RNA_prototypes.hh",
];

/// bf_rna sources besides the generated files.
pub const BF_RNA_SRC: &[&str] = &[
    "rna_access.cc",
    "rna_access_compare_override.cc",
    "rna_define.cc",
    "rna_path.cc",
    "rna_access_internal.hh",
    "rna_curves_utils.hh",
    "rna_defaults.hh",
    "rna_internal.hh",
    "rna_internal_types.hh",
    "rna_nodetree_common.hh",
    "rna_screen_utils.hh",
];

/// Test sources built when WITH_GTESTS is on.
pub const TEST_SRC: &[&str] = &["makesrna_test.cc", "rna_path_test.cc"];
pub const TEST_COMMON_SRC: &[&str] = &["makesrna_utils.cc"];

/// Feature option -> preprocessor define added when the option is on.
pub const FEATURE_DEFINES: &[(&str, &str)] = &[
    ("WITH_EXPERIMENTAL_FEATURES", "WITH_SIMULATION_DATABLOCK"),
    ("WITH_CYCLES", "WITH_CYCLES"),
    ("WITH_PYTHON", "WITH_PYTHON"),
    ("WITH_IMAGE_OPENJPEG", "WITH_IMAGE_OPENJPEG"),
    ("WITH_IMAGE_CINEON", "WITH_IMAGE_CINEON"),
    ("WITH_IMAGE_WEBP", "WITH_IMAGE_WEBP"),
    ("WITH_CODEC_FFMPEG", "WITH_FFMPEG"),
    ("WITH_FFTW3", "WITH_FFTW3"),
    ("WITH_MOD_FLUID", "WITH_FLUID"),
    ("WITH_MOD_OCEANSIM", "WITH_OCEANSIM"),
    ("WITH_SDL", "WITH_SDL"),
    ("WITH_OPENAL", "WITH_OPENAL"),
    ("WITH_COREAUDIO", "WITH_COREAUDIO"),
    ("WITH_JACK", "WITH_JACK"),
    ("WITH_PULSEAUDIO", "WITH_PULSEAUDIO"),
    ("WITH_WASAPI", "WITH_WASAPI"),
    ("WITH_INTERNATIONAL", "WITH_INTERNATIONAL"),
    ("WITH_ALEMBIC", "WITH_ALEMBIC"),
    ("WITH_BULLET", "WITH_BULLET"),
    ("WITH_FREESTYLE", "WITH_FREESTYLE"),
    ("WITH_OPENSUBDIV", "WITH_OPENSUBDIV"),
    ("WITH_INPUT_NDOF", "WITH_INPUT_NDOF"),
    ("WITH_XR_OPENXR", "WITH_XR_OPENXR"),
    ("WITH_OPENGL_BACKEND", "WITH_OPENGL_BACKEND"),
    ("WITH_METAL_BACKEND", "WITH_METAL_BACKEND"),
    ("WITH_VULKAN_BACKEND", "WITH_VULKAN_BACKEND"),
    ("WITH_GMP", "WITH_GMP"),
];

/// Feature option -> extra include directory.
pub const FEATURE_INCLUDES: &[(&str, &str)] = &[
    ("WITH_PYTHON", "../../python"),
    ("WITH_ALEMBIC", "../../io/alembic"),
    ("WITH_BULLET", "../../../../intern/rigidbody"),
    ("WITH_FREESTYLE", "../../freestyle"),
    ("WITH_OPENSUBDIV", "../../../../intern/opensubdiv"),
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub enabled: Vec<String>,
    pub c_compiler: String,
    pub cxx_compiler: String,
    pub generator: String,
    pub have_malloc_stats_h: bool,
    pub with_usd: bool,
    pub with_gtests: bool,
}
impl BuildOptions {
    pub fn is_enabled(&self, option: &str) -> bool {
        self.enabled.iter().any(|o| o == option)
    }
    /// Definition sources, with USD appended when enabled.
    pub fn defsrc(&self) -> Vec<&'static str> {
        let mut src: Vec<&'static str> = DEFSRC.to_vec();
        if self.with_usd { src.push("rna_usd.cc"); }
        src
    }
    pub fn defines(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.have_malloc_stats_h { out.push("HAVE_MALLOC_STATS_H"); }
        if self.generator.contains("Unix Makefiles") { out.push("USE_MAKEFILE_WORKAROUND"); }
        if self.with_usd { out.push("WITH_USD"); }
        for (option, define) in FEATURE_DEFINES {
            if self.is_enabled(option) { out.push(define); }
        }
        out
    }
    pub fn include_dirs(&self) -> Vec<&'static str> {
        let mut out: Vec<&'static str> = INC.to_vec();
        for (option, dir) in FEATURE_INCLUDES {
            if self.is_enabled(option) { out.push(dir); }
        }
        out
    }
    /// Extra C flag so implicit declarations fail early under GCC.
    pub fn c_flags(&self) -> Vec<&'static str> {
        if self.c_compiler == "GNU" {
            vec!["-Werror=implicit-function-declaration"]
        } else {
            Vec::new()
        }
    }
    /// Relaxed warning flags for generated sources, per compiler family.
    pub fn generated_flags(&self) -> (Vec<&'static str>, Vec<&'static str>, Vec<&'static str>) {
        let mut flags = Vec::new();
        let mut cflags = Vec::new();
        let mut cxxflags = Vec::new();
        let gnu_like = |c: &str| c == "GNU" || c.contains("Clang");
        if gnu_like(&self.c_compiler) { cflags.push("-Wno-missing-prototypes"); }
        if gnu_like(&self.cxx_compiler) { cxxflags.push("-Wno-missing-declarations"); }
        if self.c_compiler.contains("Clang") {
            flags.push("-Wno-missing-variable-declarations");
        }
        (flags, cflags, cxxflags)
    }
    pub fn test_sources(&self) -> Vec<&'static str> {
        if self.with_gtests { TEST_SRC.to_vec() } else { Vec::new() }
    }
}

/// Generated source name for a definition file: rna_X.cc -> rna_X_gen.cc
/// in the binary directory (the CMake regex replacement).
pub fn generated_source_name(defsrc: &str, binary_dir: &str) -> Option<String> {
    let stem = defsrc.strip_suffix(".cc")?;
    let name = stem.strip_prefix("rna_")?;
    if name.is_empty()
        || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return None;
    }
    Some(format!("{binary_dir}/rna_{name}_gen.cc"))
}

pub fn all_generated_sources(options: &BuildOptions, binary_dir: &str) -> Vec<String> {
    let mut out: Vec<String> = options
        .defsrc()
        .iter()
        .filter_map(|src| generated_source_name(src, binary_dir))
        .collect();
    out.extend(GENSRC_EXTRA.iter().map(|s| s.to_string()));
    out
}

/// The custom command that runs the generator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenerateCommand {
    pub program: String,
    pub dna_dir: String,
    pub out_dir: String,
    pub header_out_dir: String,
    pub depends: Vec<String>,
}
pub fn generate_command(source_dir: &str, binary_dir: &str) -> GenerateCommand {
    GenerateCommand {
        program: "$<TARGET_FILE:makesrna>".to_string(),
        dna_dir: format!("{source_dir}/source/blender/makesdna/"),
        out_dir: format!("{binary_dir}/"),
        header_out_dir: format!("{binary_dir}/../"),
        depends: vec!["makesrna".to_string()],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_lists_and_generated_names() {
        assert!(DEFSRC.contains(&"rna_object.cc"));
        assert!(!DEFSRC.contains(&"rna_access.cc"));
        assert_eq!(
            generated_source_name("rna_object.cc", "/build").as_deref(),
            Some("/build/rna_object_gen.cc")
        );
        assert_eq!(generated_source_name("makesrna.cc", "/build"), None);
        let options = BuildOptions { with_usd: true, ..Default::default() };
        assert!(options.defsrc().contains(&"rna_usd.cc"));
        assert!(options.defines().contains(&"WITH_USD"));
    }
    #[test]
    fn feature_logic() {
        let options = BuildOptions {
            enabled: vec!["WITH_PYTHON".into(), "WITH_CODEC_FFMPEG".into()],
            c_compiler: "GNU".into(),
            cxx_compiler: "GNU".into(),
            generator: "Unix Makefiles".into(),
            ..Default::default()
        };
        let defines = options.defines();
        assert!(defines.contains(&"WITH_PYTHON"));
        assert!(defines.contains(&"WITH_FFMPEG"));
        assert!(defines.contains(&"USE_MAKEFILE_WORKAROUND"));
        assert!(options.include_dirs().contains(&"../../python"));
        assert_eq!(options.c_flags(), vec!["-Werror=implicit-function-declaration"]);
        let (_, cflags, cxxflags) = options.generated_flags();
        assert_eq!(cflags, vec!["-Wno-missing-prototypes"]);
        assert_eq!(cxxflags, vec!["-Wno-missing-declarations"]);
    }
}
