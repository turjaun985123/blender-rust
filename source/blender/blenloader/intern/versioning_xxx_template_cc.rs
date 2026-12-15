//! Rust port of upstream `source/blender/blenloader/intern/versioning_xxx_template.cc`.
//!
//! Template for a new per-release versioning file: two entry points, one run
//! before linking (`blo_do_versions_xxx`) and one after linking
//! (`do_versions_after_linking_xxx`). Both are intentionally empty in the
//! original; new versioning code is added inside `MAIN_VERSION_FILE_ATLEAST`
//! guards and the subversion in `BKE_blender_version.h` is bumped.
//! Stand-in DNA types are used until the real DNA modules land.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/versioning_xxx_template.cc";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written";

/// Stand-in for `FileData` (readfile.hh): per-load state.
#[derive(Debug, Default)]
pub struct FileData {
    pub versionfile: i32,
    pub subversionfile: i32,
}

/// Stand-in for `Library`.
#[derive(Debug, Default)]
pub struct Library {
    pub filepath: String,
}

/// Stand-in for `Main`: only the file version matters to the template.
#[derive(Debug, Default)]
pub struct Main {
    pub versionfile: i32,
    pub subversionfile: i32,
}

impl Main {
    /// `MAIN_VERSION_FILE_ATLEAST(bmain, ver, subver)`.
    pub fn version_file_at_least(&self, ver: i32, subver: i32) -> bool {
        self.versionfile > ver || (self.versionfile == ver && self.subversionfile >= subver)
    }
    /// Negated guard used around every versioning block.
    pub fn version_file_older_than(&self, ver: i32, subver: i32) -> bool {
        !self.version_file_at_least(ver, subver)
    }
}

/// One versioning step registered against the (version, subversion) it fixes.
pub struct VersionStep {
    pub version: i32,
    pub subversion: i32,
    pub name: &'static str,
    pub apply: fn(&mut Main),
}

/// Run every step whose target version is newer than the file being loaded,
/// in registration order. This is the shape real `blo_do_versions_*`
/// functions open-code with sequential `if (!MAIN_VERSION_FILE_ATLEAST(...))`
/// blocks; the template itself registers no steps.
pub fn run_version_steps(main: &mut Main, steps: &[VersionStep]) -> usize {
    let mut ran = 0;
    for step in steps {
        if main.version_file_older_than(step.version, step.subversion) {
            (step.apply)(main);
            ran += 1;
        }
    }
    ran
}

/// After-linking hook. Empty in the template: add guarded blocks above the
/// reminder, and bump the subversion when doing so.
pub fn do_versions_after_linking_xxx(_fd: &mut FileData, _bmain: &mut Main) {
    // Always bump subversion in BKE_blender_version.h when adding versioning
    // code here, and wrap it inside a MAIN_VERSION_FILE_ATLEAST check.
    // Keep this message at the bottom of the function.
}

/// Pre-linking hook. Empty in the template, same rules as above.
pub fn blo_do_versions_xxx(_fd: &mut FileData, _lib: Option<&Library>, _bmain: &mut Main) {
    // Always bump subversion in BKE_blender_version.h when adding versioning
    // code here, and wrap it inside a MAIN_VERSION_FILE_ATLEAST check.
    // Keep this message at the bottom of the function.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_hooks_are_noops() {
        let mut fd = FileData { versionfile: 500, subversionfile: 0 };
        let mut main = Main { versionfile: 500, subversionfile: 0 };
        blo_do_versions_xxx(&mut fd, None, &mut main);
        do_versions_after_linking_xxx(&mut fd, &mut main);
        assert_eq!(main.versionfile, 500);
    }

    #[test]
    fn version_guard_semantics() {
        let main = Main { versionfile: 503, subversionfile: 15 };
        assert!(main.version_file_at_least(503, 15));
        assert!(main.version_file_at_least(502, 99));
        assert!(main.version_file_older_than(503, 16));
        assert!(main.version_file_older_than(504, 0));
    }

    #[test]
    fn steps_run_only_for_older_files() {
        fn bump(m: &mut Main) { m.subversionfile += 100; }
        let steps = [VersionStep { version: 504, subversion: 1, name: "x", apply: bump }];
        let mut old = Main { versionfile: 503, subversionfile: 0 };
        assert_eq!(run_version_steps(&mut old, &steps), 1);
        let mut new = Main { versionfile: 504, subversionfile: 1 };
        assert_eq!(run_version_steps(&mut new, &steps), 0);
    }
}
