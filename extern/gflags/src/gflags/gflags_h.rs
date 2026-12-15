//! gflags public header: flag types, info record, registry API.
//!
//! Third-party: BSD-3-Clause (Google Inc., see extern COPYING). Original C/C++ body not copied; this is an
//! independent Rust reimplementation of its public surface/behaviour.
//! Upstream Blender commit 7d892b4e; mirrors upstream layout 1:1.

pub const ORIGINAL_PATH: &str = "extern/gflags/src/gflags/gflags.h";
pub const ORIGINAL_LINES: u32 = 610;
pub const STATUS: &str = "written-partial: DEFINE_*/DECLARE_* macro family and pointer-identity validator registration not ported; registry value model instead";

use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

pub type Int32 = i32;
pub type Uint32 = u32;
pub type Int64 = i64;
pub type Uint64 = u64;
pub const GFLAGS_NAMESPACE: &str = "google";
pub const STRIPPED_FLAG_HELP: &str = "(unknown)";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FlagType { Bool, Int32, Uint32, Int64, Uint64, Double, String }
impl FlagType {
    pub fn name(self) -> &'static str {
        match self { Self::Bool=>"bool", Self::Int32=>"int32", Self::Uint32=>"uint32",
            Self::Int64=>"int64", Self::Uint64=>"uint64", Self::Double=>"double", Self::String=>"string" }
    }
    /// Parse a textual value, returning the canonical string form.
    pub fn canonicalize(self, text: &str) -> Option<String> {
        Some(match self {
            Self::Bool => parse_bool(text)?.to_string(),
            Self::Int32 => text.parse::<i32>().ok()?.to_string(),
            Self::Uint32 => parse_uint(text, u32::MAX as u64)?.to_string(),
            Self::Int64 => text.parse::<i64>().ok()?.to_string(),
            Self::Uint64 => parse_uint(text, u64::MAX)?.to_string(),
            Self::Double => { let v: f64 = text.parse().ok()?; format!("{v}") }
            Self::String => text.to_string(),
        })
    }
}
pub fn parse_bool(text: &str) -> Option<bool> {
    match text.to_ascii_lowercase().as_str() {
        "1"|"t"|"true"|"y"|"yes" => Some(true),
        "0"|"f"|"false"|"n"|"no" => Some(false),
        _ => None,
    }
}
fn parse_uint(text: &str, max: u64) -> Option<u64> {
    let v = if let Some(h) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        u64::from_str_radix(h, 16).ok()?
    } else { text.parse::<u64>().ok()? };
    (v <= max).then_some(v)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlagSettingMode { SetFlagValue, SetDefaultValue, SetValueIfDefault }

#[derive(Clone, Debug, PartialEq)]
pub struct CommandLineFlagInfo {
    pub name: String,
    pub flag_type: FlagType,
    pub description: String,
    pub current_value: String,
    pub default_value: String,
    pub filename: String,
    pub has_validator: bool,
    pub is_default: bool,
}
impl CommandLineFlagInfo {
    pub fn describe(&self) -> String {
        format!("    -{} ({}); default: {}; current: {}\n      type: {}",
            self.name, self.description, self.default_value, self.current_value, self.flag_type.name())
    }
}

#[derive(Default)]
struct Registry {
    flags: BTreeMap<String, CommandLineFlagInfo>,
    argv: Vec<String>,
    usage: String,
    version: String,
    validators: BTreeMap<String, fn(&str, &str) -> bool>,
}
fn registry() -> &'static Mutex<Registry> {
    static R: OnceLock<Mutex<Registry>> = OnceLock::new();
    R.get_or_init(|| Mutex::new(Registry::default()))
}
fn lock() -> std::sync::MutexGuard<'static, Registry> {
    registry().lock().unwrap_or_else(|e| e.into_inner())
}

/// Register (or replace) a flag; returns false if the default is invalid
/// for the type. Mirrors FlagRegisterer construction.
pub fn register_flag(name: &str, ty: FlagType, default: &str, help: &str, filename: &str) -> bool {
    let Some(canon) = ty.canonicalize(default) else { return false };
    lock().flags.insert(name.to_string(), CommandLineFlagInfo {
        name: name.into(), flag_type: ty, description: help.into(),
        current_value: canon.clone(), default_value: canon,
        filename: filename.into(), has_validator: false, is_default: true,
    });
    true
}
pub fn register_flag_validator(name: &str, f: fn(&str, &str) -> bool) -> bool {
    let mut r = lock();
    match r.flags.get_mut(name) {
        Some(info) => { info.has_validator = true; r.validators.insert(name.into(), f); true }
        None => false,
    }
}
pub fn get_all_flags() -> Vec<CommandLineFlagInfo> { lock().flags.values().cloned().collect() }
pub fn get_command_line_option(name: &str) -> Option<String> {
    lock().flags.get(name).map(|f| f.current_value.clone())
}
pub fn get_command_line_flag_info(name: &str) -> Option<CommandLineFlagInfo> {
    lock().flags.get(name).cloned()
}
/// Set an option; returns the previous value, or "" on unknown/invalid
/// (upstream returns the old value string, empty on failure).
pub fn set_command_line_option_with_mode(name: &str, value: &str, mode: FlagSettingMode) -> String {
    let mut r = lock();
    let Some(info) = r.flags.get(name).cloned() else { return String::new() };
    if mode == FlagSettingMode::SetValueIfDefault && !info.is_default { return info.current_value; }
    let Some(canon) = info.flag_type.canonicalize(value) else { return String::new() };
    if let Some(v) = r.validators.get(name) { if !v(name, &canon) { return String::new(); } }
    let old = info.current_value.clone();
    if let Some(slot) = r.flags.get_mut(name) {
        match mode {
            FlagSettingMode::SetDefaultValue => slot.default_value = canon,
            _ => { slot.current_value = canon; slot.is_default = false; }
        }
    }
    old
}
pub fn set_command_line_option(name: &str, value: &str) -> String {
    set_command_line_option_with_mode(name, value, FlagSettingMode::SetFlagValue)
}
pub fn describe_one_flag(flag: &CommandLineFlagInfo) -> String { flag.describe() }
pub fn set_argv(argv: Vec<String>) { lock().argv = argv; }
pub fn get_argvs() -> Vec<String> { lock().argv.clone() }
pub fn get_argv() -> String { lock().argv.join(" ") }
pub fn get_argv0() -> String { lock().argv.first().cloned().unwrap_or_default() }
pub fn get_argv_sum() -> u32 {
    lock().argv.iter().flat_map(|a| a.bytes()).fold(0u32, |s, b| s.wrapping_add(b as u32))
}
pub fn program_invocation_name() -> String {
    let a = get_argv0(); if a.is_empty() { "UNKNOWN".into() } else { a }
}
pub fn program_invocation_short_name() -> String {
    let a = program_invocation_name();
    a.rsplit(['/', '\\']).next().unwrap_or(&a).to_string()
}
pub fn set_usage_message(u: &str) { lock().usage = u.into(); }
pub fn program_usage() -> String { lock().usage.clone() }
pub fn set_version_string(v: &str) { lock().version = v.into(); }
pub fn version_string() -> String { lock().version.clone() }
pub fn commandline_flags_into_string() -> String {
    get_all_flags().iter().map(|f| format!("--{}={}\n", f.name, f.current_value)).collect()
}

/// Snapshot/restore of all flag values (upstream FlagSaver).
pub struct FlagSaver { saved: BTreeMap<String, (String, bool)> }
impl FlagSaver {
    pub fn new() -> Self {
        Self { saved: lock().flags.iter().map(|(k, v)| (k.clone(), (v.current_value.clone(), v.is_default))).collect() }
    }
}
impl Default for FlagSaver { fn default() -> Self { Self::new() } }
impl Drop for FlagSaver {
    fn drop(&mut self) {
        let mut r = lock();
        for (k, (val, is_def)) in &self.saved {
            if let Some(f) = r.flags.get_mut(k) { f.current_value = val.clone(); f.is_default = *is_def; }
        }
    }
}
pub fn bool_from_env(var: &str, def: bool) -> bool {
    std::env::var(var).ok().and_then(|v| parse_bool(&v)).unwrap_or(def)
}
pub fn int64_from_env(var: &str, def: i64) -> i64 {
    std::env::var(var).ok().and_then(|v| v.parse().ok()).unwrap_or(def)
}
pub fn double_from_env(var: &str, def: f64) -> f64 {
    std::env::var(var).ok().and_then(|v| v.parse().ok()).unwrap_or(def)
}
pub fn string_from_env(var: &str, def: &str) -> String { std::env::var(var).unwrap_or_else(|_| def.into()) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canonical_forms() {
        assert_eq!(FlagType::Bool.canonicalize("yes").unwrap(), "true");
        assert_eq!(FlagType::Uint32.canonicalize("0x10").unwrap(), "16");
        assert!(FlagType::Int32.canonicalize("9999999999").is_none());
        assert!(FlagType::Bool.canonicalize("maybe").is_none());
    }
    #[test]
    fn register_and_set() {
        assert!(register_flag("ext31_h_count", FlagType::Int32, "3", "n", "t.cc"));
        assert_eq!(set_command_line_option("ext31_h_count", "7"), "3");
        assert_eq!(get_command_line_option("ext31_h_count").unwrap(), "7");
        assert_eq!(set_command_line_option("ext31_h_count", "x"), "");
    }
}
