//! Conversion of upstream Blender build file `build_files/cmake/buildinfo.cmake`.
//!
//! Build-system logic as data plus decision functions over stand-ins:
//! assignments, searches, external projects and other commands are
//! recorded in tables below; CMake execution itself is not performed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/cmake/buildinfo.cmake";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 210;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: git queries and file write/copy recorded as actions; branch/hash decisions and header rendering implemented";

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


/// Fields written into `buildinfo.h`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildInfo {
    pub hash: String,
    pub commit_timestamp: i64,
    pub branch: String,
    pub date: String,
    pub time: String,
}

impl Default for BuildInfo {
    fn default() -> Self {
        BuildInfo {
            hash: "unknown".to_string(),
            commit_timestamp: 0,
            branch: "unknown".to_string(),
            date: String::new(),
            time: String::new(),
        }
    }
}

/// Branch decision for a detached HEAD: reachable from `main`/release
/// branches means `main`; a tag pointing at HEAD names the branch;
/// otherwise it stays `unknown`. Git queries are recorded actions.
pub fn detached_head_branch(reachable_from_main: bool, tag_at_head: Option<&str>) -> String {
    if reachable_from_main {
        "main".to_string()
    } else if let Some(tag) = tag_at_head.filter(|t| !t.is_empty()) {
        tag.to_string()
    } else {
        "unknown".to_string()
    }
}

/// Append the `(modified)` marker when the tree is dirty or has
/// unpushed commits.
pub fn branch_with_modified_marker(branch: &str, dirty: bool, unpushed: bool) -> String {
    if dirty || unpushed { format!("{branch} (modified)") } else { branch.to_string() }
}

/// Render the `buildinfo.h.txt` content exactly as the original's
/// `file(WRITE ...)` would, before the copy-if-different step.
pub fn render_buildinfo_header(info: &BuildInfo) -> String {
    format!(
        "#define BUILD_HASH \"{}\"\n#define BUILD_COMMIT_TIMESTAMP {}\n#define BUILD_BRANCH \"{}\"\n#define BUILD_DATE \"{}\"\n#define BUILD_TIME \"{}\"\n#include \"buildinfo_static.h\"\n",
        info.hash, info.commit_timestamp, info.branch, info.date, info.time
    )
}


/// Every variable assignment in the original, in source order.
pub const ASSIGNMENTS: &[Assignment] = &[
    Assignment { name: "MY_WC_HASH", value: "unknown", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MY_WC_BRANCH", value: "unknown", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MY_WC_COMMIT_TIMESTAMP", value: "0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MY_WC_BRANCH", value: "main", mode: "set", condition: "(EXISTS ${SOURCE_DIR}/.git) AND (MY_WC_BRANCH STREQUAL HEAD) AND (NOT _git_contains_check STREQUAL )", scope: "", cache: "" },
    Assignment { name: "MY_WC_BRANCH", value: "main", mode: "set", condition: "(EXISTS ${SOURCE_DIR}/.git) AND (MY_WC_BRANCH STREQUAL HEAD) AND (NOT (NOT _git_contains_check STREQUAL )) AND (_git_tag_hashes MATCHES ${_git_head_hash})", scope: "", cache: "" },
    Assignment { name: "MY_WC_BRANCH", value: "${_branch}", mode: "set", condition: "(EXISTS ${SOURCE_DIR}/.git) AND (MY_WC_BRANCH STREQUAL HEAD) AND (NOT (NOT _git_contains_check STREQUAL )) AND (NOT (_git_tag_hashes MATCHES ${_git_head_hash})) AND (FOREACH _branch ${_git_contains_branches}) AND (NOT ${_branch} MATCHES \\(HEAD.*)", scope: "", cache: "" },
    Assignment { name: "_branch", value: "", mode: "unset", condition: "(EXISTS ${SOURCE_DIR}/.git) AND (MY_WC_BRANCH STREQUAL HEAD) AND (NOT (NOT _git_contains_check STREQUAL )) AND (NOT (_git_tag_hashes MATCHES ${_git_head_hash}))", scope: "", cache: "" },
    Assignment { name: "_git_contains_branches", value: "", mode: "unset", condition: "(EXISTS ${SOURCE_DIR}/.git) AND (MY_WC_BRANCH STREQUAL HEAD) AND (NOT (NOT _git_contains_check STREQUAL )) AND (NOT (_git_tag_hashes MATCHES ${_git_head_hash}))", scope: "", cache: "" },
    Assignment { name: "_git_tag_hashes", value: "", mode: "unset", condition: "(EXISTS ${SOURCE_DIR}/.git) AND (MY_WC_BRANCH STREQUAL HEAD) AND (NOT (NOT _git_contains_check STREQUAL ))", scope: "", cache: "" },
    Assignment { name: "_git_head_hash", value: "", mode: "unset", condition: "(EXISTS ${SOURCE_DIR}/.git) AND (MY_WC_BRANCH STREQUAL HEAD) AND (NOT (NOT _git_contains_check STREQUAL ))", scope: "", cache: "" },
    Assignment { name: "_git_contains_check", value: "", mode: "unset", condition: "(EXISTS ${SOURCE_DIR}/.git) AND (MY_WC_BRANCH STREQUAL HEAD)", scope: "", cache: "" },
    Assignment { name: "_git_below_check", value: "", mode: "unset", condition: "(EXISTS ${SOURCE_DIR}/.git) AND (NOT (MY_WC_BRANCH STREQUAL HEAD))", scope: "", cache: "" },
    Assignment { name: "MY_WC_COMMIT_TIMESTAMP", value: "0", mode: "set", condition: "(EXISTS ${SOURCE_DIR}/.git) AND (MY_WC_COMMIT_TIMESTAMP STREQUAL )", scope: "", cache: "" },
    Assignment { name: "_git_unpushed_log", value: "", mode: "unset", condition: "(EXISTS ${SOURCE_DIR}/.git) AND (NOT (NOT _git_changed_files STREQUAL ))", scope: "", cache: "" },
    Assignment { name: "_git_changed_files", value: "", mode: "unset", condition: "(EXISTS ${SOURCE_DIR}/.git)", scope: "", cache: "" },
    Assignment { name: "MY_WC_HASH", value: "", mode: "unset", condition: "", scope: "", cache: "" },
    Assignment { name: "MY_WC_COMMIT_TIMESTAMP", value: "", mode: "unset", condition: "", scope: "", cache: "" },
    Assignment { name: "MY_WC_BRANCH", value: "", mode: "unset", condition: "", scope: "", cache: "" },
    Assignment { name: "BUILD_DATE", value: "", mode: "unset", condition: "", scope: "", cache: "" },
    Assignment { name: "BUILD_TIME", value: "", mode: "unset", condition: "", scope: "", cache: "" },
];

/// Every non-assignment command in the original, in source order,
/// recorded as an action rather than executed.
pub const ACTIONS: &[Action] = &[
    Action { command: "execute_process", subject: "COMMAND", arguments: &["git", "rev-parse", "--abbrev-ref", "HEAD", "WORKING_DIRECTORY", "${SOURCE_DIR}", "OUTPUT_VARIABLE", "MY_WC_BRANCH", "OUTPUT_STRIP_TRAILING_WHITESPACE"], condition: "(EXISTS ${SOURCE_DIR}/.git)", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["git", "rev-parse", "--short=12", "HEAD", "WORKING_DIRECTORY", "${SOURCE_DIR}", "OUTPUT_VARIABLE", "MY_WC_HASH", "OUTPUT_STRIP_TRAILING_WHITESPACE"], condition: "(EXISTS ${SOURCE_DIR}/.git) AND (MY_WC_BRANCH STREQUAL HEAD)", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["git", "branch", "--list", "main", "blender-v*", "--contains", "${MY_WC_HASH}", "WORKING_DIRECTORY", "${SOURCE_DIR}", "OUTPUT_VARIABLE", "_git_contains_check", "OUTPUT_STRIP_TRAILING_WHITESPACE"], condition: "(EXISTS ${SOURCE_DIR}/.git) AND (MY_WC_BRANCH STREQUAL HEAD)", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["git", "show-ref", "--tags", "-d", "WORKING_DIRECTORY", "${SOURCE_DIR}", "OUTPUT_VARIABLE", "_git_tag_hashes", "OUTPUT_STRIP_TRAILING_WHITESPACE"], condition: "(EXISTS ${SOURCE_DIR}/.git) AND (MY_WC_BRANCH STREQUAL HEAD) AND (NOT (NOT _git_contains_check STREQUAL ))", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["git", "rev-parse", "HEAD", "WORKING_DIRECTORY", "${SOURCE_DIR}", "OUTPUT_VARIABLE", "_git_head_hash", "OUTPUT_STRIP_TRAILING_WHITESPACE"], condition: "(EXISTS ${SOURCE_DIR}/.git) AND (MY_WC_BRANCH STREQUAL HEAD) AND (NOT (NOT _git_contains_check STREQUAL ))", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["git", "branch", "--contains", "${MY_WC_HASH}", "WORKING_DIRECTORY", "${SOURCE_DIR}", "OUTPUT_VARIABLE", "_git_contains_branches", "OUTPUT_STRIP_TRAILING_WHITESPACE"], condition: "(EXISTS ${SOURCE_DIR}/.git) AND (MY_WC_BRANCH STREQUAL HEAD) AND (NOT (NOT _git_contains_check STREQUAL )) AND (NOT (_git_tag_hashes MATCHES ${_git_head_hash}))", scope: "" },
    Action { command: "string", subject: "REGEX", arguments: &["REPLACE", "^\\*[ \t]+", "", "_git_contains_branches", "${_git_contains_branches}"], condition: "(EXISTS ${SOURCE_DIR}/.git) AND (MY_WC_BRANCH STREQUAL HEAD) AND (NOT (NOT _git_contains_check STREQUAL )) AND (NOT (_git_tag_hashes MATCHES ${_git_head_hash}))", scope: "" },
    Action { command: "string", subject: "REGEX", arguments: &["REPLACE", "[\r\n]+", ";", "_git_contains_branches", "${_git_contains_branches}"], condition: "(EXISTS ${SOURCE_DIR}/.git) AND (MY_WC_BRANCH STREQUAL HEAD) AND (NOT (NOT _git_contains_check STREQUAL )) AND (NOT (_git_tag_hashes MATCHES ${_git_head_hash}))", scope: "" },
    Action { command: "string", subject: "REGEX", arguments: &["REPLACE", ";[ \t]+", ";", "_git_contains_branches", "${_git_contains_branches}"], condition: "(EXISTS ${SOURCE_DIR}/.git) AND (MY_WC_BRANCH STREQUAL HEAD) AND (NOT (NOT _git_contains_check STREQUAL )) AND (NOT (_git_tag_hashes MATCHES ${_git_head_hash}))", scope: "" },
    Action { command: "foreach", subject: "_branch", arguments: &["${_git_contains_branches}"], condition: "(EXISTS ${SOURCE_DIR}/.git) AND (MY_WC_BRANCH STREQUAL HEAD) AND (NOT (NOT _git_contains_check STREQUAL )) AND (NOT (_git_tag_hashes MATCHES ${_git_head_hash}))", scope: "" },
    Action { command: "break", subject: "", arguments: &[], condition: "(EXISTS ${SOURCE_DIR}/.git) AND (MY_WC_BRANCH STREQUAL HEAD) AND (NOT (NOT _git_contains_check STREQUAL )) AND (NOT (_git_tag_hashes MATCHES ${_git_head_hash})) AND (FOREACH _branch ${_git_contains_branches}) AND (NOT ${_branch} MATCHES \\(HEAD.*)", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["git", "log", "HEAD..@{u}", "WORKING_DIRECTORY", "${SOURCE_DIR}", "OUTPUT_VARIABLE", "_git_below_check", "OUTPUT_STRIP_TRAILING_WHITESPACE", "ERROR_QUIET"], condition: "(EXISTS ${SOURCE_DIR}/.git) AND (NOT (MY_WC_BRANCH STREQUAL HEAD))", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["git", "rev-parse", "--short=12", "HEAD", "WORKING_DIRECTORY", "${SOURCE_DIR}", "OUTPUT_VARIABLE", "MY_WC_HASH", "OUTPUT_STRIP_TRAILING_WHITESPACE"], condition: "(EXISTS ${SOURCE_DIR}/.git) AND (NOT (MY_WC_BRANCH STREQUAL HEAD)) AND (NOT _git_below_check STREQUAL )", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["git", "rev-parse", "--short=12", "@{u}", "WORKING_DIRECTORY", "${SOURCE_DIR}", "OUTPUT_VARIABLE", "MY_WC_HASH", "OUTPUT_STRIP_TRAILING_WHITESPACE", "ERROR_QUIET"], condition: "(EXISTS ${SOURCE_DIR}/.git) AND (NOT (MY_WC_BRANCH STREQUAL HEAD)) AND (NOT (NOT _git_below_check STREQUAL ))", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["git", "rev-parse", "--short=12", "HEAD", "WORKING_DIRECTORY", "${SOURCE_DIR}", "OUTPUT_VARIABLE", "MY_WC_HASH", "OUTPUT_STRIP_TRAILING_WHITESPACE"], condition: "(EXISTS ${SOURCE_DIR}/.git) AND (NOT (MY_WC_BRANCH STREQUAL HEAD)) AND (NOT (NOT _git_below_check STREQUAL )) AND (MY_WC_HASH STREQUAL )", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["git", "log", "-1", "--format=%ct", "WORKING_DIRECTORY", "${SOURCE_DIR}", "OUTPUT_VARIABLE", "MY_WC_COMMIT_TIMESTAMP", "OUTPUT_STRIP_TRAILING_WHITESPACE"], condition: "(EXISTS ${SOURCE_DIR}/.git)", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["git", "update-index", "-q", "--refresh", "WORKING_DIRECTORY", "${SOURCE_DIR}", "OUTPUT_STRIP_TRAILING_WHITESPACE"], condition: "(EXISTS ${SOURCE_DIR}/.git)", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["git", "diff-index", "--name-only", "HEAD", "--", "WORKING_DIRECTORY", "${SOURCE_DIR}", "OUTPUT_VARIABLE", "_git_changed_files", "OUTPUT_STRIP_TRAILING_WHITESPACE"], condition: "(EXISTS ${SOURCE_DIR}/.git)", scope: "" },
    Action { command: "string", subject: "APPEND", arguments: &["MY_WC_BRANCH", " (modified)"], condition: "(EXISTS ${SOURCE_DIR}/.git) AND (NOT _git_changed_files STREQUAL )", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["git", "log", "@{u}..", "WORKING_DIRECTORY", "${SOURCE_DIR}", "OUTPUT_VARIABLE", "_git_unpushed_log", "OUTPUT_STRIP_TRAILING_WHITESPACE", "ERROR_QUIET"], condition: "(EXISTS ${SOURCE_DIR}/.git) AND (NOT (NOT _git_changed_files STREQUAL ))", scope: "" },
    Action { command: "string", subject: "APPEND", arguments: &["MY_WC_BRANCH", " (modified)"], condition: "(EXISTS ${SOURCE_DIR}/.git) AND (NOT (NOT _git_changed_files STREQUAL )) AND (NOT _git_unpushed_log STREQUAL )", scope: "" },
    Action { command: "string", subject: "TIMESTAMP", arguments: &["BUILD_DATE", "%Y-%m-%d", "UTC"], condition: "(NOT BUILD_DATE)", scope: "" },
    Action { command: "string", subject: "TIMESTAMP", arguments: &["BUILD_TIME", "%H:%M:%S", "UTC"], condition: "(NOT BUILD_TIME)", scope: "" },
    Action { command: "file", subject: "WRITE", arguments: &["buildinfo.h.txt", "#define BUILD_HASH \"${MY_WC_HASH}\"\n", "#define BUILD_COMMIT_TIMESTAMP ${MY_WC_COMMIT_TIMESTAMP}\n", "#define BUILD_BRANCH \"${MY_WC_BRANCH}\"\n", "#define BUILD_DATE \"${BUILD_DATE}\"\n", "#define BUILD_TIME \"${BUILD_TIME}\"\n", "#include \"buildinfo_static.h\"\n"], condition: "", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["${CMAKE_COMMAND}", "-E", "copy_if_different", "buildinfo.h.txt", "buildinfo.h"], condition: "", scope: "" },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_identity() {
        assert_eq!(ORIGINAL_PATH, "build_files/cmake/buildinfo.cmake");
        assert_eq!(ORIGINAL_LINES, 210);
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
        assert!(env.contains_key("MY_WC_HASH"));
    }

    #[test]
    fn buildinfo_rendering() {
        let info = BuildInfo::default();
        assert!(render_buildinfo_header(&info).contains("BUILD_HASH"));
        assert_eq!(detached_head_branch(true, None), "main");
        assert_eq!(branch_with_modified_marker("main", true, false), "main (modified)");
    }
}
