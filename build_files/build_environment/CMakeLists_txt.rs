//! Conversion of upstream Blender build file `build_files/build_environment/CMakeLists.txt`.
//!
//! Declares 123 include(s).
//! Build-system logic as data plus decision functions over stand-ins:
//! assignments and other commands are recorded in the tables below;
//! CMake execution itself is recorded as actions, not performed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/build_environment/CMakeLists.txt";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 214;

/// Conversion status of this file.
pub const STATUS: &str = "written";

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
    Assignment { name: "CMAKE_MODULE_PATH", value: "${CMAKE_SOURCE_DIR}/../cmake/Modules", mode: "append", condition: "", scope: "", cache: "" },
    Assignment { name: "mingw_LIBDIR", value: "${LIBDIR}", mode: "set", condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT (ENABLE_MSYS2))", scope: "", cache: "" },
];

/// Every non-assignment command in the original, in source order,
/// recorded as an action rather than executed.
pub const ACTIONS: &[Action] = &[
    Action { command: "cmake_minimum_required", subject: "VERSION", arguments: &["3.10"], condition: "", scope: "" },
    Action { command: "project", subject: "BlenderDependencies", arguments: &[], condition: "", scope: "" },
    Action { command: "cmake_policy", subject: "SET", arguments: &["CMP0135", "NEW"], condition: "(POLICY CMP0135)", scope: "" },
    Action { command: "include", subject: "ExternalProject", arguments: &[], condition: "", scope: "" },
    Action { command: "include", subject: "cmake/options.cmake", arguments: &[], condition: "", scope: "" },
    Action { command: "include", subject: "cmake/versions.cmake", arguments: &[], condition: "", scope: "" },
    Action { command: "include", subject: "cmake/download.cmake", arguments: &[], condition: "", scope: "" },
    Action { command: "return", subject: "", arguments: &[], condition: "(PACKAGE_DOWNLOAD_ONLY)", scope: "" },
    Action { command: "include", subject: "cmake/macros.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/check_software.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/setup_msys2.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (ENABLE_MSYS2)", scope: "" },
    Action { command: "include", subject: "cmake/check_compilers.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/harvest.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/ssl.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/zlib.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/zstd.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/openal.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/png.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/jpeg.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/blosc.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/pthreads.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/deflate.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/imath.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/brotli.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/freetype.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/epoxy.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/alembic.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/opensubdiv.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/sdl.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/nasm.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (UNIX)", scope: "" },
    Action { command: "include", subject: "cmake/tiff.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/flexbison.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (WIN32)", scope: "" },
    Action { command: "include", subject: "cmake/flex.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT (WIN32) AND (UNIX AND NOT APPLE))", scope: "" },
    Action { command: "include", subject: "cmake/tbb.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/python.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/llvm.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/osl.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/cython.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/numpy.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/zstandard.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/python_site_packages.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/package_python.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/openimageio.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/usd.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/materialx.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/openexr.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/openvdb.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/potrace.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/haru.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/pugixml.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/fribidi.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/harfbuzz.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/xr_openxr_sdk.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/hiprt.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT APPLE) AND (NOT BLENDER_PLATFORM_ARM)", scope: "" },
    Action { command: "include", subject: "cmake/dpcpp.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT APPLE) AND (NOT BLENDER_PLATFORM_ARM)", scope: "" },
    Action { command: "include", subject: "cmake/dpcpp_deps.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT APPLE) AND (NOT BLENDER_PLATFORM_ARM)", scope: "" },
    Action { command: "include", subject: "cmake/emhash.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT APPLE) AND (NOT BLENDER_PLATFORM_ARM)", scope: "" },
    Action { command: "include", subject: "cmake/parallelhashmap.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT APPLE) AND (NOT BLENDER_PLATFORM_ARM)", scope: "" },
    Action { command: "include", subject: "cmake/igc.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT APPLE) AND (NOT BLENDER_PLATFORM_ARM) AND (NOT WIN32)", scope: "" },
    Action { command: "include", subject: "cmake/gmmlib.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT APPLE) AND (NOT BLENDER_PLATFORM_ARM) AND (NOT WIN32)", scope: "" },
    Action { command: "include", subject: "cmake/ocloc.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT APPLE) AND (NOT BLENDER_PLATFORM_ARM) AND (NOT WIN32)", scope: "" },
    Action { command: "include", subject: "cmake/ispc.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/openpgl.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/embree_windows_arm.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (BLENDER_PLATFORM_WINDOWS_ARM)", scope: "" },
    Action { command: "include", subject: "cmake/embree.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT (BLENDER_PLATFORM_WINDOWS_ARM))", scope: "" },
    Action { command: "include", subject: "cmake/fmt.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/robinmap.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/xml2.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/expat.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/pystring.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/yamlcpp.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/minizipng.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/opencolorio.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/openjph.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/thorvg.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/libheif.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/ffi.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/sse2neon.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (BLENDER_PLATFORM_ARM)", scope: "" },
    Action { command: "include", subject: "cmake/webp.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/level-zero.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT APPLE)", scope: "" },
    Action { command: "include", subject: "cmake/gmp.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2)", scope: "" },
    Action { command: "include", subject: "cmake/openjpeg.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2)", scope: "" },
    Action { command: "include", subject: "cmake/sqlite.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2)", scope: "" },
    Action { command: "include", subject: "cmake/fftw.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2)", scope: "" },
    Action { command: "include", subject: "cmake/aom.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2)", scope: "" },
    Action { command: "include", subject: "cmake/openimagedenoise.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2) AND (NOT WIN32 OR BUILD_MODE STREQUAL Release)", scope: "" },
    Action { command: "include", subject: "cmake/lame.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2) AND (NOT WIN32 OR BUILD_MODE STREQUAL Release)", scope: "" },
    Action { command: "include", subject: "cmake/ogg.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2) AND (NOT WIN32 OR BUILD_MODE STREQUAL Release)", scope: "" },
    Action { command: "include", subject: "cmake/vorbis.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2) AND (NOT WIN32 OR BUILD_MODE STREQUAL Release)", scope: "" },
    Action { command: "include", subject: "cmake/theora.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2) AND (NOT WIN32 OR BUILD_MODE STREQUAL Release)", scope: "" },
    Action { command: "include", subject: "cmake/opus.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2) AND (NOT WIN32 OR BUILD_MODE STREQUAL Release)", scope: "" },
    Action { command: "include", subject: "cmake/vpx.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2) AND (NOT WIN32 OR BUILD_MODE STREQUAL Release)", scope: "" },
    Action { command: "include", subject: "cmake/x264.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2) AND (NOT WIN32 OR BUILD_MODE STREQUAL Release)", scope: "" },
    Action { command: "include", subject: "cmake/x265.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2) AND (NOT WIN32 OR BUILD_MODE STREQUAL Release)", scope: "" },
    Action { command: "include", subject: "cmake/ffnvcodec.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2) AND (NOT WIN32 OR BUILD_MODE STREQUAL Release) AND (NOT APPLE AND NOT BLENDER_PLATFORM_WINDOWS_ARM)", scope: "" },
    Action { command: "include", subject: "cmake/amf.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2) AND (NOT WIN32 OR BUILD_MODE STREQUAL Release) AND (WIN32 AND NOT BLENDER_PLATFORM_WINDOWS_ARM)", scope: "" },
    Action { command: "include", subject: "cmake/ffmpeg.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2) AND (NOT WIN32 OR BUILD_MODE STREQUAL Release)", scope: "" },
    Action { command: "include", subject: "cmake/flac.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2) AND (NOT WIN32 OR BUILD_MODE STREQUAL Release)", scope: "" },
    Action { command: "include", subject: "cmake/sndfile.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2) AND (NOT WIN32 OR BUILD_MODE STREQUAL Release)", scope: "" },
    Action { command: "include", subject: "cmake/ktx.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2) AND (NOT WIN32 OR BUILD_MODE STREQUAL Release)", scope: "" },
    Action { command: "include", subject: "cmake/spnav.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2) AND (NOT WIN32 OR BUILD_MODE STREQUAL Release) AND (UNIX) AND (NOT APPLE)", scope: "" },
    Action { command: "include", subject: "cmake/jemalloc.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (NOT WIN32 OR ENABLE_MSYS2) AND (NOT WIN32 OR BUILD_MODE STREQUAL Release) AND (UNIX) AND (NOT APPLE)", scope: "" },
    Action { command: "include", subject: "cmake/bzip2.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (UNIX)", scope: "" },
    Action { command: "include", subject: "cmake/lzma.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (UNIX)", scope: "" },
    Action { command: "include", subject: "cmake/wayland_protocols.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (UNIX AND NOT APPLE)", scope: "" },
    Action { command: "include", subject: "cmake/wayland.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (UNIX AND NOT APPLE)", scope: "" },
    Action { command: "include", subject: "cmake/wayland_weston.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (UNIX AND NOT APPLE)", scope: "" },
    Action { command: "include", subject: "cmake/shaderc_deps.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/shaderc.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/vulkan.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/vulkan-memory-allocator.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/spirv-reflect.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/pybind11.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/nanobind.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/manifold.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/rubberband.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/abseil.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/eigen.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/ceres.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/draco.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/meshoptimizer.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/tracy.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/jolt.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/rapidjson.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/opentimelineio.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/deps_md.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "include", subject: "cmake/cve_check.cmake", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY))", scope: "" },
    Action { command: "harvest_strip_all_libraries", subject: "", arguments: &[], condition: "NOT ((PACKAGE_DOWNLOAD_ONLY)) AND (UNIX)", scope: "" },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_identity_and_tables() {
        assert_eq!(ORIGINAL_PATH, "build_files/build_environment/CMakeLists.txt");
        assert_eq!(ORIGINAL_LINES, 214);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
        assert_eq!(ASSIGNMENTS.len(), 2);
        assert_eq!(ACTIONS.len(), 128);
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
