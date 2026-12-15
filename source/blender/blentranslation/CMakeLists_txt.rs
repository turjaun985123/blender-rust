//! Build description for the `bf_blentranslation` library, as data:
//! sources, include dirs, link libraries and the feature switches that
//! change them. Evaluating it is a build-system action; the selection
//! logic below mirrors the original conditionals.

pub const ORIGINAL_PATH: &str = "source/blender/blentranslation/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 65;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_blentranslation";
pub const LIBRARY_ALIAS: &str = "bf::blentranslation";

/// Feature switches consulted by the original file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub with_international: bool,
    pub with_python: bool,
    pub with_input_ime: bool,
    pub apple: bool,
}

pub const PUBLIC_INCLUDES: &[&str] = &[".", "../makesrna"];
pub const SYSTEM_INCLUDES: &[&str] = &[];

pub const BASE_SOURCES: &[&str] = &[
    "intern/blt_lang.cc",
    "intern/blt_translation.cc",
    "intern/date_string.cc",
    "BLT_date_string.hh",
    "BLT_lang.hh",
    "BLT_translation.hh",
];

/// Added only with `WITH_INTERNATIONAL` (the `.mo` catalog reader).
pub const INTERNATIONAL_SOURCES: &[&str] = &["intern/messages.cc", "intern/messages.hh"];
/// Added only with `WITH_INTERNATIONAL` on Apple platforms.
pub const APPLE_SOURCES: &[&str] = &["intern/messages_apple.mm"];

pub const PRIVATE_LIBRARIES: &[&str] = &[
    "bf::blenkernel",
    "bf::blenlib",
    "bf::dna",
    "bf::imbuf",
    "bf::intern::clog",
    "bf::intern::guardedalloc",
];

/// Subdirectories entered conditionally: `msgfmt` (the `.po` -> `.mo`
/// compiler) only exists in international builds.
pub const INTERNATIONAL_SUBDIRECTORIES: &[&str] = &["msgfmt"];

pub fn sources(opts: &BuildOptions) -> Vec<&'static str> {
    let mut src: Vec<&'static str> = BASE_SOURCES.to_vec();
    if opts.with_international {
        src.extend_from_slice(INTERNATIONAL_SOURCES);
        if opts.apple {
            src.extend_from_slice(APPLE_SOURCES);
        }
    }
    src
}

pub fn includes(opts: &BuildOptions) -> Vec<&'static str> {
    let mut inc: Vec<&'static str> = PUBLIC_INCLUDES.to_vec();
    if opts.with_python {
        inc.push("../python");
    }
    inc
}

/// Compile definitions added per switch, in original order.
pub fn definitions(opts: &BuildOptions) -> Vec<&'static str> {
    let mut defs = Vec::new();
    if opts.with_international {
        defs.push("WITH_INTERNATIONAL");
    }
    if opts.with_python {
        defs.push("WITH_PYTHON");
    }
    if opts.with_input_ime {
        defs.push("WITH_INPUT_IME");
    }
    defs
}

pub fn subdirectories(opts: &BuildOptions) -> Vec<&'static str> {
    if opts.with_international {
        INTERNATIONAL_SUBDIRECTORIES.to_vec()
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimal_build_has_no_catalog_reader() {
        let opts = BuildOptions::default();
        assert_eq!(sources(&opts).len(), 6);
        assert!(definitions(&opts).is_empty());
        assert!(subdirectories(&opts).is_empty());
        assert_eq!(includes(&opts), vec![".", "../makesrna"]);
    }

    #[test]
    fn international_apple_python_build() {
        let opts = BuildOptions {
            with_international: true,
            with_python: true,
            with_input_ime: true,
            apple: true,
        };
        let src = sources(&opts);
        assert_eq!(src.len(), 9);
        assert!(src.contains(&"intern/messages_apple.mm"));
        assert_eq!(
            definitions(&opts),
            vec!["WITH_INTERNATIONAL", "WITH_PYTHON", "WITH_INPUT_IME"]
        );
        assert_eq!(subdirectories(&opts), vec!["msgfmt"]);
        assert!(includes(&opts).contains(&"../python"));
        // Apple source must not leak into non-Apple international builds.
        let linux = BuildOptions { apple: false, ..opts };
        assert!(!sources(&linux).contains(&"intern/messages_apple.mm"));
    }
}
