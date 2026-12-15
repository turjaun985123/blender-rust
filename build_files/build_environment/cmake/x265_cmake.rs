//! Conversion of upstream Blender build file `build_files/build_environment/cmake/x265.cmake`.
//!
//! Build-system logic as data plus decision functions over stand-ins:
//! assignments, searches, external projects and other commands are
//! recorded in tables below; CMake execution itself is not performed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/build_environment/cmake/x265.cmake";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 182;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: file value production recorded as actions, not evaluated";

use std::collections::{BTreeMap, BTreeSet};

/// Stand-in for the CMake variable environment: name -> value template
/// already expanded. `ENV:NAME` keys stand in for `$ENV{NAME}`.
pub type Env = BTreeMap<String, String>;

/// One variable assignment from the original, in source order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Assignment {
    pub name: &'static str,
    /// Value as a `${...}` template (list items space-joined).
    pub value: &'static str,
    /// `set`, `append`, `prepend`, `option` or `unset`.
    pub mode: &'static str,
    /// Guarding condition expression; empty means unconditional.
    pub condition: &'static str,
    /// Empty at top level; `function:name` / `macro:name` inside a body.
    pub scope: &'static str,
    /// Cache type when the original used `CACHE`, else empty.
    pub cache: &'static str,
}

/// A non-assignment command recorded as an action: it is described, not
/// executed, by this conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Action {
    pub command: &'static str,
    pub subject: &'static str,
    pub arguments: &'static [&'static str],
    pub condition: &'static str,
    pub scope: &'static str,
}

/// Expand `${VAR}`, `${${VAR}}` and `$ENV{VAR}` templates against `env`.
/// Unknown variables expand to empty, as in CMake. Generator expressions
/// (`$<...>`) are left untouched.
pub fn expand(template: &str, env: &Env) -> String {
    let mut out = String::with_capacity(template.len());
    let bytes = template.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if template[i..].starts_with("$ENV{") || template[i..].starts_with("${") {
            let env_ref = template[i..].starts_with("$ENV{");
            let open = if env_ref { i + 5 } else { i + 2 };
            let mut depth = 1usize;
            let mut j = open;
            while j < bytes.len() && depth > 0 {
                if template[j..].starts_with("${") { depth += 1; j += 2; continue; }
                if bytes[j] == b'}' { depth -= 1; if depth == 0 { break; } }
                j += 1;
            }
            if depth == 0 {
                let inner = expand(&template[open..j], env);
                let key = if env_ref { format!("ENV:{inner}") } else { inner };
                if let Some(v) = env.get(&key) { out.push_str(v); }
                i = j + 1;
                continue;
            }
        }
        let ch_len = template[i..].chars().next().map_or(1, |c| c.len_utf8());
        out.push_str(&template[i..i + ch_len]);
        i += ch_len;
    }
    out
}

/// CMake truthiness of an already-expanded value.
pub fn truthy(value: &str) -> bool {
    let v = value.trim();
    if v.is_empty() { return false; }
    let up = v.to_ascii_uppercase();
    if matches!(up.as_str(), "0" | "OFF" | "NO" | "FALSE" | "N" | "IGNORE" | "NOTFOUND")
        || up.ends_with("-NOTFOUND") {
        return false;
    }
    if let Ok(n) = v.parse::<f64>() { return n != 0.0; }
    true
}

fn tokenize_condition(cond: &str) -> Vec<String> {
    let mut toks = Vec::new();
    let chars: Vec<char> = cond.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() { i += 1; continue; }
        if c == '(' || c == ')' { toks.push(c.to_string()); i += 1; continue; }
        if c == '"' {
            let mut s = String::new(); i += 1;
            while i < chars.len() && chars[i] != '"' { s.push(chars[i]); i += 1; }
            i += 1; toks.push(format!("\"{s}\"")); continue;
        }
        let mut s = String::new();
        let mut depth = 0i32;
        while i < chars.len() {
            let c = chars[i];
            if depth == 0 && (c.is_whitespace() || c == '(' || c == ')') { break; }
            if c == '{' { depth += 1; }
            if c == '}' { depth -= 1; }
            s.push(c); i += 1;
        }
        toks.push(s);
    }
    toks
}

struct CondParser<'a> {
    toks: Vec<String>,
    pos: usize,
    env: &'a Env,
    paths: &'a BTreeSet<String>,
}

impl<'a> CondParser<'a> {
    fn peek(&self) -> Option<&str> { self.toks.get(self.pos).map(String::as_str) }
    fn next(&mut self) -> Option<String> {
        let t = self.toks.get(self.pos).cloned();
        if t.is_some() { self.pos += 1; }
        t
    }
    fn resolve(&self, tok: &str) -> String {
        if let Some(q) = tok.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
            return expand(q, self.env);
        }
        let expanded = expand(tok, self.env);
        if expanded != tok { return expanded; }
        // Bare names dereference when defined, as in CMake `if()`.
        if let Some(v) = self.env.get(tok) { return v.clone(); }
        tok.to_string()
    }
    fn parse_or(&mut self) -> bool {
        let mut v = self.parse_and();
        while self.peek() == Some("OR") { self.next(); let r = self.parse_and(); v = v || r; }
        v
    }
    fn parse_and(&mut self) -> bool {
        let mut v = self.parse_unary();
        while self.peek() == Some("AND") { self.next(); let r = self.parse_unary(); v = v && r; }
        v
    }
    fn parse_unary(&mut self) -> bool {
        if self.peek() == Some("NOT") { self.next(); return !self.parse_unary(); }
        self.parse_primary()
    }
    fn parse_primary(&mut self) -> bool {
        match self.next() {
            None => false,
            Some(t) if t == "(" => {
                let v = self.parse_or();
                if self.peek() == Some(")") { self.next(); }
                v
            }
            Some(t) if t == "DEFINED" => match self.next() {
                Some(name) => {
                    if let Some(env_name) = name.strip_prefix("ENV{").and_then(|s| s.strip_suffix('}')) {
                        self.env.contains_key(&format!("ENV:{env_name}"))
                    } else if let Some(cache_name) = name.strip_prefix("CACHE{").and_then(|s| s.strip_suffix('}')) {
                        self.env.contains_key(cache_name)
                    } else {
                        self.env.contains_key(&expand(&name, self.env))
                    }
                }
                None => false,
            },
            Some(t) if matches!(t.as_str(), "EXISTS" | "IS_DIRECTORY" | "IS_SYMLINK" | "IS_ABSOLUTE") => {
                match self.next() {
                    Some(p) => {
                        let path = self.resolve(&p);
                        if t == "IS_ABSOLUTE" { path.starts_with('/') || path.contains(":/") }
                        else { self.paths.contains(&path) }
                    }
                    None => false,
                }
            }
            Some(t) if matches!(t.as_str(), "TARGET" | "COMMAND" | "POLICY" | "TEST") => {
                match self.next() {
                    Some(name) => self.env.contains_key(&format!("{t}:{name}")),
                    None => false,
                }
            }
            Some(lhs) => {
                if let Some(op) = self.peek().map(str::to_string) {
                    if is_comparison(&op) {
                        self.next();
                        let rhs = self.next().unwrap_or_default();
                        return compare(&op, &self.resolve(&lhs), &self.resolve(&rhs), &rhs, self.env);
                    }
                }
                // Bare/quoted single argument: truthiness, where an
                // undefined bare name is false.
                if lhs.starts_with('"') || lhs.contains("${") {
                    truthy(&self.resolve(&lhs))
                } else if let Some(v) = self.env.get(&lhs) {
                    truthy(v)
                } else {
                    matches!(lhs.to_ascii_uppercase().as_str(), "ON" | "YES" | "TRUE" | "Y")
                        || lhs.parse::<f64>().map_or(false, |n| n != 0.0)
                }
            }
        }
    }
}

fn is_comparison(op: &str) -> bool {
    matches!(op, "STREQUAL" | "STRLESS" | "STRGREATER" | "STRLESS_EQUAL" | "STRGREATER_EQUAL"
        | "EQUAL" | "LESS" | "GREATER" | "LESS_EQUAL" | "GREATER_EQUAL" | "MATCHES" | "IN_LIST"
        | "VERSION_EQUAL" | "VERSION_LESS" | "VERSION_GREATER" | "VERSION_LESS_EQUAL"
        | "VERSION_GREATER_EQUAL" | "PATH_EQUAL")
}

fn compare(op: &str, lhs: &str, rhs: &str, rhs_raw: &str, env: &Env) -> bool {
    match op {
        "STREQUAL" | "PATH_EQUAL" => lhs == rhs,
        "STRLESS" => lhs < rhs,
        "STRGREATER" => lhs > rhs,
        "STRLESS_EQUAL" => lhs <= rhs,
        "STRGREATER_EQUAL" => lhs >= rhs,
        "IN_LIST" => env.get(rhs_raw).map_or(false, |list| {
            list.split([';', ' ']).any(|item| item == lhs)
        }),
        "MATCHES" => matches_simple(lhs, rhs),
        _ if op.starts_with("VERSION_") => {
            let ord = compare_versions(lhs, rhs);
            match op {
                "VERSION_EQUAL" => ord == std::cmp::Ordering::Equal,
                "VERSION_LESS" => ord == std::cmp::Ordering::Less,
                "VERSION_GREATER" => ord == std::cmp::Ordering::Greater,
                "VERSION_LESS_EQUAL" => ord != std::cmp::Ordering::Greater,
                _ => ord != std::cmp::Ordering::Less,
            }
        }
        _ => {
            let (a, b) = (lhs.parse::<f64>(), rhs.parse::<f64>());
            match (a, b) {
                (Ok(a), Ok(b)) => match op {
                    "EQUAL" => a == b,
                    "LESS" => a < b,
                    "GREATER" => a > b,
                    "LESS_EQUAL" => a <= b,
                    _ => a >= b,
                },
                _ => match op {
                    "EQUAL" => lhs == rhs,
                    "LESS" => lhs < rhs,
                    "GREATER" => lhs > rhs,
                    "LESS_EQUAL" => lhs <= rhs,
                    _ => lhs >= rhs,
                },
            }
        }
    }
}

/// Dotted-version comparison over numeric components.
pub fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering {
    let pa: Vec<&str> = a.split(['.', '-', '_']).collect();
    let pb: Vec<&str> = b.split(['.', '-', '_']).collect();
    for i in 0..pa.len().max(pb.len()) {
        let x = pa.get(i).and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
        let y = pb.get(i).and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
        match x.cmp(&y) {
            std::cmp::Ordering::Equal => continue,
            other => return other,
        }
    }
    std::cmp::Ordering::Equal
}

/// Simplified `MATCHES`: `^`/`$` anchors and `.*` wildcards only; other
/// regex syntax is treated literally.
fn matches_simple(text: &str, pattern: &str) -> bool {
    let anchored_start = pattern.starts_with('^');
    let anchored_end = pattern.ends_with('$');
    let core = pattern.trim_start_matches('^').trim_end_matches('$');
    let parts: Vec<&str> = core.split(".*").collect();
    let mut pos = 0usize;
    for (idx, part) in parts.iter().enumerate() {
        if part.is_empty() { continue; }
        match text[pos..].find(part) {
            Some(found) => {
                if idx == 0 && anchored_start && found != 0 { return false; }
                pos += found + part.len();
            }
            None => return false,
        }
    }
    !anchored_end || pos == text.len() || core.ends_with(".*")
}

/// Evaluate a recorded condition against stand-in variables and the set
/// of paths that exist. Empty condition holds. `FOREACH ...` guards
/// (loop bodies) never hold at top level.
pub fn condition_holds(condition: &str, env: &Env, existing_paths: &BTreeSet<String>) -> bool {
    let cond = condition.trim();
    if cond.is_empty() { return true; }
    if cond.contains("FOREACH ") { return false; }
    let mut parser = CondParser { toks: tokenize_condition(cond), pos: 0, env, paths: existing_paths };
    parser.parse_or()
}

/// Apply top-level assignments in source order over `initial`, honouring
/// conditions. Function/macro bodies and loop bodies are not applied.
pub fn resolved_assignments(initial: &Env, existing_paths: &BTreeSet<String>) -> Env {
    let mut env = initial.clone();
    for a in ASSIGNMENTS {
        if !a.scope.is_empty() { continue; }
        if !condition_holds(a.condition, &env, existing_paths) { continue; }
        let name = expand(a.name, &env);
        match a.mode {
            "unset" => { env.remove(&name); }
            "append" | "prepend" => {
                let value = expand(a.value, &env);
                let old = env.get(&name).cloned().unwrap_or_default();
                let joined = if old.is_empty() { value }
                    else if a.mode == "append" { format!("{old} {value}") }
                    else { format!("{value} {old}") };
                env.insert(name, joined);
            }
            "option" => {
                if !env.contains_key(&name) {
                    let value = expand(a.value, &env);
                    env.insert(name, value);
                }
            }
            _ => {
                let value = expand(a.value, &env);
                env.insert(name, value);
            }
        }
    }
    env
}

/// Recorded actions whose condition holds in `env` (top level only).
pub fn active_actions<'a>(env: &Env, existing_paths: &BTreeSet<String>) -> Vec<&'a Action> {
    ACTIONS.iter()
        .filter(|a| a.scope.is_empty() && condition_holds(a.condition, env, existing_paths))
        .collect()
}


/// One `ExternalProject_Add` declaration, as data. Downloading,
/// configuring and building it are recorded, not performed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExternalProject {
    pub name: &'static str,
    pub condition: &'static str,
    pub scope: &'static str,
    pub url: &'static str,
    pub url_hash: &'static str,
    pub prefix: &'static str,
    pub install_dir: &'static str,
    pub download_dir: &'static str,
    pub source_dir: &'static str,
    pub binary_dir: &'static str,
    pub cmake_args: &'static [&'static str],
    pub configure_command: &'static [&'static str],
    pub build_command: &'static [&'static str],
    pub install_command: &'static [&'static str],
    pub patch_command: &'static [&'static str],
    pub depends: &'static [&'static str],
    /// Remaining keyword sections as `KEY=value` templates.
    pub other: &'static [&'static str],
}

/// External projects whose condition holds in `env`.
pub fn active_external_projects(env: &Env, existing_paths: &BTreeSet<String>) -> Vec<&'static ExternalProject> {
    EXTERNAL_PROJECTS.iter()
        .filter(|p| p.scope.is_empty() && condition_holds(p.condition, env, existing_paths))
        .collect()
}

/// `add_dependencies` targets recorded for `target` in active actions.
pub fn dependencies_of(target: &str, env: &Env, existing_paths: &BTreeSet<String>) -> Vec<&'static str> {
    let mut out = Vec::new();
    for action in active_actions(env, existing_paths) {
        if action.command == "add_dependencies" && action.subject == target {
            out.extend(action.arguments.iter().copied());
        }
    }
    out
}

/// Active `harvest(...)` actions (library harvesting into the deps tree).
pub fn harvest_actions<'a>(env: &Env, existing_paths: &BTreeSet<String>) -> Vec<&'a Action> {
    active_actions(env, existing_paths).into_iter().filter(|a| a.command == "harvest").collect()
}


/// Every variable assignment in the original, in source order.
pub const ASSIGNMENTS: &[Assignment] = &[
    Assignment { name: "LIB_PREFIX", value: "", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "LIB_SUFFIX", value: "-static", mode: "set", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "LIB_PREFIX", value: "lib", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "LIB_SUFFIX", value: "", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "X265_COMMON_ARGS", value: "-DCMAKE_C_COMPILER=${LIBDIR}/llvm/bin/clang-cl.exe -DCMAKE_CXX_COMPILER=${LIBDIR}/llvm/bin/clang-cl.exe -DCMAKE_C_FLAGS_INIT=\"--target=arm64-pc-windows-msvc\" -DCMAKE_CXX_FLAGS_INIT=\"--target=arm64-pc-windows-msvc\" -DCMAKE_CXX_STANDARD=11", mode: "set", condition: "(BLENDER_PLATFORM_WINDOWS_ARM)", scope: "", cache: "" },
    Assignment { name: "X265_12_PATCH_COMMAND", value: "COMMAND ${PATCH_CMD} -p 1 -d ${BUILD_DIR}/x265_12/src/external_x265_12 < ${PATCH_DIR}/x265_windows_arm.diff", mode: "set", condition: "(BLENDER_PLATFORM_WINDOWS_ARM)", scope: "", cache: "" },
    Assignment { name: "X265_10_PATCH_COMMAND", value: "COMMAND ${PATCH_CMD} -p 1 -d ${BUILD_DIR}/x265_10/src/external_x265_10 < ${PATCH_DIR}/x265_windows_arm.diff", mode: "set", condition: "(BLENDER_PLATFORM_WINDOWS_ARM)", scope: "", cache: "" },
    Assignment { name: "X265_PATCH_COMMAND", value: "COMMAND ${PATCH_CMD} -p 1 -d ${BUILD_DIR}/x265/src/external_x265 < ${PATCH_DIR}/x265_windows_arm.diff", mode: "set", condition: "(BLENDER_PLATFORM_WINDOWS_ARM)", scope: "", cache: "" },
    Assignment { name: "X265_COMMON_ARGS", value: "", mode: "set", condition: "(NOT (BLENDER_PLATFORM_WINDOWS_ARM) AND (APPLE))", scope: "", cache: "" },
    Assignment { name: "X265_12_PATCH_COMMAND", value: "COMMAND ${PATCH_CMD} -p 1 -d ${BUILD_DIR}/x265_12/src/external_x265_12 < ${PATCH_DIR}/x265_apple.diff", mode: "set", condition: "(NOT (BLENDER_PLATFORM_WINDOWS_ARM) AND (APPLE))", scope: "", cache: "" },
    Assignment { name: "X265_10_PATCH_COMMAND", value: "COMMAND ${PATCH_CMD} -p 1 -d ${BUILD_DIR}/x265_10/src/external_x265_10 < ${PATCH_DIR}/x265_apple.diff", mode: "set", condition: "(NOT (BLENDER_PLATFORM_WINDOWS_ARM) AND (APPLE))", scope: "", cache: "" },
    Assignment { name: "X265_PATCH_COMMAND", value: "COMMAND ${PATCH_CMD} -p 1 -d ${BUILD_DIR}/x265/src/external_x265 < ${PATCH_DIR}/x265_apple.diff", mode: "set", condition: "(NOT (BLENDER_PLATFORM_WINDOWS_ARM) AND (APPLE))", scope: "", cache: "" },
    Assignment { name: "X265_COMMON_ARGS", value: "", mode: "set", condition: "(NOT (BLENDER_PLATFORM_WINDOWS_ARM) AND NOT (APPLE))", scope: "", cache: "" },
    Assignment { name: "X265_12_PATCH_COMMAND", value: "", mode: "set", condition: "(NOT (BLENDER_PLATFORM_WINDOWS_ARM) AND NOT (APPLE))", scope: "", cache: "" },
    Assignment { name: "X265_10_PATCH_COMMAND", value: "", mode: "set", condition: "(NOT (BLENDER_PLATFORM_WINDOWS_ARM) AND NOT (APPLE))", scope: "", cache: "" },
    Assignment { name: "X265_PATCH_COMMAND", value: "", mode: "set", condition: "(NOT (BLENDER_PLATFORM_WINDOWS_ARM) AND NOT (APPLE))", scope: "", cache: "" },
    Assignment { name: "X265_12_EXTRA_ARGS", value: "-DHIGH_BIT_DEPTH=ON -DEXPORT_C_API=OFF -DENABLE_SHARED=OFF -DENABLE_PIC=ON -DENABLE_CLI=OFF -DMAIN12=ON", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "X265_10_EXTRA_ARGS", value: "-DHIGH_BIT_DEPTH=ON -DEXPORT_C_API=OFF -DENABLE_SHARED=OFF -DENABLE_PIC=ON -DENABLE_CLI=OFF", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "X265_EXTRA_ARGS", value: "-DENABLE_SHARED=OFF -DEXTRA_LIB=${LIBDIR}/x265_12/lib/${LIB_PREFIX}x265${LIB_SUFFIX}${LIBEXT}^^${LIBDIR}/x265_10/lib/${LIB_PREFIX}x265${LIB_SUFFIX}${LIBEXT} -DLINKED_10BIT=ON -DLINKED_12BIT=ON", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "X265_EXTRA_ARGS", value: "-DCMAKE_STATIC_LIBRARY_SUFFIX_C=_unmerged${LIB_SUFFIX}${LIBEXT}.part -DCMAKE_STATIC_LIBRARY_SUFFIX_CXX=_unmerged${LIB_SUFFIX}${LIBEXT}.part", mode: "append", condition: "(UNIX)", scope: "", cache: "" },
    Assignment { name: "X265_EXTRA_ARGS", value: "-DNASM_EXECUTABLE=${NASM_PATH}", mode: "append", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "X265_10_EXTRA_ARGS", value: "-DNASM_EXECUTABLE=${NASM_PATH}", mode: "append", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "X265_12_EXTRA_ARGS", value: "-DNASM_EXECUTABLE=${NASM_PATH}", mode: "append", condition: "(WIN32)", scope: "", cache: "" },
    Assignment { name: "_ar_stdin", value: "${BUILD_DIR}/x265/tmp/x265_ar_script.stdin", mode: "set", condition: "(UNIX) AND (CMAKE_SYSTEM_NAME STREQUAL Linux)", scope: "", cache: "" },
    Assignment { name: "_ar_cmake", value: "${BUILD_DIR}/x265/tmp/x265_ar_script.cmake", mode: "set", condition: "(UNIX) AND (CMAKE_SYSTEM_NAME STREQUAL Linux)", scope: "", cache: "" },
    Assignment { name: "_ar_stdin", value: "", mode: "unset", condition: "(UNIX) AND (CMAKE_SYSTEM_NAME STREQUAL Linux)", scope: "", cache: "" },
    Assignment { name: "_ar_cmake", value: "", mode: "unset", condition: "(UNIX) AND (CMAKE_SYSTEM_NAME STREQUAL Linux)", scope: "", cache: "" },
    Assignment { name: "LIB_PREFIX", value: "", mode: "unset", condition: "", scope: "", cache: "" },
    Assignment { name: "LIB_SUFFIX", value: "", mode: "unset", condition: "", scope: "", cache: "" },
];

/// Every non-assignment command in the original, in source order,
/// recorded as an action rather than executed.
pub const ACTIONS: &[Action] = &[
    Action { command: "add_dependencies", subject: "external_x265", arguments: &["external_x265_12", "external_x265_10"], condition: "", scope: "" },
    Action { command: "externalproject_add_step", subject: "external_x265", arguments: &["after_install", "COMMAND", "${CMAKE_AR}", "/OUT:${LIBDIR}/x265/lib/x265.lib", "${LIBDIR}/x265/lib/${LIB_PREFIX}x265${LIB_SUFFIX}.lib", "${LIBDIR}/x265_10/lib/${LIB_PREFIX}x265${LIB_SUFFIX}.lib", "${LIBDIR}/x265_12/lib/${LIB_PREFIX}x265${LIB_SUFFIX}.lib", "DEPENDEES", "install"], condition: "(BUILD_MODE STREQUAL Release AND WIN32)", scope: "" },
    Action { command: "file", subject: "WRITE", arguments: &["${_ar_stdin}", "\nCREATE ${LIBDIR}/x265/lib/${LIB_PREFIX}x265${LIB_SUFFIX}${LIBEXT}\nADDLIB ${LIBDIR}/x265/lib/${LIB_PREFIX}x265${LIB_SUFFIX}_unmerged${LIBEXT}.part\nADDLIB ${LIBDIR}/x265_10/lib/${LIB_PREFIX}x265${LIB_SUFFIX}${LIBEXT}\nADDLIB ${LIBDIR}/x265_12/lib/${LIB_PREFIX}x265${LIB_SUFFIX}${LIBEXT}\nSAVE\nEND\n"], condition: "(UNIX) AND (CMAKE_SYSTEM_NAME STREQUAL Linux)", scope: "" },
    Action { command: "file", subject: "WRITE", arguments: &["${_ar_cmake}", "\nmath(EXPR INDEX_AR \"${CMAKE_ARGC}-2\")\nmath(EXPR INDEX_AR_INPUT \"${CMAKE_ARGC}-1\")\n\nset(ARG_AR ${CMAKE_ARGV${INDEX_AR}})\nset(ARG_AR_INPUT ${CMAKE_ARGV${INDEX_AR_INPUT}})\n\nexecute_process(\n  COMMAND ${ARG_AR} -M\n  INPUT_FILE ${ARG_AR_INPUT}\n)"], condition: "(UNIX) AND (CMAKE_SYSTEM_NAME STREQUAL Linux)", scope: "" },
    Action { command: "externalproject_add_step", subject: "external_x265", arguments: &["after_install", "COMMAND", "${CMAKE_COMMAND}", "-P", "${_ar_cmake}", "--", "${CMAKE_AR}", "${_ar_stdin}", "DEPENDEES", "install"], condition: "(UNIX) AND (CMAKE_SYSTEM_NAME STREQUAL Linux)", scope: "" },
    Action { command: "externalproject_add_step", subject: "external_x265", arguments: &["after_install", "COMMAND", "libtool", "-static", "-o", "${LIBDIR}/x265/lib/${LIB_PREFIX}x265${LIB_SUFFIX}${LIBEXT}", "${LIBDIR}/x265/lib/${LIB_PREFIX}x265${LIB_SUFFIX}_unmerged${LIBEXT}.part", "${LIBDIR}/x265_10/lib/${LIB_PREFIX}x265${LIB_SUFFIX}${LIBEXT}", "${LIBDIR}/x265_12/lib/${LIB_PREFIX}x265${LIB_SUFFIX}${LIBEXT}", "DEPENDEES", "install"], condition: "(UNIX) AND (NOT (CMAKE_SYSTEM_NAME STREQUAL Linux))", scope: "" },
    Action { command: "harvest", subject: "external_x265", arguments: &["x265/lib", "ffmpeg/lib", "*.a"], condition: "(UNIX)", scope: "" },
];

/// Every external project declared in the original, in source order.
pub const EXTERNAL_PROJECTS: &[ExternalProject] = &[
    ExternalProject {
        name: "external_x265_12",
        condition: "",
        scope: "",
        url: "file://${PACKAGE_DIR}/${X265_FILE}",
        url_hash: "${X265_HASH_TYPE}=${X265_HASH}",
        prefix: "${BUILD_DIR}/x265_12 CMAKE_GENERATOR ${PLATFORM_ALT_GENERATOR}",
        install_dir: "${LIBDIR}/x265_12",
        download_dir: "${DOWNLOAD_DIR}",
        source_dir: "",
        binary_dir: "",
        cmake_args: &["-DCMAKE_INSTALL_PREFIX=${LIBDIR}/x265_12", "${DEFAULT_CMAKE_FLAGS}", "${X265_COMMON_ARGS}", "${X265_12_EXTRA_ARGS}"],
        configure_command: &[],
        build_command: &[],
        install_command: &[],
        patch_command: &["${X265_12_PATCH_COMMAND}"],
        depends: &[],
        other: &["SOURCE_SUBDIR=source"],
    },
    ExternalProject {
        name: "external_x265_10",
        condition: "",
        scope: "",
        url: "file://${PACKAGE_DIR}/${X265_FILE}",
        url_hash: "${X265_HASH_TYPE}=${X265_HASH}",
        prefix: "${BUILD_DIR}/x265_10 CMAKE_GENERATOR ${PLATFORM_ALT_GENERATOR}",
        install_dir: "${LIBDIR}/x265_10",
        download_dir: "${DOWNLOAD_DIR}",
        source_dir: "",
        binary_dir: "",
        cmake_args: &["-DCMAKE_INSTALL_PREFIX=${LIBDIR}/x265_10", "${DEFAULT_CMAKE_FLAGS}", "${X265_COMMON_ARGS}", "${X265_10_EXTRA_ARGS}"],
        configure_command: &[],
        build_command: &[],
        install_command: &[],
        patch_command: &["${X265_10_PATCH_COMMAND}"],
        depends: &[],
        other: &["SOURCE_SUBDIR=source"],
    },
    ExternalProject {
        name: "external_x265",
        condition: "",
        scope: "",
        url: "file://${PACKAGE_DIR}/${X265_FILE}",
        url_hash: "${X265_HASH_TYPE}=${X265_HASH}",
        prefix: "${BUILD_DIR}/x265 CMAKE_GENERATOR ${PLATFORM_ALT_GENERATOR}",
        install_dir: "${LIBDIR}/x265",
        download_dir: "${DOWNLOAD_DIR}",
        source_dir: "",
        binary_dir: "",
        cmake_args: &["-DCMAKE_INSTALL_PREFIX=${LIBDIR}/x265", "${DEFAULT_CMAKE_FLAGS}", "${X265_COMMON_ARGS}", "${X265_EXTRA_ARGS}"],
        configure_command: &[],
        build_command: &[],
        install_command: &[],
        patch_command: &["${X265_PATCH_COMMAND}"],
        depends: &[],
        other: &["SOURCE_SUBDIR=source", "LIST_SEPARATOR=^^"],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_identity() {
        assert_eq!(ORIGINAL_PATH, "build_files/build_environment/cmake/x265.cmake");
        assert_eq!(ORIGINAL_LINES, 182);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
    }

    #[test]
    fn expand_and_truthiness() {
        let mut env = Env::new();
        env.insert("ROOT".to_string(), "/opt/deps".to_string());
        env.insert("ENV:HOME".to_string(), "/home/tester".to_string());
        assert_eq!(expand("${ROOT}/lib", &env), "/opt/deps/lib");
        assert_eq!(expand("$ENV{HOME}/x", &env), "/home/tester/x");
        assert_eq!(expand("${MISSING}y", &env), "y");
        assert!(truthy("ON") && truthy("1") && !truthy("OFF") && !truthy("X-NOTFOUND"));
    }

    #[test]
    fn condition_evaluation() {
        let mut env = Env::new();
        env.insert("WIN32".to_string(), "TRUE".to_string());
        env.insert("BUILD_MODE".to_string(), "Debug".to_string());
        let paths = BTreeSet::new();
        assert!(condition_holds("", &env, &paths));
        assert!(condition_holds("WIN32", &env, &paths));
        assert!(!condition_holds("NOT WIN32", &env, &paths));
        assert!(condition_holds("BUILD_MODE STREQUAL Debug", &env, &paths));
        assert!(!condition_holds("APPLE", &env, &paths));
    }

    #[test]
    fn resolved_assignments_apply() {
        let env = resolved_assignments(&Env::new(), &BTreeSet::new());
        assert!(env.contains_key("X265_12_EXTRA_ARGS"));
    }

    #[test]
    fn external_projects_recorded() {
        assert_eq!(EXTERNAL_PROJECTS.len(), 3);
        assert!(EXTERNAL_PROJECTS.iter().all(|p| !p.name.is_empty()));
    }
}
