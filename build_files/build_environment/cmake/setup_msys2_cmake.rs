//! Conversion of upstream Blender build file `build_files/build_environment/cmake/setup_msys2.cmake`.
//!
//! Declares function(s) download_package, cmake_to_msys_path.
//! Build-system logic as data plus decision functions over stand-ins:
//! assignments and other commands are recorded in the tables below;
//! CMake execution itself is recorded as actions, not performed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/build_environment/cmake/setup_msys2.cmake";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 231;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: function/macro bodies recorded as scoped actions, not callable; string value production recorded as actions, not evaluated; list value production recorded as actions, not evaluated; file value production recorded as actions, not evaluated; execute_process value production recorded as actions, not evaluated";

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
    Assignment { name: "URL", value: "${MSYS2_${package_name}_URL}", mode: "set", condition: "", scope: "function:download_package", cache: "" },
    Assignment { name: "HASH", value: "${MSYS2_${package_name}_HASH}", mode: "set", condition: "", scope: "function:download_package", cache: "" },
    Assignment { name: "_final_filename", value: "${DOWNLOAD_DIR}/${_file_name}", mode: "set", condition: "", scope: "function:download_package", cache: "" },
    Assignment { name: "MSYS2_${package_name}_FILE", value: "${_final_filename}", mode: "set", condition: "", scope: "function:download_package", cache: "PARENT_SCOPE" },
    Assignment { name: "_final_url", value: "${URL}", mode: "set", condition: "(NOT EXISTS ${_final_filename}) AND (MSYS2_USE_UPSTREAM_PACKAGES)", scope: "function:download_package", cache: "" },
    Assignment { name: "_final_url", value: "https://projects.blender.org/blender/lib-windows_x64/media/branch/build_environment/${_file_name}", mode: "set", condition: "(NOT EXISTS ${_final_filename}) AND (NOT (MSYS2_USE_UPSTREAM_PACKAGES))", scope: "function:download_package", cache: "" },
    Assignment { name: "MSYS2_BASE_URL", value: "https://repo.msys2.org/distrib/x86_64/msys2-base-x86_64-20221028.tar.xz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MSYS2_BASE_HASH", value: "545cc6a4c36bb98058f2b2945c5d06de523516db", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MSYS2_NASM_URL", value: "https://www.nasm.us/pub/nasm/releasebuilds/3.01/win64/nasm-3.01-win64.zip", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MSYS2_NASM_HASH", value: "f11c96089462db07cb42de03ebb11dcb101b5154", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MSYS2_PERL_URL", value: "https://github.com/StrawberryPerl/Perl-Dist-Strawberry/releases/download/SP_5380_5361/strawberry-perl-5.38.0.1-64bit-portable.zip", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MSYS2_PERL_HASH", value: "987c870cc2401e481e3ddbdd1462d2a52da34187", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MSYS2_GAS_URL", value: "https://raw.githubusercontent.com/FFmpeg/gas-preprocessor/7380ac24e1cd23a5e6d76c6af083d8fc5ab9e943/gas-preprocessor.pl", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MSYS2_GAS_HASH", value: "313c45e9ae7e4b6c13475e65ee4063593dac2cbe", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MSYS2_AR_URL", value: "https://raw.githubusercontent.com/gcc-mirror/gcc/releases/gcc-12.2.0/ar-lib", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MSYS2_AR_HASH", value: "77194f45708a80f502102fa881a8a5cb048b03af", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "${ResultingPath}", value: "${_result}", mode: "set", condition: "", scope: "function:cmake_to_msys_path", cache: "PARENT_SCOPE" },
    Assignment { name: "NASM_PATH", value: "${DOWNLOAD_DIR}/msys2/msys64/usr/bin/nasm.exe", mode: "set", condition: "", scope: "", cache: "" },
];

/// Every non-assignment command in the original, in source order,
/// recorded as an action rather than executed.
pub const ACTIONS: &[Action] = &[
    Action { command: "function", subject: "download_package", arguments: &["package_name"], condition: "", scope: "" },
    Action { command: "string", subject: "REPLACE", arguments: &["/", ";", "_url_list", "${URL}"], condition: "", scope: "function:download_package" },
    Action { command: "list", subject: "GET", arguments: &["_url_list", "-1", "_file_name"], condition: "", scope: "function:download_package" },
    Action { command: "message", subject: "STATUS", arguments: &["Downloading ${_final_filename} from ${_final_url}"], condition: "(NOT EXISTS ${_final_filename})", scope: "function:download_package" },
    Action { command: "file", subject: "DOWNLOAD", arguments: &["${_final_url}", "${_final_filename}", "TIMEOUT", "1800", "EXPECTED_HASH", "SHA1=${HASH}", "TLS_VERIFY", "ON", "SHOW_PROGRESS"], condition: "(NOT EXISTS ${_final_filename})", scope: "function:download_package" },
    Action { command: "file", subject: "SHA1", arguments: &["${_final_filename}", "LOCAL_HASH"], condition: "(EXISTS ${_final_filename}) AND (FORCE_CHECK_HASH)", scope: "function:download_package" },
    Action { command: "message", subject: "FATAL_ERROR", arguments: &["${_final_filename} SHA1 mismatch\nExpected\t: ${HASH}\nActual\t: ${LOCAL_HASH}"], condition: "(EXISTS ${_final_filename}) AND (FORCE_CHECK_HASH) AND (NOT ${HASH} STREQUAL ${LOCAL_HASH})", scope: "function:download_package" },
    Action { command: "download_package", subject: "BASE", arguments: &[], condition: "", scope: "" },
    Action { command: "download_package", subject: "NASM", arguments: &[], condition: "", scope: "" },
    Action { command: "download_package", subject: "PERL", arguments: &[], condition: "", scope: "" },
    Action { command: "download_package", subject: "GAS", arguments: &[], condition: "", scope: "" },
    Action { command: "download_package", subject: "AR", arguments: &[], condition: "", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["LIBDIR = ${LIBDIR}"], condition: "", scope: "" },
    Action { command: "function", subject: "cmake_to_msys_path", arguments: &["MsysPath", "ResultingPath"], condition: "", scope: "" },
    Action { command: "string", subject: "REPLACE", arguments: &[":", "", "TmpPath", "${MsysPath}"], condition: "", scope: "function:cmake_to_msys_path" },
    Action { command: "string", subject: "SUBSTRING", arguments: &["${TmpPath}", "0", "1", "Drive"], condition: "", scope: "function:cmake_to_msys_path" },
    Action { command: "string", subject: "SUBSTRING", arguments: &["${TmpPath}", "1", "255", "PathPart"], condition: "", scope: "function:cmake_to_msys_path" },
    Action { command: "string", subject: "TOLOWER", arguments: &["${Drive}", "LowerDrive"], condition: "", scope: "function:cmake_to_msys_path" },
    Action { command: "string", subject: "CONCAT", arguments: &["_result", "/", "${LowerDrive}", "${PathPart}"], condition: "", scope: "function:cmake_to_msys_path" },
    Action { command: "cmake_to_msys_path", subject: "${LIBDIR}", arguments: &["msys2_LIBDIR"], condition: "", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["msys2_LIBDIR = ${msys2_LIBDIR}"], condition: "", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["${CMAKE_COMMAND}", "-E", "make_directory", "${DOWNLOAD_DIR}/msys2", "WORKING_DIRECTORY", "${DOWNLOAD_DIR}"], condition: "(NOT EXISTS ${DOWNLOAD_DIR}/msys2)", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["Extracting msys2 base"], condition: "(( NOT EXISTS ${DOWNLOAD_DIR}/msys2/msys64/msys2_shell.cmd ) AND ( EXISTS ${MSYS2_BASE_FILE} ))", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["${CMAKE_COMMAND}", "-E", "tar", "jxf", "${MSYS2_BASE_FILE}", "WORKING_DIRECTORY", "${DOWNLOAD_DIR}/msys2"], condition: "(( NOT EXISTS ${DOWNLOAD_DIR}/msys2/msys64/msys2_shell.cmd ) AND ( EXISTS ${MSYS2_BASE_FILE} ))", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["Performing first-time load for msys2"], condition: "(( NOT EXISTS ${DOWNLOAD_DIR}/msys2/msys64/msys2_shell.cmd ) AND ( EXISTS ${MSYS2_BASE_FILE} ))", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["${DOWNLOAD_DIR}/msys2/msys64/msys2_shell.cmd", "-defterm", "-no-start", "-clang64", "-c", "exit", "WORKING_DIRECTORY", "${DOWNLOAD_DIR}/msys2/msys64"], condition: "(( NOT EXISTS ${DOWNLOAD_DIR}/msys2/msys64/msys2_shell.cmd ) AND ( EXISTS ${MSYS2_BASE_FILE} ))", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["${DOWNLOAD_DIR}/msys2/msys64/msys2_shell.cmd", "-defterm", "-no-start", "-clang64", "-c", "pacman -Sy --noconfirm && exit", "WORKING_DIRECTORY", "${DOWNLOAD_DIR}/msys2/msys64"], condition: "(( NOT EXISTS ${DOWNLOAD_DIR}/msys2/msys64/msys2_shell.cmd ) AND ( EXISTS ${MSYS2_BASE_FILE} ))", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["Refreshing pacman"], condition: "(NOT EXISTS ${DOWNLOAD_DIR}/msys2/msys64/usr/bin/m4.exe)", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["${DOWNLOAD_DIR}/msys2/msys64/msys2_shell.cmd", "-defterm", "-no-start", "-clang64", "-c", "pacman -Syy --noconfirm && exit", "WORKING_DIRECTORY", "${DOWNLOAD_DIR}/msys2/msys64"], condition: "(NOT EXISTS ${DOWNLOAD_DIR}/msys2/msys64/usr/bin/m4.exe)", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["Installing required packages"], condition: "(NOT EXISTS ${DOWNLOAD_DIR}/msys2/msys64/usr/bin/m4.exe)", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["${DOWNLOAD_DIR}/msys2/msys64/usr/bin/pacman", "-S", "msys2-runtime", "--noconfirm", "WORKING_DIRECTORY", "${DOWNLOAD_DIR}/msys2/msys64"], condition: "(NOT EXISTS ${DOWNLOAD_DIR}/msys2/msys64/usr/bin/m4.exe) AND (NOT BLENDER_PLATFORM_WINDOWS_ARM)", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["${DOWNLOAD_DIR}/msys2/msys64/msys2_shell.cmd", "-defterm", "-no-start", "-clang64", "-c", "pacman -S patch m4 coreutils pkgconf make diffutils autoconf-wrapper --noconfirm && exit", "WORKING_DIRECTORY", "${DOWNLOAD_DIR}/msys2/msys64"], condition: "(NOT EXISTS ${DOWNLOAD_DIR}/msys2/msys64/usr/bin/m4.exe)", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["${CMAKE_COMMAND}", "-E", "rm", "${DOWNLOAD_DIR}/msys2/msys64/usr/bin/perl.exe", "WORKING_DIRECTORY", "${DOWNLOAD_DIR}/msys2/msys64"], condition: "(EXISTS ${DOWNLOAD_DIR}/msys2/msys64/usr/bin/perl.exe)", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["${CMAKE_COMMAND}", "-E", "rm", "${DOWNLOAD_DIR}/msys2/msys64/usr/bin/link.exe", "WORKING_DIRECTORY", "${DOWNLOAD_DIR}/msys2/msys64"], condition: "(EXISTS ${DOWNLOAD_DIR}/msys2/msys64/usr/bin/link.exe)", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["Extracting nasm"], condition: "(( NOT EXISTS ${DOWNLOAD_DIR}/msys2/msys64/usr/bin/nasm.exe ) AND ( EXISTS ${MSYS2_NASM_FILE} ))", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["${CMAKE_COMMAND}", "-E", "tar", "jxf", "${MSYS2_NASM_FILE}", "WORKING_DIRECTORY", "${DOWNLOAD_DIR}/"], condition: "(( NOT EXISTS ${DOWNLOAD_DIR}/msys2/msys64/usr/bin/nasm.exe ) AND ( EXISTS ${MSYS2_NASM_FILE} ))", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["${CMAKE_COMMAND}", "-E", "copy", "${DOWNLOAD_DIR}/nasm-3.01/nasm.exe", "${DOWNLOAD_DIR}/msys2/msys64/usr/bin/nasm.exe"], condition: "(( NOT EXISTS ${DOWNLOAD_DIR}/msys2/msys64/usr/bin/nasm.exe ) AND ( EXISTS ${MSYS2_NASM_FILE} ))", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["${CMAKE_COMMAND}", "-E", "make_directory", "${DOWNLOAD_DIR}/perl", "WORKING_DIRECTORY", "${DOWNLOAD_DIR}"], condition: "(NOT EXISTS ${DOWNLOAD_DIR}/perl)", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["Extracting perl"], condition: "(( NOT EXISTS ${DOWNLOAD_DIR}/perl/portable.perl ) AND ( EXISTS ${MSYS2_PERL_FILE} ))", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["${CMAKE_COMMAND}", "-E", "tar", "jxf", "${MSYS2_PERL_FILE}", "WORKING_DIRECTORY", "${DOWNLOAD_DIR}/perl"], condition: "(( NOT EXISTS ${DOWNLOAD_DIR}/perl/portable.perl ) AND ( EXISTS ${MSYS2_PERL_FILE} ))", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["${CMAKE_COMMAND}", "-E", "copy", "${MSYS2_GAS_FILE}", "${DOWNLOAD_DIR}/msys2/msys64/usr/bin/gas-preprocessor.pl"], condition: "(NOT EXISTS ${DOWNLOAD_DIR}/msys2/msys64/usr/bin/gas-preprocessor.pl)", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["Checking for ar-lib"], condition: "", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["${CMAKE_COMMAND}", "-E", "copy", "${MSYS2_AR_FILE}", "${DOWNLOAD_DIR}/msys2/msys64/usr/bin/ar-lib"], condition: "(NOT EXISTS ${DOWNLOAD_DIR}/msys2/msys64/usr/bin/ar-lib)", scope: "" },
    Action { command: "message", subject: "STATUS", arguments: &["Installing ming64sh.cmd"], condition: "(NOT EXISTS ${DOWNLOAD_DIR}/msys2/msys64/ming64sh.cmd)", scope: "" },
    Action { command: "execute_process", subject: "COMMAND", arguments: &["${CMAKE_COMMAND}", "-E", "copy", "${PATCH_DIR}/ming64sh.cmd", "${DOWNLOAD_DIR}/msys2/msys64/ming64sh.cmd"], condition: "(NOT EXISTS ${DOWNLOAD_DIR}/msys2/msys64/ming64sh.cmd)", scope: "" },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_identity_and_tables() {
        assert_eq!(ORIGINAL_PATH, "build_files/build_environment/cmake/setup_msys2.cmake");
        assert_eq!(ORIGINAL_LINES, 231);
        assert!(STATUS == "written" || STATUS.starts_with("written-partial: "));
        assert_eq!(ASSIGNMENTS.len(), 18);
        assert_eq!(ACTIONS.len(), 45);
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
