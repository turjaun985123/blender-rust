//! Build definition for the `bf_python` library.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 369;
pub const STATUS: &str = "written-partial: CMake evaluation and target creation (lists and conditional defines modelled as data)";

/// Target created by `blender_add_lib(bf_python ...)`; it depends on
/// `bf_rna` for `RNA_prototypes.hh`.
pub const TARGET: &str = "bf_python";
pub const DEPENDENCIES: &[&str] = &["bf_rna"];
/// Source/header list (`set(SRC ...)`) in order.
pub const SRC: &[&str] = &[
    "bpy.cc",
    "bpy_app.cc",
    "bpy_app_alembic.cc",
    "bpy_app_build_options.cc",
    "bpy_app_ffmpeg.cc",
    "bpy_app_handlers.cc",
    "bpy_app_icons.cc",
    "bpy_app_ocio.cc",
    "bpy_app_oiio.cc",
    "bpy_app_opensubdiv.cc",
    "bpy_app_openvdb.cc",
    "bpy_app_sdl.cc",
    "bpy_app_timers.cc",
    "bpy_app_translations.cc",
    "bpy_app_usd.cc",
    "bpy_audaspace.cc",
    "bpy_capi_utils.cc",
    "bpy_cli_command.cc",
    "bpy_driver.cc",
    "bpy_driver_bytecode.cc",
    "bpy_geometry_set.cc",
    "bpy_gizmo_wrap.cc",
    "bpy_inline_shader_nodes.cc",
    "bpy_interface.cc",
    "bpy_interface_atexit.cc",
    "bpy_interface_run.cc",
    "bpy_intern_string.cc",
    "bpy_library_load.cc",
    "bpy_library_write.cc",
    "bpy_msgbus.cc",
    "bpy_operator.cc",
    "bpy_operator_function.cc",
    "bpy_operator_wrap.cc",
    "bpy_path.cc",
    "bpy_props.cc",
    "bpy_rna.cc",
    "bpy_rna_anim.cc",
    "bpy_rna_array.cc",
    "bpy_rna_callback.cc",
    "bpy_rna_context.cc",
    "bpy_rna_data.cc",
    "bpy_rna_driver.cc",
    "bpy_rna_gizmo.cc",
    "bpy_rna_id_collection.cc",
    "bpy_rna_operator.cc",
    "bpy_rna_text.cc",
    "bpy_rna_types_capi.cc",
    "bpy_rna_ui.cc",
    "bpy_rna_wm.cc",
    "bpy_traceback.cc",
    "bpy_utils_previews.cc",
    "bpy_utils_units.cc",
    "bpy.hh",
    "bpy_app.hh",
    "bpy_app_alembic.hh",
    "bpy_app_build_options.hh",
    "bpy_app_ffmpeg.hh",
    "bpy_app_handlers.hh",
    "bpy_app_icons.hh",
    "bpy_app_ocio.hh",
    "bpy_app_oiio.hh",
    "bpy_app_opensubdiv.hh",
    "bpy_app_openvdb.hh",
    "bpy_app_sdl.hh",
    "bpy_app_timers.hh",
    "bpy_app_translations.hh",
    "bpy_app_usd.hh",
    "bpy_audaspace.hh",
    "bpy_capi_utils.hh",
    "bpy_cli_command.hh",
    "bpy_driver.hh",
    "bpy_driver_bytecode.hh",
    "bpy_geometry_set.hh",
    "bpy_gizmo_wrap.hh",
    "bpy_inline_shader_nodes.hh",
    "bpy_intern_string.hh",
    "bpy_library.hh",
    "bpy_msgbus.hh",
    "bpy_operator.hh",
    "bpy_operator_function.hh",
    "bpy_operator_wrap.hh",
    "bpy_path.hh",
    "bpy_props.hh",
    "bpy_rna.hh",
    "bpy_rna_anim.hh",
    "bpy_rna_callback.hh",
    "bpy_rna_context.hh",
    "bpy_rna_data.hh",
    "bpy_rna_driver.hh",
    "bpy_rna_gizmo.hh",
    "bpy_rna_id_collection.hh",
    "bpy_rna_operator.hh",
    "bpy_rna_text.hh",
    "bpy_rna_types_capi.hh",
    "bpy_rna_ui.hh",
    "bpy_rna_wm.hh",
    "bpy_traceback.hh",
    "bpy_utils_previews.hh",
    "bpy_utils_units.hh",
    "../BPY_extern.hh",
    "../BPY_extern_clog.hh",
    "../BPY_extern_python.hh",
    "../BPY_extern_run.hh",
];

/// Include dirs (`set(INC ...)`); conditional appends below.
pub const INC: &[&str] = &[
    "..",
    "../../editors/include",
    "../../imbuf/intern/oiio",
    "../../makesrna",
    "../../../../intern/mantaflow/extern",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna",
];

/// Link libraries (`set(LIB ...)`, PRIVATE markers kept).
pub const LIB: &[&str] = &[
    "PRIVATE",
    "bf::blenkernel",
    "PRIVATE",
    "bf::blenlib",
    "PRIVATE",
    "bf::blenloader",
    "PRIVATE",
    "bf::blentranslation",
    "PRIVATE",
    "bf::depsgraph",
    "PRIVATE",
    "bf::dna",
    "bf_editor_animation",
    "bf_editor_interface",
    "bf_editor_space_api",
    "PRIVATE",
    "bf::gpu",
    "PRIVATE",
    "bf::imbuf",
    "PRIVATE",
    "bf::intern::clog",
    "PRIVATE",
    "bf::intern::guardedalloc",
    "PRIVATE",
    "bf::animrig",
    "bf_python_gpu",
    "PRIVATE",
    "bf::imbuf::opencolorio",
    "PRIVATE",
    "bf::nodes",
    "PRIVATE",
    "bf::windowmanager",
    "PRIVATE",
    "bf::dependencies::optional::python",
    "PRIVATE",
    "bf::dependencies::optional::ffmpeg",
    "PRIVATE",
    "bf::dependencies::optional::sdl",
];

/// Conditional include-dir appends: (option, dir).
pub const CONDITIONAL_INC: &[(&str, &str)] = &[
    ("WITH_CYCLES", "../../../../intern/cycles/blender"),
    ("WITH_FREESTYLE", "../../freestyle/intern/python"),
    ("WITH_OPENSUBDIV", "../../../../intern/opensubdiv"),
    ("WITH_ALEMBIC", "../../io/alembic"),
    ("WITH_USD", "../../io/usd"),
];
/// Conditional library appends: (option, library).
pub const CONDITIONAL_LIB: &[(&str, &str)] = &[
    ("WITH_AUDASPACE+WITH_PYTHON_NUMPY", "bf::dependencies::optional::audaspace"),
    ("WITH_HYDRA", "bf_render_hydra"),
];
/// `if(WITH_X) add_definitions(-DWITH_Y)`: (option, define). Options are
/// usually identical to their define; exceptions (e.g. WITH_MOD_FLUID ->
/// WITH_FLUID, WITH_CODEC_SNDFILE -> WITH_SNDFILE) are preserved.
pub const CONDITIONAL_DEFINES: &[(&str, &str)] = &[
    ("WITH_BUILDINFO", "BUILD_DATE"),
    ("WITH_INSTALL_PORTABLE", "WITH_INSTALL_PORTABLE"),
    ("WITH_PYTHON_MODULE", "WITH_PYTHON_MODULE"),
    ("WITH_PYTHON_SAFETY", "WITH_PYTHON_SAFETY"),
    ("WITH_AUDASPACE", "WITH_AUDASPACE"),
    ("WITH_PYTHON_NUMPY", "WITH_AUDASPACE_PY"),
    ("WITH_BULLET", "WITH_BULLET"),
    ("WITH_CODEC_SNDFILE", "WITH_SNDFILE"),
    ("WITH_CYCLES", "WITH_CYCLES"),
    ("WITH_CYCLES_OSL", "WITH_CYCLES_OSL"),
    ("WITH_EMBREE", "WITH_EMBREE"),
    ("WITH_FREESTYLE", "WITH_FREESTYLE"),
    ("WITH_IMAGE_CINEON", "WITH_IMAGE_CINEON"),
    ("WITH_IMAGE_OPENJPEG", "WITH_IMAGE_OPENJPEG"),
    ("WITH_IMAGE_WEBP", "WITH_IMAGE_WEBP"),
    ("WITH_INPUT_NDOF", "WITH_INPUT_NDOF"),
    ("WITH_INTERNATIONAL", "WITH_INTERNATIONAL"),
    ("WITH_OPENAL", "WITH_OPENAL"),
    ("WITH_OPENSUBDIV", "WITH_OPENSUBDIV"),
    ("WITH_JACK", "WITH_JACK"),
    ("WITH_COREAUDIO", "WITH_COREAUDIO"),
    ("WITH_LIBMV", "WITH_LIBMV"),
    ("WITH_PULSEAUDIO", "WITH_PULSEAUDIO"),
    ("WITH_WASAPI", "WITH_WASAPI"),
    ("WITH_MOD_OCEANSIM", "WITH_OCEANSIM"),
    ("WITH_MOD_REMESH", "WITH_MOD_REMESH"),
    ("WITH_MOD_FLUID", "WITH_FLUID"),
    ("WITH_IO_WAVEFRONT_OBJ", "WITH_IO_WAVEFRONT_OBJ"),
    ("WITH_IO_PLY", "WITH_IO_PLY"),
    ("WITH_IO_SPZ", "WITH_IO_SPZ"),
    ("WITH_IO_STL", "WITH_IO_STL"),
    ("WITH_IO_FBX", "WITH_IO_FBX"),
    ("WITH_IO_GREASE_PENCIL", "WITH_IO_GREASE_PENCIL"),
    ("WITH_ALEMBIC", "WITH_ALEMBIC"),
    ("WITH_USD", "WITH_USD"),
    ("WITH_XR_OPENXR", "WITH_XR_OPENXR"),
    ("WITH_POTRACE", "WITH_POTRACE"),
    ("WITH_PUGIXML", "WITH_PUGIXML"),
    ("WITH_HARU", "WITH_HARU"),
    ("WITH_SDL", "WITH_SDL"),
    ("WITH_HYDRA", "WITH_HYDRA"),
    ("WITH_OPENTIMELINEIO", "WITH_OPENTIMELINEIO"),
    ("WITH_EXPERIMENTAL_FEATURES", "WITH_EXPERIMENTAL_FEATURES"),
];
/// Defines for a set of enabled options, in file order, deduplicated.
pub fn defines_for(enabled: &[&str]) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for (option, define) in CONDITIONAL_DEFINES {
        if enabled.contains(option) && !out.contains(define) {
            out.push(define);
        }
    }
    out
}
pub fn inc_for(enabled: &[&str]) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = INC.to_vec();
    for (option, dir) in CONDITIONAL_INC {
        if enabled.contains(option) { out.push(dir); }
    }
    out
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn lists_and_defines() {
        assert_eq!(TARGET, "bf_python");
        assert!(SRC.contains(&"bpy_app.cc"));
        assert!(SRC.contains(&"../BPY_extern.hh"));
        assert!(LIB.contains(&"bf_python_gpu"));
        let defs = defines_for(&["WITH_MOD_FLUID", "WITH_ALEMBIC"]);
        assert!(defs.contains(&"WITH_FLUID"));
        assert!(defs.contains(&"WITH_ALEMBIC"));
        assert!(!defines_for(&[]).contains(&"WITH_FLUID"));
    }
}
