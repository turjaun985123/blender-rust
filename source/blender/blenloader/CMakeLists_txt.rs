//! Build description of the `bf_blenloader` library, as data.
//! Mirrors upstream `CMakeLists.txt`: include dirs, sources, link
//! libraries, conditional definitions and the optional test suite.
pub const ORIGINAL_PATH: &str = "source/blender/blenloader/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 144;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_blenloader";
pub const LIBRARY_ALIAS: &str = "bf::blenloader";

/// Public include directories (`.` is this directory).
pub const INC_PUBLIC: &[&str] = &[".", "../editors/include", "../makesrna"];
/// Generated include dir holding `RNA_prototypes.hh`.
pub const INC_GENERATED: &str = "${CMAKE_BINARY_DIR}/source/blender/makesrna";
pub const INC_SYS: &[&str] = &[];

pub const SRC: &[&str] = &[
    "${CMAKE_SOURCE_DIR}/release/datafiles/userdef/userdef_default_theme.c",
    "intern/blend_validate.cc", "intern/readblenentry.cc", "intern/readfile.cc",
    "intern/readfile_tempload.cc", "intern/undofile.cc",
    "intern/versioning_250.cc", "intern/versioning_260.cc", "intern/versioning_270.cc",
    "intern/versioning_280.cc", "intern/versioning_290.cc", "intern/versioning_300.cc",
    "intern/versioning_400.cc", "intern/versioning_401.cc", "intern/versioning_402.cc",
    "intern/versioning_403.cc", "intern/versioning_404.cc", "intern/versioning_405.cc",
    "intern/versioning_500.cc", "intern/versioning_501.cc", "intern/versioning_502.cc",
    "intern/versioning_503.cc", "intern/versioning_504.cc",
    "intern/versioning_common.cc", "intern/versioning_defaults.cc",
    "intern/versioning_dna.cc", "intern/versioning_legacy.cc",
    "intern/versioning_userdef.cc", "intern/writefile.cc",
    "BLO_blend_validate.hh", "BLO_read_write.hh", "BLO_readfile.hh",
    "BLO_undofile.hh", "BLO_userdef_default.h", "BLO_writefile.hh",
    "versioning_common.hh", "intern/readfile.hh", "intern/writefile.hh",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkVisibility { Private, Public }
use LinkVisibility::{Private, Public};

pub const LIB: &[(LinkVisibility, &str)] = &[
    (Private, "bf::animrig"), (Private, "bf::asset_system"),
    (Private, "bf::blenkernel"), (Private, "bf::blenlib"),
    (Public, "bf::blenloader_core"),
    (Private, "bf::blentranslation"), (Private, "bf::bmesh"),
    (Private, "bf::depsgraph"), (Private, "bf::dna"), (Private, "bf::draw"),
    (Private, "bf::gpu"), (Private, "bf::imbuf"), (Private, "bf::imbuf::movie"),
    (Private, "bf::intern::clog"), (Private, "bf::intern::guardedalloc"),
    (Private, "bf::intern::memutil"), (Private, "bf::nodes"),
    (Private, "bf::render"), (Private, "bf::sequencer"),
    (Private, "bf::windowmanager"), (Private, "bf::extern::xxhash"),
    (Private, "bf::dependencies::zstd"),
];

/// Feature flags consulted by the upstream script.
#[derive(Clone, Copy, Debug, Default)]
pub struct BuildOptions {
    pub with_buildinfo: bool,
    pub with_codec_ffmpeg: bool,
    pub with_alembic: bool,
    pub with_gtests: bool,
    pub with_experimental_features: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BuildPlan {
    pub include_dirs: Vec<&'static str>,
    pub definitions: Vec<&'static str>,
    pub dependencies: Vec<&'static str>,
    pub test_util_sources: Vec<&'static str>,
    pub test_sources: Vec<&'static str>,
}

/// Evaluate the conditional parts of the script for `opts`.
pub fn build_plan(opts: &BuildOptions) -> BuildPlan {
    let mut plan = BuildPlan {
        include_dirs: INC_PUBLIC.iter().copied().chain([INC_GENERATED]).collect(),
        // RNA_prototypes.hh must exist before compiling.
        dependencies: vec!["bf_rna"],
        ..Default::default()
    };
    if opts.with_buildinfo { plan.definitions.push("WITH_BUILDINFO"); }
    if opts.with_codec_ffmpeg { plan.definitions.push("WITH_FFMPEG"); }
    if opts.with_alembic {
        plan.include_dirs.push("../io/alembic");
        plan.definitions.push("WITH_ALEMBIC");
    }
    if opts.with_experimental_features {
        plan.definitions.push("WITH_EXPERIMENTAL_FEATURES");
    }
    if opts.with_gtests {
        plan.test_util_sources = vec![
            "tests/blendfile_loading_base_test.cc",
            "tests/blendfile_loading_base_test.h",
        ];
        plan.test_sources = vec![
            "tests/blendfile_load_test.cc",
            "tests/sdna_encode_subset_test.cc",
        ];
    }
    plan
}

pub const TEST_UTIL_LIB_EXTRA: &[&str] = &[
    "bf::blenfont", "bf_blenloader",
    "bf::dependencies::gflags", "bf::dependencies::glog",
];
pub const TEST_SUITE_NAME: &str = "blenloader";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conditionals() {
        let plan = build_plan(&BuildOptions { with_alembic: true, with_gtests: true, ..Default::default() });
        assert!(plan.definitions.contains(&"WITH_ALEMBIC"));
        assert!(plan.include_dirs.contains(&"../io/alembic"));
        assert_eq!(plan.test_sources.len(), 2);
        assert!(LIB.iter().any(|(v, n)| *v == Public && *n == "bf::blenloader_core"));
        assert_eq!(SRC.iter().filter(|s| s.starts_with("intern/versioning_")).count(), 22);
    }
}
