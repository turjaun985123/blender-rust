//! Conversion of upstream Blender build file `build_files/cmake/Modules/GTest.cmake`.
//!
//! Build-system logic as data plus decision functions over stand-ins:
//! assignments, searches, external projects and other commands are
//! recorded in tables below; CMake execution itself is not performed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/cmake/Modules/GTest.cmake";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 412;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: gtest_discover_tests removed upstream and legacy positional/AUTO argument parsing plus add_test registration recorded as actions; source scanning and test planning implemented";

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


/// One test case scanned from source text, as `gtest_add_tests` does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannedTest {
    pub suite: String,
    pub name: String,
    pub disabled: bool,
}

/// Scan source text for `TEST`, `TEST_F`, `TEST_P`, `TYPED_TEST` and
/// `TYPED_TEST_P` declarations and return suite/name pairs in order.
/// This mirrors the original's regex scan, including its blindness to
/// declarations split in ways the pattern cannot see.
pub fn scan_gtest_cases(source: &str) -> Vec<ScannedTest> {
    const MACROS: [&str; 5] = ["TYPED_TEST_P", "TYPED_TEST", "TEST_F", "TEST_P", "TEST"];
    let mut out = Vec::new();
    let bytes = source.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let mut matched = None;
        for m in MACROS {
            if source[i..].starts_with(m) {
                let before_ok = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
                let after = i + m.len();
                let after_ok = after >= bytes.len()
                    || !(bytes[after].is_ascii_alphanumeric() || bytes[after] == b'_');
                if before_ok && after_ok { matched = Some(m); break; }
            }
        }
        if let Some(m) = matched {
            let rest = source[i + m.len()..].trim_start();
            if let Some(inner) = rest.strip_prefix('(') {
                if let Some(close) = inner.find(')') {
                    let args: Vec<&str> = inner[..close].split(',').map(str::trim).collect();
                    if args.len() >= 2 && is_ident(args[0]) && is_ident(args[1]) {
                        out.push(ScannedTest {
                            disabled: args[0].starts_with("DISABLED_")
                                || args[1].starts_with("DISABLED_"),
                            suite: args[0].to_string(),
                            name: args[1].to_string(),
                        });
                    }
                    let after_macro = i + m.len();
                    let skipped = source[after_macro..].len() - rest.len();
                    i = after_macro + skipped + 1 + close + 1;
                    continue;
                }
            }
        }
        i += 1;
    }
    out
}

fn is_ident(s: &str) -> bool {
    !s.is_empty()
        && s.chars().next().map_or(false, |c| c.is_ascii_alphabetic() || c == '_')
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// CTest test name for a scanned case under prefix/suffix.
pub fn ctest_test_name(prefix: &str, test: &ScannedTest, suffix: &str) -> String {
    format!("{prefix}{}.{}{suffix}", test.suite, test.name)
}

/// One planned `add_test` registration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedTest {
    pub name: String,
    pub command: Vec<String>,
    pub disabled: bool,
}

/// Plan the `add_test` registrations `gtest_add_tests` would create
/// for `target` from scanned sources. Registration itself is recorded,
/// not performed.
pub fn plan_gtest_add_tests(
    target: &str,
    sources_text: &str,
    extra_args: &[&str],
    prefix: &str,
    suffix: &str,
) -> Vec<PlannedTest> {
    scan_gtest_cases(sources_text).iter().map(|test| {
        let mut command = vec![
            target.to_string(),
            format!("--gtest_filter={}.{}", test.suite, test.name),
            "--gtest_also_run_disabled_tests".to_string(),
        ];
        command.extend(extra_args.iter().map(|a| a.to_string()));
        PlannedTest { name: ctest_test_name(prefix, test, suffix), command, disabled: test.disabled }
    }).collect()
}


/// Every variable assignment in the original, in source order.
pub const ASSIGNMENTS: &[Assignment] = &[
    Assignment { name: "options", value: "SKIP_DEPENDENCY", mode: "set", condition: "", scope: "function:gtest_add_tests", cache: "" },
    Assignment { name: "oneValueArgs", value: "TARGET WORKING_DIRECTORY TEST_PREFIX TEST_SUFFIX TEST_LIST", mode: "set", condition: "", scope: "function:gtest_add_tests", cache: "" },
    Assignment { name: "multiValueArgs", value: "SOURCES EXTRA_ARGS", mode: "set", condition: "", scope: "function:gtest_add_tests", cache: "" },
    Assignment { name: "allKeywords", value: "${options} ${oneValueArgs} ${multiValueArgs}", mode: "set", condition: "", scope: "function:gtest_add_tests", cache: "" },
    Assignment { name: "sources", value: "", mode: "unset", condition: "", scope: "function:gtest_add_tests", cache: "" },
    Assignment { name: "autoAddSources", value: "YES", mode: "set", condition: "(${ARGV0} IN_LIST allKeywords)", scope: "function:gtest_add_tests", cache: "" },
    Assignment { name: "ARGS_TARGET", value: "${ARGV0}", mode: "set", condition: "(NOT (${ARGV0} IN_LIST allKeywords))", scope: "function:gtest_add_tests", cache: "" },
    Assignment { name: "ARGS_EXTRA_ARGS", value: "${ARGV1}", mode: "set", condition: "(NOT (${ARGV0} IN_LIST allKeywords))", scope: "function:gtest_add_tests", cache: "" },
    Assignment { name: "ARGS_SOURCES", value: "${ARGV}", mode: "set", condition: "(NOT (${ARGV0} IN_LIST allKeywords)) AND (NOT ${ARGV2} STREQUAL AUTO)", scope: "function:gtest_add_tests", cache: "" },
    Assignment { name: "workDir", value: "", mode: "unset", condition: "(NOT ARGS_WORKING_DIRECTORY)", scope: "function:gtest_add_tests", cache: "" },
    Assignment { name: "workDir", value: "WORKING_DIRECTORY ${ARGS_WORKING_DIRECTORY}", mode: "set", condition: "(NOT (NOT ARGS_WORKING_DIRECTORY))", scope: "function:gtest_add_tests", cache: "" },
    Assignment { name: "testList", value: "", mode: "unset", condition: "", scope: "function:gtest_add_tests", cache: "" },
    Assignment { name: "gtest_case_name_regex", value: ".*\\( *([A-Za-z_0-9]+) *, *([A-Za-z_0-9]+) *\\).*", mode: "set", condition: "", scope: "function:gtest_add_tests", cache: "" },
    Assignment { name: "gtest_test_type_regex", value: "(TYPED_TEST|TEST_?[FP]?)", mode: "set", condition: "", scope: "function:gtest_add_tests", cache: "" },
    Assignment { name: "test_filters", value: "", mode: "set", condition: "", scope: "function:gtest_add_tests", cache: "" },
    Assignment { name: "ctest_test_name", value: "${ARGS_TEST_PREFIX}${orig_test_name}${ARGS_TEST_SUFFIX}", mode: "set", condition: "(FOREACH source IN LISTS ARGS_SOURCES) AND (FOREACH hit ${found_tests}) AND (gtest_test_name MATCHES (^|\\.)DISABLED_) AND (CMAKE_VERSION VERSION_GREATER_EQUAL 3.8.20170401)", scope: "function:gtest_add_tests", cache: "" },
    Assignment { name: "testList", value: "${ctest_test_name}", mode: "append", condition: "(FOREACH source IN LISTS ARGS_SOURCES) AND (FOREACH hit ${found_tests}) AND (gtest_test_name MATCHES (^|\\.)DISABLED_) AND (CMAKE_VERSION VERSION_GREATER_EQUAL 3.8.20170401)", scope: "function:gtest_add_tests", cache: "" },
    Assignment { name: "test_filters", value: "${gtest_suite_name}.*", mode: "append", condition: "(FOREACH source IN LISTS ARGS_SOURCES) AND (FOREACH hit ${found_tests}) AND (NOT (gtest_test_name MATCHES (^|\\.)DISABLED_))", scope: "function:gtest_add_tests", cache: "" },
    Assignment { name: "testList", value: "${ARGS_TEST_PREFIX}", mode: "append", condition: "", scope: "function:gtest_add_tests", cache: "" },
    Assignment { name: "${ARGS_TEST_LIST}", value: "${testList}", mode: "set", condition: "(ARGS_TEST_LIST)", scope: "function:gtest_add_tests", cache: "PARENT_SCOPE" },
];

/// Every non-assignment command in the original, in source order,
/// recorded as an action rather than executed.
pub const ACTIONS: &[Action] = &[
    Action { command: "cmake_policy", subject: "PUSH", arguments: &[], condition: "", scope: "" },
    Action { command: "cmake_policy", subject: "SET", arguments: &["CMP0057", "NEW"], condition: "", scope: "" },
    Action { command: "function", subject: "gtest_add_tests", arguments: &[], condition: "", scope: "" },
    Action { command: "message", subject: "FATAL_ERROR", arguments: &["No arguments supplied to gtest_add_tests()"], condition: "(ARGC LESS 1)", scope: "function:gtest_add_tests" },
    Action { command: "cmake_parse_arguments", subject: "ARGS", arguments: &["${options}", "${oneValueArgs}", "${multiValueArgs}", "${ARGN}"], condition: "(${ARGV0} IN_LIST allKeywords)", scope: "function:gtest_add_tests" },
    Action { command: "message", subject: "FATAL_ERROR", arguments: &["gtest_add_tests() without keyword options requires at least 3 arguments"], condition: "(NOT (${ARGV0} IN_LIST allKeywords)) AND (ARGC LESS 3)", scope: "function:gtest_add_tests" },
    Action { command: "list", subject: "REMOVE_AT", arguments: &["ARGS_SOURCES", "0", "1"], condition: "(NOT (${ARGV0} IN_LIST allKeywords)) AND (NOT ${ARGV2} STREQUAL AUTO)", scope: "function:gtest_add_tests" },
    Action { command: "message", subject: "FATAL_ERROR", arguments: &["${ARGS_TARGET} does not define an existing CMake target"], condition: "(NOT TARGET ${ARGS_TARGET} AND NOT ARGS_SOURCES)", scope: "function:gtest_add_tests" },
    Action { command: "get_property", subject: "ARGS_SOURCES", arguments: &["TARGET", "${ARGS_TARGET}", "PROPERTY", "SOURCES"], condition: "(NOT ARGS_SOURCES)", scope: "function:gtest_add_tests" },
    Action { command: "foreach", subject: "source", arguments: &["IN", "LISTS", "ARGS_SOURCES"], condition: "", scope: "function:gtest_add_tests" },
    Action { command: "set_property", subject: "DIRECTORY", arguments: &["APPEND", "PROPERTY", "CMAKE_CONFIGURE_DEPENDS", "${source}"], condition: "(FOREACH source IN LISTS ARGS_SOURCES) AND (NOT ARGS_SKIP_DEPENDENCY)", scope: "function:gtest_add_tests" },
    Action { command: "file", subject: "READ", arguments: &["${source}", "contents"], condition: "(FOREACH source IN LISTS ARGS_SOURCES)", scope: "function:gtest_add_tests" },
    Action { command: "string", subject: "REGEX", arguments: &["MATCHALL", "${gtest_test_type_regex} *\\(([A-Za-z_0-9 ,]+)\\)", "found_tests", "${contents}"], condition: "(FOREACH source IN LISTS ARGS_SOURCES)", scope: "function:gtest_add_tests" },
    Action { command: "foreach", subject: "hit", arguments: &["${found_tests}"], condition: "(FOREACH source IN LISTS ARGS_SOURCES)", scope: "function:gtest_add_tests" },
    Action { command: "string", subject: "REGEX", arguments: &["MATCH", "${gtest_test_type_regex}", "test_type", "${hit}"], condition: "(FOREACH source IN LISTS ARGS_SOURCES) AND (FOREACH hit ${found_tests})", scope: "function:gtest_add_tests" },
    Action { command: "string", subject: "REGEX", arguments: &["REPLACE", "${gtest_case_name_regex}", "\\1.\\2/*", "gtest_test_name", "${hit}"], condition: "(FOREACH source IN LISTS ARGS_SOURCES) AND (FOREACH hit ${found_tests}) AND (x${test_type} STREQUAL xTEST_P)", scope: "function:gtest_add_tests" },
    Action { command: "string", subject: "REGEX", arguments: &["REPLACE", "${gtest_case_name_regex}", "\\1.\\2", "gtest_test_name", "${hit}"], condition: "(FOREACH source IN LISTS ARGS_SOURCES) AND (FOREACH hit ${found_tests}) AND (NOT (x${test_type} STREQUAL xTEST_P) AND (x${test_type} STREQUAL xTEST_F OR x${test_type} STREQUAL xTEST))", scope: "function:gtest_add_tests" },
    Action { command: "string", subject: "REGEX", arguments: &["REPLACE", "${gtest_case_name_regex}", "\\1/*.\\2", "gtest_test_name", "${hit}"], condition: "(FOREACH source IN LISTS ARGS_SOURCES) AND (FOREACH hit ${found_tests}) AND (NOT (x${test_type} STREQUAL xTEST_P) AND NOT (x${test_type} STREQUAL xTEST_F OR x${test_type} STREQUAL xTEST) AND (x${test_type} STREQUAL xTYPED_TEST))", scope: "function:gtest_add_tests" },
    Action { command: "message", subject: "WARNING", arguments: &["Could not parse GTest ${hit} for adding to CTest."], condition: "(FOREACH source IN LISTS ARGS_SOURCES) AND (FOREACH hit ${found_tests}) AND (NOT (x${test_type} STREQUAL xTEST_P) AND NOT (x${test_type} STREQUAL xTEST_F OR x${test_type} STREQUAL xTEST) AND NOT (x${test_type} STREQUAL xTYPED_TEST))", scope: "function:gtest_add_tests" },
    Action { command: "continue", subject: "", arguments: &[], condition: "(FOREACH source IN LISTS ARGS_SOURCES) AND (FOREACH hit ${found_tests}) AND (NOT (x${test_type} STREQUAL xTEST_P) AND NOT (x${test_type} STREQUAL xTEST_F OR x${test_type} STREQUAL xTEST) AND NOT (x${test_type} STREQUAL xTYPED_TEST))", scope: "function:gtest_add_tests" },
    Action { command: "string", subject: "REGEX", arguments: &["REPLACE", "(^|\\.)DISABLED_", "\\1", "orig_test_name", "${gtest_test_name}"], condition: "(FOREACH source IN LISTS ARGS_SOURCES) AND (FOREACH hit ${found_tests}) AND (gtest_test_name MATCHES (^|\\.)DISABLED_) AND (CMAKE_VERSION VERSION_GREATER_EQUAL 3.8.20170401)", scope: "function:gtest_add_tests" },
    Action { command: "add_test", subject: "NAME", arguments: &["${ctest_test_name}", "${workDir}", "COMMAND", "${ARGS_TARGET}", "--gtest_also_run_disabled_tests", "--gtest_filter=${gtest_test_name}", "${ARGS_EXTRA_ARGS}"], condition: "(FOREACH source IN LISTS ARGS_SOURCES) AND (FOREACH hit ${found_tests}) AND (gtest_test_name MATCHES (^|\\.)DISABLED_) AND (CMAKE_VERSION VERSION_GREATER_EQUAL 3.8.20170401)", scope: "function:gtest_add_tests" },
    Action { command: "set_tests_properties", subject: "${ctest_test_name}", arguments: &["PROPERTIES", "DISABLED", "TRUE"], condition: "(FOREACH source IN LISTS ARGS_SOURCES) AND (FOREACH hit ${found_tests}) AND (gtest_test_name MATCHES (^|\\.)DISABLED_) AND (CMAKE_VERSION VERSION_GREATER_EQUAL 3.8.20170401)", scope: "function:gtest_add_tests" },
    Action { command: "string", subject: "REGEX", arguments: &["REPLACE", "\\..*$", "", "gtest_suite_name", "${gtest_test_name}"], condition: "(FOREACH source IN LISTS ARGS_SOURCES) AND (FOREACH hit ${found_tests}) AND (NOT (gtest_test_name MATCHES (^|\\.)DISABLED_))", scope: "function:gtest_add_tests" },
    Action { command: "list", subject: "REMOVE_DUPLICATES", arguments: &["test_filters"], condition: "", scope: "function:gtest_add_tests" },
    Action { command: "list", subject: "JOIN", arguments: &["test_filters", ":", "gtest_filter"], condition: "", scope: "function:gtest_add_tests" },
    Action { command: "add_test", subject: "NAME", arguments: &["${ARGS_TEST_PREFIX}", "${workDir}", "COMMAND", "${ARGS_TARGET}", "--gtest_filter=${gtest_filter}", "${ARGS_EXTRA_ARGS}"], condition: "", scope: "function:gtest_add_tests" },
    Action { command: "cmake_policy", subject: "POP", arguments: &[], condition: "", scope: "" },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_identity() {
        assert_eq!(ORIGINAL_PATH, "build_files/cmake/Modules/GTest.cmake");
        assert_eq!(ORIGINAL_LINES, 412);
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
    fn scan_and_plan() {
        let src = "TEST(Math, Adds) {} TEST_F(Fixture, DISABLED_Skips) {}";
        let cases = scan_gtest_cases(src);
        assert_eq!(cases.len(), 2);
        assert!(cases[1].disabled);
        let plan = plan_gtest_add_tests("foo_test", src, &[], "", "");
        assert_eq!(plan[0].name, "Math.Adds");
    }
}
