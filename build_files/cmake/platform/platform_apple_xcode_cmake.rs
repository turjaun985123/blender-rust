//! Xcode/SDK detection, deployment target and fake-compiler ccache shim.
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/cmake/platform/platform_apple_xcode.cmake";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 200;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: uname/xcode-select/xcodebuild/pkgutil probes recorded as actions";


/// A recorded build-system action (execution is the caller's job).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    FindPackage { name: &'static str, required: bool },
    Include { path: &'static str },
    SetVariable { name: String, value: String },
    Message { level: &'static str, text: String },
    RunCommand { argv: Vec<String> },
    CreateTarget { name: String, kind: &'static str },
}
/// One function/macro declared by the original file.
#[derive(Clone, Copy, Debug)]
pub struct DeclaredCallable {
    pub kind: &'static str, // "function" or "macro"
    pub name: &'static str,
    pub args: &'static str,
}
pub const CALLABLES: &[DeclaredCallable] = &[

];
pub const FIND_PACKAGES: &[&str] = &[

];
pub const INCLUDES: &[&str] = &[

];
pub const SET_VARIABLES: &[&str] = &[
    "CMAKE_OSX_ARCHITECTURES",
    "XCODE_SDK_DIR",
    "OSX_SDK_TEST_VERSIONS",
    "OSX_SDK_PATH",
    "OSX_SDK_FOUND",
    "OSX_SDKROOT",
    "CURRENT_OSX_SDK_PATH",
    "CMAKE_OSX_SYSROOT",
    "CMAKE_XCODE_ATTRIBUTE_SDKROOT",
    "OSX_MIN_DEPLOYMENT_TARGET",
    "CMAKE_OSX_DEPLOYMENT_TARGET",
    "_fake_compiler_dir",
    "_fake_C_COMPILER",
    "_fake_CXX_COMPILER",
    "CMAKE_XCODE_ATTRIBUTE_CC",
    "CMAKE_XCODE_ATTRIBUTE_CXX",
    "CMAKE_XCODE_ATTRIBUTE_LD",
    "CMAKE_XCODE_ATTRIBUTE_LDPLUSPLUS",
    "WITH_COMPILER_CCACHE",
];

/// Whether the original declares a callable with this name.
pub fn declares(name: &str) -> bool { CALLABLES.iter().any(|c| c.name == name) }
/// Recorded actions for the file's top-level includes and package probes.
pub fn top_level_actions() -> Vec<Action> {
    let mut v: Vec<Action> = INCLUDES.iter().map(|p| Action::Include { path: p }).collect();
    v.extend(FIND_PACKAGES.iter().map(|n| Action::FindPackage { name: n, required: false }));
    v
}

/// Recorded probe commands, in original order.
pub fn probe_actions() -> Vec<Action> {
    ["uname -m", "xcode-select --print-path", "xcodebuild -version",
     "xcodebuild -version -sdk macosx SDKVersion",
     "pkgutil --pkg-info=com.apple.pkg.CLTools_Executables"]
        .iter().map(|c| Action::RunCommand {
            argv: c.split_whitespace().map(|s| s.to_string()).collect() })
        .collect()
}
/// Parse the Xcode version from `xcodebuild -version` output
/// (first line, e.g. "Xcode 11.4" followed by a build-number line).
pub fn parse_xcode_version(output: &str) -> Option<String> {
    let single = output.replace('\n', " ");
    let start = single.find("Xcode ")? + "Xcode ".len();
    let ver: String = single[start..].chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    if ver.is_empty() { None } else { Some(ver) }
}
/// Parse a dotted version into comparable components.
pub fn version_parts(v: &str) -> Vec<u32> {
    v.split('.').map(|p| p.parse().unwrap_or(0)).collect()
}
pub fn version_at_least(v: &str, minimum: &str) -> bool {
    version_parts(v) >= version_parts(minimum)
}
/// SDKs directory under the developer dir.
pub fn xcode_sdk_dir(developer_dir: &str) -> String {
    format!("{}/Platforms/MacOSX.platform/Developer/SDKs",
            developer_dir.trim_end_matches('/'))
}
/// Candidate SDK paths tried for a system version, newest spelling first.
pub fn sdk_candidates(sdk_dir: &str, system: &str) -> Vec<String> {
    vec![format!("{}/MacOSX{}.sdk", sdk_dir, system),
         format!("{}/MacOSX.sdk", sdk_dir)]
}
/// Deployment target: the minimum, unless the SDK is older.
pub fn deployment_target(sdk_version: &str, minimum: &str) -> String {
    if version_at_least(sdk_version, minimum) {
        minimum.into()
    } else {
        sdk_version.into()
    }
}
/// Architectures cache value: detected native arch when unset.
pub fn osx_architectures(configured: Option<&str>, uname_m: &str) -> String {
    configured.unwrap_or(uname_m).into()
}
/// Fake-compiler shim names used to route Xcode builds through ccache.
pub fn fake_compiler_names() -> (&'static str, &'static str) {
    ("ccache-cc", "ccache-cxx")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_consistent() {
        for c in CALLABLES { assert!(declares(c.name)); }
        assert_eq!(top_level_actions().len(), INCLUDES.len() + FIND_PACKAGES.len());
    }
}
