//! Rust equivalent of upstream `source/blender/imbuf/CMakeLists.txt` (Blender 7d892b4e), written from
//! scratch; no upstream code copied. Self-contained: cross-module types are
//! duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 148;
pub const STATUS: &str = "written";

//! Build description of the `bf_imbuf` library, as data: subdirectories,
//! include paths, sources, link libraries, and the conditional additions
//! for optional image formats, Windows, and the gtest suite. A resolver
//! turns a feature set into the effective source/library/include lists,
//! mirroring what the CMake lists would contain for that configuration.

pub const LIBRARY_NAME: &str = "bf_imbuf";
/// Alias target created for the library (`bf::imbuf`).
pub const LIBRARY_ALIAS: &str = "bf::imbuf";

pub const SUBDIRECTORIES: &[&str] = &["movie", "opencolorio"];

/// Include directories; the first entry is PUBLIC, the rest private.
pub const PUBLIC_INCLUDE_DIRS: &[&str] = &["."];
pub const INCLUDE_DIRS: &[&str] = &["./movie", "../makesrna", "../../../intern/memutil"];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
/// Extra include directory added on Windows only.
pub const WINDOWS_INCLUDE_DIRS: &[&str] = &["../../../intern/utfconv"];

pub const SOURCES: &[&str] = &[
    "intern/allocimbuf.cc",
    "intern/cache.cc",
    "intern/colormanagement.cc",
    "intern/colormanagement_inline.h",
    "intern/conversion.cc",
    "intern/filetype.cc",
    "intern/filter.cc",
    "intern/format_avif.cc",
    "intern/format_bmp.cc",
    "intern/format_dds.cc",
    "intern/format_hdr.cc",
    "intern/format_iris.cc",
    "intern/format_jpeg.cc",
    "intern/format_png.cc",
    "intern/format_psd.cc",
    "intern/format_svg.cc",
    "intern/format_targa.cc",
    "intern/format_tiff.cc",
    "intern/imageprocess.cc",
    "intern/metadata.cc",
    "intern/module.cc",
    "intern/partial_update.cc",
    "intern/pixel_pool.cc",
    "intern/pixel_pool.hh",
    "intern/readimage.cc",
    "intern/rectop.cc",
    "intern/rotate.cc",
    "intern/scaling.cc",
    "intern/stereoimbuf.cc",
    "intern/svg.cc",
    "intern/thumbs.cc",
    "intern/thumbs_blend.cc",
    "intern/thumbs_font.cc",
    "intern/transform.cc",
    "intern/util.cc",
    "intern/util_gpu.cc",
    "intern/writeimage.cc",
    "IMB_cache.hh",
    "IMB_colormanagement.hh",
    "IMB_imbuf.hh",
    "IMB_imbuf_enums.h",
    "IMB_imbuf_types.hh",
    "IMB_interp.hh",
    "IMB_metadata.hh",
    "IMB_openexr.hh",
    "IMB_partial_update.hh",
    "IMB_svg.hh",
    "IMB_thumbs.hh",
    "intern/IMB_colormanagement_intern.hh",
    "intern/IMB_filetype.hh",
    "intern/IMB_filter.hh",
    "intern/imbuf.hh",
];

/// Link libraries with their visibility (`true` = PRIVATE).
pub const LIBRARIES: &[(&str, bool)] = &[
    ("bf::blenkernel", true),
    ("bf::blenlib", true),
    ("bf::blenloader", true),
    ("bf::depsgraph", true),
    ("bf::dna", true),
    ("bf::gpu", true),
    ("bf_imbuf_openimageio", false),
    ("bf_imbuf_openexr", false),
    ("bf::intern::clog", true),
    ("bf::intern::guardedalloc", true),
    ("bf_intern_memutil", false),
    ("bf::imbuf::opencolorio", true),
    ("bf::dependencies::thorvg", true),
    ("bf::sequencer", true),
    ("bf::dependencies::zlib", true),
    ("bf::dependencies::openimageio", true),
    ("bf::dependencies::jpeg", true),
];

/// Files marked HEADER_FILE_ONLY: listed for IDEs, never compiled.
pub const HEADER_ONLY_SOURCES: &[&str] = &["intern/colormanagement_inline.cc"];

pub const TEST_SOURCES: &[&str] = &[
    "tests/IMB_colormanagement_test.cc",
    "tests/IMB_partial_update_test.cc",
    "tests/IMB_pixel_pool_test.cc",
    "tests/IMB_scaling_test.cc",
    "tests/IMB_svg_test.cc",
    "tests/IMB_transform_test.cc",
];
pub const TEST_SUITE_NAME: &str = "imbuf";

/// Optional-format feature switches that append sources/libraries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImbufFeatures {
    pub with_image_openjpeg: bool,
    pub with_image_cineon: bool,
    pub with_image_webp: bool,
    pub windows: bool,
    pub with_gtests: bool,
}

/// Effective build lists for one feature set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImbufBuild {
    pub sources: Vec<&'static str>,
    pub libraries: Vec<(&'static str, bool)>,
    pub include_dirs: Vec<&'static str>,
    pub defines: Vec<&'static str>,
    pub test_sources: Vec<&'static str>,
}

pub fn resolve(features: ImbufFeatures) -> ImbufBuild {
    let mut build = ImbufBuild {
        sources: SOURCES.to_vec(),
        libraries: LIBRARIES.to_vec(),
        include_dirs: PUBLIC_INCLUDE_DIRS.iter().chain(INCLUDE_DIRS.iter()).copied().collect(),
        defines: Vec::new(),
        test_sources: Vec::new(),
    };
    if features.with_image_openjpeg {
        build.sources.push("intern/format_jp2.cc");
        build.libraries.push(("bf::dependencies::optional::openjpeg", true));
    }
    if features.with_image_cineon {
        build.sources.push("intern/format_dpx.cc");
        build.libraries.push(("bf_imbuf_cineon", false));
        build.defines.push("WITH_IMAGE_CINEON");
    }
    if features.with_image_webp {
        build.sources.push("intern/format_webp.cc");
        build.libraries.push(("bf::dependencies::optional::webp", true));
    }
    if features.windows {
        build.include_dirs.extend_from_slice(WINDOWS_INCLUDE_DIRS);
    }
    if features.with_gtests {
        build.test_sources = TEST_SOURCES.to_vec();
    }
    build
}

impl ImbufBuild {
    /// Sources that actually produce object files (headers excluded).
    pub fn compilable_sources(&self) -> Vec<&'static str> {
        self.sources.iter().copied()
            .filter(|s| s.ends_with(".cc") && !HEADER_ONLY_SOURCES.contains(s))
            .collect()
    }
    pub fn public_libraries(&self) -> Vec<&'static str> {
        self.libraries.iter().filter(|(_, private)| !private).map(|(name, _)| *name).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn base_lists() {
        assert_eq!(SOURCES.len(), 52);
        assert_eq!(LIBRARIES.len(), 17);
        assert_eq!(SUBDIRECTORIES, &["movie", "opencolorio"][..]);
        let build = resolve(ImbufFeatures::default());
        assert_eq!(build.sources.len(), 52);
        assert!(build.defines.is_empty() && build.test_sources.is_empty());
        assert_eq!(build.public_libraries(),
                   ["bf_imbuf_openimageio", "bf_imbuf_openexr", "bf_intern_memutil"]);
        // 35 .cc in the base list; the inline header is not a source entry.
        assert_eq!(build.compilable_sources().len(), 35);
    }
    #[test]
    fn optional_features() {
        let build = resolve(ImbufFeatures {
            with_image_openjpeg: true, with_image_cineon: true,
            with_image_webp: true, windows: true, with_gtests: true,
        });
        assert_eq!(build.sources.len(), 55);
        assert_eq!(build.libraries.len(), 20);
        assert_eq!(build.defines, ["WITH_IMAGE_CINEON"]);
        assert_eq!(build.test_sources.len(), 6);
        assert!(build.include_dirs.contains(&"../../../intern/utfconv"));
        for src in ["intern/format_jp2.cc", "intern/format_dpx.cc", "intern/format_webp.cc"] {
            assert!(build.sources.contains(&src));
        }
    }
}
