//! Rust port of upstream Blender `source/blender/blenfont/CMakeLists.txt`.
//! Upstream commit: 7d892b4e. Written, unverified; no build run.
//! The build description as data, resolvable without CMake.

pub const ORIGINAL_PATH: &str = "source/blender/blenfont/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 75;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_blenfont";
pub const LIBRARY_ALIAS: &str = "bf::blenfont";
pub const INCLUDE_PUBLIC: &[&str] = &[".", "../makesrna"];
pub const INCLUDE_SYSTEM: &[&str] = &[];
pub const SOURCES: &[&str] = &[
    "intern/blf.cc", "intern/blf_default.cc", "intern/blf_dir.cc",
    "intern/blf_font.cc", "intern/blf_font_default.cc", "intern/blf_glyph.cc",
    "intern/blf_glyph_curves.cc", "intern/blf_thumbs.cc",
    "BLF_api.hh", "BLF_enums.hh",
    "intern/blf_internal.hh", "intern/blf_internal_types.hh",
];
pub const LIBRARIES_PRIVATE: &[&str] = &[
    "bf::blenkernel", "bf::blenlib", "bf::blentranslation", "bf::dna",
    "bf::gpu", "bf::imbuf", "bf::intern::guardedalloc",
    "bf::dependencies::freetype",
];
pub const TEST_SOURCES: &[&str] = &["tests/BLF_tests.cc"];
pub const TEST_LIBRARIES: &[&str] = &["bf::blenfont"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub win32: bool,
    pub with_python: bool,
    pub with_headless: bool,
    pub with_gtests: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedBuild {
    pub sources: Vec<&'static str>,
    pub include_dirs: Vec<&'static str>,
    pub libraries: Vec<&'static str>,
    pub definitions: Vec<&'static str>,
    pub test_sources: Vec<&'static str>,
    pub test_libraries: Vec<&'static str>,
}

pub fn resolve(opts: BuildOptions) -> ResolvedBuild {
    let mut sources: Vec<&'static str> = SOURCES.to_vec();
    if opts.win32 {
        sources.push("intern/blf_font_win32_compat.cc");
    }
    let mut include_dirs: Vec<&'static str> = INCLUDE_PUBLIC.to_vec();
    let mut definitions = Vec::new();
    if opts.with_python {
        definitions.push("WITH_PYTHON");
        include_dirs.push("../python");
    }
    let mut libraries: Vec<&'static str> = LIBRARIES_PRIVATE.to_vec();
    if opts.with_headless {
        definitions.push("WITH_HEADLESS");
    } else {
        // SVG icons live in editor datafiles; absent when headless.
        libraries.push("bf::editor::datafiles");
    }
    let (test_sources, test_libraries) = if opts.with_gtests {
        (TEST_SOURCES.to_vec(), TEST_LIBRARIES.to_vec())
    } else {
        (Vec::new(), Vec::new())
    };
    ResolvedBuild { sources, include_dirs, libraries, definitions, test_sources, test_libraries }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_options() {
        let base = resolve(BuildOptions::default());
        assert_eq!(base.sources.len(), 12);
        assert!(base.libraries.contains(&"bf::editor::datafiles"));
        assert!(base.test_sources.is_empty());
        let full = resolve(BuildOptions {
            win32: true, with_python: true, with_headless: true, with_gtests: true,
        });
        assert_eq!(full.sources.len(), 13);
        assert_eq!(full.definitions, vec!["WITH_PYTHON", "WITH_HEADLESS"]);
        assert!(!full.libraries.contains(&"bf::editor::datafiles"));
        assert_eq!(full.test_sources, vec!["tests/BLF_tests.cc"]);
    }
}
