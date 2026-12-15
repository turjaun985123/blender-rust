//! Conversion of upstream Blender build file `build_files/build_environment/cmake/igc.cmake`.
//!
//! Declares external project(s) external_igc_opencl_clang, external_igc_llvm, external_igc_spirv_translator, external_igc.
//! Build-system logic as data plus decision functions over stand-ins:
//! assignments and other commands are recorded in the tables below;
//! CMake execution itself is recorded as actions, not performed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/build_environment/cmake/igc.cmake";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 145;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: string value production recorded as actions, not evaluated";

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


/// One `ExternalProject_Add` declaration, as data (`other` = remaining
/// keyword sections as `KEY=value`); building it is not performed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExternalProject { pub name: &'static str, pub condition: &'static str, pub scope: &'static str,
    pub url: &'static str, pub url_hash: &'static str, pub prefix: &'static str,
    pub install_dir: &'static str, pub download_dir: &'static str,
    pub source_dir: &'static str, pub binary_dir: &'static str,
    pub cmake_args: &'static [&'static str], pub configure_command: &'static [&'static str],
    pub build_command: &'static [&'static str], pub install_command: &'static [&'static str],
    pub patch_command: &'static [&'static str], pub depends: &'static [&'static str],
    pub other: &'static [&'static str] }
/// External projects whose condition holds in `env`.
pub fn active_external_projects(env: &Env, existing_paths: &BTreeSet<String>) -> Vec<&'static ExternalProject> {
    EXTERNAL_PROJECTS.iter().filter(|p| p.scope.is_empty() && condition_holds(p.condition, env, existing_paths)).collect()
}


/// `add_dependencies` targets recorded for `target` in active actions.
pub fn dependencies_of(target: &str, env: &Env, existing_paths: &BTreeSet<String>) -> Vec<&'static str> {
    active_actions(env, existing_paths).iter().filter(|a| a.command == "add_dependencies" && a.subject == target)
        .flat_map(|a| a.arguments.iter().copied()).collect()
}


/// Active `harvest(...)` actions (library harvesting into the deps tree).
pub fn harvest_actions<'a>(env: &Env, existing_paths: &BTreeSet<String>) -> Vec<&'a Action> {
    active_actions(env, existing_paths).into_iter().filter(|a| a.command == "harvest").collect()
}

/// Every variable assignment in the original, in source order.
pub const ASSIGNMENTS: &[Assignment] = &[
    Assignment { name: "IGC_OPENCL_CLANG_PATCH_DIR", value: "${BUILD_DIR}/igc_opencl_clang/src/external_igc_opencl_clang/patches", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_LLVM_SOURCE_DIR", value: "${BUILD_DIR}/igc_llvm/src/external_igc_llvm", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_TRANSLATOR_SOURCE_DIR", value: "${BUILD_DIR}/igc_spirv_translator/src/external_igc_spirv_translator", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_GENERATOR", value: "Ninja", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "IGC_TARGET", value: "Windows64", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "IGC_GENERATOR", value: "Unix Makefiles", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "IGC_TARGET", value: "Linux64", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "IGC_EXTRA_ARGS", value: "-DIGC_OPTION__ARCHITECTURE_TARGET=${IGC_TARGET} -DIGC_OPTION__ARCHITECTURE_HOST=${IGC_TARGET}", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_EXTRA_ARGS", value: "-DFLEX_EXECUTABLE=${LIBDIR}/flex/bin/flex -DFLEX_INCLUDE_DIR=${LIBDIR}/flex/include", mode: "append", condition: "", scope: "", cache: "" },
];

/// Every non-assignment command in the original, in source order,
/// recorded as an action rather than executed.
pub const ACTIONS: &[Action] = &[
    Action { command: "unpack_only", subject: "igc_vcintrinsics", arguments: &[], condition: "", scope: "" },
    Action { command: "unpack_only", subject: "igc_spirv_headers", arguments: &[], condition: "", scope: "" },
    Action { command: "unpack_only", subject: "igc_spirv_tools", arguments: &[], condition: "", scope: "" },
    Action { command: "add_dependencies", subject: "external_igc_llvm", arguments: &["external_igc_opencl_clang"], condition: "", scope: "" },
    Action { command: "add_dependencies", subject: "external_igc_spirv_translator", arguments: &["external_igc_opencl_clang"], condition: "", scope: "" },
    Action { command: "string", subject: "REPLACE", arguments: &["-DCMAKE_CXX_STANDARD=20", " ", "IGC_CMAKE_FLAGS", "${DEFAULT_CMAKE_FLAGS}"], condition: "", scope: "" },
    Action { command: "add_dependencies", subject: "external_igc", arguments: &["external_igc_vcintrinsics", "external_igc_llvm", "external_igc_opencl_clang", "external_igc_spirv_headers", "external_igc_spirv_tools", "external_igc_spirv_translator", "external_flex"], condition: "", scope: "" },
    Action { command: "harvest", subject: "external_igc", arguments: &["igc", "dpcpp/lib/igc", "*"], condition: "", scope: "" },
];

/// Every external project declared in the original, in source order.
pub const EXTERNAL_PROJECTS: &[ExternalProject] = &[
    ExternalProject {
        name: "external_igc_opencl_clang", condition: "", scope: "",
        url: "file://${PACKAGE_DIR}/${IGC_OPENCL_CLANG_FILE}", url_hash: "${IGC_OPENCL_CLANG_HASH_TYPE}=${IGC_OPENCL_CLANG_HASH}",
        prefix: "${BUILD_DIR}/igc_opencl_clang", install_dir: "",
        download_dir: "${DOWNLOAD_DIR}", source_dir: "", binary_dir: "",
        cmake_args: &[],
        configure_command: &["echo", "."],
        build_command: &["echo", "."],
        install_command: &["echo", "."],
        patch_command: &[],
        depends: &[],
        other: &[],
    },
    ExternalProject {
        name: "external_igc_llvm", condition: "", scope: "",
        url: "file://${PACKAGE_DIR}/${IGC_LLVM_FILE}", url_hash: "${IGC_LLVM_HASH_TYPE}=${IGC_LLVM_HASH}",
        prefix: "${BUILD_DIR}/igc_llvm", install_dir: "",
        download_dir: "${DOWNLOAD_DIR}", source_dir: "", binary_dir: "",
        cmake_args: &[],
        configure_command: &["echo", "."],
        build_command: &["echo", "."],
        install_command: &["echo", "."],
        patch_command: &["${PATCH_CMD}", "-p", "1", "-d", "${IGC_LLVM_SOURCE_DIR}", "<", "${IGC_OPENCL_CLANG_PATCH_DIR}/clang/0001-Remove-__IMAGE_SUPPORT__-macro-for-SPIR.patch", "&&", "${PATCH_CMD}", "-p", "1", "-d", "${IGC_LLVM_SOURCE_DIR}", "<", "${IGC_OPENCL_CLANG_PATCH_DIR}/clang/0002-Remove-wrong-check-of-__opencl_c_images-feature-macr.patch", "&&", "${PATCH_CMD}", "-p", "1", "-d", "${IGC_LLVM_SOURCE_DIR}", "<", "${IGC_OPENCL_CLANG_PATCH_DIR}/clang/0003-Fix-checking-mechanism-for-read_write-Image-type.patch", "&&", "${PATCH_CMD}", "-p", "1", "-d", "${IGC_LLVM_SOURCE_DIR}", "<", "${IGC_OPENCL_CLANG_PATCH_DIR}/clang/0004-OpenCL-Allow-undefining-header-only-macros.patch", "&&", "${PATCH_CMD}", "-p", "1", "-d", "${IGC_LLVM_SOURCE_DIR}", "<", "${IGC_OPENCL_CLANG_PATCH_DIR}/clang/0005-Enable-use-of-GNU-C-extension.patch"],
        depends: &[],
        other: &[],
    },
    ExternalProject {
        name: "external_igc_spirv_translator", condition: "", scope: "",
        url: "file://${PACKAGE_DIR}/${IGC_SPIRV_TRANSLATOR_FILE}", url_hash: "${IGC_SPIRV_TRANSLATOR_HASH_TYPE}=${IGC_SPIRV_TRANSLATOR_HASH}",
        prefix: "${BUILD_DIR}/igc_spirv_translator", install_dir: "",
        download_dir: "${DOWNLOAD_DIR}", source_dir: "", binary_dir: "",
        cmake_args: &[],
        configure_command: &["echo", "."],
        build_command: &["echo", "."],
        install_command: &["echo", "."],
        patch_command: &[],
        depends: &[],
        other: &[],
    },
    ExternalProject {
        name: "external_igc", condition: "", scope: "",
        url: "file://${PACKAGE_DIR}/${IGC_FILE}", url_hash: "${IGC_HASH_TYPE}=${IGC_HASH}",
        prefix: "${BUILD_DIR}/igc", install_dir: "${LIBDIR}/igc",
        download_dir: "${DOWNLOAD_DIR}", source_dir: "", binary_dir: "",
        cmake_args: &["-DCMAKE_INSTALL_PREFIX=${LIBDIR}/igc", "${IGC_CMAKE_FLAGS}", "${IGC_EXTRA_ARGS}"],
        configure_command: &[],
        build_command: &[],
        install_command: &["${CMAKE_COMMAND}", "--install", ".", "--strip"],
        patch_command: &["${CMAKE_COMMAND}", "-E", "create_symlink", "${BUILD_DIR}/igc_llvm/src/external_igc_llvm/", "${BUILD_DIR}/igc/src/llvm-project", "&&", "${CMAKE_COMMAND}", "-E", "create_symlink", "${BUILD_DIR}/igc_opencl_clang/src/external_igc_opencl_clang/", "${BUILD_DIR}/igc/src/llvm-project/llvm/projects/opencl-clang", "&&", "${CMAKE_COMMAND}", "-E", "create_symlink", "${BUILD_DIR}/igc_spirv_translator/src/external_igc_spirv_translator/", "${BUILD_DIR}/igc/src/llvm-project/llvm/projects/llvm-spirv", "&&", "${CMAKE_COMMAND}", "-E", "create_symlink", "${BUILD_DIR}/igc_spirv_tools/src/external_igc_spirv_tools/", "${BUILD_DIR}/igc/src/SPIRV-Tools", "&&", "${CMAKE_COMMAND}", "-E", "create_symlink", "${BUILD_DIR}/igc_spirv_headers/src/external_igc_spirv_headers/", "${BUILD_DIR}/igc/src/SPIRV-Headers", "&&", "${CMAKE_COMMAND}", "-E", "create_symlink", "${BUILD_DIR}/igc_vcintrinsics/src/external_igc_vcintrinsics/", "${BUILD_DIR}/igc/src/vc-intrinsics"],
        depends: &[],
        other: &["CMAKE_GENERATOR=${IGC_GENERATOR}"],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_identity_and_tables() {
        assert_eq!(ORIGINAL_PATH, "build_files/build_environment/cmake/igc.cmake");
        assert_eq!(ORIGINAL_LINES, 145);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
        assert_eq!(ASSIGNMENTS.len(), 9);
        assert_eq!(ACTIONS.len(), 8);
        assert_eq!(EXTERNAL_PROJECTS.len(), 4);
        assert!(EXTERNAL_PROJECTS.iter().all(|p| !p.name.is_empty()));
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
