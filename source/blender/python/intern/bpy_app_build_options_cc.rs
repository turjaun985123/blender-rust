//! `bpy.app.build_options` struct sequence.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and any live backend are named omissions in `STATUS`; no
//! upstream C++ is copied, only the public API shape and verified
//! constants are reproduced.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_app_build_options.cc";
pub const ORIGINAL_LINES: u32 = 370;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing) (PyStructSequence); compile-time WITH_* define evaluation";

pub const STRUCT_NAME: &str = "bpy.app.build_options";
pub const STRUCT_DOC: &str =
    "This module contains information about options blender is built with";
pub const USER_CREATABLE: bool = false;

/// How a field's boolean is decided at compile time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OptionSource {
    /// `#ifdef WITH_...` (or `_OPENMP` for openmp).
    Define(&'static str),
    /// Hard-coded true (always built in).
    AlwaysTrue,
    /// Hard-coded false (removed feature, e.g. AVI codec).
    AlwaysFalse,
}
use OptionSource::{AlwaysFalse, AlwaysTrue, Define};
/// Fields in struct-sequence order; names mostly follow the CMake
/// options, lowercase, after `WITH_`.
pub const FIELDS: &[(&str, OptionSource)] = &[
    ("bullet", Define("WITH_BULLET")),
    ("codec_avi", AlwaysFalse),
    ("codec_ffmpeg", Define("WITH_FFMPEG")),
    ("codec_sndfile", Define("WITH_SNDFILE")),
    ("compositor_cpu", AlwaysTrue),
    ("cycles", Define("WITH_CYCLES")),
    ("cycles_osl", Define("WITH_CYCLES_OSL")),
    ("freestyle", Define("WITH_FREESTYLE")),
    ("image_cineon", Define("WITH_IMAGE_CINEON")),
    ("image_dds", AlwaysTrue),
    ("image_hdr", AlwaysTrue),
    ("image_openexr", AlwaysTrue),
    ("image_openjpeg", Define("WITH_IMAGE_OPENJPEG")),
    ("image_tiff", AlwaysTrue),
    ("image_webp", Define("WITH_IMAGE_WEBP")),
    ("input_ndof", Define("WITH_INPUT_NDOF")),
    ("audaspace", Define("WITH_AUDASPACE")),
    ("international", Define("WITH_INTERNATIONAL")),
    ("openal", Define("WITH_OPENAL")),
    ("opensubdiv", Define("WITH_OPENSUBDIV")),
    ("sdl", Define("WITH_SDL")),
    ("coreaudio", Define("WITH_COREAUDIO")),
    ("jack", Define("WITH_JACK")),
    ("pulseaudio", Define("WITH_PULSEAUDIO")),
    ("wasapi", Define("WITH_WASAPI")),
    ("libmv", Define("WITH_LIBMV")),
    ("mod_oceansim", Define("WITH_OCEANSIM")),
    ("mod_remesh", Define("WITH_MOD_REMESH")),
    ("io_wavefront_obj", Define("WITH_IO_WAVEFRONT_OBJ")),
    ("io_ply", Define("WITH_IO_PLY")),
    ("io_spz", Define("WITH_IO_SPZ")),
    ("io_stl", Define("WITH_IO_STL")),
    ("io_fbx", Define("WITH_IO_FBX")),
    ("io_gpencil", Define("WITH_IO_GREASE_PENCIL")),
    ("opencolorio", AlwaysTrue),
    ("openmp", Define("_OPENMP")),
    ("openvdb", Define("WITH_OPENVDB")),
    ("alembic", Define("WITH_ALEMBIC")),
    ("usd", Define("WITH_USD")),
    ("fluid", Define("WITH_FLUID")),
    ("xr_openxr", Define("WITH_XR_OPENXR")),
    ("opentimelineio", Define("WITH_OPENTIMELINEIO")),
    ("potrace", Define("WITH_POTRACE")),
    ("pugixml", Define("WITH_PUGIXML")),
    ("haru", Define("WITH_HARU")),
    ("experimental_features", Define("WITH_EXPERIMENTAL_FEATURES")),
];
/// Build the struct-sequence values from the set of defined macros.
pub fn make_builtopts_info(defined: &[&str]) -> Vec<(&'static str, bool)> {
    FIELDS.iter().map(|(name, source)| {
        let value = match source {
            Define(d) => defined.contains(d),
            AlwaysTrue => true,
            AlwaysFalse => false,
        };
        (*name, value)
    }).collect()
}
pub fn bpy_app_build_options_struct(defined: &[&str]) -> Vec<(&'static str, bool)> {
    make_builtopts_info(defined)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn fields_and_values() {
        assert_eq!(FIELDS.len(), 46);
        let info = make_builtopts_info(&["WITH_CYCLES", "WITH_FLUID"]);
        let get = |n: &str| info.iter().find(|(k, _)| *k == n).unwrap().1;
        assert!(get("cycles") && get("fluid"));
        assert!(!get("bullet"));
        assert!(get("compositor_cpu") && get("image_openexr"));
        assert!(!get("codec_avi"));
    }
}
