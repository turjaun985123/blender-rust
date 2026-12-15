//! Conversion of upstream Blender build file `build_files/cmake/Modules/FindClangTidy.cmake`.
//!
//! Build-system logic as data plus decision functions over stand-ins:
//! assignments, searches, external projects and other commands are
//! recorded in tables below; CMake execution itself is not performed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/cmake/Modules/FindClangTidy.cmake";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 108;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: execute_process/string value production recorded as actions, not evaluated";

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
    Assignment { name: "CLANG_TIDY_ROOT_DIR", value: "$ENV{CLANG_TIDY_ROOT_DIR}", mode: "set", condition: "(NOT (DEFINED CLANG_TIDY_ROOT_DIR) AND (DEFINED ENV{CLANG_TIDY_ROOT_DIR}))", scope: "", cache: "" },
    Assignment { name: "CLANG_TIDY_ROOT_DIR", value: "", mode: "set", condition: "(NOT (DEFINED CLANG_TIDY_ROOT_DIR) AND NOT (DEFINED ENV{CLANG_TIDY_ROOT_DIR}))", scope: "", cache: "" },
    Assignment { name: "_clang_tidy_SEARCH_DIRS", value: "${CLANG_TIDY_ROOT_DIR} /usr/local/bin", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "CLANG_TIDY_FOUND", value: "FALSE", mode: "set", condition: "(CLANG_TIDY_EXECUTABLE AND NOT EXISTS ${CLANG_TIDY_EXECUTABLE})", scope: "", cache: "" },
    Assignment { name: "CLANG_TIDY_FOUND", value: "TRUE", mode: "set", condition: "(NOT (CLANG_TIDY_EXECUTABLE AND NOT EXISTS ${CLANG_TIDY_EXECUTABLE}) AND (CLANG_TIDY_EXECUTABLE))", scope: "", cache: "" },
    Assignment { name: "CLANG_TIDY_VERSION_MAJOR", value: "0", mode: "set", condition: "(NOT (CLANG_TIDY_EXECUTABLE AND NOT EXISTS ${CLANG_TIDY_EXECUTABLE}) AND (CLANG_TIDY_EXECUTABLE))", scope: "", cache: "" },
    Assignment { name: "CLANG_TIDY_VERSION_MINOR", value: "0", mode: "set", condition: "(NOT (CLANG_TIDY_EXECUTABLE AND NOT EXISTS ${CLANG_TIDY_EXECUTABLE}) AND (CLANG_TIDY_EXECUTABLE))", scope: "", cache: "" },
    Assignment { name: "CLANG_TIDY_VERSION_PATCH", value: "0", mode: "set", condition: "(NOT (CLANG_TIDY_EXECUTABLE AND NOT EXISTS ${CLANG_TIDY_EXECUTABLE}) AND (CLANG_TIDY_EXECUTABLE))", scope: "", cache: "" },
    Assignment { name: "NUM_CLANG_TIDY_VERSION_PARTS", value: "", mode: "unset", condition: "(NOT (CLANG_TIDY_EXECUTABLE AND NOT EXISTS ${CLANG_TIDY_EXECUTABLE}) AND (CLANG_TIDY_EXECUTABLE)) AND (CLANG_TIDY_VERSION_RAW MATCHES LLVM version .*)", scope: "", cache: "" },
    Assignment { name: "CLANG_SEMANTIC_VERSION", value: "", mode: "unset", condition: "(NOT (CLANG_TIDY_EXECUTABLE AND NOT EXISTS ${CLANG_TIDY_EXECUTABLE}) AND (CLANG_TIDY_EXECUTABLE)) AND (CLANG_TIDY_VERSION_RAW MATCHES LLVM version .*)", scope: "", cache: "" },
    Assignment { name: "CLANG_VERSION_PARTS", value: "", mode: "unset", condition: "(NOT (CLANG_TIDY_EXECUTABLE AND NOT EXISTS ${CLANG_TIDY_EXECUTABLE}) AND (CLANG_TIDY_EXECUTABLE)) AND (CLANG_TIDY_VERSION_RAW MATCHES LLVM version .*)", scope: "", cache: "" },
    Assignment { name: "CLANG_TIDY_VERSION", value: "${CLANG_TIDY_VERSION_MAJOR}.\n${CLANG_TIDY_VERSION_MINOR}.\n${CLANG_TIDY_VERSION_PATCH}", mode: "set", condition: "(NOT (CLANG_TIDY_EXECUTABLE AND NOT EXISTS ${CLANG_TIDY_EXECUTABLE}) AND (CLANG_TIDY_EXECUTABLE))", scope: "", cache: "" },
    Assignment { name: "CLANG_TIDY_VERSION_RAW", value: "", mode: "unset", condition: "(NOT (CLANG_TIDY_EXECUTABLE AND NOT EXISTS ${CLANG_TIDY_EXECUTABLE}) AND (CLANG_TIDY_EXECUTABLE))", scope: "", cache: "" },
    Assignment { name: "CLANG_TIDY_FOUND", value: "FALSE", mode: "set", condition: "(NOT (CLANG_TIDY_EXECUTABLE AND NOT EXISTS ${CLANG_TIDY_EXECUTABLE}) AND NOT (CLANG_TIDY_EXECUTABLE))", scope: "", cache: "" },
    Assignment { name: "_clang_tidy_SEARCH_DIRS", value: "", mode: "unset", condition: "", scope: "", cache: "" },
];

/// Every non-assignment command in the original, in source order,
/// recorded as an action rather than executed.
pub const ACTIONS: &[Action] = &[
    Action { command: "message", subject: "WARNING", arguments: &["Cached or directly specified Clang-Tidy executable does not exist."], condition: "(CLANG_TIDY_EXECUTABLE AND NOT EXISTS ${CLANG_TIDY_EXECUTABLE})", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["${CLANG_TIDY_EXECUTABLE}", "-version", "OUTPUT_VARIABLE", "CLANG_TIDY_VERSION_RAW", "ERROR_QUIET", "OUTPUT_STRIP_TRAILING_WHITESPACE"], condition: "(NOT (CLANG_TIDY_EXECUTABLE AND NOT EXISTS ${CLANG_TIDY_EXECUTABLE}) AND (CLANG_TIDY_EXECUTABLE))", scope: "" },
    Action { command: "string", subject: "REGEX", arguments: &["REPLACE", ".*LLVM version ([.0-9]+).*", "\\1", "CLANG_SEMANTIC_VERSION", "${CLANG_TIDY_VERSION_RAW}"], condition: "(NOT (CLANG_TIDY_EXECUTABLE AND NOT EXISTS ${CLANG_TIDY_EXECUTABLE}) AND (CLANG_TIDY_EXECUTABLE)) AND (CLANG_TIDY_VERSION_RAW MATCHES LLVM version .*)", scope: "" },
    Action { command: "string", subject: "REPLACE", arguments: &[".", ";", "CLANG_VERSION_PARTS", "${CLANG_SEMANTIC_VERSION}"], condition: "(NOT (CLANG_TIDY_EXECUTABLE AND NOT EXISTS ${CLANG_TIDY_EXECUTABLE}) AND (CLANG_TIDY_EXECUTABLE)) AND (CLANG_TIDY_VERSION_RAW MATCHES LLVM version .*)", scope: "" },
    Action { command: "list", subject: "LENGTH", arguments: &["CLANG_VERSION_PARTS", "NUM_CLANG_TIDY_VERSION_PARTS"], condition: "(NOT (CLANG_TIDY_EXECUTABLE AND NOT EXISTS ${CLANG_TIDY_EXECUTABLE}) AND (CLANG_TIDY_EXECUTABLE)) AND (CLANG_TIDY_VERSION_RAW MATCHES LLVM version .*)", scope: "" },
    Action { command: "list", subject: "GET", arguments: &["CLANG_VERSION_PARTS", "0", "CLANG_TIDY_VERSION_MAJOR"], condition: "(NOT (CLANG_TIDY_EXECUTABLE AND NOT EXISTS ${CLANG_TIDY_EXECUTABLE}) AND (CLANG_TIDY_EXECUTABLE)) AND (CLANG_TIDY_VERSION_RAW MATCHES LLVM version .*) AND (NUM_CLANG_TIDY_VERSION_PARTS GREATER 0)", scope: "" },
    Action { command: "list", subject: "GET", arguments: &["CLANG_VERSION_PARTS", "1", "CLANG_TIDY_VERSION_MINOR"], condition: "(NOT (CLANG_TIDY_EXECUTABLE AND NOT EXISTS ${CLANG_TIDY_EXECUTABLE}) AND (CLANG_TIDY_EXECUTABLE)) AND (CLANG_TIDY_VERSION_RAW MATCHES LLVM version .*) AND (NUM_CLANG_TIDY_VERSION_PARTS GREATER 1)", scope: "" },
    Action { command: "list", subject: "GET", arguments: &["CLANG_VERSION_PARTS", "2", "CLANG_TIDY_VERSION_PATCH"], condition: "(NOT (CLANG_TIDY_EXECUTABLE AND NOT EXISTS ${CLANG_TIDY_EXECUTABLE}) AND (CLANG_TIDY_EXECUTABLE)) AND (CLANG_TIDY_VERSION_RAW MATCHES LLVM version .*) AND (NUM_CLANG_TIDY_VERSION_PARTS GREATER 2)", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["Found clang-tidy ${CLANG_TIDY_EXECUTABLE} (${CLANG_TIDY_VERSION})"], condition: "(NOT (CLANG_TIDY_EXECUTABLE AND NOT EXISTS ${CLANG_TIDY_EXECUTABLE}) AND (CLANG_TIDY_EXECUTABLE))", scope: "" },
];

/// Every filesystem search in the original, in source order.
pub const SEARCHES: &[Search] = &[
    Search { kind: "program", variable: "CLANG_TIDY_EXECUTABLE", names: &["clang-tidy-12", "clang-tidy-11", "clang-tidy-10", "clang-tidy-9", "clang-tidy-8", "clang-tidy-7", "clang-tidy"], hints: &["${_clang_tidy_SEARCH_DIRS}"], suffixes: &[], condition: "", scope: "", required: false },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_identity() {
        assert_eq!(ORIGINAL_PATH, "build_files/cmake/Modules/FindClangTidy.cmake");
        assert_eq!(ORIGINAL_LINES, 108);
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
        assert!(env.contains_key("_clang_tidy_SEARCH_DIRS"));
    }

    #[test]
    fn searches_recorded() {
        assert_eq!(SEARCHES.len(), 1);
        assert!(!is_found(&Env::new()));
    }
}
