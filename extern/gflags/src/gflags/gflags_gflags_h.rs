//! Rust mirror of `extern/gflags/src/gflags/gflags_gflags.h`.
//! Upstream: gflags 2.2.1, BSD-3-Clause, Copyright (c) 2014 Andreas
//! Schuh. Internal header (only includable by gflags.h): re-exports
//! the `google` namespace symbols into the alternative/deprecated
//! `gflags` namespace via using-declarations. Mirrored as a symbol
//! catalog plus the value types those symbols operate on, so the
//! alias surface is checkable without the full gflags.h port.
pub const ORIGINAL_PATH: &str = "extern/gflags/src/gflags/gflags_gflags.h";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str = "written";
pub const SOURCE_NAMESPACE: &str = "google"; // GFLAGS_NAMESPACE
pub const ALIAS_NAMESPACE: &str = "gflags";
pub const INCLUDE_GUARD_ERROR: &str =
    "The internal header gflags_gflags.h may only be included by gflags.h";

pub type Int32 = i32; pub type Uint32 = u32;
pub type Int64 = i64; pub type Uint64 = u64;

/// `FlagSettingMode` values re-exported by the header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlagSettingMode { SetFlagsValue, SetFlagIfDefault, SetFlagsDefault }
impl FlagSettingMode {
    pub fn cpp_name(self) -> &'static str { match self {
        Self::SetFlagsValue => "SET_FLAGS_VALUE",
        Self::SetFlagIfDefault => "SET_FLAG_IF_DEFAULT",
        Self::SetFlagsDefault => "SET_FLAGS_DEFAULT" } }
}
/// `CommandLineFlagInfo` fields the alias exposes (subset shape).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CommandLineFlagInfo {
    pub name: String, pub flag_type: String, pub description: String,
    pub current_value: String, pub default_value: String,
    pub filename: String, pub is_default: bool, pub has_validator_fn: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolKind { Type, Function, EnumValue, Class }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReExport { pub name: &'static str, pub kind: SymbolKind }
const fn f(name: &'static str) -> ReExport { ReExport { name, kind: SymbolKind::Function } }
/// Every using-declaration in the header, in order. `ParseCommandLineFlags`
/// is excluded under SWIG (`#ifndef SWIG`).
pub const RE_EXPORTS: &[ReExport] = &[
    ReExport { name: "int32", kind: SymbolKind::Type },
    ReExport { name: "uint32", kind: SymbolKind::Type },
    ReExport { name: "int64", kind: SymbolKind::Type },
    ReExport { name: "uint64", kind: SymbolKind::Type },
    f("RegisterFlagValidator"),
    ReExport { name: "CommandLineFlagInfo", kind: SymbolKind::Class },
    f("GetAllFlags"), f("ShowUsageWithFlags"), f("ShowUsageWithFlagsRestrict"),
    f("DescribeOneFlag"), f("SetArgv"), f("GetArgvs"), f("GetArgv"),
    f("GetArgv0"), f("GetArgvSum"), f("ProgramInvocationName"),
    f("ProgramInvocationShortName"), f("ProgramUsage"), f("VersionString"),
    f("GetCommandLineOption"), f("GetCommandLineFlagInfo"),
    f("GetCommandLineFlagInfoOrDie"),
    ReExport { name: "FlagSettingMode", kind: SymbolKind::Type },
    ReExport { name: "SET_FLAGS_VALUE", kind: SymbolKind::EnumValue },
    ReExport { name: "SET_FLAG_IF_DEFAULT", kind: SymbolKind::EnumValue },
    ReExport { name: "SET_FLAGS_DEFAULT", kind: SymbolKind::EnumValue },
    f("SetCommandLineOption"), f("SetCommandLineOptionWithMode"),
    ReExport { name: "FlagSaver", kind: SymbolKind::Class },
    f("CommandlineFlagsIntoString"), f("ReadFlagsFromString"),
    f("AppendFlagsIntoFile"), f("ReadFromFlagsFile"),
    f("BoolFromEnv"), f("Int32FromEnv"), f("Uint32FromEnv"),
    f("Int64FromEnv"), f("Uint64FromEnv"), f("DoubleFromEnv"),
    f("StringFromEnv"), f("SetUsageMessage"), f("SetVersionString"),
    f("ParseCommandLineNonHelpFlags"), f("HandleCommandLineHelpFlags"),
    f("AllowCommandLineReparsing"), f("ReparseCommandLineNonHelpFlags"),
    f("ShutDownCommandLineFlags"),
    ReExport { name: "FlagRegisterer", kind: SymbolKind::Class },
    f("ParseCommandLineFlags"),
];
pub fn re_exports(swig: bool) -> Vec<&'static ReExport> {
    RE_EXPORTS.iter()
        .filter(|r| !(swig && r.name == "ParseCommandLineFlags")).collect() }
pub fn is_re_exported(name: &str, swig: bool) -> bool {
    re_exports(swig).iter().any(|r| r.name == name) }
/// Render one using-declaration as in the header.
pub fn using_declaration(name: &str) -> String {
    format!("using {SOURCE_NAMESPACE}::{name};") }
pub fn namespace_block(swig: bool) -> String {
    let mut out = format!("namespace {ALIAS_NAMESPACE} {{\n");
    for r in re_exports(swig) { out.push_str(&using_declaration(r.name)); out.push('\n'); }
    out.push_str("} // namespace gflags\n");
    out
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn alias_surface() {
        assert!(is_re_exported("ParseCommandLineFlags", false));
        assert!(!is_re_exported("ParseCommandLineFlags", true));
        assert_eq!(using_declaration("GetAllFlags"), "using google::GetAllFlags;");
        assert_eq!(FlagSettingMode::SetFlagIfDefault.cpp_name(), "SET_FLAG_IF_DEFAULT");
        assert!(namespace_block(false).contains("namespace gflags")); } }
