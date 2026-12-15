//! Conversion of upstream Blender build file `build_files/build_environment/cmake/options.cmake`.
//!
//! Declares 1 include(s).
//! Build-system logic as data plus decision functions over stand-ins:
//! assignments and other commands are recorded in the tables below;
//! CMake execution itself is recorded as actions, not performed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/build_environment/cmake/options.cmake";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 327;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: cmake_host_system_information value production recorded as actions, not evaluated; file value production recorded as actions, not evaluated";

use std::collections::{BTreeMap, BTreeSet};
/// Stand-in CMake variable environment (`ENV:NAME` = `$ENV{NAME}`,
/// `TARGET:name`/`COMMAND:name` mark defined targets/commands).
pub type Env = BTreeMap<String, String>;
/// One assignment, in source order: `value` template (list items
/// space-joined), `mode` set/append/prepend/concat/concat_prepend/
/// option/unset, `condition` (empty = unconditional), `scope`
/// (empty = top level, else `function:name`), `cache` type if used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Assignment { pub name: &'static str, pub value: &'static str, pub mode: &'static str,
    pub condition: &'static str, pub scope: &'static str, pub cache: &'static str }
/// A non-assignment command recorded as an action, not executed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Action { pub command: &'static str, pub subject: &'static str,
    pub arguments: &'static [&'static str], pub condition: &'static str, pub scope: &'static str }
/// Expand `${VAR}`, nested `${${VAR}}`, `$ENV{VAR}`; unknown = empty.
pub fn expand(template: &str, env: &Env) -> String {
    let (b, mut out, mut i) = (template.as_bytes(), String::new(), 0);
    while i < b.len() {
        let env_ref = template[i..].starts_with("$ENV{");
        if env_ref || template[i..].starts_with("${") {
            let open = i + if env_ref { 5 } else { 2 };
            let (mut depth, mut j) = (1usize, open);
            while j < b.len() && depth > 0 {
                if template[j..].starts_with("${") { depth += 1; j += 2; continue; }
                if b[j] == b'}' { depth -= 1; if depth == 0 { break; } }
                j += 1;
            }
            if depth == 0 {
                let inner = expand(&template[open..j], env);
                let key = if env_ref { format!("ENV:{inner}") } else { inner };
                if let Some(v) = env.get(&key) { out.push_str(v); }
                i = j + 1; continue;
            }
        }
        let len = template[i..].chars().next().map_or(1, |c| c.len_utf8());
        out.push_str(&template[i..i + len]); i += len;
    }
    out
}
/// CMake truthiness of an already-expanded value.
pub fn truthy(value: &str) -> bool {
    let v = value.trim(); if v.is_empty() { return false; }
    let up = v.to_ascii_uppercase();
    if matches!(up.as_str(), "0"|"OFF"|"NO"|"FALSE"|"N"|"IGNORE"|"NOTFOUND") || up.ends_with("-NOTFOUND") { return false; }
    v.parse::<f64>().map_or(true, |n| n != 0.0)
}
fn tokenize(cond: &str) -> Vec<String> {
    let (cs, mut toks, mut i): (Vec<char>, Vec<String>, usize) = (cond.chars().collect(), Vec::new(), 0);
    while i < cs.len() {
        let c = cs[i];
        if c.is_whitespace() { i += 1; continue; }
        if c == '(' || c == ')' { toks.push(c.to_string()); i += 1; continue; }
        if c == '"' { let mut s = String::new(); i += 1;
            while i < cs.len() && cs[i] != '"' { s.push(cs[i]); i += 1; }
            i += 1; toks.push(format!("\"{s}\"")); continue; }
        let (mut s, mut depth) = (String::new(), 0i32);
        while i < cs.len() { let c = cs[i];
            if depth == 0 && (c.is_whitespace() || c == '(' || c == ')') { break; }
            if c == '{' { depth += 1; } else if c == '}' { depth -= 1; }
            s.push(c); i += 1; }
        toks.push(s);
    }
    toks
}
struct Parser<'a> { toks: Vec<String>, pos: usize, env: &'a Env, paths: &'a BTreeSet<String> }
impl Parser<'_> {
    fn peek(&self) -> Option<&str> { self.toks.get(self.pos).map(String::as_str) }
    fn next(&mut self) -> Option<String> { let t = self.toks.get(self.pos).cloned(); if t.is_some() { self.pos += 1; } t }
    fn resolve(&self, tok: &str) -> String {
        if let Some(q) = tok.strip_prefix('"').and_then(|s| s.strip_suffix('"')) { return expand(q, self.env); }
        let e = expand(tok, self.env); if e != tok { return e; }
        self.env.get(tok).cloned().unwrap_or_else(|| tok.to_string())
    }
    fn or(&mut self) -> bool { let mut v = self.and(); while self.peek() == Some("OR") { self.next(); let r = self.and(); v = v || r; } v }
    fn and(&mut self) -> bool { let mut v = self.unary(); while self.peek() == Some("AND") { self.next(); let r = self.unary(); v = v && r; } v }
    fn unary(&mut self) -> bool { if self.peek() == Some("NOT") { self.next(); !self.unary() } else { self.primary() } }
    fn primary(&mut self) -> bool {
        match self.next() {
            None => false,
            Some(t) if t == "(" => { let v = self.or(); if self.peek() == Some(")") { self.next(); } v }
            Some(t) if t == "DEFINED" => match self.next() {
                Some(name) => {
                    if let Some(e) = name.strip_prefix("ENV{").and_then(|s| s.strip_suffix('}')) { self.env.contains_key(&format!("ENV:{e}")) }
                    else if let Some(c) = name.strip_prefix("CACHE{").and_then(|s| s.strip_suffix('}')) { self.env.contains_key(c) }
                    else { self.env.contains_key(&expand(&name, self.env)) }
                }
                None => false,
            },
            Some(t) if matches!(t.as_str(), "EXISTS"|"IS_DIRECTORY"|"IS_SYMLINK"|"IS_ABSOLUTE"|"IS_NEWER_THAN") => {
                let p = self.next().map(|p| self.resolve(&p)).unwrap_or_default();
                if t == "IS_NEWER_THAN" { let _ = self.next(); }
                if t == "IS_ABSOLUTE" { p.starts_with('/') || p.contains(":/") } else { self.paths.contains(&p) }
            }
            Some(t) if matches!(t.as_str(), "TARGET"|"COMMAND"|"POLICY"|"TEST") =>
                self.next().map_or(false, |n| self.env.contains_key(&format!("{t}:{n}"))),
            Some(lhs) => {
                if let Some(op) = self.peek().map(str::to_string) {
                    if is_comparison(&op) { self.next(); let rhs = self.next().unwrap_or_default();
                        return compare(&op, &self.resolve(&lhs), &self.resolve(&rhs), &rhs, self.env); }
                }
                if lhs.starts_with('"') || lhs.contains("${") { truthy(&self.resolve(&lhs)) }
                else if let Some(v) = self.env.get(&lhs) { truthy(v) }
                else { matches!(lhs.to_ascii_uppercase().as_str(), "ON"|"YES"|"TRUE"|"Y") || lhs.parse::<f64>().map_or(false, |n| n != 0.0) }
            }
        }
    }
}
fn is_comparison(op: &str) -> bool { matches!(op, "STREQUAL"|"STRLESS"|"STRGREATER"|"STRLESS_EQUAL"|"STRGREATER_EQUAL"
    |"EQUAL"|"LESS"|"GREATER"|"LESS_EQUAL"|"GREATER_EQUAL"|"MATCHES"|"IN_LIST"|"VERSION_EQUAL"|"VERSION_LESS"
    |"VERSION_GREATER"|"VERSION_LESS_EQUAL"|"VERSION_GREATER_EQUAL"|"PATH_EQUAL") }
fn compare(op: &str, lhs: &str, rhs: &str, rhs_raw: &str, env: &Env) -> bool {
    use std::cmp::Ordering::*;
    if op == "IN_LIST" { return env.get(rhs_raw).map_or(false, |l| l.split([';', ' ']).any(|i| i == lhs)); }
    if op == "MATCHES" { return matches_simple(lhs, rhs); }
    let ord = if op.starts_with("VERSION_") { compare_versions(lhs, rhs) }
        else if op.starts_with("STR") || op == "PATH_EQUAL" { lhs.cmp(rhs) }
        else { match (lhs.parse::<f64>(), rhs.parse::<f64>()) {
            (Ok(a), Ok(b)) => a.partial_cmp(&b).unwrap_or(Equal), _ => lhs.cmp(rhs) } };
    match op { "STREQUAL"|"PATH_EQUAL"|"EQUAL"|"VERSION_EQUAL" => ord == Equal,
        "STRLESS"|"LESS"|"VERSION_LESS" => ord == Less,
        "STRGREATER"|"GREATER"|"VERSION_GREATER" => ord == Greater,
        "STRLESS_EQUAL"|"LESS_EQUAL"|"VERSION_LESS_EQUAL" => ord != Greater,
        _ => ord != Less }
}
/// Dotted-version comparison over numeric components.
pub fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering {
    let (pa, pb): (Vec<&str>, Vec<&str>) = (a.split(['.', '-', '_']).collect(), b.split(['.', '-', '_']).collect());
    for i in 0..pa.len().max(pb.len()) {
        let x = pa.get(i).and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
        let y = pb.get(i).and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
        if x != y { return x.cmp(&y); }
    }
    std::cmp::Ordering::Equal
}
/// Simplified `MATCHES`: `^`/`$` anchors and `.*` wildcards only.
fn matches_simple(text: &str, pattern: &str) -> bool {
    let (a_start, a_end) = (pattern.starts_with('^'), pattern.ends_with('$'));
    let core = pattern.trim_start_matches('^').trim_end_matches('$');
    let mut pos = 0usize;
    for (idx, part) in core.split(".*").enumerate() {
        if part.is_empty() { continue; }
        match text[pos..].find(part) {
            Some(f) => { if idx == 0 && a_start && f != 0 { return false; } pos += f + part.len(); }
            None => return false,
        }
    }
    !a_end || pos == text.len() || core.ends_with(".*")
}
/// Evaluate a recorded condition; empty holds, `FOREACH` guards never
/// hold at top level (loop bodies are recorded, not unrolled).
pub fn condition_holds(condition: &str, env: &Env, existing_paths: &BTreeSet<String>) -> bool {
    let cond = condition.trim();
    if cond.is_empty() { return true; }
    if cond.contains("FOREACH ") { return false; }
    Parser { toks: tokenize(cond), pos: 0, env, paths: existing_paths }.or()
}
/// Apply top-level assignments in source order over `initial`.
pub fn resolved_assignments(initial: &Env, existing_paths: &BTreeSet<String>) -> Env {
    let mut env = initial.clone();
    for a in ASSIGNMENTS {
        if !a.scope.is_empty() || !condition_holds(a.condition, &env, existing_paths) { continue; }
        let name = expand(a.name, &env);
        match a.mode {
            "unset" => { env.remove(&name); }
            "option" => { if !env.contains_key(&name) { let v = expand(a.value, &env); env.insert(name, v); } }
            "append"|"prepend"|"concat"|"concat_prepend" => {
                let (value, old) = (expand(a.value, &env), env.get(&name).cloned().unwrap_or_default());
                let joined = match a.mode {
                    "append" if !old.is_empty() && !value.is_empty() => format!("{old} {value}"),
                    "prepend" if !old.is_empty() && !value.is_empty() => format!("{value} {old}"),
                    "concat" => format!("{old}{value}"), "concat_prepend" => format!("{value}{old}"),
                    _ if old.is_empty() => value, _ => old };
                env.insert(name, joined);
            }
            _ => { let v = expand(a.value, &env); env.insert(name, v); }
        }
    }
    env
}
/// Recorded top-level actions whose condition holds in `env`.
pub fn active_actions<'a>(env: &Env, existing_paths: &BTreeSet<String>) -> Vec<&'a Action> {
    ACTIONS.iter().filter(|a| a.scope.is_empty() && condition_holds(a.condition, env, existing_paths)).collect()
}


/// `include(...)` subjects active in `env`, in source order.
pub fn active_includes(env: &Env, existing_paths: &BTreeSet<String>) -> Vec<&'static str> {
    active_actions(env, existing_paths).iter().filter(|a| a.command == "include").map(|a| a.subject).collect()
}

/// Every variable assignment in the original, in source order.
pub const ASSIGNMENTS: &[Assignment] = &[
    Assignment { name: "ENABLE_MSYS2", value: "ON", mode: "option", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "MSYS2_USE_UPSTREAM_PACKAGES", value: "OFF", mode: "option", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "FORCE_CHECK_HASH", value: "OFF", mode: "option", condition: "", scope: "", cache: "" },
    Assignment { name: "MAKE_THREADS", value: "${NUM_CORES}", mode: "set", condition: "", scope: "", cache: "STRING" },
    Assignment { name: "PYTHON_MAKE_THREADS", value: "1", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "PYTHON_MAKE_THREADS", value: "${MAKE_THREADS}", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "BUILD_MODE", value: "Release", mode: "set", condition: "(NOT BUILD_MODE)", scope: "", cache: "" },
    Assignment { name: "LIBDIR", value: "${CMAKE_CURRENT_BINARY_DIR}/Debug", mode: "set", condition: "(BUILD_MODE STREQUAL Debug)", scope: "", cache: "" },
    Assignment { name: "MESON_BUILD_TYPE", value: "-Dbuildtype=debug", mode: "set", condition: "(BUILD_MODE STREQUAL Debug)", scope: "", cache: "" },
    Assignment { name: "LIBDIR", value: "${CMAKE_CURRENT_BINARY_DIR}/Release", mode: "set", condition: "(NOT (BUILD_MODE STREQUAL Debug))", scope: "", cache: "" },
    Assignment { name: "MESON_BUILD_TYPE", value: "-Dbuildtype=release", mode: "set", condition: "(NOT (BUILD_MODE STREQUAL Debug))", scope: "", cache: "" },
    Assignment { name: "DOWNLOAD_DIR", value: "${CMAKE_CURRENT_BINARY_DIR}/downloads", mode: "set", condition: "", scope: "", cache: "STRING" },
    Assignment { name: "PACKAGE_DIR", value: "${CMAKE_CURRENT_BINARY_DIR}/packages", mode: "set", condition: "", scope: "", cache: "PATH" },
    Assignment { name: "PACKAGE_USE_UPSTREAM_SOURCES", value: "ON", mode: "option", condition: "", scope: "", cache: "" },
    Assignment { name: "PACKAGE_DOWNLOAD_ONLY", value: "OFF", mode: "option", condition: "", scope: "", cache: "" },
    Assignment { name: "WITH_STRICT_BUILD_OPTIONS", value: "OFF", mode: "option", condition: "", scope: "", cache: "" },
    Assignment { name: "PATCH_DIR", value: "${CMAKE_CURRENT_SOURCE_DIR}/patches", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BUILD_DIR", value: "${CMAKE_CURRENT_BINARY_DIR}/build", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BLENDER_PLATFORM_ARM", value: "ON", mode: "set", condition: "(WIN32) AND (CMAKE_SYSTEM_PROCESSOR STREQUAL ARM64)", scope: "", cache: "" },
    Assignment { name: "BLENDER_PLATFORM_WINDOWS_ARM", value: "ON", mode: "set", condition: "(WIN32) AND (CMAKE_SYSTEM_PROCESSOR STREQUAL ARM64)", scope: "", cache: "" },
    Assignment { name: "PATCH_CMD", value: "${DOWNLOAD_DIR}/msys2/msys64/usr/bin/patch.exe", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "LIBEXT", value: ".lib", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "SHAREDLIBEXT", value: ".lib", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "LIBPREFIX", value: "", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "MESON", value: "${LIBDIR}/python/Scripts/meson", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "COMMON_DEFINES", value: "/DPSAPI_VERSION=2 /DTINYFORMAT_ALLOW_WCHAR_STRINGS", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "COMMON_MSVC_FLAGS", value: "/Wv:18", mode: "set", condition: "(WIN32) AND (MSVC_VERSION GREATER 1909)", scope: "", cache: "" },
    Assignment { name: "COMMON_MSVC_FLAGS", value: " /bigobj /experimental:deterministic /utf-8", mode: "concat", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "COMMON_MSVC_FLAGS", value: " /arch:SSE4.2", mode: "concat", condition: "(WIN32) AND (NOT BLENDER_PLATFORM_WINDOWS_ARM)", scope: "", cache: "" },
    Assignment { name: "COMMON_MSVC_FLAGS", value: " /cgthreads1 ", mode: "concat", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "BLENDER_CMAKE_C_FLAGS_DEBUG", value: "/MDd ${COMMON_MSVC_FLAGS} /O2 /Ob2 /D_DEBUG /DPSAPI_VERSION=2 /DTINYFORMAT_ALLOW_WCHAR_STRINGS", mode: "set", condition: "(WIN32) AND (WITH_OPTIMIZED_DEBUG)", scope: "", cache: "" },
    Assignment { name: "BLENDER_CMAKE_C_FLAGS_DEBUG", value: "/MDd ${COMMON_MSVC_FLAGS} /Zi /Ob0 /Od /RTC1 /D_DEBUG /DPSAPI_VERSION=2 /DTINYFORMAT_ALLOW_WCHAR_STRINGS", mode: "set", condition: "(WIN32) AND (NOT (WITH_OPTIMIZED_DEBUG))", scope: "", cache: "" },
    Assignment { name: "BLENDER_CMAKE_C_FLAGS_MINSIZEREL", value: "/MD ${COMMON_MSVC_FLAGS} /O1 /Ob1 /D NDEBUG /DPSAPI_VERSION=2 /DTINYFORMAT_ALLOW_WCHAR_STRINGS", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "BLENDER_CMAKE_C_FLAGS_RELEASE", value: "/MD ${COMMON_MSVC_FLAGS} /O2 /Ob2 /DNDEBUG /DPSAPI_VERSION=2 /DTINYFORMAT_ALLOW_WCHAR_STRINGS", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "BLENDER_CMAKE_C_FLAGS_RELWITHDEBINFO", value: "/MD ${COMMON_MSVC_FLAGS} /Zi /O2 /Ob1 /D NDEBUG /DPSAPI_VERSION=2 /DTINYFORMAT_ALLOW_WCHAR_STRINGS", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "BLENDER_CMAKE_CXX_FLAGS_DEBUG", value: "/MDd ${COMMON_MSVC_FLAGS} /D_SILENCE_ALL_CXX17_DEPRECATION_WARNINGS /O2 /Ob2 /D_DEBUG /D PLATFORM_WINDOWS /DPSAPI_VERSION=2 /DTINYFORMAT_ALLOW_WCHAR_STRINGS", mode: "set", condition: "(WIN32) AND (WITH_OPTIMIZED_DEBUG)", scope: "", cache: "" },
    Assignment { name: "BLENDER_CMAKE_CXX_FLAGS_DEBUG", value: "/D_DEBUG /D PLATFORM_WINDOWS /D_SILENCE_ALL_CXX17_DEPRECATION_WARNINGS /MTd  ${COMMON_MSVC_FLAGS} /Zi /Ob0 /Od /RTC1 /DPSAPI_VERSION=2 /DTINYFORMAT_ALLOW_WCHAR_STRINGS", mode: "set", condition: "(WIN32) AND (NOT (WITH_OPTIMIZED_DEBUG))", scope: "", cache: "" },
    Assignment { name: "BLENDER_CMAKE_CXX_FLAGS_MINSIZEREL", value: "/MD ${COMMON_MSVC_FLAGS} /D_SILENCE_ALL_CXX17_DEPRECATION_WARNINGS /O1 /Ob1 /D NDEBUG  /D PLATFORM_WINDOWS /DPSAPI_VERSION=2 /DTINYFORMAT_ALLOW_WCHAR_STRINGS", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "BLENDER_CMAKE_CXX_FLAGS_RELEASE", value: "/MD ${COMMON_MSVC_FLAGS} /D_SILENCE_ALL_CXX17_DEPRECATION_WARNINGS /O2 /Ob2 /D NDEBUG /D PLATFORM_WINDOWS /DPSAPI_VERSION=2 /DTINYFORMAT_ALLOW_WCHAR_STRINGS", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "BLENDER_CMAKE_CXX_FLAGS_RELWITHDEBINFO", value: "/MD ${COMMON_MSVC_FLAGS} /D_SILENCE_ALL_CXX17_DEPRECATION_WARNINGS /Zi /O2 /Ob1 /D NDEBUG /D PLATFORM_WINDOWS /DPSAPI_VERSION=2 /DTINYFORMAT_ALLOW_WCHAR_STRINGS", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "COMMON_CLANG_FLAGS", value: "-D_DLL -D_MT", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "BLENDER_CLANG_CMAKE_C_FLAGS_DEBUG", value: "${COMMON_CLANG_FLAGS} -Xclang --dependent-lib=msvcrtd -O2 -D_DEBUG -DPSAPI_VERSION=2 -DTINYFORMAT_ALLOW_WCHAR_STRINGS", mode: "set", condition: "(WIN32) AND (WITH_OPTIMIZED_DEBUG)", scope: "", cache: "" },
    Assignment { name: "BLENDER_CLANG_CMAKE_C_FLAGS_DEBUG", value: "${COMMON_CLANG_FLAGS} -Xclang --dependent-lib=msvcrtd -g -D_DEBUG -DPSAPI_VERSION=2 -DTINYFORMAT_ALLOW_WCHAR_STRINGS", mode: "set", condition: "(WIN32) AND (NOT (WITH_OPTIMIZED_DEBUG))", scope: "", cache: "" },
    Assignment { name: "BLENDER_CLANG_CMAKE_C_FLAGS_MINSIZEREL", value: "${COMMON_CLANG_FLAGS} -Xclang --dependent-lib=msvcrt -Os -DNDEBUG -DPSAPI_VERSION=2 -DTINYFORMAT_ALLOW_WCHAR_STRINGS", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "BLENDER_CLANG_CMAKE_C_FLAGS_RELEASE", value: "${COMMON_CLANG_FLAGS}  -Xclang --dependent-lib=msvcrt -O2 -DNDEBUG -DPSAPI_VERSION=2 -DTINYFORMAT_ALLOW_WCHAR_STRINGS", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "BLENDER_CLANG_CMAKE_C_FLAGS_RELWITHDEBINFO", value: "${COMMON_CLANG_FLAGS} -Xclang --dependent-lib=msvcrt -g -O2 -DNDEBUG -DPSAPI_VERSION=2 -DTINYFORMAT_ALLOW_WCHAR_STRINGS", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "BLENDER_CLANG_CMAKE_CXX_FLAGS_DEBUG", value: "${COMMON_CLANG_FLAGS} -Xclang --dependent-lib=msvcrtd -D_SILENCE_ALL_CXX17_DEPRECATION_WARNINGS -O2 -D_DEBUG -DPLATFORM_WINDOWS -DPSAPI_VERSION=2 -DTINYFORMAT_ALLOW_WCHAR_STRINGS", mode: "set", condition: "(WIN32) AND (WITH_OPTIMIZED_DEBUG)", scope: "", cache: "" },
    Assignment { name: "BLENDER_CLANG_CMAKE_CXX_FLAGS_DEBUG", value: "${COMMON_CLANG_FLAGS} -Xclang --dependent-lib=msvcrtd -D_DEBUG -DPLATFORM_WINDOWS -D_SILENCE_ALL_CXX17_DEPRECATION_WARNINGS -g -DPSAPI_VERSION=2 -DTINYFORMAT_ALLOW_WCHAR_STRINGS", mode: "set", condition: "(WIN32) AND (NOT (WITH_OPTIMIZED_DEBUG))", scope: "", cache: "" },
    Assignment { name: "BLENDER_CLANG_CMAKE_CXX_FLAGS_MINSIZEREL", value: "${COMMON_CLANG_FLAGS} -Xclang --dependent-lib=msvcrt -D_SILENCE_ALL_CXX17_DEPRECATION_WARNINGS -O2 -DNDEBUG  -DPLATFORM_WINDOWS -DPSAPI_VERSION=2 -DTINYFORMAT_ALLOW_WCHAR_STRINGS", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "BLENDER_CLANG_CMAKE_CXX_FLAGS_RELEASE", value: "${COMMON_CLANG_FLAGS} -Xclang --dependent-lib=msvcrt -D_SILENCE_ALL_CXX17_DEPRECATION_WARNINGS -O2 -DNDEBUG -DPLATFORM_WINDOWS -DPSAPI_VERSION=2 -DTINYFORMAT_ALLOW_WCHAR_STRINGS", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "BLENDER_CLANG_CMAKE_CXX_FLAGS_RELWITHDEBINFO", value: "${COMMON_CLANG_FLAGS} -Xclang --dependent-lib=msvcrt -D_SILENCE_ALL_CXX17_DEPRECATION_WARNINGS -g -O2 -DNDEBUG -DPLATFORM_WINDOWS -DPSAPI_VERSION=2 -DTINYFORMAT_ALLOW_WCHAR_STRINGS", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "DEFAULT_CLANG_CMAKE_FLAGS", value: "-DCMAKE_BUILD_TYPE=${BUILD_MODE} -DCMAKE_C_FLAGS_DEBUG=${BLENDER_CLANG_CMAKE_C_FLAGS_DEBUG} -DCMAKE_C_FLAGS_MINSIZEREL=${BLENDER_CLANG_CMAKE_C_FLAGS_MINSIZEREL} -DCMAKE_C_FLAGS_RELEASE=${BLENDER_CLANG_CMAKE_C_FLAGS_RELEASE} -DCMAKE_C_FLAGS_RELWITHDEBINFO=${BLENDER_CLANG_CMAKE_C_FLAGS_RELWITHDEBINFO} -DCMAKE_CXX_FLAGS_DEBUG=${BLENDER_CLANG_CMAKE_CXX_FLAGS_DEBUG} -DCMAKE_CXX_FLAGS_MINSIZEREL=${BLENDER_CLANG_CMAKE_CXX_FLAGS_MINSIZEREL} -DCMAKE_CXX_FLAGS_RELEASE=${BLENDER_CLANG_CMAKE_CXX_FLAGS_RELEASE} -DCMAKE_CXX_FLAGS_RELWITHDEBINFO=${BLENDER_CLANG_CMAKE_CXX_FLAGS_RELWITHDEBINFO} -DCMAKE_CXX_STANDARD=20", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "PLATFORM_FLAGS", value: "", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "PLATFORM_CMAKE_FLAGS", value: "-DCMAKE_C_COMPILER=${CMAKE_C_COMPILER} -DCMAKE_CXX_COMPILER=${CMAKE_CXX_COMPILER} -DCMAKE_AR=${CMAKE_AR} -DCMAKE_LINKER=${CMAKE_LINKER} -DCMAKE_MT=${CMAKE_MT} -DCMAKE_RC_COMPILER=${CMAKE_RC_COMPILER}", mode: "set", condition: "(WIN32) AND (BLENDER_PLATFORM_ARM)", scope: "", cache: "" },
    Assignment { name: "PLATFORM_CMAKE_FLAGS", value: "", mode: "set", condition: "(WIN32) AND (NOT (BLENDER_PLATFORM_ARM))", scope: "", cache: "" },
    Assignment { name: "MINGW_PATH", value: "${DOWNLOAD_DIR}/msys2/msys64/", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "MINGW_SHELL", value: "ming64sh.cmd", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "PERL_SHELL", value: "${DOWNLOAD_DIR}/perl/portableshell.bat", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "MINGW_HOST", value: "x86_64-w64-mingw32", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "MINGW_CFLAGS", value: "", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "MINGW_LDFLAGS", value: "", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "CONFIGURE_ENV_MSVC", value: "cd ${MINGW_PATH} && call ${PERL_SHELL} && call ${MINGW_SHELL} && set path && set CFLAGS= && set LDFLAGS=", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "CONFIGURE_ENV", value: "cd ${MINGW_PATH} && call ${PERL_SHELL} && call ${MINGW_SHELL} && set path && set CC=cl && set CXX=cl && set CFLAGS=${MINGW_CFLAGS} && set LDFLAGS=${MINGW_LDFLAGS}", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "CONFIGURE_ENV_NO_PERL", value: "cd ${MINGW_PATH} && call ${MINGW_SHELL} && set path && set CC=cl && set CXX=cl && set LD=link && set CFLAGS=${MINGW_CFLAGS} && set LDFLAGS=${MINGW_LDFLAGS}", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "CONFIGURE_ENV_CLANG_CL_NO_PERL", value: "cd ${MINGW_PATH} && call ${MINGW_SHELL} && set path && set CC=${LIBDIR}/llvm/bin/clang-cl.exe && set CXX=${LIBDIR}/llvm/bin/clang-cl.exe && set RANLIB=${LIBDIR}/llvm/bin/llvm-ranlib.exe && set RC=${LIBDIR}/llvm/bin/llvm-rc.exe && set AR=${LIBDIR}/llvm/bin/llvm-ar.exe && set CFLAGS=${MINGW_CFLAGS} && set LDFLAGS=${MINGW_LDFLAGS}", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "CONFIGURE_COMMAND", value: "sh ./configure", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "CONFIGURE_COMMAND_NO_TARGET", value: "${CONFIGURE_COMMAND}", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "PATCH_CMD", value: "patch", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "LIBEXT", value: ".a", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "LIBPREFIX", value: "lib", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "MESON", value: "${LIBDIR}/python/bin/meson", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "SHAREDLIBEXT", value: ".dylib", mode: "set", condition: "(NOT (WIN32)) AND (APPLE)", scope: "", cache: "" },
    Assignment { name: "BLENDER_PLATFORM_ARM", value: "ON", mode: "set", condition: "(NOT (WIN32)) AND (APPLE) AND (${CMAKE_OSX_ARCHITECTURES} STREQUAL arm64)", scope: "", cache: "" },
    Assignment { name: "PLATFORM_CFLAGS", value: "-isysroot ${CMAKE_OSX_SYSROOT} -mmacosx-version-min=${CMAKE_OSX_DEPLOYMENT_TARGET} -arch ${CMAKE_OSX_ARCHITECTURES}", mode: "set", condition: "(NOT (WIN32)) AND (APPLE)", scope: "", cache: "" },
    Assignment { name: "PLATFORM_CXXFLAGS", value: "-isysroot ${CMAKE_OSX_SYSROOT} -mmacosx-version-min=${CMAKE_OSX_DEPLOYMENT_TARGET} -std=c++20 -stdlib=libc++ -arch ${CMAKE_OSX_ARCHITECTURES}", mode: "set", condition: "(NOT (WIN32)) AND (APPLE)", scope: "", cache: "" },
    Assignment { name: "PLATFORM_LDFLAGS", value: "-isysroot ${CMAKE_OSX_SYSROOT} -mmacosx-version-min=${CMAKE_OSX_DEPLOYMENT_TARGET} -arch ${CMAKE_OSX_ARCHITECTURES} -headerpad_max_install_names", mode: "set", condition: "(NOT (WIN32)) AND (APPLE)", scope: "", cache: "" },
    Assignment { name: "PLATFORM_BUILD_TARGET", value: "--build=x86_64-apple-darwin19.0.0", mode: "set", condition: "(NOT (WIN32)) AND (APPLE) AND (${CMAKE_OSX_ARCHITECTURES} STREQUAL x86_64)", scope: "", cache: "" },
    Assignment { name: "PLATFORM_BUILD_TARGET", value: "--build=aarch64-apple-darwin20.0.0", mode: "set", condition: "(NOT (WIN32)) AND (APPLE) AND (NOT (${CMAKE_OSX_ARCHITECTURES} STREQUAL x86_64))", scope: "", cache: "" },
    Assignment { name: "PLATFORM_CMAKE_FLAGS", value: "-DCMAKE_OSX_ARCHITECTURES:STRING=${CMAKE_OSX_ARCHITECTURES} -DCMAKE_OSX_DEPLOYMENT_TARGET:STRING=${CMAKE_OSX_DEPLOYMENT_TARGET} -DCMAKE_OSX_SYSROOT:PATH=${CMAKE_OSX_SYSROOT}", mode: "set", condition: "(NOT (WIN32)) AND (APPLE)", scope: "", cache: "" },
    Assignment { name: "SHAREDLIBEXT", value: ".so", mode: "set", condition: "(NOT (WIN32)) AND (NOT (APPLE))", scope: "", cache: "" },
    Assignment { name: "BLENDER_PLATFORM_ARM", value: "ON", mode: "set", condition: "(NOT (WIN32)) AND (NOT (APPLE)) AND (${CMAKE_SYSTEM_PROCESSOR} STREQUAL aarch64)", scope: "", cache: "" },
    Assignment { name: "PLATFORM_CFLAGS", value: "-fPIC", mode: "set", condition: "(NOT (WIN32)) AND (NOT (APPLE))", scope: "", cache: "" },
    Assignment { name: "PLATFORM_CXXFLAGS", value: "-std=c++20 -fPIC", mode: "set", condition: "(NOT (WIN32)) AND (NOT (APPLE))", scope: "", cache: "" },
    Assignment { name: "PLATFORM_LDFLAGS", value: "", mode: "set", condition: "(NOT (WIN32)) AND (NOT (APPLE))", scope: "", cache: "" },
    Assignment { name: "PLATFORM_BUILD_TARGET", value: "", mode: "set", condition: "(NOT (WIN32)) AND (NOT (APPLE))", scope: "", cache: "" },
    Assignment { name: "PLATFORM_CMAKE_FLAGS", value: "-DCMAKE_INSTALL_LIBDIR=lib", mode: "set", condition: "(NOT (WIN32)) AND (NOT (APPLE))", scope: "", cache: "" },
    Assignment { name: "PLATFORM_CFLAGS", value: "${PLATFORM_CFLAGS} -march=armv8.2-a+dotprod+fp16+lse", mode: "set", condition: "(NOT (WIN32)) AND (NOT (APPLE)) AND (BLENDER_PLATFORM_ARM)", scope: "", cache: "" },
    Assignment { name: "PLATFORM_CXXFLAGS", value: "${PLATFORM_CXXFLAGS} -fPIC -march=armv8.2-a+dotprod+fp16+lse", mode: "set", condition: "(NOT (WIN32)) AND (NOT (APPLE)) AND (BLENDER_PLATFORM_ARM)", scope: "", cache: "" },
    Assignment { name: "BLENDER_CMAKE_C_FLAGS_DEBUG", value: "-O2 -DNDEBUG ${PLATFORM_CFLAGS}", mode: "set", condition: "(NOT (WIN32)) AND (WITH_OPTIMIZED_DEBUG)", scope: "", cache: "" },
    Assignment { name: "BLENDER_CMAKE_C_FLAGS_DEBUG", value: "-g ${PLATFORM_CFLAGS}", mode: "set", condition: "(NOT (WIN32)) AND (NOT (WITH_OPTIMIZED_DEBUG))", scope: "", cache: "" },
    Assignment { name: "BLENDER_CMAKE_C_FLAGS_MINSIZEREL", value: "-Os -DNDEBUG ${PLATFORM_CFLAGS}", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "BLENDER_CMAKE_C_FLAGS_RELEASE", value: "-O2 -DNDEBUG ${PLATFORM_CFLAGS}", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "BLENDER_CMAKE_C_FLAGS_RELWITHDEBINFO", value: "-O2 -g -DNDEBUG ${PLATFORM_CFLAGS}", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "BLENDER_CMAKE_CXX_FLAGS_DEBUG", value: "-O2 -DNDEBUG ${PLATFORM_CXXFLAGS}", mode: "set", condition: "(NOT (WIN32)) AND (WITH_OPTIMIZED_DEBUG)", scope: "", cache: "" },
    Assignment { name: "BLENDER_CMAKE_CXX_FLAGS_DEBUG", value: "-g ${PLATFORM_CXXFLAGS}", mode: "set", condition: "(NOT (WIN32)) AND (NOT (WITH_OPTIMIZED_DEBUG))", scope: "", cache: "" },
    Assignment { name: "BLENDER_CMAKE_CXX_FLAGS_MINSIZEREL", value: "-Os -DNDEBUG ${PLATFORM_CXXFLAGS}", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "BLENDER_CMAKE_CXX_FLAGS_RELEASE", value: "-O2 -DNDEBUG ${PLATFORM_CXXFLAGS}", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "BLENDER_CMAKE_CXX_FLAGS_RELWITHDEBINFO", value: "-O2 -g -DNDEBUG ${PLATFORM_CXXFLAGS}", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "CONFIGURE_ENV", value: "export MACOSX_DEPLOYMENT_TARGET=${CMAKE_OSX_DEPLOYMENT_TARGET} && export MACOSX_SDK_VERSION=${CMAKE_OSX_DEPLOYMENT_TARGET} && export CFLAGS=${PLATFORM_CFLAGS} && export CXXFLAGS=${PLATFORM_CXXFLAGS} && export LDFLAGS=${PLATFORM_LDFLAGS}", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "CONFIGURE_ENV_NO_PERL", value: "${CONFIGURE_ENV}", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "CONFIGURE_COMMAND", value: "./configure ${PLATFORM_BUILD_TARGET}", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "CONFIGURE_COMMAND_NO_TARGET", value: "./configure", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "DEFAULT_CMAKE_FLAGS", value: "-DCMAKE_BUILD_TYPE=${BUILD_MODE} -DCMAKE_C_FLAGS_DEBUG=${BLENDER_CMAKE_C_FLAGS_DEBUG} -DCMAKE_C_FLAGS_MINSIZEREL=${BLENDER_CMAKE_C_FLAGS_MINSIZEREL} -DCMAKE_C_FLAGS_RELEASE=${BLENDER_CMAKE_C_FLAGS_RELEASE} -DCMAKE_C_FLAGS_RELWITHDEBINFO=${BLENDER_CMAKE_C_FLAGS_RELWITHDEBINFO} -DCMAKE_CXX_FLAGS_DEBUG=${BLENDER_CMAKE_CXX_FLAGS_DEBUG} -DCMAKE_CXX_FLAGS_MINSIZEREL=${BLENDER_CMAKE_CXX_FLAGS_MINSIZEREL} -DCMAKE_CXX_FLAGS_RELEASE=${BLENDER_CMAKE_CXX_FLAGS_RELEASE} -DCMAKE_CXX_FLAGS_RELWITHDEBINFO=${BLENDER_CMAKE_CXX_FLAGS_RELWITHDEBINFO} -DCMAKE_CXX_STANDARD=20 ${PLATFORM_CMAKE_FLAGS}", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZLIB_LIBRARY", value: "zlibstaticd${LIBEXT}", mode: "set", condition: "(WIN32) AND (BUILD_MODE STREQUAL Debug)", scope: "", cache: "" },
    Assignment { name: "ZLIB_LIBRARY", value: "zlibstatic${LIBEXT}", mode: "set", condition: "(WIN32) AND (NOT (BUILD_MODE STREQUAL Debug))", scope: "", cache: "" },
    Assignment { name: "ZLIB_LIBRARY", value: "libz${LIBEXT}", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "CMAKE_INSTALL_MESSAGE", value: "LAZY", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PLATFORM_ALT_GENERATOR", value: "Ninja", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "PLATFORM_ALT_GENERATOR", value: "Unix Makefiles", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
];

/// Every non-assignment command in the original, in source order,
/// recorded as an action rather than executed.
pub const ACTIONS: &[Action] = &[
    Action { command: "cmake_host_system_information", subject: "RESULT", arguments: &["NUM_CORES", "QUERY", "NUMBER_OF_LOGICAL_CORES"], condition: "", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["Build type not specified: defaulting to a release build."], condition: "(NOT BUILD_MODE)", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["BuildMode = ${BUILD_MODE}"], condition: "", scope: "" },
    Action { command: "file", subject: "TO_CMAKE_PATH", arguments: &["${DOWNLOAD_DIR}", "DOWNLOAD_DIR"], condition: "", scope: "" },
    Action { command: "file", subject: "TO_CMAKE_PATH", arguments: &["${PACKAGE_DIR}", "PACKAGE_DIR"], condition: "", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["LIBDIR = ${LIBDIR}"], condition: "", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["DOWNLOAD_DIR = ${DOWNLOAD_DIR}"], condition: "", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["PACKAGE_DIR = ${PACKAGE_DIR}"], condition: "", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["PATCH_DIR = ${PATCH_DIR}"], condition: "", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["BUILD_DIR = ${BUILD_DIR}"], condition: "", scope: "" },
    Action { command: "include", subject: "../cmake/platform/platform_apple_xcode.cmake", arguments: &[], condition: "(NOT (WIN32)) AND (APPLE)", scope: "" },
    Action { command: "set_property", subject: "GLOBAL", arguments: &["PROPERTY", "USE_FOLDERS", "ON"], condition: "(MSVC)", scope: "" },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_identity_and_tables() {
        assert_eq!(ORIGINAL_PATH, "build_files/build_environment/cmake/options.cmake");
        assert_eq!(ORIGINAL_LINES, 327);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
        assert_eq!(ASSIGNMENTS.len(), 109);
        assert_eq!(ACTIONS.len(), 12);
    }

    #[test]
    fn expand_truthiness_and_conditions() {
        let mut env = Env::new();
        env.insert("ROOT".to_string(), "/opt/deps".to_string());
        env.insert("WIN32".to_string(), "TRUE".to_string());
        env.insert("BUILD_MODE".to_string(), "Debug".to_string());
        let paths = BTreeSet::new();
        assert_eq!(expand("${ROOT}/lib", &env), "/opt/deps/lib");
        assert_eq!(expand("${MISSING}y", &env), "y");
        assert!(truthy("ON") && !truthy("OFF") && !truthy("X-NOTFOUND"));
        assert!(condition_holds("", &env, &paths));
        assert!(condition_holds("(WIN32) AND (BUILD_MODE STREQUAL Debug)", &env, &paths));
        assert!(!condition_holds("APPLE", &env, &paths));
        assert!(!condition_holds("NOT (WIN32)", &env, &paths));
    }
}
