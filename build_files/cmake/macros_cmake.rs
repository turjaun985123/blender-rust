//! Shared CMake helper macros: lists, paths, flags, libraries, codegen.
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/cmake/macros.cmake";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1716;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: target/flag mutation and compiler-flag probes recorded as actions";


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
    DeclaredCallable { kind: "function", name: "list_insert_after", args: "list_id item_check item_add" },
    DeclaredCallable { kind: "function", name: "list_insert_before", args: "list_id item_check item_add" },
    DeclaredCallable { kind: "function", name: "list_assert_duplicates", args: "list_id" },
    DeclaredCallable { kind: "function", name: "path_ensure_trailing_slash", args: "path_new path_input" },
    DeclaredCallable { kind: "function", name: "path_strip_trailing_slash", args: "path_new path_input" },
    DeclaredCallable { kind: "function", name: "file_suffix", args: "file_name_new file_name file_suffix" },
    DeclaredCallable { kind: "function", name: "file_list_suffix", args: "fp_list_new fp_list fn_suffix" },
    DeclaredCallable { kind: "function", name: "target_link_libraries_optimized", args: "TARGET LIBS" },
    DeclaredCallable { kind: "function", name: "target_link_libraries_debug", args: "TARGET LIBS" },
    DeclaredCallable { kind: "function", name: "absolute_include_dirs", args: "includes_absolute" },
    DeclaredCallable { kind: "function", name: "blender_target_include_dirs_impl", args: "target system includes" },
    DeclaredCallable { kind: "function", name: "blender_target_include_dirs", args: "target" },
    DeclaredCallable { kind: "function", name: "blender_target_include_dirs_sys", args: "target" },
    DeclaredCallable { kind: "function", name: "blender_set_target_unity_build", args: "target batch_size" },
    DeclaredCallable { kind: "function", name: "blender_user_header_search_paths", args: "name includes" },
    DeclaredCallable { kind: "function", name: "blender_source_group", args: "name sources" },
    DeclaredCallable { kind: "macro", name: "add_c_and_cxx_flags_custom_test", args: "name" },
    DeclaredCallable { kind: "function", name: "blender_link_libraries", args: "target library_deps" },
    DeclaredCallable { kind: "function", name: "is_c_or_cxx_source", args: "file variable" },
    DeclaredCallable { kind: "function", name: "blender_add_lib__impl", args: "name sources includes includes_sys library_deps" },
    DeclaredCallable { kind: "function", name: "blender_add_lib_nolist", args: "name sources includes includes_sys library_deps" },
    DeclaredCallable { kind: "function", name: "blender_add_lib", args: "name sources includes includes_sys library_deps" },
    DeclaredCallable { kind: "function", name: "setup_heavy_lib_pool", args: "" },
    DeclaredCallable { kind: "function", name: "setup_platform_linker_flags", args: "target" },
    DeclaredCallable { kind: "function", name: "setup_platform_linker_symbol_hiding", args: "target" },
    DeclaredCallable { kind: "function", name: "setup_platform_linker_libs", args: "target" },
    DeclaredCallable { kind: "function", name: "get_compiler_simd_flags", args: "_simd_flags" },
    DeclaredCallable { kind: "function", name: "test_neon_support", args: "" },
    DeclaredCallable { kind: "function", name: "message_first_run", args: "" },
    DeclaredCallable { kind: "macro", name: "remove_c_and_cxx_flag", args: "_flag" },
    DeclaredCallable { kind: "macro", name: "remove_c_and_cxx_flag_regex", args: "_flag" },
    DeclaredCallable { kind: "macro", name: "add_c_flag", args: "flag" },
    DeclaredCallable { kind: "macro", name: "add_cxx_flag", args: "flag" },
    DeclaredCallable { kind: "macro", name: "add_c_and_cxx_flag", args: "flag" },
    DeclaredCallable { kind: "macro", name: "add_c_flag_per_config", args: "flag" },
    DeclaredCallable { kind: "macro", name: "add_cxx_flag_per_config", args: "flag" },
    DeclaredCallable { kind: "macro", name: "remove_strict_flags", args: "" },
    DeclaredCallable { kind: "macro", name: "remove_extra_strict_flags", args: "" },
    DeclaredCallable { kind: "function", name: "remove_strict_c_flags_file", args: "filenames" },
    DeclaredCallable { kind: "function", name: "remove_strict_cxx_flags_file", args: "filenames" },
    DeclaredCallable { kind: "macro", name: "remove_c_and_cxx_flag_unsigned_char", args: "" },
    DeclaredCallable { kind: "function", name: "add_check_c_compiler_flag_impl", args: "_CFLAGS _CACHE_VAR _FLAG" },
    DeclaredCallable { kind: "function", name: "add_check_cxx_compiler_flag_impl", args: "_CXXFLAGS _CACHE_VAR _FLAG" },
    DeclaredCallable { kind: "function", name: "ADD_CHECK_C_COMPILER_FLAGS", args: "_CFLAGS" },
    DeclaredCallable { kind: "function", name: "ADD_CHECK_CXX_COMPILER_FLAGS", args: "_CXXFLAGS" },
    DeclaredCallable { kind: "function", name: "get_blender_version", args: "" },
    DeclaredCallable { kind: "function", name: "delayed_install", args: "base files destination" },
    DeclaredCallable { kind: "function", name: "delayed_do_install", args: "targetdir" },
    DeclaredCallable { kind: "function", name: "data_to_c", args: "file_from file_to list_to_add" },
    DeclaredCallable { kind: "function", name: "data_to_c_simple", args: "file_from list_to_add" },
    DeclaredCallable { kind: "function", name: "glsl_to_c", args: "file_from list_to_add include_list" },
    DeclaredCallable { kind: "function", name: "msgfmt_simple", args: "file_from list_to_add" },
    DeclaredCallable { kind: "function", name: "find_python_package", args: "package relative_inc_dir" },
    DeclaredCallable { kind: "function", name: "find_python_module_file", args: "module_file out_var_abs out_var_rel" },
    DeclaredCallable { kind: "function", name: "print_all_vars", args: "" },
    DeclaredCallable { kind: "function", name: "set_and_warn_dependency", args: "_dependency _setting _val" },
    DeclaredCallable { kind: "function", name: "set_and_warn_incompatible", args: "_dependency _setting _val" },
    DeclaredCallable { kind: "function", name: "set_and_warn_library_found", args: "_library_name _library_found _setting" },
    DeclaredCallable { kind: "function", name: "without_system_libs_begin", args: "" },
    DeclaredCallable { kind: "function", name: "without_system_libs_end", args: "" },
    DeclaredCallable { kind: "function", name: "add_bundled_libraries", args: "library_dir" },
    DeclaredCallable { kind: "function", name: "windows_install_shared_manifest", args: "" },
    DeclaredCallable { kind: "function", name: "windows_generate_manifest", args: "" },
    DeclaredCallable { kind: "function", name: "windows_generate_shared_manifest", args: "" },
    DeclaredCallable { kind: "function", name: "windows_process_platform_bundled_libraries", args: "library_deps" },
    DeclaredCallable { kind: "function", name: "compile_sources_as_cpp", args: "library sources define" },
    DeclaredCallable { kind: "macro", name: "optimize_debug_target", args: "executable" },
];
pub const FIND_PACKAGES: &[&str] = &[

];
pub const INCLUDES: &[&str] = &[
    "CheckCXXSourceCompiles",
    "CheckCCompilerFlag",
    "CheckCXXCompilerFlag",
];
pub const SET_VARIABLES: &[&str] = &[
    "_index",
    "_fp_list_new",
    "_cmake_find_library_suffixes_back",
    "CMAKE_FIND_LIBRARY_SUFFIXES",
    "_ALL_INCS",
    "next_interface_mode",
    "GROUP_ID",
    "CMAKE_C_FLAGS",
    "CMAKE_CXX_FLAGS",
    "dependency_libraries",
    "next_library_mode",
    "link_library",
    "result",
    "_all_headers",
    "_HEAVY_LIBS",
    "_HEAVY_FILES",
    "_TARGET",
    "_is_new",
    "cache_var",
    "BLENDER_VERSION",
    "BLENDER_VERSION_MAJOR",
    "BLENDER_VERSION_MINOR",
    "BLENDER_VERSION_PATCH",
    "BLENDER_VERSION_CYCLE",
    "_inc_list",
    "WITH_PYTHON_INSTALL_",
    "_relative_inc_dir",
    "WITH_PYTHON_",
    "_temp",
    "PYTHON_",
    "_python_mod_file_deps_test",
    "_python_base",
    "_",
    "CMAKE_IGNORE_PATH",
    "_library_dir",
    "PLATFORM_BUNDLED_LIBRARIES",
    "PLATFORM_BUNDLED_LIBRARY_DIRS",
    "options",
    "oneValueArgs",
    "multiValueArgs",
    "WINDOWS_INSTALL_ALL",
    "WINDOWS_INSTALL_DEBUG",
    "WINDOWS_INSTALL_RELEASE",
    "WINDOWS_CONFIGURATIONS",
    "WINDOWS_SHARED_MANIFEST_DEBUG",
    "WINDOWS_SHARED_MANIFEST_RELEASE",
    "MANIFEST_LIBS",
];

/// Whether the original declares a callable with this name.
pub fn declares(name: &str) -> bool { CALLABLES.iter().any(|c| c.name == name) }
/// Recorded actions for the file's top-level includes and package probes.
pub fn top_level_actions() -> Vec<Action> {
    let mut v: Vec<Action> = INCLUDES.iter().map(|p| Action::Include { path: p }).collect();
    v.extend(FIND_PACKAGES.iter().map(|n| Action::FindPackage { name: n, required: false }));
    v
}

// ---- pure list/path helpers (the macro bodies' decision logic) ----
/// Insert `item_add` after the first `item_check`; append if absent.
pub fn list_insert_after(list: &mut Vec<String>, item_check: &str, item_add: &str) {
    match list.iter().position(|x| x == item_check) {
        Some(i) => list.insert(i + 1, item_add.into()),
        None => list.push(item_add.into()),
    }
}
/// Insert `item_add` before the first `item_check`; prepend if absent.
pub fn list_insert_before(list: &mut Vec<String>, item_check: &str, item_add: &str) {
    match list.iter().position(|x| x == item_check) {
        Some(i) => list.insert(i, item_add.into()),
        None => list.insert(0, item_add.into()),
    }
}
/// Duplicated entries, for `list_assert_duplicates` diagnostics.
pub fn list_duplicates(list: &[String]) -> Vec<String> {
    let mut seen: Vec<&String> = Vec::new();
    let mut dup: Vec<String> = Vec::new();
    for x in list {
        if seen.contains(&x) && !dup.contains(x) { dup.push(x.clone()); }
        seen.push(x);
    }
    dup
}
pub fn path_ensure_trailing_slash(path: &str) -> String {
    if path.ends_with('/') { path.into() } else { format!("{}/", path) }
}
pub fn path_strip_trailing_slash(path: &str) -> String {
    path.trim_end_matches('/').into()
}
/// Replace a file's suffix (extension) with `suffix`.
pub fn file_suffix(file_name: &str, suffix: &str) -> String {
    let stem = match file_name.rfind('.') {
        Some(i) if !file_name[..i].ends_with('/') => &file_name[..i],
        _ => file_name,
    };
    format!("{}.{}", stem, suffix.trim_start_matches('.'))
}
pub fn file_list_suffix(files: &[String], suffix: &str) -> Vec<String> {
    files.iter().map(|f| file_suffix(f, suffix)).collect()
}
pub fn is_c_or_cxx_source(file: &str) -> bool {
    [".c", ".cc", ".cpp", ".cxx", ".C", ".m", ".mm"]
        .iter().any(|e| file.ends_with(e))
}
/// Absolute-ify include dirs against a base; `${...}`/absolute pass through.
pub fn absolute_include_dirs(includes: &[String], base: &str) -> Vec<String> {
    includes.iter().map(|i| {
        if i.starts_with('/') || i.starts_with("${") || i.contains("::") {
            i.clone()
        } else {
            format!("{}/{}", base.trim_end_matches('/'), i)
        }
    }).collect()
}
// ---- compiler flag bookkeeping ----
/// Mutable C/CXX flag strings, mirroring the add/remove flag macros.
#[derive(Clone, Debug, Default)]
pub struct FlagSet { pub c_flags: String, pub cxx_flags: String }
impl FlagSet {
    fn add(slot: &mut String, flag: &str) {
        if !slot.split_whitespace().any(|f| f == flag) {
            if !slot.is_empty() { slot.push(' '); }
            slot.push_str(flag);
        }
    }
    fn remove(slot: &mut String, flag: &str) {
        *slot = slot.split_whitespace().filter(|f| *f != flag)
            .collect::<Vec<_>>().join(" ");
    }
    pub fn add_c_flag(&mut self, flag: &str) { Self::add(&mut self.c_flags, flag); }
    pub fn add_cxx_flag(&mut self, flag: &str) { Self::add(&mut self.cxx_flags, flag); }
    pub fn add_c_and_cxx_flag(&mut self, flag: &str) {
        self.add_c_flag(flag); self.add_cxx_flag(flag);
    }
    pub fn remove_c_and_cxx_flag(&mut self, flag: &str) {
        Self::remove(&mut self.c_flags, flag);
        Self::remove(&mut self.cxx_flags, flag);
    }
    /// Remove flags matching a simple prefix pattern (regex stand-in).
    pub fn remove_c_and_cxx_flag_prefix(&mut self, prefix: &str) {
        for slot in [&mut self.c_flags, &mut self.cxx_flags] {
            *slot = slot.split_whitespace()
                .filter(|f| !f.starts_with(prefix))
                .collect::<Vec<_>>().join(" ");
        }
    }
}
/// Strict-warning flags removed for third-party / generated files.
pub const STRICT_FLAG_PREFIXES: &[&str] = &["-Werror", "-Wall", "-Wextra"];
pub fn remove_strict_flags(flags: &mut FlagSet) {
    for p in STRICT_FLAG_PREFIXES { flags.remove_c_and_cxx_flag_prefix(p); }
}
// ---- version / codegen naming ----
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlenderVersion { pub major: u32, pub minor: u32, pub patch: u32 }
impl BlenderVersion {
    pub fn to_string(&self) -> String {
        format!("{}.{}.{}", self.major, self.minor, self.patch)
    }
    /// Parse `BLENDER_VERSION` style "major.minor.patch" text.
    pub fn parse(text: &str) -> Option<Self> {
        let mut it = text.trim().split('.');
        Some(Self { major: it.next()?.parse().ok()?,
                    minor: it.next()?.parse().ok()?,
                    patch: it.next().unwrap_or("0").parse().ok()? })
    }
}
/// Symbol name `data_to_c` derives from a filename (or the override).
pub fn data_to_c_symbol(file_from: &str, override_name: Option<&str>) -> String {
    if let Some(o) = override_name { return o.into(); }
    let base = file_from.rsplit('/').next().unwrap_or(file_from);
    base.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect()
}
/// Generated C filename for `data_to_c` / `glsl_to_c` inputs.
pub fn generated_c_name(file_from: &str) -> String {
    format!("{}.c", file_from.rsplit('/').next().unwrap_or(file_from))
}
/// Link-library keyword state machine used by blender_link_libraries:
/// plain names are libraries; PUBLIC/PRIVATE/INTERFACE switch mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkMode { Plain, Public, Private, Interface }
pub fn classify_link_items(items: &[String]) -> Vec<(LinkMode, String)> {
    let mut mode = LinkMode::Plain;
    let mut out = Vec::new();
    for item in items {
        match item.as_str() {
            "PUBLIC" => mode = LinkMode::Public,
            "PRIVATE" => mode = LinkMode::Private,
            "INTERFACE" => mode = LinkMode::Interface,
            _ => out.push((mode, item.clone())),
        }
    }
    out
}
/// Optimized/debug-only link items (`target_link_libraries_optimized`).
pub fn config_link_items(libs: &[String], optimized: bool) -> Vec<String> {
    let kw = if optimized { "optimized" } else { "debug" };
    libs.iter().flat_map(|l| [kw.to_string(), l.clone()]).collect()
}
/// Dependency-warning decision (`set_and_warn_dependency` family).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DependencyWarning {
    None,
    /// Setting forced because the dependency is missing/incompatible.
    Forced { setting: String, value: String, reason: &'static str },
}
pub fn warn_dependency(dependency_found: bool, setting: &str, value: &str,
                       incompatible: bool) -> DependencyWarning {
    if incompatible {
        DependencyWarning::Forced { setting: setting.into(), value: value.into(),
            reason: "incompatible" }
    } else if !dependency_found {
        DependencyWarning::Forced { setting: setting.into(), value: value.into(),
            reason: "not found" }
    } else {
        DependencyWarning::None
    }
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
