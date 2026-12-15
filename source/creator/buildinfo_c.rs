//! Rust port of upstream Blender file `source/creator/buildinfo.c`
//! (self-contained stand-ins; no module wiring).
//!
//! The original is a 55-line translation unit whose only job is to
//! materialise the build-description strings the build system injects
//! through the generated `buildinfo.h` header (date, time, commit hash,
//! branch, platform, type and the compiler/linker flag strings). When
//! `BUILD_DATE` is not defined the file contributes no symbols at all;
//! when the flag strings are missing it substitutes a fixed alert
//! string so a broken build system is visible in `--version` output
//! instead of silently printing empty fields. `build_commit_date` and
//! `build_commit_time` start empty and are filled in by `creator.cc`
//! from `build_commit_timestamp` at start-up (fixed 16-byte buffers).
//!
//! Here the injected macros become a [`BuildInfoDefines`] input record
//! and the globals become the fields of [`BuildInfo`]; constructing it
//! reproduces exactly the conditional logic of the C file.

pub const ORIGINAL_PATH: &str = "source/creator/buildinfo.c";
pub const ORIGINAL_LINES: u32 = 55;
pub const STATUS: &str = "written";

/// Substitute used for every flag string when the build system did not
/// provide `BUILD_CFLAGS` (and therefore none of its companions).
pub const UNMAINTAINED_BUILDSYSTEM_ALERT: &str = "unmaintained buildsystem alert!";

/// Capacity of the `build_commit_date` / `build_commit_time` buffers,
/// including the terminating NUL (`char[16]` in the original).
pub const COMMIT_DATE_TIME_CAPACITY: usize = 16;

/// The values the generated `buildinfo.h` header would define.
///
/// `build_date: None` models the header (or the whole build-info
/// feature) being absent: the original then defines no symbols, which
/// [`BuildInfo::from_defines`] represents by returning `None`.
/// `cflags: None` models `BUILD_CFLAGS` being undefined while the rest
/// of the header exists.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BuildInfoDefines {
    pub build_date: Option<String>,
    pub build_time: String,
    pub build_hash: String,
    /// Seconds since the epoch of the source commit (`ulong` upstream).
    pub build_commit_timestamp: u64,
    pub build_branch: String,
    pub build_platform: String,
    pub build_type: String,
    pub cflags: Option<String>,
    pub cxxflags: String,
    pub linkflags: String,
    pub build_system: String,
}

/// The materialised build-info globals.
///
/// Field names drop the redundant `build_` prefix of the C globals
/// (`build_date` -> `date`, `build_cflags` -> `cflags`, ...).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildInfo {
    pub date: String,
    pub time: String,
    pub hash: String,
    pub commit_timestamp: u64,
    /// Filled later from `commit_timestamp`; empty at construction,
    /// truncated to fit the original 16-byte buffer when set.
    pub commit_date: String,
    pub commit_time: String,
    pub branch: String,
    pub platform: String,
    pub build_type: String,
    pub cflags: String,
    pub cxxflags: String,
    pub linkflags: String,
    pub build_system: String,
    /// True when the alert substitute was used for the flag strings.
    pub flags_are_alert: bool,
}

impl BuildInfo {
    /// Mirror the `#ifdef BUILD_DATE` / `#ifdef BUILD_CFLAGS` structure
    /// of the original: no date define means no build info at all; a
    /// date without cflags means all four flag strings become the
    /// alert text (the companions are not consulted individually).
    pub fn from_defines(defines: &BuildInfoDefines) -> Option<BuildInfo> {
        let date = defines.build_date.clone()?;
        let (cflags, cxxflags, linkflags, build_system, flags_are_alert) =
            match &defines.cflags {
                Some(cflags) => (
                    cflags.clone(),
                    defines.cxxflags.clone(),
                    defines.linkflags.clone(),
                    defines.build_system.clone(),
                    false,
                ),
                None => (
                    UNMAINTAINED_BUILDSYSTEM_ALERT.to_string(),
                    UNMAINTAINED_BUILDSYSTEM_ALERT.to_string(),
                    UNMAINTAINED_BUILDSYSTEM_ALERT.to_string(),
                    UNMAINTAINED_BUILDSYSTEM_ALERT.to_string(),
                    true,
                ),
            };
        Some(BuildInfo {
            date,
            time: defines.build_time.clone(),
            hash: defines.build_hash.clone(),
            commit_timestamp: defines.build_commit_timestamp,
            commit_date: String::new(),
            commit_time: String::new(),
            branch: defines.build_branch.clone(),
            platform: defines.build_platform.clone(),
            build_type: defines.build_type.clone(),
            cflags,
            cxxflags,
            linkflags,
            build_system,
            flags_are_alert,
        })
    }

    /// Store the commit date/time derived from `commit_timestamp`,
    /// honouring the fixed 16-byte buffers (15 usable characters).
    /// Returns the strings actually stored.
    pub fn set_commit_date_time(&mut self, date: &str, time: &str) -> (&str, &str) {
        self.commit_date = truncate_to_buffer(date);
        self.commit_time = truncate_to_buffer(time);
        (&self.commit_date, &self.commit_time)
    }

    /// Whether the commit date/time have been filled in yet (they are
    /// empty between construction and the start-up formatting step).
    pub fn commit_date_time_ready(&self) -> bool {
        !self.commit_date.is_empty() && !self.commit_time.is_empty()
    }

    /// The `name: value` lines `--version` prints for build info, in
    /// the original order (see `print_version_full` in creator_args).
    pub fn version_lines(&self) -> Vec<(&'static str, &str)> {
        vec![
            ("build date", &self.date),
            ("build time", &self.time),
            ("build commit date", &self.commit_date),
            ("build commit time", &self.commit_time),
            ("build hash", &self.hash),
            ("build branch", &self.branch),
            ("build platform", &self.platform),
            ("build type", &self.build_type),
            ("build c flags", &self.cflags),
            ("build c++ flags", &self.cxxflags),
            ("build link flags", &self.linkflags),
            ("build system", &self.build_system),
        ]
    }
}

/// Truncate to what fits a `char[16]` buffer including its NUL,
/// without splitting a UTF-8 character.
pub fn truncate_to_buffer(value: &str) -> String {
    let max = COMMIT_DATE_TIME_CAPACITY - 1;
    if value.len() <= max {
        return value.to_string();
    }
    let mut end = max;
    while end > 0 && !value.is_char_boundary(end) {
        end -= 1;
    }
    value[..end].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn defines() -> BuildInfoDefines {
        BuildInfoDefines {
            build_date: Some("2026-12-15".into()),
            build_time: "18:21".into(),
            build_hash: "7d892b4e".into(),
            build_commit_timestamp: 1_765_000_000,
            build_branch: "main".into(),
            build_platform: "Linux".into(),
            build_type: "Release".into(),
            cflags: Some("-O2".into()),
            cxxflags: "-O2 -std=c++17".into(),
            linkflags: "-lm".into(),
            build_system: "CMake".into(),
        }
    }

    #[test]
    fn no_date_define_means_no_symbols() {
        let mut d = defines();
        d.build_date = None;
        assert_eq!(BuildInfo::from_defines(&d), None);
    }

    #[test]
    fn full_defines_are_copied_verbatim() {
        let info = BuildInfo::from_defines(&defines()).unwrap();
        assert_eq!(info.date, "2026-12-15");
        assert_eq!(info.hash, "7d892b4e");
        assert_eq!(info.cflags, "-O2");
        assert_eq!(info.build_system, "CMake");
        assert!(!info.flags_are_alert);
        assert!(!info.commit_date_time_ready());
    }

    #[test]
    fn missing_cflags_substitutes_alert_everywhere() {
        let mut d = defines();
        d.cflags = None;
        let info = BuildInfo::from_defines(&d).unwrap();
        assert!(info.flags_are_alert);
        for s in [&info.cflags, &info.cxxflags, &info.linkflags, &info.build_system] {
            assert_eq!(s, UNMAINTAINED_BUILDSYSTEM_ALERT);
        }
        assert_eq!(info.platform, "Linux");
    }

    #[test]
    fn commit_date_time_fit_the_16_byte_buffers() {
        let mut info = BuildInfo::from_defines(&defines()).unwrap();
        let (date, time) = info.set_commit_date_time("2026-12-15", "18:21");
        assert_eq!((date, time), ("2026-12-15", "18:21"));
        assert!(info.commit_date_time_ready());
        assert_eq!(truncate_to_buffer("0123456789abcdefXYZ").len(), 15);
        assert_eq!(truncate_to_buffer("date-unknown"), "date-unknown");
    }

    #[test]
    fn version_lines_follow_original_order() {
        let info = BuildInfo::from_defines(&defines()).unwrap();
        let names: Vec<_> = info.version_lines().iter().map(|(n, _)| *n).collect();
        assert_eq!(names.first(), Some(&"build date"));
        assert_eq!(names.last(), Some(&"build system"));
        assert_eq!(names.len(), 12);
    }
}
