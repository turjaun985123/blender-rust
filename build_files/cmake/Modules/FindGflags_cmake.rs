//! Conversion of upstream Blender build file `build_files/cmake/Modules/FindGflags.cmake`.
//!
//! Build-system logic as data plus decision functions over stand-ins:
//! assignments, searches, external projects and other commands are
//! recorded in tables below; CMake execution itself is not performed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/cmake/Modules/FindGflags.cmake";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 581;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: function/macro bodies recorded as scoped actions, not callable; foreach iteration recorded, loop bodies not unrolled; file/string value production recorded as actions, not evaluated";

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


/// One `find_path` / `find_library` / `find_program` / `find_file`
/// search, as data. The filesystem search itself is not performed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Search {
    /// `path`, `library`, `program` or `file`.
    pub kind: &'static str,
    pub variable: &'static str,
    pub names: &'static [&'static str],
    pub hints: &'static [&'static str],
    pub suffixes: &'static [&'static str],
    pub condition: &'static str,
    pub scope: &'static str,
    pub required: bool,
}

/// Variables that must be set for the package to count as found, from
/// `find_package_handle_standard_args`; falls back to every top-level
/// search variable.
pub fn required_variables() -> Vec<&'static str> {
    for action in ACTIONS {
        if action.command == "find_package_handle_standard_args" {
            let mut vars: Vec<&'static str> = Vec::new();
            let mut after_required = false;
            for arg in action.arguments {
                if *arg == "REQUIRED_VARS" { after_required = true; continue; }
                if matches!(*arg, "VERSION_VAR" | "HANDLE_COMPONENTS" | "CONFIG_MODE"
                    | "REASON_FAILURE_MESSAGE" | "NAME_MISMATCHED") { break; }
                if after_required || *arg != "DEFAULT_MSG" { vars.push(*arg); }
            }
            vars.retain(|v| *v != "DEFAULT_MSG");
            if !vars.is_empty() { return vars; }
        }
    }
    SEARCHES.iter().filter(|s| s.scope.is_empty()).map(|s| s.variable).collect()
}

/// Decision stand-in for the module's `*_FOUND` result: every required
/// variable present, truthy and not a `*-NOTFOUND` sentinel.
pub fn is_found(env: &Env) -> bool {
    let required = required_variables();
    !required.is_empty() && required.iter().all(|name| {
        env.get(&expand(name, env)).map_or(false, |v| truthy(v))
    })
}

/// Candidate paths a search would try, in order, given root directories
/// standing in for the hint expansion: hint/name and hint/suffix/name.
pub fn candidate_paths(search: &Search, env: &Env) -> Vec<String> {
    let mut out = Vec::new();
    for hint in search.hints {
        let hint = expand(hint, env);
        if hint.is_empty() { continue; }
        for name in search.names {
            out.push(format!("{hint}/{name}"));
            for suffix in search.suffixes {
                out.push(format!("{hint}/{suffix}/{name}"));
            }
        }
    }
    out
}


/// Every variable assignment in the original, in source order.
pub const ASSIGNMENTS: &[Assignment] = &[
    Assignment { name: "GFLAGS_ROOT_DIR", value: "$ENV{GFLAGS_ROOT_DIR}", mode: "set", condition: "(NOT (DEFINED GFLAGS_ROOT_DIR) AND (DEFINED ENV{GFLAGS_ROOT_DIR}))", scope: "", cache: "" },
    Assignment { name: "GFLAGS_ROOT_DIR", value: "", mode: "set", condition: "(NOT (DEFINED GFLAGS_ROOT_DIR) AND NOT (DEFINED ENV{GFLAGS_ROOT_DIR}))", scope: "", cache: "" },
    Assignment { name: "GFLAGS_ROOT_DIR_INCLUDE", value: "${GFLAGS_ROOT_DIR}/include", mode: "set", condition: "(DEFINED GFLAGS_ROOT_DIR)", scope: "", cache: "" },
    Assignment { name: "GFLAGS_ROOT_DIR_LIB", value: "${GFLAGS_ROOT_DIR}/lib", mode: "set", condition: "(DEFINED GFLAGS_ROOT_DIR)", scope: "", cache: "" },
    Assignment { name: "CMAKE_FIND_LIBRARY_PREFIXES", value: "${CALLERS_CMAKE_FIND_LIBRARY_PREFIXES}", mode: "set", condition: "(MSVC)", scope: "macro:GFLAGS_RESET_FIND_LIBRARY_PREFIX", cache: "" },
    Assignment { name: "GFLAGS_FOUND", value: "", mode: "unset", condition: "", scope: "macro:GFLAGS_REPORT_NOT_FOUND", cache: "" },
    Assignment { name: "GFLAGS_INCLUDE_DIRS", value: "", mode: "unset", condition: "", scope: "macro:GFLAGS_REPORT_NOT_FOUND", cache: "" },
    Assignment { name: "GFLAGS_LIBRARIES", value: "", mode: "unset", condition: "", scope: "macro:GFLAGS_REPORT_NOT_FOUND", cache: "" },
    Assignment { name: "GFLAGS_NAMESPACE", value: "", mode: "set", condition: "", scope: "macro:GFLAGS_REPORT_NOT_FOUND", cache: "STRING" },
    Assignment { name: "GFLAGS_NAMESPACE", value: "", mode: "set", condition: "", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_TRY_COMPILE", cache: "PARENT_SCOPE" },
    Assignment { name: "CMAKE_REQUIRED_INCLUDES", value: "${GFLAGS_INCLUDE_DIR}", mode: "set", condition: "", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_TRY_COMPILE", cache: "" },
    Assignment { name: "CMAKE_REQUIRED_LIBRARIES", value: "${GFLAGS_LIBRARY} ${GFLAGS_LINK_LIBRARIES}", mode: "set", condition: "", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_TRY_COMPILE", cache: "" },
    Assignment { name: "GFLAGS_NAMESPACE", value: "google", mode: "set", condition: "(GFLAGS_IN_GOOGLE_NAMESPACE)", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_TRY_COMPILE", cache: "PARENT_SCOPE" },
    Assignment { name: "CMAKE_REQUIRED_INCLUDES", value: "${GFLAGS_INCLUDE_DIR}", mode: "set", condition: "", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_TRY_COMPILE", cache: "" },
    Assignment { name: "CMAKE_REQUIRED_LIBRARIES", value: "${GFLAGS_LIBRARY} ${GFLAGS_LINK_LIBRARIES}", mode: "set", condition: "", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_TRY_COMPILE", cache: "" },
    Assignment { name: "GFLAGS_NAMESPACE", value: "gflags", mode: "set", condition: "(GFLAGS_IN_GFLAGS_NAMESPACE)", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_TRY_COMPILE", cache: "PARENT_SCOPE" },
    Assignment { name: "GFLAGS_NAMESPACE", value: "", mode: "set", condition: "", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_REGEX", cache: "PARENT_SCOPE" },
    Assignment { name: "GFLAGS_HEADER_FILE", value: "${GFLAGS_INCLUDE_DIR}/gflags/gflags.h", mode: "set", condition: "", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_REGEX", cache: "" },
    Assignment { name: "GFLAGS_NAMESPACE", value: "${GFLAGS_NAMESPACE}", mode: "set", condition: "(GFLAGS_NAMESPACE STREQUAL google OR GFLAGS_NAMESPACE STREQUAL gflags)", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_REGEX", cache: "PARENT_SCOPE" },
    Assignment { name: "GFLAGS_DECLARE_FILE", value: "${GFLAGS_INCLUDE_DIR}/gflags/gflags_declare.h", mode: "set", condition: "", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_REGEX", cache: "" },
    Assignment { name: "GFLAGS_NAMESPACE", value: "${GFLAGS_NAMESPACE}", mode: "set", condition: "(GFLAGS_NAMESPACE STREQUAL google OR GFLAGS_NAMESPACE STREQUAL gflags)", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_REGEX", cache: "PARENT_SCOPE" },
    Assignment { name: "GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION", value: "TRUE", mode: "set", condition: "(NOT DEFINED GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION AND NOT GFLAGS_INCLUDE_DIR_HINTS AND NOT GFLAGS_LIBRARY_DIR_HINTS)", scope: "", cache: "" },
    Assignment { name: "FOUND_INSTALLED_GFLAGS_CMAKE_CONFIGURATION", value: "${gflags_FOUND}", mode: "set", condition: "(GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION)", scope: "", cache: "" },
    Assignment { name: "CHECK_GFLAGS_IMPORTED_TARGET_NAMES", value: "gflags-shared gflags-static gflags_nothreads-shared gflags_nothreads-static", mode: "append", condition: "(GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION) AND (gflags_FOUND) AND (${gflags_VERSION} VERSION_LESS 2.1.3 AND NOT TARGET ${gflags_LIBRARIES})", scope: "", cache: "" },
    Assignment { name: "gflags_LIBRARIES", value: "${CHECK_GFLAGS_TARGET}", mode: "set", condition: "(GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION) AND (gflags_FOUND) AND (${gflags_VERSION} VERSION_LESS 2.1.3 AND NOT TARGET ${gflags_LIBRARIES}) AND (FOREACH CHECK_GFLAGS_TARGET ${CHECK_GFLAGS_IMPORTED_TARGET_NAMES}) AND (TARGET ${CHECK_GFLAGS_TARGET})", scope: "", cache: "" },
    Assignment { name: "FOUND_INSTALLED_GFLAGS_CMAKE_CONFIGURATION", value: "FALSE", mode: "set", condition: "(GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION) AND (gflags_FOUND) AND (${gflags_VERSION} VERSION_LESS 2.1.3 AND NOT TARGET ${gflags_LIBRARIES}) AND (NOT TARGET ${gflags_LIBRARIES})", scope: "", cache: "" },
    Assignment { name: "GFLAGS_FOUND", value: "${gflags_FOUND}", mode: "set", condition: "(GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION) AND (FOUND_INSTALLED_GFLAGS_CMAKE_CONFIGURATION)", scope: "", cache: "" },
    Assignment { name: "GFLAGS_INCLUDE_DIR", value: "${gflags_INCLUDE_DIR}", mode: "set", condition: "(GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION) AND (FOUND_INSTALLED_GFLAGS_CMAKE_CONFIGURATION)", scope: "", cache: "" },
    Assignment { name: "GFLAGS_LIBRARY", value: "${gflags_LIBRARIES}", mode: "set", condition: "(GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION) AND (FOUND_INSTALLED_GFLAGS_CMAKE_CONFIGURATION)", scope: "", cache: "" },
    Assignment { name: "CALLERS_CMAKE_FIND_LIBRARY_PREFIXES", value: "${CMAKE_FIND_LIBRARY_PREFIXES}", mode: "set", condition: "(NOT GFLAGS_FOUND) AND (MSVC)", scope: "", cache: "" },
    Assignment { name: "CMAKE_FIND_LIBRARY_PREFIXES", value: "lib  ${CMAKE_FIND_LIBRARY_PREFIXES}", mode: "set", condition: "(NOT GFLAGS_FOUND) AND (MSVC)", scope: "", cache: "" },
    Assignment { name: "GFLAGS_CHECK_INCLUDE_DIRS", value: "${GFLAGS_ROOT_DIR_INCLUDE} /usr/local/include /usr/local/homebrew/include /opt/local/var/macports/software /opt/local/include /usr/include /opt/lib/gflags/include", mode: "append", condition: "(NOT GFLAGS_FOUND)", scope: "", cache: "" },
    Assignment { name: "GFLAGS_CHECK_PATH_SUFFIXES", value: "gflags/include gflags/Include", mode: "append", condition: "(NOT GFLAGS_FOUND)", scope: "", cache: "" },
    Assignment { name: "GFLAGS_CHECK_LIBRARY_DIRS", value: "${GFLAGS_ROOT_DIR_LIB} /usr/local/lib /usr/local/homebrew/lib /opt/local/lib /usr/lib /opt/lib/gflags/lib", mode: "append", condition: "(NOT GFLAGS_FOUND)", scope: "", cache: "" },
    Assignment { name: "GFLAGS_CHECK_LIBRARY_SUFFIXES", value: "gflags/lib gflags/Lib", mode: "append", condition: "(NOT GFLAGS_FOUND)", scope: "", cache: "" },
    Assignment { name: "GFLAGS_LINK_LIBRARIES", value: "${CMAKE_THREAD_LIBS_INIT}", mode: "set", condition: "(NOT GFLAGS_FOUND)", scope: "", cache: "" },
    Assignment { name: "GFLAGS_LINK_LIBRARIES", value: "shlwapi.lib", mode: "append", condition: "(NOT GFLAGS_FOUND) AND (WIN32) AND (HAVE_SHLWAPI)", scope: "", cache: "" },
    Assignment { name: "GFLAGS_FOUND", value: "TRUE", mode: "set", condition: "(NOT GFLAGS_FOUND)", scope: "", cache: "" },
    Assignment { name: "GFLAGS_NAMESPACE", value: "${GFLAGS_NAMESPACE}", mode: "set", condition: "(NOT GFLAGS_FOUND)", scope: "", cache: "STRING" },
    Assignment { name: "GFLAGS_INCLUDE_DIRS", value: "${GFLAGS_INCLUDE_DIR}", mode: "set", condition: "(GFLAGS_FOUND)", scope: "", cache: "" },
    Assignment { name: "GFLAGS_LIBRARIES", value: "${GFLAGS_LIBRARY} ${GFLAGS_LINK_LIBRARIES}", mode: "set", condition: "(GFLAGS_FOUND)", scope: "", cache: "" },
];

/// Every non-assignment command in the original, in source order,
/// recorded as an action rather than executed.
pub const ACTIONS: &[Action] = &[
    Action { command: "macro", subject: "GFLAGS_RESET_FIND_LIBRARY_PREFIX", arguments: &[], condition: "", scope: "" },
    Action { command: "macro", subject: "GFLAGS_REPORT_NOT_FOUND", arguments: &["REASON_MSG"], condition: "", scope: "" },
    Action { command: "mark_as_advanced", subject: "CLEAR", arguments: &["GFLAGS_INCLUDE_DIR", "GFLAGS_LIBRARY", "GFLAGS_NAMESPACE"], condition: "", scope: "macro:GFLAGS_REPORT_NOT_FOUND" },
    Action { command: "gflags_reset_find_library_prefix", subject: "", arguments: &[], condition: "", scope: "macro:GFLAGS_REPORT_NOT_FOUND" },
    Action { command: "message", subject: "STATUS", arguments: &["Failed to find gflags - ", "${REASON_MSG}", "${ARGN}"], condition: "(Gflags_FIND_QUIETLY)", scope: "macro:GFLAGS_REPORT_NOT_FOUND" },
    Action { command: "message", subject: "FATAL_ERROR", arguments: &["Failed to find gflags - ", "${REASON_MSG}", "${ARGN}"], condition: "(NOT (Gflags_FIND_QUIETLY) AND (Gflags_FIND_REQUIRED))", scope: "macro:GFLAGS_REPORT_NOT_FOUND" },
    Action { command: "message", subject: "STATUS", arguments: &["Failed to find gflags - ", "${REASON_MSG}", "${ARGN}"], condition: "(NOT (Gflags_FIND_QUIETLY) AND NOT (Gflags_FIND_REQUIRED))", scope: "macro:GFLAGS_REPORT_NOT_FOUND" },
    Action { command: "return", subject: "", arguments: &[], condition: "", scope: "macro:GFLAGS_REPORT_NOT_FOUND" },
    Action { command: "function", subject: "GFLAGS_CHECK_VARS_DEFINED", arguments: &[], condition: "", scope: "" },
    Action { command: "foreach", subject: "CHECK_VAR", arguments: &["${ARGN}"], condition: "", scope: "function:GFLAGS_CHECK_VARS_DEFINED" },
    Action { command: "message", subject: "FATAL_ERROR", arguments: &["Ceres Bug: ${CHECK_VAR} is not defined."], condition: "(FOREACH CHECK_VAR ${ARGN}) AND (NOT DEFINED ${CHECK_VAR})", scope: "function:GFLAGS_CHECK_VARS_DEFINED" },
    Action { command: "function", subject: "GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_TRY_COMPILE", arguments: &[], condition: "", scope: "" },
    Action { command: "gflags_check_vars_defined", subject: "GFLAGS_INCLUDE_DIR", arguments: &["GFLAGS_LIBRARY"], condition: "", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_TRY_COMPILE" },
    Action { command: "include", subject: "CheckCXXSourceCompiles", arguments: &[], condition: "", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_TRY_COMPILE" },
    Action { command: "check_cxx_source_compiles", subject: "#include <gflags/gflags.h>\n     int main(int argc, char * argv[]) {\n       google::ParseCommandLineFlags(&argc, &argv, true);\n       return 0;\n     }", arguments: &["GFLAGS_IN_GOOGLE_NAMESPACE"], condition: "", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_TRY_COMPILE" },
    Action { command: "return", subject: "", arguments: &[], condition: "(GFLAGS_IN_GOOGLE_NAMESPACE)", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_TRY_COMPILE" },
    Action { command: "check_cxx_source_compiles", subject: "#include <gflags/gflags.h>\n     int main(int argc, char * argv[]) {\n        gflags::ParseCommandLineFlags(&argc, &argv, true);\n        return 0;\n     }", arguments: &["GFLAGS_IN_GFLAGS_NAMESPACE"], condition: "", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_TRY_COMPILE" },
    Action { command: "return", subject: "", arguments: &[], condition: "(GFLAGS_IN_GFLAGS_NAMESPACE)", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_TRY_COMPILE" },
    Action { command: "function", subject: "GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_REGEX", arguments: &[], condition: "", scope: "" },
    Action { command: "gflags_check_vars_defined", subject: "GFLAGS_INCLUDE_DIR", arguments: &[], condition: "", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_REGEX" },
    Action { command: "gflags_report_not_found", subject: "Could not find file: ${GFLAGS_HEADER_FILE} ", arguments: &["containing namespace information in gflags install located at: ", "${GFLAGS_INCLUDE_DIR}."], condition: "(NOT EXISTS ${GFLAGS_HEADER_FILE})", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_REGEX" },
    Action { command: "file", subject: "READ", arguments: &["${GFLAGS_HEADER_FILE}", "GFLAGS_HEADER_FILE_CONTENTS"], condition: "", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_REGEX" },
    Action { command: "string", subject: "REGEX", arguments: &["MATCH", "namespace [A-Za-z]+", "GFLAGS_NAMESPACE", "${GFLAGS_HEADER_FILE_CONTENTS}"], condition: "", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_REGEX" },
    Action { command: "string", subject: "REGEX", arguments: &["REPLACE", "namespace ([A-Za-z]+)", "\\1", "GFLAGS_NAMESPACE", "${GFLAGS_NAMESPACE}"], condition: "", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_REGEX" },
    Action { command: "gflags_report_not_found", subject: "Failed to extract gflags namespace from header file: ", arguments: &["${GFLAGS_HEADER_FILE}."], condition: "(NOT GFLAGS_NAMESPACE)", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_REGEX" },
    Action { command: "return", subject: "", arguments: &[], condition: "(GFLAGS_NAMESPACE STREQUAL google OR GFLAGS_NAMESPACE STREQUAL gflags)", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_REGEX" },
    Action { command: "gflags_report_not_found", subject: "Could not find file: ${GFLAGS_DECLARE_FILE} ", arguments: &["containing namespace information in gflags install located at: ", "${GFLAGS_INCLUDE_DIR}."], condition: "(NOT EXISTS ${GFLAGS_DECLARE_FILE})", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_REGEX" },
    Action { command: "file", subject: "READ", arguments: &["${GFLAGS_DECLARE_FILE}", "GFLAGS_DECLARE_FILE_CONTENTS"], condition: "", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_REGEX" },
    Action { command: "string", subject: "REGEX", arguments: &["MATCH", "#define GFLAGS_NAMESPACE [A-Za-z]+", "GFLAGS_NAMESPACE", "${GFLAGS_DECLARE_FILE_CONTENTS}"], condition: "", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_REGEX" },
    Action { command: "string", subject: "REGEX", arguments: &["REPLACE", "#define GFLAGS_NAMESPACE ([A-Za-z]+)", "\\1", "GFLAGS_NAMESPACE", "${GFLAGS_NAMESPACE}"], condition: "", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_REGEX" },
    Action { command: "gflags_report_not_found", subject: "Failed to extract gflags namespace from declare file: ", arguments: &["${GFLAGS_DECLARE_FILE}."], condition: "(NOT GFLAGS_NAMESPACE)", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_REGEX" },
    Action { command: "return", subject: "", arguments: &[], condition: "(GFLAGS_NAMESPACE STREQUAL google OR GFLAGS_NAMESPACE STREQUAL gflags)", scope: "function:GFLAGS_CHECK_GFLAGS_NAMESPACE_USING_REGEX" },
    Action { command: "message", subject: "STATUS", arguments: &["No preference for use of exported gflags CMake configuration ", "set, and no hints for include/library directories provided. ", "Defaulting to preferring an installed/exported gflags CMake configuration ", "if available."], condition: "(NOT DEFINED GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION AND NOT GFLAGS_INCLUDE_DIR_HINTS AND NOT GFLAGS_LIBRARY_DIR_HINTS)", scope: "" },
    Action { command: "find_package", subject: "gflags", arguments: &["QUIET", "NO_MODULE", "NO_CMAKE_PACKAGE_REGISTRY", "NO_CMAKE_BUILDS_PATH"], condition: "(GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION)", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["Found installed version of gflags: ${gflags_DIR}"], condition: "(GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION) AND (gflags_FOUND)", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["Failed to find installed gflags CMake configuration, ", "searching for gflags build directories exported with CMake."], condition: "(GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION) AND (NOT (gflags_FOUND))", scope: "" },
    Action { command: "find_package", subject: "gflags", arguments: &["QUIET", "NO_MODULE", "NO_CMAKE_BUILDS_PATH"], condition: "(GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION) AND (NOT (gflags_FOUND))", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["Found exported gflags build directory: ${gflags_DIR}"], condition: "(GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION) AND (NOT (gflags_FOUND)) AND (gflags_FOUND)", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["Detected broken gflags install in: ${gflags_DIR}, ", "version: ${gflags_VERSION} <= 2.1.2 which defines gflags_LIBRARIES = ", "${gflags_LIBRARIES} which is not an imported CMake target, see: ", "https://github.com/gflags/gflags/issues/110.  Attempting to fix by ", "detecting correct gflags target."], condition: "(GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION) AND (gflags_FOUND) AND (${gflags_VERSION} VERSION_LESS 2.1.3 AND NOT TARGET ${gflags_LIBRARIES})", scope: "" },
    Action { command: "foreach", subject: "CHECK_GFLAGS_TARGET", arguments: &["${CHECK_GFLAGS_IMPORTED_TARGET_NAMES}"], condition: "(GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION) AND (gflags_FOUND) AND (${gflags_VERSION} VERSION_LESS 2.1.3 AND NOT TARGET ${gflags_LIBRARIES})", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["Found valid gflags target: ${CHECK_GFLAGS_TARGET}, ", "updating gflags_LIBRARIES."], condition: "(GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION) AND (gflags_FOUND) AND (${gflags_VERSION} VERSION_LESS 2.1.3 AND NOT TARGET ${gflags_LIBRARIES}) AND (FOREACH CHECK_GFLAGS_TARGET ${CHECK_GFLAGS_IMPORTED_TARGET_NAMES}) AND (TARGET ${CHECK_GFLAGS_TARGET})", scope: "" },
    Action { command: "break", subject: "", arguments: &[], condition: "(GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION) AND (gflags_FOUND) AND (${gflags_VERSION} VERSION_LESS 2.1.3 AND NOT TARGET ${gflags_LIBRARIES}) AND (FOREACH CHECK_GFLAGS_TARGET ${CHECK_GFLAGS_IMPORTED_TARGET_NAMES}) AND (TARGET ${CHECK_GFLAGS_TARGET})", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["Failed to fix detected broken gflags install in: ", "${gflags_DIR}, version: ${gflags_VERSION} <= 2.1.2, none of the ", "imported targets for gflags: ${CHECK_GFLAGS_IMPORTED_TARGET_NAMES} ", "are defined.  Will continue with a manual search for gflags ", "components.  We recommend you build/install a version of gflags > ", "2.1.2 (or master)."], condition: "(GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION) AND (gflags_FOUND) AND (${gflags_VERSION} VERSION_LESS 2.1.3 AND NOT TARGET ${gflags_LIBRARIES}) AND (NOT TARGET ${gflags_LIBRARIES})", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["Detected gflags version: ${gflags_VERSION}"], condition: "(GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION) AND (FOUND_INSTALLED_GFLAGS_CMAKE_CONFIGURATION)", scope: "" },
    Action { command: "gflags_check_gflags_namespace_using_regex", subject: "", arguments: &[], condition: "(GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION) AND (FOUND_INSTALLED_GFLAGS_CMAKE_CONFIGURATION)", scope: "" },
    Action { command: "gflags_report_not_found", subject: "Failed to determine gflags namespace using regex for gflags ", arguments: &["version: ${gflags_VERSION} exported here: ${gflags_DIR} using CMake."], condition: "(GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION) AND (FOUND_INSTALLED_GFLAGS_CMAKE_CONFIGURATION) AND (NOT GFLAGS_NAMESPACE)", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["Failed to find an installed/exported CMake configuration ", "for gflags, will perform search for installed gflags components."], condition: "(GFLAGS_PREFER_EXPORTED_GFLAGS_CMAKE_CONFIGURATION) AND (NOT (FOUND_INSTALLED_GFLAGS_CMAKE_CONFIGURATION))", scope: "" },
    Action { command: "gflags_report_not_found", subject: "Could not find gflags include directory, set GFLAGS_INCLUDE_DIR ", arguments: &["to directory containing gflags/gflags.h"], condition: "(NOT GFLAGS_FOUND) AND (NOT GFLAGS_INCLUDE_DIR OR NOT EXISTS ${GFLAGS_INCLUDE_DIR})", scope: "" },
    Action { command: "gflags_report_not_found", subject: "Could not find gflags library, set GFLAGS_LIBRARY ", arguments: &["to full path to libgflags."], condition: "(NOT GFLAGS_FOUND) AND (NOT GFLAGS_LIBRARY OR NOT EXISTS ${GFLAGS_LIBRARY})", scope: "" },
    Action { command: "find_package", subject: "Threads", arguments: &["QUIET"], condition: "(NOT GFLAGS_FOUND)", scope: "" },
    Action { command: "include", subject: "CheckIncludeFileCXX", arguments: &[], condition: "(NOT GFLAGS_FOUND) AND (WIN32)", scope: "" },
    Action { command: "check_include_file_cxx", subject: "shlwapi.h", arguments: &["HAVE_SHLWAPI"], condition: "(NOT GFLAGS_FOUND) AND (WIN32)", scope: "" },
    Action { command: "gflags_check_gflags_namespace_using_try_compile", subject: "", arguments: &[], condition: "(NOT GFLAGS_FOUND) AND (GFLAGS_INCLUDE_DIR AND NOT GFLAGS_NAMESPACE)", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["Failed to find gflags namespace using ", "check_cxx_source_compiles(), trying namespace regex instead, ", "this is expected on Windows."], condition: "(NOT GFLAGS_FOUND) AND (GFLAGS_INCLUDE_DIR AND NOT GFLAGS_NAMESPACE) AND (NOT GFLAGS_NAMESPACE)", scope: "" },
    Action { command: "gflags_check_gflags_namespace_using_regex", subject: "", arguments: &[], condition: "(NOT GFLAGS_FOUND) AND (GFLAGS_INCLUDE_DIR AND NOT GFLAGS_NAMESPACE) AND (NOT GFLAGS_NAMESPACE)", scope: "" },
    Action { command: "gflags_report_not_found", subject: "Failed to determine gflags namespace either by ", arguments: &["check_cxx_source_compiles(), or namespace regex."], condition: "(NOT GFLAGS_FOUND) AND (GFLAGS_INCLUDE_DIR AND NOT GFLAGS_NAMESPACE) AND (NOT GFLAGS_NAMESPACE) AND (NOT GFLAGS_NAMESPACE)", scope: "" },
    Action { command: "gflags_report_not_found", subject: "Caller defined GFLAGS_NAMESPACE:", arguments: &[" ${GFLAGS_NAMESPACE} is not valid, not google or gflags."], condition: "(NOT GFLAGS_FOUND) AND (GFLAGS_NAMESPACE AND NOT GFLAGS_NAMESPACE STREQUAL google AND NOT GFLAGS_NAMESPACE STREQUAL gflags)", scope: "" },
    Action { command: "gflags_report_not_found", subject: "Caller defined GFLAGS_INCLUDE_DIR:", arguments: &[" ${GFLAGS_INCLUDE_DIR} does not contain gflags/gflags.h header."], condition: "(NOT GFLAGS_FOUND) AND (GFLAGS_INCLUDE_DIR AND NOT EXISTS ${GFLAGS_INCLUDE_DIR}/gflags/gflags.h)", scope: "" },
    Action { command: "string", subject: "TOLOWER", arguments: &["${GFLAGS_LIBRARY}", "LOWERCASE_GFLAGS_LIBRARY"], condition: "(NOT GFLAGS_FOUND)", scope: "" },
    Action { command: "gflags_report_not_found", subject: "Caller defined GFLAGS_LIBRARY: ", arguments: &["${GFLAGS_LIBRARY} does not match gflags."], condition: "(NOT GFLAGS_FOUND) AND (GFLAGS_LIBRARY AND NOT ${LOWERCASE_GFLAGS_LIBRARY} MATCHES .*gflags[^/]*)", scope: "" },
    Action { command: "gflags_reset_find_library_prefix", subject: "", arguments: &[], condition: "(NOT GFLAGS_FOUND)", scope: "" },
    Action { command: "include", subject: "FindPackageHandleStandardArgs", arguments: &[], condition: "", scope: "" },
    Action { command: "find_package_handle_standard_args", subject: "GFLAGS", arguments: &["DEFAULT_MSG", "GFLAGS_INCLUDE_DIRS", "GFLAGS_LIBRARIES", "GFLAGS_NAMESPACE"], condition: "", scope: "" },
    Action { command: "mark_as_advanced", subject: "FORCE", arguments: &["GFLAGS_INCLUDE_DIR", "GFLAGS_LIBRARY", "GFLAGS_NAMESPACE", "gflags_DIR"], condition: "(GFLAGS_FOUND)", scope: "" },
];

/// Every filesystem search in the original, in source order.
pub const SEARCHES: &[Search] = &[
    Search { kind: "path", variable: "GFLAGS_INCLUDE_DIR", names: &["gflags/gflags.h"], hints: &["${GFLAGS_INCLUDE_DIR_HINTS}", "${GFLAGS_CHECK_INCLUDE_DIRS}"], suffixes: &["${GFLAGS_CHECK_PATH_SUFFIXES}"], condition: "(NOT GFLAGS_FOUND)", scope: "", required: false },
    Search { kind: "library", variable: "GFLAGS_LIBRARY", names: &["gflags"], hints: &["${GFLAGS_LIBRARY_DIR_HINTS}", "${GFLAGS_CHECK_LIBRARY_DIRS}"], suffixes: &["${GFLAGS_CHECK_LIBRARY_SUFFIXES}"], condition: "(NOT GFLAGS_FOUND)", scope: "", required: false },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_identity() {
        assert_eq!(ORIGINAL_PATH, "build_files/cmake/Modules/FindGflags.cmake");
        assert_eq!(ORIGINAL_LINES, 581);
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
    fn searches_recorded() {
        assert_eq!(SEARCHES.len(), 2);
        assert!(!is_found(&Env::new()));
    }
}
