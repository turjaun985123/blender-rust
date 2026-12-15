//! Conversion of upstream Blender build file `build_files/build_environment/cmake/download.cmake`.
//!
//! Declares function(s) download_source.
//! Build-system logic as data plus decision functions over stand-ins:
//! assignments and other commands are recorded in the tables below;
//! CMake execution itself is recorded as actions, not performed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/build_environment/cmake/download.cmake";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 203;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: function/macro bodies recorded as scoped actions, not callable; file value production recorded as actions, not evaluated";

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

/// Every variable assignment in the original, in source order.
pub const ASSIGNMENTS: &[Assignment] = &[
    Assignment { name: "TARGET_FILE", value: "${${dep}_FILE}", mode: "set", condition: "", scope: "function:download_source", cache: "" },
    Assignment { name: "TARGET_HASH_TYPE", value: "${${dep}_HASH_TYPE}", mode: "set", condition: "", scope: "function:download_source", cache: "" },
    Assignment { name: "TARGET_HASH", value: "${${dep}_HASH}", mode: "set", condition: "", scope: "function:download_source", cache: "" },
    Assignment { name: "TARGET_URI", value: "${${dep}_URI}", mode: "set", condition: "(PACKAGE_USE_UPSTREAM_SOURCES)", scope: "function:download_source", cache: "" },
    Assignment { name: "TARGET_URI", value: "https://projects.blender.org/blender/lib-source/media/branch/blender-v${BLENDER_VERSION}-release/${TARGET_FILE}", mode: "set", condition: "(NOT (PACKAGE_USE_UPSTREAM_SOURCES) AND (BLENDER_VERSION))", scope: "function:download_source", cache: "" },
    Assignment { name: "TARGET_URI", value: "https://projects.blender.org/blender/lib-source/media/branch/main/${TARGET_FILE}", mode: "set", condition: "(NOT (PACKAGE_USE_UPSTREAM_SOURCES) AND NOT (BLENDER_VERSION))", scope: "function:download_source", cache: "" },
    Assignment { name: "TARGET_FILE", value: "${PACKAGE_DIR}/${TARGET_FILE}", mode: "set", condition: "", scope: "function:download_source", cache: "" },
];

/// Every non-assignment command in the original, in source order,
/// recorded as an action rather than executed.
pub const ACTIONS: &[Action] = &[
    Action { command: "function", subject: "download_source", arguments: &["dep"], condition: "", scope: "" },
    Action { command: "message", subject: "FATAL_ERROR", arguments: &["${dep}_FILE variable not set"], condition: "(NOT DEFINED TARGET_FILE)", scope: "function:download_source" },
    Action { command: "message", subject: "FATAL_ERROR", arguments: &["${dep}_HASH variable not set"], condition: "(NOT DEFINED TARGET_HASH)", scope: "function:download_source" },
    Action { command: "message", subject: "FATAL_ERROR", arguments: &["${dep}_HASH_TYPE variable not set"], condition: "(NOT DEFINED TARGET_HASH_TYPE)", scope: "function:download_source" },
    Action { command: "message", subject: "FATAL_ERROR", arguments: &["${dep}_URI variable not set"], condition: "(NOT DEFINED TARGET_URI)", scope: "function:download_source" },
    Action { command: "message", subject: "STATUS", arguments: &["Checking source : ${dep} (${TARGET_FILE})"], condition: "", scope: "function:download_source" },
    Action { command: "message", subject: "STATUS", arguments: &["Checking source : ${dep} - source not found downloading from ${TARGET_URI}"], condition: "(NOT EXISTS ${TARGET_FILE})", scope: "function:download_source" },
    Action { command: "file", subject: "DOWNLOAD", arguments: &["${TARGET_URI}", "${TARGET_FILE}", "TIMEOUT", "1800", "EXPECTED_HASH", "${TARGET_HASH_TYPE}=${TARGET_HASH}", "TLS_VERIFY", "ON", "SHOW_PROGRESS"], condition: "(NOT EXISTS ${TARGET_FILE})", scope: "function:download_source" },
    Action { command: "file", subject: "SIZE", arguments: &["${TARGET_FILE}", "TARGET_SIZE"], condition: "(EXISTS ${TARGET_FILE})", scope: "function:download_source" },
    Action { command: "file", subject: "REMOVE", arguments: &["${TARGET_FILE}"], condition: "(EXISTS ${TARGET_FILE}) AND (${TARGET_SIZE} EQUAL 0)", scope: "function:download_source" },
    Action { command: "message", subject: "FATAL_ERROR", arguments: &["for ${TARGET_FILE} file size 0, download likely failed, deleted..."], condition: "(EXISTS ${TARGET_FILE}) AND (${TARGET_SIZE} EQUAL 0)", scope: "function:download_source" },
    Action { command: "file", subject: "${TARGET_HASH_TYPE}", arguments: &["${TARGET_FILE}", "LOCAL_HASH"], condition: "(EXISTS ${TARGET_FILE}) AND (NOT PACKAGE_USE_UPSTREAM_SOURCES OR FORCE_CHECK_HASH)", scope: "function:download_source" },
    Action { command: "message", subject: "FATAL_ERROR", arguments: &["${TARGET_FILE} ${TARGET_HASH_TYPE} mismatch\n", "Expected\t: ${TARGET_HASH}\nActual\t: ${LOCAL_HASH}"], condition: "(EXISTS ${TARGET_FILE}) AND (NOT PACKAGE_USE_UPSTREAM_SOURCES OR FORCE_CHECK_HASH) AND (NOT ${TARGET_HASH} STREQUAL ${LOCAL_HASH})", scope: "function:download_source" },
    Action { command: "download_source", subject: "ZLIB", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "OPENAL", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "PNG", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "JPEG", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "BLOSC", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "PTHREADS", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "OPENEXR", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "FREETYPE", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "EPOXY", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "ALEMBIC", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "OPENSUBDIV", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "SDL", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "OPENCOLORIO", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "MINIZIPNG", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "LLVM", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "OPENIMAGEIO", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "TIFF", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "OSL", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "PYTHON", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "TBB", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "OPENVDB", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "CYTHON", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "ZSTANDARD", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "NUMPY", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "LAME", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "OGG", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "VORBIS", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "THEORA", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "FLAC", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "VPX", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "OPUS", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "X264", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "X265", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "OPENJPEG", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "FFMPEG", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "FFNVCODEC", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "AMF", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "FFTW", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "SNDFILE", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "WEBP", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "SPNAV", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "JEMALLOC", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "XML2", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "YAMLCPP", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "EXPAT", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "PUGIXML", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "FLEXBISON", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "BZIP2", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "FFI", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "LZMA", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "SSL", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "SQLITE", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "EMBREE", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "USD", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "MATERIALX", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "OIDN", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "NASM", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "XR_OPENXR_SDK", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "WL_PROTOCOLS", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "WAYLAND", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "WAYLAND_WESTON", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "ISPC", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "GMP", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "POTRACE", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "HARU", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "ZSTD", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "SSE2NEON", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "FLEX", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "BROTLI", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "FMT", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "ROBINMAP", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "IMATH", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "PYSTRING", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "OPENPGL", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "LEVEL_ZERO", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "DPCPP", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "VCINTRINSICS", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "OPENCLHEADERS", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "ICDLOADER", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "EMHASH", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "DPCPP_SPIRV_HEADERS", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "UNIFIED_MEMORY_FRAMEWORK", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "PARALLEL_HASHMAP", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "HWLOC", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "IGC", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "IGC_LLVM", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "IGC_OPENCL_CLANG", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "IGC_VCINTRINSICS", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "IGC_SPIRV_HEADERS", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "IGC_SPIRV_TOOLS", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "IGC_SPIRV_TRANSLATOR", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "GMMLIB", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "OCLOC", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "AOM", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "FRIBIDI", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "HARFBUZZ", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "SHADERC", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "SHADERC_GLSLANG", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "VULKAN_HEADERS", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "VULKAN_LOADER", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "VULKAN_UTILITY_LIBRARIES", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "SPIRV_HEADERS", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "SPIRV_REFLECT", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "SPIRV_TOOLS", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "VULKAN_MEMORY_ALLOCATOR", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "PYBIND11", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "DEFLATE", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "HIPRT", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "NANOBIND", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "MANIFOLD", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "RUBBERBAND", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "OPENJPH", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "THORVG", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "LIBHEIF", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "ABSEIL", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "EIGEN", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "CERES", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "DRACO", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "MESHOPTIMIZER", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "TRACY", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "JOLT", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "RAPIDJSON", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "OPENTIMELINEIO", arguments: &[], condition: "", scope: "" },
    Action { command: "download_source", subject: "KTX", arguments: &[], condition: "", scope: "" },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_identity_and_tables() {
        assert_eq!(ORIGINAL_PATH, "build_files/build_environment/cmake/download.cmake");
        assert_eq!(ORIGINAL_LINES, 203);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
        assert_eq!(ASSIGNMENTS.len(), 7);
        assert_eq!(ACTIONS.len(), 137);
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
