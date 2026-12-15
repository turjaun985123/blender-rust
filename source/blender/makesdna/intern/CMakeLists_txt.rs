//! Rust port of upstream Blender file `source/blender/makesdna/intern/CMakeLists.txt`.
//!
//! The original is build-system logic, so this port captures it as data:
//! include directories, linked libraries, source lists, the generated
//! DNA files, and the three build targets (the `makesdna` code generator
//! executable plus the `bf_dna`, `bf_dna_defaults` and `bf_dna_blenlib`
//! libraries), including the conditional pieces (ASAN thread sources,
//! `HAVE_MALLOC_STATS_H`). A future Rust build driver can consume these
//! tables directly; nothing here invokes CMake.

#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/intern/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 187;
pub const STATUS: &str = "written";

/// Visibility of an include directory or linked library.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visibility {
    Public,
    Private,
}

/// One include directory entry; paths are relative to this directory,
/// `${CMAKE_CURRENT_BINARY_DIR}` is kept symbolic as `BUILD_DIR`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IncludeDir {
    pub visibility: Option<Visibility>,
    pub path: &'static str,
}

pub const BUILD_DIR: &str = "${CMAKE_CURRENT_BINARY_DIR}";

/// Include directories for the main DNA targets.
pub const INC: &[IncludeDir] = &[
    IncludeDir { visibility: Some(Visibility::Public), path: ".." },
    IncludeDir { visibility: Some(Visibility::Public), path: BUILD_DIR },
    IncludeDir { visibility: None, path: "../../blenlib" },
    IncludeDir { visibility: None, path: "../../imbuf" },
    IncludeDir { visibility: None, path: "../../imbuf/movie" },
];

/// System include directories (empty in the original).
pub const INC_SYS: &[IncludeDir] = &[];

/// One linked library entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lib {
    pub visibility: Option<Visibility>,
    pub name: &'static str,
}

/// Libraries linked by the main DNA targets.
pub const LIB: &[Lib] = &[
    Lib { visibility: Some(Visibility::Private), name: "bf::intern::guardedalloc" },
    Lib { visibility: Some(Visibility::Private), name: "bf::dependencies::optional::tbb" },
    Lib { visibility: Some(Visibility::Public), name: "bf::dependencies::openimageio" },
    Lib { visibility: None, name: "bf::dependencies::fmt" },
];

/// Compile definitions added unconditionally.
pub const DEFINITIONS: &[&str] = &["WITH_DNA_GHASH"];

/// Extra definition when malloc statistics are available (for mallocn).
pub const DEFINITION_IF_HAVE_MALLOC_STATS_H: &str = "HAVE_MALLOC_STATS_H";

/// Generated header listing every DNA header as an include.
pub const DNA_HEADER_INCLUDE_FILE: &str = "dna_includes_all.h";
/// Generated header listing every DNA header as a string.
pub const DNA_HEADER_STRING_FILE: &str = "dna_includes_as_strings.h";

/// First line written into both generated headers.
pub const GENERATED_HEADER_BANNER: &str = "/* Do not edit manually, changes will be overwritten. */\n";

/// Build the include-list header content from the DNA header list
/// (`SRC_DNA_INC`, defined by the parent directory in the original).
pub fn dna_include_text(headers: &[&str]) -> String {
    let mut text = String::from(GENERATED_HEADER_BANNER);
    for header in headers {
        text.push_str("#include \"");
        text.push_str(header);
        text.push_str("\"\n");
    }
    text
}

/// Build the string-list header content: one quoted file name per line.
pub fn dna_file_list(headers: &[&str]) -> String {
    let mut text = String::from(GENERATED_HEADER_BANNER);
    for header in headers {
        let file_name = header.rsplit('/').next().unwrap_or(header);
        text.push('\t');
        text.push('"');
        text.push_str(file_name);
        text.push_str("\",\n");
    }
    text
}

/// Subset of blenlib compiled into the `makesdna` executable.
pub const BLENLIB_SRC: &[&str] = &[
    "../../blenlib/intern/BLI_assert.cc",
    "../../blenlib/intern/BLI_ghash.cc",
    "../../blenlib/intern/BLI_ghash_utils.cc",
    "../../blenlib/intern/BLI_linklist.cc",
    "../../blenlib/intern/BLI_memarena.cc",
    "../../blenlib/intern/BLI_mempool.cc",
    "../../blenlib/intern/listbase.cc",
    "../../blenlib/intern/string.cc",
    "../../blenlib/intern/hash_mm2a.cc",
];

/// Extra blenlib sources needed by the mempool under AddressSanitizer.
pub const BLENLIB_SRC_ASAN: &[&str] = &[
    "../../blenlib/intern/gsqueue.cc",
    "../../blenlib/intern/threads.cc",
    "../../blenlib/intern/time.cc",
];

/// Sources of the `makesdna` executable (plus the DNA headers and the
/// two generated headers, appended by the build).
pub const MAKESDNA_SRC: &[&str] = &[
    "dna_parse.cc",
    "dna_utils.cc",
    "makesdna.cc",
    "dna_parse.h",
    "dna_utils.h",
];

/// Files produced by running `makesdna`, in the build directory.
pub const MAKESDNA_OUTPUTS: &[&str] = &[
    "dna.cc",
    "dna_defaults.cc",
    "dna_struct_ids.cc",
    "dna_type_offsets.h",
    "dna_verify.cc",
];

/// Directory argument passed to `makesdna`: where the DNA headers live.
pub const MAKESDNA_INPUT_DIR: &str = "source/blender/makesdna/";

/// Argument order for the `makesdna` invocation: the five output paths
/// (dna.cc, dna_type_offsets.h, dna_verify.cc, dna_struct_ids.cc,
/// dna_defaults.cc) followed by the DNA header directory.
pub const MAKESDNA_ARG_OUTPUTS: &[&str] = &[
    "dna.cc",
    "dna_type_offsets.h",
    "dna_verify.cc",
    "dna_struct_ids.cc",
    "dna_defaults.cc",
];

/// A library target built from this directory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LibraryTarget {
    pub name: &'static str,
    pub alias: &'static str,
    pub sources: &'static [&'static str],
    pub include_dirs: &'static [IncludeDir],
    pub libs: &'static [Lib],
}

/// Sources of `bf_dna` (plus generated dna.cc, dna_struct_ids.cc,
/// dna_verify.cc, dna_type_offsets.h and the DNA headers).
pub const BF_DNA_SRC: &[&str] = &[
    "dna_genfile.cc",
    "dna_utils.cc",
    "dna_rename_defs.h",
    "dna_utils.h",
];

pub const BF_DNA: LibraryTarget = LibraryTarget {
    name: "bf_dna",
    alias: "bf::dna",
    sources: BF_DNA_SRC,
    include_dirs: INC,
    libs: LIB,
};

/// Sources of `bf_dna_defaults` (plus generated dna_defaults.cc, the
/// default theme data file and the DNA headers).
pub const BF_DNA_DEFAULTS_SRC: &[&str] = &["release/datafiles/userdef/userdef_default_theme.c"];

pub const BF_DNA_DEFAULTS: LibraryTarget = LibraryTarget {
    name: "bf_dna_defaults",
    alias: "bf::dna_defaults",
    sources: BF_DNA_DEFAULTS_SRC,
    include_dirs: INC,
    libs: &[
        Lib { visibility: None, name: "bf::intern::guardedalloc" },
        Lib { visibility: None, name: "bf::dna" },
    ],
};

/// Include directories for `bf_dna_blenlib`.
pub const BF_DNA_BLENLIB_INC: &[IncludeDir] = &[
    IncludeDir { visibility: None, path: ".." },
    IncludeDir { visibility: None, path: "../../blenlib" },
];

/// Extra blenlib source only in `bf_dna_blenlib` (ustring identifier
/// storage for RNA), on top of `BLENLIB_SRC` and `SRC_DNA_OTHER_INC`.
pub const BF_DNA_BLENLIB_EXTRA_SRC: &[&str] = &["../../blenlib/intern/ustring.cc"];

pub const BF_DNA_BLENLIB: LibraryTarget = LibraryTarget {
    name: "bf_dna_blenlib",
    alias: "bf::dna_blenlib",
    sources: BF_DNA_BLENLIB_EXTRA_SRC,
    include_dirs: BF_DNA_BLENLIB_INC,
    libs: &[
        Lib { visibility: Some(Visibility::Private), name: "bf::intern::guardedalloc" },
        Lib { visibility: Some(Visibility::Private), name: "bf::dependencies::fmt" },
        Lib { visibility: Some(Visibility::Private), name: "bf::dependencies::optional::tbb" },
    ],
};

/// All library targets, in declaration order.
pub const LIBRARY_TARGETS: &[LibraryTarget] = &[BF_DNA, BF_DNA_DEFAULTS, BF_DNA_BLENLIB];

/// The code-generator executable target name.
pub const MAKESDNA_TARGET: &str = "makesdna";
/// Its link libraries beyond the shared `LIB` set.
pub const MAKESDNA_EXTRA_LIBS: &[Lib] = &[Lib {
    visibility: Some(Visibility::Private),
    name: "bf::dependencies::pthreads",
}];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_headers() {
        let headers = ["DNA_ID.h", "DNA_space_types.h"];
        assert_eq!(
            dna_include_text(&headers),
            "/* Do not edit manually, changes will be overwritten. */\n#include \"DNA_ID.h\"\n#include \"DNA_space_types.h\"\n"
        );
        assert_eq!(
            dna_file_list(&["source/blender/makesdna/DNA_ID.h"]),
            "/* Do not edit manually, changes will be overwritten. */\n\t\"DNA_ID.h\",\n"
        );
    }

    #[test]
    fn targets_and_sources() {
        assert_eq!(LIBRARY_TARGETS.len(), 3);
        assert_eq!(BF_DNA.alias, "bf::dna");
        assert_eq!(MAKESDNA_OUTPUTS.len(), 5);
        assert_eq!(MAKESDNA_ARG_OUTPUTS.len(), 5);
        assert!(BLENLIB_SRC.iter().all(|s| s.ends_with(".cc")));
        assert_eq!(BLENLIB_SRC_ASAN.len(), 3);
        assert_eq!(INC[0].path, "..");
        assert!(INC_SYS.is_empty());
    }
}
