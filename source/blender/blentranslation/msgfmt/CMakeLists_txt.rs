//! Build description for the standalone `msgfmt` executable (the
//! `.po` -> `.mo` catalog compiler), as data. Only entered from the
//! parent directory in `WITH_INTERNATIONAL` builds.

pub const ORIGINAL_PATH: &str = "source/blender/blentranslation/msgfmt/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written";

pub const EXECUTABLE_NAME: &str = "msgfmt";
pub const INCLUDES: &[&str] = &[];
pub const BASE_SOURCES: &[&str] = &["msgfmt.cc"];

/// Manifest selecting comctl32 v6 for the Windows crash popup; added
/// unless an external manifest is configured.
pub const WINDOWS_MANIFEST_SOURCE: &str = "${CMAKE_BINARY_DIR}/tests.exe.manifest";

pub const PRIVATE_LIBRARIES: &[&str] = &[
    "bf::blenlib",
    "bf::intern::guardedalloc",
    "bf::dependencies::zlib",
];
/// `${PLATFORM_LINKLIBS}` placeholder, resolved by the build system.
pub const PLATFORM_LINKLIBS_PLACEHOLDER: &str = "${PLATFORM_LINKLIBS}";
/// Extra Windows-only link library (UTF conversion).
pub const WINDOWS_LIBRARIES: &[&str] = &["bf_intern_utfconv"];
/// Windows debug linker flag: drop the default MSVCRT library.
pub const WINDOWS_DEBUG_LINKER_FLAG: &str = "/nodefaultlib:MSVCRT.lib";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildOptions {
    pub win32: bool,
    pub with_windows_external_manifest: bool,
}

impl BuildOptions {
    /// Whether the manifest is both compiled in and copied next to the
    /// executable as `msgfmt.manifest` after the build.
    pub fn uses_bundled_manifest(&self) -> bool {
        self.win32 && !self.with_windows_external_manifest
    }
}

pub fn sources(opts: &BuildOptions) -> Vec<&'static str> {
    let mut src: Vec<&'static str> = BASE_SOURCES.to_vec();
    if opts.uses_bundled_manifest() {
        src.push(WINDOWS_MANIFEST_SOURCE);
    }
    src
}

pub fn libraries(opts: &BuildOptions) -> Vec<&'static str> {
    let mut lib: Vec<&'static str> = PRIVATE_LIBRARIES.to_vec();
    lib.push(PLATFORM_LINKLIBS_PLACEHOLDER);
    if opts.win32 {
        lib.extend_from_slice(WINDOWS_LIBRARIES);
    }
    lib
}

/// Post-build copy destination for the manifest, when bundled.
pub fn manifest_copy_destination(opts: &BuildOptions) -> Option<String> {
    opts.uses_bundled_manifest()
        .then(|| format!("$<TARGET_FILE_DIR:{EXECUTABLE_NAME}>/$<TARGET_FILE_NAME:{EXECUTABLE_NAME}>.manifest"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_windows_build() {
        let opts = BuildOptions::default();
        assert_eq!(sources(&opts), vec!["msgfmt.cc"]);
        assert_eq!(libraries(&opts).len(), 4);
        assert_eq!(manifest_copy_destination(&opts), None);
    }

    #[test]
    fn windows_bundled_manifest() {
        let opts = BuildOptions { win32: true, with_windows_external_manifest: false };
        assert!(sources(&opts).contains(&WINDOWS_MANIFEST_SOURCE));
        assert!(libraries(&opts).contains(&"bf_intern_utfconv"));
        assert!(manifest_copy_destination(&opts).unwrap().ends_with("msgfmt>.manifest"));
        let external = BuildOptions { win32: true, with_windows_external_manifest: true };
        assert_eq!(sources(&external), vec!["msgfmt.cc"]);
        assert_eq!(manifest_copy_destination(&external), None);
        // UTF conversion library stays on Windows either way.
        assert!(libraries(&external).contains(&"bf_intern_utfconv"));
    }
}
