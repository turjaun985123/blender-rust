//! Rust port of upstream Blender file `extern/gmock/include/gmock/gmock.h`
//! (GoogleMock, third-party; Google Inc., BSD-3-Clause).
//!
//! Upstream commit: 7d892b4e. The original is the umbrella header: it
//! includes the actions, cardinalities, function-mocker, matchers,
//! more-actions, more-matchers, nice-strict and spec-builders headers
//! (plus internal utils/port), declares three flags, and declares
//! `InitGoogleMock`. It documents the two statement syntaxes:
//! `ON_CALL(obj, Method(...)).With(...)? .WillByDefault(...)` and
//! `EXPECT_CALL(obj, Method(...)).With(...)? .Times(...)?
//! .InSequence(...)* .WillOnce(...)* .WillRepeatedly(...)?
//! .RetiresOnSaturation()?`.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "extern/gmock/include/gmock/gmock.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 97;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: InitGoogleMock argv mutation and GoogleTest init unported (flag parsing modelled purely)";

/// Headers the umbrella header re-exports, in include order.
pub const INCLUDED_HEADERS: &[&str] = &[
    "gmock/gmock-actions.h",
    "gmock/gmock-cardinalities.h",
    "gmock/gmock-function-mocker.h",
    "gmock/gmock-matchers.h",
    "gmock/gmock-more-actions.h",
    "gmock/gmock-more-matchers.h",
    "gmock/gmock-nice-strict.h",
    "gmock/gmock-spec-builders.h",
    "gmock/internal/gmock-internal-utils.h",
    "gmock/internal/gmock-port.h",
];

/// Default mock behaviour values (`--gmock_default_mock_behavior`):
/// 0 = naggy, 1 = nice, 2 = strict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefaultMockBehavior {
    Naggy = 0,
    Nice = 1,
    Strict = 2,
}
impl DefaultMockBehavior {
    pub fn from_i32(v: i32) -> Option<Self> {
        match v {
            0 => Some(Self::Naggy),
            1 => Some(Self::Nice),
            2 => Some(Self::Strict),
            _ => None,
        }
    }
}

/// The three flags declared by this header, with upstream defaults.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GmockFlags {
    /// `--gmock_catch_leaked_mocks` (default true upstream).
    pub catch_leaked_mocks: bool,
    /// `--gmock_verbose` ("info" / "warning" / "error"; default "warning").
    pub verbose: String,
    /// `--gmock_default_mock_behavior`.
    pub default_mock_behavior: DefaultMockBehavior,
}
impl Default for GmockFlags {
    fn default() -> Self {
        Self {
            catch_leaked_mocks: true,
            verbose: "warning".to_owned(),
            default_mock_behavior: DefaultMockBehavior::Naggy,
        }
    }
}

/// Result of `InitGoogleMock`-style parsing: recognised gmock flags are
/// consumed, everything else is left for the test runner (the C++ version
/// removes consumed flags from argv in place).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitResult {
    pub flags: GmockFlags,
    pub remaining_args: Vec<String>,
    /// Unrecognised `--gmock_*` arguments, reported not silently dropped.
    pub unknown_gmock_args: Vec<String>,
}

/// Pure model of `InitGoogleMock(int*, char**)`: parses
/// `--gmock_catch_leaked_mocks[=true|false]`, `--gmock_verbose=LEVEL`
/// and `--gmock_default_mock_behavior=N` from `args` (excluding argv[0]
/// handling, which stays with the caller).
pub fn init_google_mock(args: &[String]) -> InitResult {
    let mut flags = GmockFlags::default();
    let mut remaining = Vec::new();
    let mut unknown = Vec::new();
    for arg in args {
        if let Some(v) = arg.strip_prefix("--gmock_catch_leaked_mocks") {
            match v {
                "" | "=true" | "=1" => flags.catch_leaked_mocks = true,
                "=false" | "=0" => flags.catch_leaked_mocks = false,
                _ => unknown.push(arg.clone()),
            }
        } else if let Some(v) = arg.strip_prefix("--gmock_verbose=") {
            flags.verbose = v.to_owned();
        } else if let Some(v) = arg.strip_prefix("--gmock_default_mock_behavior=") {
            match v.parse::<i32>().ok().and_then(DefaultMockBehavior::from_i32) {
                Some(b) => flags.default_mock_behavior = b,
                None => unknown.push(arg.clone()),
            }
        } else if arg.starts_with("--gmock_") {
            unknown.push(arg.clone());
        } else {
            remaining.push(arg.clone());
        }
    }
    InitResult { flags, remaining_args: remaining, unknown_gmock_args: unknown }
}

/// No-argument overload (`InitGoogleMock()` for embedded platforms):
/// defaults only.
pub fn init_google_mock_no_args() -> GmockFlags {
    GmockFlags::default()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_and_consumes_flags() {
        let args: Vec<String> = ["--gmock_verbose=info", "--gtest_filter=X.*",
            "--gmock_default_mock_behavior=2", "--gmock_catch_leaked_mocks=false",
            "--gmock_bogus=1"].iter().map(|s| s.to_string()).collect();
        let r = init_google_mock(&args);
        assert_eq!(r.flags.verbose, "info");
        assert_eq!(r.flags.default_mock_behavior, DefaultMockBehavior::Strict);
        assert!(!r.flags.catch_leaked_mocks);
        assert_eq!(r.remaining_args, vec!["--gtest_filter=X.*".to_string()]);
        assert_eq!(r.unknown_gmock_args.len(), 1);
    }
}
