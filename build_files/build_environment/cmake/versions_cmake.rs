//! Conversion of upstream Blender build file `build_files/build_environment/cmake/versions.cmake`.
//!
//! Build-system logic as data plus decision functions over stand-ins:
//! assignments, searches, external projects and other commands are
//! recorded in tables below; CMake execution itself is not performed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/build_environment/cmake/versions.cmake";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1594;

/// Conversion status of this file.
pub const STATUS: &str = "written";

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


/// Look up one `<PREFIX>_<FIELD>` entry (e.g. `ZLIB` + `VERSION`) in
/// the assignment table, expanded against the resolved environment.
pub fn dependency_field(prefix: &str, field: &str, env: &Env) -> Option<String> {
    let name = format!("{prefix}_{field}");
    ASSIGNMENTS.iter().rev()
        .find(|a| a.name == name && a.mode == "set")
        .map(|a| expand(a.value, env))
}

/// Version pinned for a dependency prefix, if it has one.
pub fn dependency_version(prefix: &str, env: &Env) -> Option<String> {
    dependency_field(prefix, "VERSION", env)
}

/// All dependency prefixes that pin a `*_VERSION`, in source order.
pub fn versioned_prefixes() -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for a in ASSIGNMENTS {
        if let Some(prefix) = a.name.strip_suffix("_VERSION") {
            if !prefix.is_empty() && !out.contains(&prefix) { out.push(prefix); }
        }
    }
    out
}


/// Every variable assignment in the original, in source order.
pub const ASSIGNMENTS: &[Assignment] = &[
    Assignment { name: "RELEASE_GCC_VERSION", value: "14.2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "RELEASE_CUDA_VERSION", value: "12.8", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "RELEASE_HIP_WINDOWS_VERSION", value: "7.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "RELEASE_HIP_UNIX_VERSION", value: "7.2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZLIB_VERSION", value: "1.3.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZLIB_URI", value: "https://github.com/madler/zlib/releases/download/v${ZLIB_VERSION}/zlib-${ZLIB_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZLIB_HASH", value: "9855b6d802d7fe5b7bd5b196a2271655", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZLIB_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZLIB_FILE", value: "zlib-${ZLIB_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZLIB_CPE", value: "cpe:2.3:a:zlib:zlib:${ZLIB_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZLIB_HOMEPAGE", value: "https://zlib.net", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZLIB_LICENSE", value: "SPDX:Zlib", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZLIB_COPYRIGHT", value: "Copyright (C) 1995-2024 Jean-loup Gailly and Mark Adler", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENAL_VERSION", value: "1.23.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENAL_URI", value: "https://github.com/kcat/openal-soft/releases/download/${OPENAL_VERSION}/openal-soft-${OPENAL_VERSION}.tar.bz2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENAL_HASH", value: "58a73698288d2787451b61f8f4431513", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENAL_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENAL_FILE", value: "openal-soft-${OPENAL_VERSION}.tar.bz2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENAL_NAME", value: "OpenAL", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENAL_HOMEPAGE", value: "https://openal-soft.org/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENAL_LICENSE", value: "SPDX:LGPL-2.1-or-later", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENAL_COPYRIGHT", value: "\nCopyright (c) 2015, Archontis Politis.\nCopyright (c) 2019, Christopher Robinson.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PNG_VERSION", value: "1.6.58", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PNG_NAME", value: "libpng", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PNG_URI", value: "http://prdownloads.sourceforge.net/libpng/libpng-${PNG_VERSION}.tar.xz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PNG_HASH", value: "28eb403f51f0f7405249132cecfe82ea5c0ef97f1b32c5a65828814ae0d34775", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PNG_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PNG_FILE", value: "libpng-${PNG_VERSION}.tar.xz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PNG_CPE", value: "cpe:2.3:a:libpng:libpng:${PNG_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PNG_HOMEPAGE", value: "http://www.libpng.org/pub/png/libpng.html", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PNG_LICENSE", value: "SPDX:libpng-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PNG_COPYRIGHT", value: "\nCopyright (c) 1995-2026 The PNG Reference Library Authors.\nCopyright (c) 2018-2026 Cosmin Truta.\nCopyright (c) 2000-2002, 2004, 2006-2018 Glenn Randers-Pehrson.\nCopyright (c) 1996-1997 Andreas Dilger.\nCopyright (c) 1995-1996 Guy Eric Schalnat, Group 42, Inc.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JPEG_VERSION", value: "2.1.3", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JPEG_URI", value: "https://github.com/libjpeg-turbo/libjpeg-turbo/archive/${JPEG_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JPEG_HASH", value: "627b980fad0573e08e4c3b80b290fc91", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JPEG_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JPEG_NAME", value: "libjpeg-turbo", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JPEG_FILE", value: "libjpeg-turbo-${JPEG_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JPEG_CPE", value: "cpe:2.3:a:d.r.commander:libjpeg-turbo:${JPEG_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JPEG_HOMEPAGE", value: "https://github.com/libjpeg-turbo/libjpeg-turbo/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JPEG_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JPEG_COPYRIGHT", value: "\nCopyright (C)2009-2020 D. R. Commander. All Rights Reserved.\nCopyright (C)2015 Viktor Szathmáry. All Rights Reserved.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BLOSC_VERSION", value: "1.21.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BLOSC_URI", value: "https://github.com/Blosc/c-blosc/archive/v${BLOSC_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BLOSC_HASH", value: "134b55813b1dca57019d2a2dc1f7a923", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BLOSC_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BLOSC_FILE", value: "blosc-${BLOSC_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BLOSC_CPE", value: "cpe:2.3:a:c-blosc_project:c-blosc:${BLOSC_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BLOSC_HOMEPAGE", value: "https://www.blosc.org/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BLOSC_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BLOSC_COPYRIGHT", value: "\nCopyright (C) 2009-2018 Francesc Alted <francesc@blosc.org>.\nCopyright (C) 2019-present Blosc Development team <blosc@blosc.org>.\nCopyright (C) 2006 by Rob Landley <rob@landley.net>.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PTHREADS_VERSION", value: "3.0.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PTHREADS_URI", value: "http://prdownloads.sourceforge.net/pthreads4w/pthreads4w-code-v${PTHREADS_VERSION}.zip", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PTHREADS_HASH", value: "f3bf81bb395840b3446197bcf4ecd653", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PTHREADS_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PTHREADS_FILE", value: "pthreads4w-code-${PTHREADS_VERSION}.zip", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PTHREADS_CPE", value: "cpe:2.3:a:pthread-win32_project:pthreads-win32:${PTHREADS_VERSION}:-:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PTHREADS_HOMEPAGE", value: "https://github.com/fwbuilder/pthreads4w", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PTHREADS_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PTHREADS_COPYRIGHT", value: "\nCopyright 1998 John E. Bossom\nCopyright 1999-2018, Pthreads4w contributors\n\nThis product includes software developed through the collaborative\neffort of several individuals, each of whom is listed in the file\nCONTRIBUTORS included with this software.\n\nThe following files are not covered under the Copyrights\nlisted above:\n\n    [1] tests/rwlock7.c\n    [1] tests/rwlock7_1.c\n    [1] tests/rwlock8.c\n    [1] tests/rwlock8_1.c\n    [2] tests/threestage.c\n\n[1] The file tests/rwlock7.c and those similarly named are derived from\ncode written by Dave Butenhof for his book 'Programming With POSIX(R)\nThreads'. The original code was obtained by free download from his\nwebsite http://home.earthlink.net/~anneart/family/Threads/source.html\n\n[2] The file tests/threestage.c is taken directly from examples in the\nbook \"Windows System Programming, Edition 4\" by Johnson (John) Hart\nSession 6, Chapter 10. ThreeStage.c\nSeveral required additional header and source files from the\nbook examples have been included inline to simplify compilation.\nThe only modification to the code has been to provide default\nvalues when run without arguments.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DEFLATE_VERSION", value: "1.18", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DEFLATE_URI", value: "https://github.com/ebiggers/libdeflate/archive/refs/tags/v${DEFLATE_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DEFLATE_HASH", value: "a29d9dd653cbe03f2d5cd83972063f9e", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DEFLATE_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DEFLATE_FILE", value: "libdeflate-v${DEFLATE_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DEFLATE_HOMEPAGE", value: "https://github.com/ebiggers/libdeflate", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DEFLATE_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DEFLATE_COPYRIGHT", value: "Copyright 2016 Eric Biggers", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENEXR_VERSION", value: "3.4.10", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENEXR_URI", value: "https://github.com/AcademySoftwareFoundation/openexr/archive/v${OPENEXR_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENEXR_HASH", value: "8926ba09c4e4cd21c7a0fa2d2b39fa82", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENEXR_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENEXR_FILE", value: "openexr-${OPENEXR_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENEXR_CPE", value: "cpe:2.3:a:openexr:openexr:${OPENEXR_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENEXR_HOMEPAGE", value: "https://github.com/AcademySoftwareFoundation/openexr", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENEXR_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENEXR_COPYRIGHT", value: "Copyright Contributors to the OpenEXR Project. All rights reserved.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IMATH_VERSION", value: "3.2.2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IMATH_URI", value: "https://github.com/AcademySoftwareFoundation/Imath/archive/v${IMATH_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IMATH_HASH", value: "e29f25ce926ac53d8e0a52197299f61b", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IMATH_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IMATH_FILE", value: "imath-${IMATH_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IMATH_HOMEPAGE", value: "https://github.com/AcademySoftwareFoundation/Imath", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IMATH_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IMATH_COPYRIGHT", value: "Copyright Contributors to the OpenEXR Project. All rights reserved.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENEXR_VERSION_POSTFIX", value: "", mode: "set", condition: "(WIN32) AND (BUILD_MODE STREQUAL Release)", scope: "", cache: "" },
    Assignment { name: "OPENEXR_VERSION_BUILD_POSTFIX", value: "", mode: "set", condition: "(WIN32) AND (BUILD_MODE STREQUAL Release)", scope: "", cache: "" },
    Assignment { name: "OPENEXR_VERSION_POSTFIX", value: "_d", mode: "set", condition: "(WIN32) AND (NOT (BUILD_MODE STREQUAL Release))", scope: "", cache: "" },
    Assignment { name: "OPENEXR_VERSION_BUILD_POSTFIX", value: "", mode: "set", condition: "(WIN32) AND (NOT (BUILD_MODE STREQUAL Release))", scope: "", cache: "" },
    Assignment { name: "OPENEXR_VERSION_BUILD_POSTFIX", value: "", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "OPENEXR_VERSION_POSTFIX", value: "", mode: "set", condition: "(NOT (WIN32))", scope: "", cache: "" },
    Assignment { name: "FREETYPE_VERSION", value: "2.13.3", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FREETYPE_URI", value: "http://prdownloads.sourceforge.net/freetype/freetype-${FREETYPE_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FREETYPE_HASH", value: "ac1f0b517f62bd40d50bc995faa5741d", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FREETYPE_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FREETYPE_FILE", value: "freetype-${FREETYPE_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FREETYPE_CPE", value: "cpe:2.3:a:freetype:freetype:${FREETYPE_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FREETYPE_HOMEPAGE", value: "https://freetype.org/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FREETYPE_NAME", value: "FreeType", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FREETYPE_LICENSE", value: "SPDX:FTL", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FREETYPE_COPYRIGHT", value: "Copyright 1996-2002, 2006 by David Turner, Robert Wilhelm, and Werner Lemberg", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EPOXY_VERSION", value: "1.5.10", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EPOXY_URI", value: "https://github.com/anholt/libepoxy/archive/refs/tags/${EPOXY_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EPOXY_HASH", value: "f0730aad115c952e77591fcc805b1dc1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EPOXY_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EPOXY_FILE", value: "libepoxy-${EPOXY_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EPOXY_HOMEPAGE", value: "https://github.com/anholt/libepoxy", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EPOXY_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EPOXY_COPYRIGHT", value: "\nCopyright © 2013-2014 Intel Corporation.\nCopyright © 2013 The Khronos Group Inc.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ALEMBIC_VERSION", value: "1.8.3", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ALEMBIC_URI", value: "https://github.com/alembic/alembic/archive/${ALEMBIC_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ALEMBIC_HASH", value: "2cd8d6e5a3ac4a014e24a4b04f4fadf9", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ALEMBIC_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ALEMBIC_FILE", value: "alembic-${ALEMBIC_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ALEMBIC_HOMEPAGE", value: "https://www.alembic.io/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ALEMBIC_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ALEMBIC_COPYRIGHT", value: "\nTM & © 2009-2015 Lucasfilm Entertainment Company Ltd. or Lucasfilm Ltd.\nAll rights reserved.\nIndustrial Light & Magic, ILM and the Bulb and Gear design logo are all\nregistered trademarks or service marks of Lucasfilm Ltd.\n© 2009-2015 Sony Pictures Imageworks Inc.  All rights reserved.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENSUBDIV_VERSION", value: "v3_7_0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENSUBDIV_URI", value: "https://github.com/PixarAnimationStudios/OpenSubdiv/archive/${OPENSUBDIV_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENSUBDIV_HASH", value: "470d53c4d4335a601c33a052ce7c33b4", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENSUBDIV_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENSUBDIV_FILE", value: "opensubdiv-${OPENSUBDIV_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENSUBDIV_NAME", value: "OpenSubdiv", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENSUBDIV_HOMEPAGE", value: "https://graphics.pixar.com/opensubdiv/docs/intro.html", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENSUBDIV_LICENSE", value: "TOST-1.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENSUBDIV_COPYRIGHT", value: "\nOpenSubdiv\nCopyright 2013 Pixar\nAll rights reserved.\nThis product includes software developed at:\nPixar (http://www.pixar.com/).\nDreamworks Animation (http://www.dreamworksanimation.com/).\nAutodesk, Inc. (http://www.autodesk.com/).\nGoogle, Inc. (http://www.google.com/).\nDigitalFish (http://digitalfish.com/).\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SDL_VERSION", value: "3.4.2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SDL_URI", value: "https://github.com/libsdl-org/SDL/releases/download/release-${SDL_VERSION}/SDL3-${SDL_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SDL_HASH", value: "b488ea1ede947c06855588314effe905", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SDL_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SDL_FILE", value: "SDL3-${SDL_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SDL_CPE", value: "cpe:2.3:a:libsdl:sdl:${SDL_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SDL_NAME", value: "SDL", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SDL_HOMEPAGE", value: "https://www.libsdl.org", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SDL_LICENSE", value: "SPDX:Zlib", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SDL_COPYRIGHT", value: "Copyright (C) 1997-2020 Sam Lantinga <slouken@libsdl.org>", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENCOLORIO_VERSION", value: "2.5.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENCOLORIO_URI", value: "https://github.com/AcademySoftwareFoundation/OpenColorIO/archive/v${OPENCOLORIO_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENCOLORIO_HASH", value: "41d6b62ac672ed333ebfdcc1108407e0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENCOLORIO_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENCOLORIO_FILE", value: "OpenColorIO-${OPENCOLORIO_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENCOLORIO_NAME", value: "OpenColorIO", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENCOLORIO_HOMEPAGE", value: "https://github.com/AcademySoftwareFoundation/OpenColorIO", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENCOLORIO_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENCOLORIO_COPYRIGHT", value: "Copyright Contributors to the OpenColorIO Project.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MINIZIPNG_VERSION", value: "4.2.2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MINIZIPNG_NAME", value: "minizip-ng", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MINIZIPNG_URI", value: "https://github.com/zlib-ng/minizip-ng/archive/${MINIZIPNG_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MINIZIPNG_HASH", value: "18f641a533be10efe89a8429197ff662", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MINIZIPNG_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MINIZIPNG_FILE", value: "minizip-ng-${MINIZIPNG_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MINIZIPNG_CPE", value: "cpe:2.3:a:zlib-ng:minizip-ng:${MINIZIPNG_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MINIZIPNG_HOMEPAGE", value: "https://github.com/zlib-ng/minizip-ng", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MINIZIPNG_LICENSE", value: "SPDX:Zlib", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MINIZIPNG_COPYRIGHT", value: "\nCopyright (C) Nathan Moinvaziri https://github.com/zlib-ng/minizip-ng.\nCopyright (C) 1998-2010 Gilles Vollant https://www.winimage.com/zLibDll/minizip.html.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LLVM_VERSION", value: "22.1.7", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LLVM_NAME", value: "LLVM", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LLVM_URI", value: "https://github.com/llvm/llvm-project/releases/download/llvmorg-${LLVM_VERSION}/llvm-project-${LLVM_VERSION}.src.tar.xz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LLVM_HASH", value: "19edd1ed7dbb9d82e160da434ea8972a", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LLVM_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LLVM_FILE", value: "llvm-project-${LLVM_VERSION}.src.tar.xz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LLVM_CPE", value: "cpe:2.3:a:llvm:compiler:${LLVM_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LLVM_HOMEPAGE", value: "https://github.com/llvm/llvm-project/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LLVM_LICENSE", value: "SPDX:Apache-2.0 WITH LLVM-exception", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LLVM_COPYRIGHT", value: "Copyright (c) 2003-2019 University of Illinois at Urbana-Champaign. All rights reserved.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENIMAGEIO_VERSION", value: "v3.1.16.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENIMAGEIO_NAME", value: "OpenImageIO", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENIMAGEIO_URI", value: "https://github.com/AcademySoftwareFoundation/OpenImageIO/archive/refs/tags/${OPENIMAGEIO_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENIMAGEIO_HASH", value: "34e4f68d174c6768ce1d035d6f2f072f", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENIMAGEIO_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENIMAGEIO_FILE", value: "OpenImageIO-${OPENIMAGEIO_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENIMAGEIO_CPE", value: "cpe:2.3:a:openimageio:openimageio:${OPENIMAGEIO_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENIMAGEIO_HOMEPAGE", value: "https://github.com/AcademySoftwareFoundation/OpenImageIO", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENIMAGEIO_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENIMAGEIO_COPYRIGHT", value: "Copyright Contributors to the OpenImageIO project.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FMT_VERSION", value: "12.1.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FMT_URI", value: "https://github.com/fmtlib/fmt/archive/refs/tags/${FMT_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FMT_HASH", value: "ea7de4299689e12b6dddd392f9896f08fb0777ac7168897a244a6d6085043fea", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FMT_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FMT_FILE", value: "fmt-${FMT_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FMT_CPE", value: "cpe:2.3:a:fmt:fmt:${FMT_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FMT_HOMEPAGE", value: "https://github.com/fmtlib/fmt", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FMT_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FMT_COPYRIGHT", value: "Copyright (c) 2012 - present, Victor Zverovich and {fmt} contributors", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ROBINMAP_VERSION", value: "v1.3.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ROBINMAP_URI", value: "https://github.com/Tessil/robin-map/archive/refs/tags/${ROBINMAP_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ROBINMAP_HASH", value: "a8424ad3b0affd4c57ed26f0f3d8a29604f0e1f2ef2089f497f614b1c94c7236", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ROBINMAP_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ROBINMAP_FILE", value: "robinmap-${ROBINMAP_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ROBINMAP_HOMEPAGE", value: "https://github.com/Tessil/robin-map", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ROBINMAP_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ROBINMAP_COPYRIGHT", value: "Copyright (c) 2017 Thibaut Goetghebuer-Planchon <tessil@gmx.com>", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TIFF_VERSION", value: "4.7.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TIFF_URI", value: "http://download.osgeo.org/libtiff/tiff-${TIFF_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TIFF_HASH", value: "f1044dd3b4466cc53464210148e08146", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TIFF_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TIFF_FILE", value: "tiff-${TIFF_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TIFF_CPE", value: "cpe:2.3:a:libtiff:libtiff:${TIFF_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TIFF_HOMEPAGE", value: "http://www.simplesystems.org/libtiff/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TIFF_NAME", value: "LibTIFF", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TIFF_LICENSE", value: "SPDX:libtiff", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TIFF_COPYRIGHT", value: "\nCopyright © 1988-1997 Sam Leffler.\nCopyright © 1991-1997 Silicon Graphics, Inc.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OSL_VERSION", value: "1.15.6.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OSL_NAME", value: "Open Shading Language", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OSL_URI", value: "https://github.com/AcademySoftwareFoundation/OpenShadingLanguage/archive/refs/tags/v${OSL_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OSL_HASH", value: "85b71407ad28c464a7ec5c9dcb33ac67f9e98b92495568549d4b9c138c91a579", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OSL_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OSL_FILE", value: "OpenShadingLanguage-${OSL_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OSL_HOMEPAGE", value: "https://github.com/AcademySoftwareFoundation/OpenShadingLanguage/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OSL_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OSL_COPYRIGHT", value: "Copyright (c) 2009-present Contributors to the Open Shading Language project.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MANIFOLD_VERSION", value: "v3.5.2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MANIFOLD_NAME", value: "Manifold", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MANIFOLD_URI", value: "https://github.com/elalish/manifold/archive/refs/tags/${MANIFOLD_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MANIFOLD_HASH", value: "4fc28c8318bd052f54e66b86b5947601", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MANIFOLD_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MANIFOLD_FILE", value: "Manifold-${MANIFOLD_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MANIFOLD_HOMEPAGE", value: "https://github.com/elalish/manifold", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MANIFOLD_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MANIFOLD_COPYRIGHT", value: "Copyright 2021-2026 The Manifold Authors.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "RUBBERBAND_VERSION", value: "4.0.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "RUBBERBAND_NAME", value: "Rubber Band Library", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "RUBBERBAND_URI", value: "https://breakfastquay.com/files/releases/rubberband-${RUBBERBAND_VERSION}.tar.bz2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "RUBBERBAND_HASH", value: "93bf3159eb91048e76eba35cf1bf766f", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "RUBBERBAND_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "RUBBERBAND_FILE", value: "rubberband-${RUBBERBAND_VERSION}.tar.bz2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "RUBBERBAND_HOMEPAGE", value: "https://breakfastquay.com/rubberband/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "RUBBERBAND_LICENSE", value: "SPDX:GPL-2.0-or-later", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "RUBBERBAND_COPYRIGHT", value: "Copyright (c) 2025 Particular Programs Ltd", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYTHON_VERSION", value: "3.13.13", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYTHON_SHORT_VERSION", value: "3.13", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYTHON_SHORT_VERSION_NO_DOTS", value: "313", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYTHON_URI", value: "https://www.python.org/ftp/python/${PYTHON_VERSION}/Python-${PYTHON_VERSION}.tar.xz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYTHON_HASH", value: "3a19dd420883dd599728c9dd07c141e7", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYTHON_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYTHON_FILE", value: "Python-${PYTHON_VERSION}.tar.xz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYTHON_CPE", value: "cpe:2.3:a:python:python:${PYTHON_VERSION}:-:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYTHON_HOMEPAGE", value: "https://www.python.org/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYTHON_NAME", value: "Python", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYTHON_LICENSE", value: "SPDX:Python-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYTHON_COPYRIGHT", value: "\nCopyright © 2001 Python Software Foundation. All rights reserved.\nCopyright © 2000 BeOpen.com. All rights reserved.\nCopyright © 1995-2000 Corporation for National Research Initiatives. All rights reserved.\nCopyright © 1991-1995 Stichting Mathematisch Centrum. All rights reserved.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYTHON_PIP_VERSION", value: "26.2.2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYTHON_PIP_CPE", value: "cpe:2.3:a:pypa:pip:${PYTHON_PIP_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TBB_YEAR", value: "2022", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TBB_NAME", value: "oneTBB", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TBB_VERSION", value: "v2022.3.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TBB_URI", value: "https://github.com/uxlfoundation/oneTBB/archive/refs/tags/${TBB_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TBB_HASH", value: "2b242c465b194ac8e1451ea1354873ae", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TBB_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TBB_FILE", value: "oneTBB-${TBB_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TBB_CPE", value: "cpe:2.3:a:intel:threading_building_blocks:${TBB_YEAR}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TBB_HOMEPAGE", value: "https://software.intel.com/en-us/oneapi/onetbb", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TBB_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TBB_COPYRIGHT", value: "Copyright (c) 2005-2020 Intel Corporation", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NANOBIND_VERSION", value: "v2.1.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NANOBIND_NAME", value: "NanoBind", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NANOBIND_URI", value: "https://github.com/wjakob/nanobind/archive/refs/tags/${NANOBIND_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NANOBIND_HASH", value: "363e96957741869bb16ff983c042e72f", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NANOBIND_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NANOBIND_FILE", value: "nanobind-${NANOBIND_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NANOBIND_HOMEPAGE", value: "https://github.com/wjakob/nanobind", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NANOBIND_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NANOBIND_COPYRIGHT", value: "2023, Wenzel Jakob", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENVDB_VERSION", value: "13.0.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENVDB_NAME", value: "OpenVDB", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENVDB_URI", value: "https://github.com/AcademySoftwareFoundation/openvdb/archive/v${OPENVDB_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENVDB_HASH", value: "7a10f529ed12d9e3ed6d3fd50f157378", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENVDB_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENVDB_FILE", value: "openvdb-${OPENVDB_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENVDB_HOMEPAGE", value: "http://www.openvdb.org/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENVDB_LICENSE", value: "SPDX:MPL-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENVDB_COPYRIGHT", value: "Copyright Contributors to the OpenVDB Project", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "CATTRS_VERSION", value: "25.1.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ATTRS_VERSION", value: "25.3.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TYPING_EXTENSIONS_VERSION", value: "4.14.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IDNA_VERSION", value: "3.10", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "CHARSET_NORMALIZER_VERSION", value: "3.4.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "URLLIB3_VERSION", value: "2.4.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "URLLIB3_CPE", value: "cpe:2.3:a:urllib3:urllib3:${URLLIB3_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "CERTIFI_VERSION", value: "2026.10.19", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "REQUESTS_VERSION", value: "2.32.3", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "CYTHON_VERSION", value: "3.0.11", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "CYTHON_URI", value: "https://github.com/cython/cython/releases/download/${CYTHON_VERSION}-1/cython-${CYTHON_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "CYTHON_HASH", value: "388b85b7c23f501320d19d991b169f5d", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "CYTHON_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "CYTHON_FILE", value: "cython-${CYTHON_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "CYTHON_HOMEPAGE", value: "https://cython.org/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "CYTHON_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "CYTHON_COPYRIGHT", value: "Copyright Contributors to the Cython Project", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZSTANDARD_VERSION", value: "0.25.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZSTANDARD_URI", value: "https://github.com/indygreg/python-zstandard/releases/download/${ZSTANDARD_VERSION}/zstandard-${ZSTANDARD_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZSTANDARD_HASH", value: "7713e1179d162cf5c7906da876ec2ccb9c3a9dcbdffef0cc7f70c3667a205f0b", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZSTANDARD_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZSTANDARD_FILE", value: "zstandard-${ZSTANDARD_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZSTANDARD_HOMEPAGE", value: "https://github.com/indygreg/python-zstandard/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZSTANDARD_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZSTANDARD_COPYRIGHT", value: "Copyright (c) 2016, Gregory Szorc. All rights reserved.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "AUTOPEP8_VERSION", value: "2.3.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYCODESTYLE_VERSION", value: "2.13", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DOCUTILS_VERSION", value: "0.22.4", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MESON_VERSION", value: "1.9.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SETUPTOOLS_VERSION", value: "80.9.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SETUPTOOLS_SCM_VERSION", value: "9.2.2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MESON_PYTHON_VERSION", value: "0.18.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PACKAGING_VERSION", value: "25.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYPROJECT_METADATA_VERSION", value: "0.9.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TOMLI_W_VERSION", value: "1.2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NUMPY_VERSION", value: "2.3.4", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NUMPY_URI", value: "https://github.com/numpy/numpy/releases/download/v${NUMPY_VERSION}/numpy-${NUMPY_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NUMPY_HASH", value: "8717ed1828a8a390c454c6636e91c46a", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NUMPY_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NUMPY_FILE", value: "numpy-${NUMPY_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NUMPY_CPE", value: "cpe:2.3:a:numpy:numpy:${NUMPY_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NUMPY_HOMEPAGE", value: "https://numpy.org/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NUMPY_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NUMPY_COPYRIGHT", value: "Copyright (c) 2005-2022, NumPy Developers. All rights reserved.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LAME_VERSION", value: "3.100", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LAME_URI", value: "http://downloads.sourceforge.net/project/lame/lame/3.100/lame-${LAME_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LAME_HASH", value: "83e260acbe4389b54fe08e0bdbf7cddb", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LAME_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LAME_FILE", value: "lame-${LAME_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LAME_CPE", value: "cpe:2.3:a:lame_project:lame:${LAME_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LAME_NAME", value: "LAME", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LAME_HOMEPAGE", value: "https://lame.sourceforge.io/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LAME_LICENSE", value: "SPDX:LGPL-2.1-or-later", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LAME_COPYRIGHT", value: "\nCopyrights (c) 1999-2011 by The LAME Project.\nCopyrights (c) 1999,2000,2001 by Mark Taylor.\nCopyrights (c) 1998 by Michael Cheng.\nCopyrights (c) 1995,1996,1997 by Michael Hipp: mpglib.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OGG_VERSION", value: "1.3.5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OGG_URI", value: "http://downloads.xiph.org/releases/ogg/libogg-${OGG_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OGG_HASH", value: "0eb4b4b9420a0f51db142ba3f9c64b333f826532dc0f48c6410ae51f4799b664", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OGG_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OGG_FILE", value: "libogg-${OGG_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OGG_HOMEPAGE", value: "https://xiph.org/ogg/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OGG_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OGG_COPYRIGHT", value: "COPYRIGHT (C) 1994-2019 by the Xiph.Org Foundation https://www.xiph.org/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VORBIS_VERSION", value: "1.3.7", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VORBIS_URI", value: "http://downloads.xiph.org/releases/vorbis/libvorbis-${VORBIS_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VORBIS_HASH", value: "0e982409a9c3fc82ee06e08205b1355e5c6aa4c36bca58146ef399621b0ce5ab", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VORBIS_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VORBIS_FILE", value: "libvorbis-${VORBIS_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VORBIS_CPE", value: "cpe:2.3:a:xiph.org:libvorbis:${VORBIS_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VORBIS_HOMEPAGE", value: "https://xiph.org/vorbis/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VORBIS_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VORBIS_COPYRIGHT", value: "Copyright (c) 2002-2020 Xiph.org Foundation", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "THEORA_VERSION", value: "1.1.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "THEORA_URI", value: "http://downloads.xiph.org/releases/theora/libtheora-${THEORA_VERSION}.tar.bz2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "THEORA_HASH", value: "b6ae1ee2fa3d42ac489287d3ec34c5885730b1296f0801ae577a35193d3affbc", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "THEORA_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "THEORA_FILE", value: "libtheora-${THEORA_VERSION}.tar.bz2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "THEORA_CPE", value: "cpe:2.3:a:xiph:theora:${THEORA_VERSION}:-:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "THEORA_HOMEPAGE", value: "https://xiph.org/theora/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "THEORA_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "THEORA_COPYRIGHT", value: "Copyright (C) 2002-2009 Xiph.org Foundation", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLAC_VERSION", value: "1.5.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLAC_URI", value: "http://downloads.xiph.org/releases/flac/flac-${FLAC_VERSION}.tar.xz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLAC_HASH", value: "f2c1c76592a82ffff8413ba3c4a1299b6c7ab06c734dee03fd88630485c2b920", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLAC_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLAC_FILE", value: "flac-${FLAC_VERSION}.tar.xz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLAC_CPE", value: "cpe:2.3:a:flac_project:flac:${FLAC_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLAC_HOMEPAGE", value: "https://xiph.org/flac/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLAC_LICENSE", value: "SPDX:GPL-2.0-or-later", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLAC_COPYRIGHT", value: "\nCopyright (C) 2001-2009  Josh Coalson.\nCopyright (C) 2011-2016  Xiph.Org Foundation.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VPX_VERSION", value: "1.15.2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VPX_URI", value: "https://github.com/webmproject/libvpx/archive/v${VPX_VERSION}/libvpx-v${VPX_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VPX_HASH", value: "26fcd3db88045dee380e581862a6ef106f49b74b6396ee95c2993a260b4636aa", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VPX_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VPX_FILE", value: "libvpx-v${VPX_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VPX_CPE", value: "cpe:2.3:a:webmproject:libvpx:${VPX_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VPX_HOMEPAGE", value: "https://github.com/webmproject/libvpx", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VPX_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VPX_COPYRIGHT", value: "Copyright (c) 2010, The WebM Project authors. All rights reserved.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPUS_VERSION", value: "1.3.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPUS_URI", value: "https://archive.mozilla.org/pub/opus/opus-${OPUS_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPUS_HASH", value: "65b58e1e25b2a114157014736a3d9dfeaad8d41be1c8179866f144a2fb44ff9d", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPUS_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPUS_FILE", value: "opus-${OPUS_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPUS_HOMEPAGE", value: "https://opus-codec.org/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPUS_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPUS_COPYRIGHT", value: "\nCopyright 2001-2023\nXiph.Org, Skype Limited, Octasic,\nJean-Marc Valin, Timothy B. Terriberry,\nCSIRO, Gregory Maxwell, Mark Borgerding,\nErik de Castro Lopo, Mozilla, Amazon\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "X264_VERSION", value: "35fe20d1ba49918ec739a5b068c208ca82f977f7", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "X264_URI", value: "https://code.videolan.org/videolan/x264/-/archive/${X264_VERSION}/x264-${X264_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "X264_HASH", value: "bb4f7da03936b5a030ed5827133b58eb3f701d7e5dce32cca4ba6df93797d42e", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "X264_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "X264_FILE", value: "x264-${X264_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "X264_HOMEPAGE", value: "https://www.videolan.org/developers/x264.html", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "X264_LICENSE", value: "SPDX:GPL-2.0-or-later", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "X264_COPYRIGHT", value: "Copyright (C) 2003-2021 x264 project", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "X265_VERSION", value: "4.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "X265_URI", value: "https://bitbucket.org/multicoreware/x265_git/downloads/x265_${X265_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "X265_HASH", value: "a31699c6a89806b74b0151e5e6a7df65de4b49050482fe5ebf8a4379d7af8f29", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "X265_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "X265_FILE", value: "x265-${X265_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "X265_HOMEPAGE", value: "https://www.videolan.org/developers/x265.html", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "X265_LICENSE", value: "SPDX:GPL-2.0-or-later", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "X265_COPYRIGHT", value: "Copyright (C) 2013-2020 MulticoreWare, Inc", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENJPEG_VERSION", value: "2.5.3", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENJPEG_SHORT_VERSION", value: "2.5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENJPEG_URI", value: "https://github.com/uclouvain/openjpeg/archive/v${OPENJPEG_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENJPEG_HASH", value: "368fe0468228e767433c9ebdea82ad9d801a3ad1e4234421f352c8b06e7aa707", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENJPEG_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENJPEG_NAME", value: "OpenJPEG", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENJPEG_HOMEPAGE", value: "https://github.com/uclouvain/openjpeg", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENJPEG_FILE", value: "openjpeg-v${OPENJPEG_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENJPEG_CPE", value: "cpe:2.3:a:uclouvain:openjpeg:${OPENJPEG_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENJPEG_LICENSE", value: "SPDX:BSD-2-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENJPEG_COPYRIGHT", value: "\nCopyright (c) 2002-2014, Universite catholique de Louvain (UCL), Belgium.\nCopyright (c) 2002-2014, Professor Benoit Macq.\nCopyright (c) 2003-2014, Antonin Descampe.\nCopyright (c) 2003-2009, Francois-Olivier Devaux.\nCopyright (c) 2005, Herve Drolon, FreeImage Team.\nCopyright (c) 2002-2003, Yannick Verschueren.\nCopyright (c) 2001-2003, David Janssens.\nCopyright (c) 2011-2012, Centre National d'Etudes Spatiales (CNES), France.\nCopyright (c) 2012, CS Systemes d'Information, France.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENJPH_VERSION", value: "0.25.2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENJPH_URI", value: "https://github.com/aous72/OpenJPH/archive/refs/tags/${OPENJPH_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENJPH_HASH", value: "ae5f09562cb811cb2fb881c5eb74583e18db941848cfa3c35787e2580f3defc6", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENJPH_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENJPH_NAME", value: "OpenJPH", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENJPH_HOMEPAGE", value: "https://github.com/aous72/OpenJPH", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENJPH_FILE", value: "openjph-v${OPENJPH_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENJPH_LICENSE", value: "SPDX:BSD-2-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENJPH_COPYRIGHT", value: "\nCopyright (c) 2019, Aous Naman\nCopyright (c) 2019, Kakadu Software Pty Ltd, Australia\nCopyright (c) 2019, The University of New South Wales, Australia\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFMPEG_VERSION", value: "8.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFMPEG_URI", value: "http://ffmpeg.org/releases/ffmpeg-${FFMPEG_VERSION}.tar.bz2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFMPEG_HASH", value: "c07039598df7d64d3c8b42c4e25b1959fc908621c6f6c2946881133f3b27eda2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFMPEG_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFMPEG_FILE", value: "ffmpeg-${FFMPEG_VERSION}.tar.bz2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFMPEG_CPE", value: "cpe:2.3:a:ffmpeg:ffmpeg:${FFMPEG_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFMPEG_NAME", value: "FFmpeg", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFMPEG_HOMEPAGE", value: "https://ffmpeg.org/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFMPEG_LICENSE", value: "SPDX:LGPL-2.1-or-later", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFMPEG_COPYRIGHT", value: "Copyright (c) 2000-2017 the FFMPEG developers", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFNVCODEC_VERSION", value: "n12.1.14.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFNVCODEC_URI", value: "https://github.com/FFmpeg/nv-codec-headers/archive/${FFNVCODEC_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFNVCODEC_HASH", value: "2fefaa227d2a3b4170797796425a59d1dd2ed5fd231db9b4244468ba327acd0b", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFNVCODEC_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFNVCODEC_FILE", value: "nv-codec-headers-${FFNVCODEC_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFNVCODEC_NAME", value: "ffnvcodec", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFNVCODEC_HOMEPAGE", value: "https://github.com/FFmpeg/nv-codec-headers", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFNVCODEC_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFNVCODEC_COPYRIGHT", value: "Copyright (c) 2010-2026 NVIDIA Corporation", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "AMF_VERSION", value: "1.5.2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "AMF_URI", value: "https://github.com/GPUOpen-LibrariesAndSDKs/AMF/archive/refs/tags/v${AMF_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "AMF_HASH", value: "8a70b6dc85261e6e6e57769bd81ac1e09c0a4c96bbd5e358ffbc2dee51e8e50a", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "AMF_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "AMF_FILE", value: "AMF-v${AMF_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "AMF_NAME", value: "AMF", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "AMF_HOMEPAGE", value: "https://github.com/GPUOpen-LibrariesAndSDKs/AMF", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "AMF_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "AMF_COPYRIGHT", value: "Copyright (c) 2017-2026 Advanced Micro Devices, Inc.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFTW_VERSION", value: "3.3.10", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFTW_NAME", value: "FFTW", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFTW_URI", value: "http://www.fftw.org/fftw-${FFTW_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFTW_HASH", value: "8ccbf6a5ea78a16dbc3e1306e234cc5c", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFTW_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFTW_FILE", value: "fftw-${FFTW_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFTW_HOMEPAGE", value: "https://www.fftw.org/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFTW_LICENSE", value: "SPDX:GPL-2.0-or-later", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFTW_COPYRIGHT", value: "\nCopyright (c) 2003, 2007-14 Matteo Frigo.\nCopyright (c) 2003, 2007-14 Massachusetts Institute of Technology\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SNDFILE_VERSION", value: "1.2.2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SNDFILE_NAME", value: "libsndfile", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SNDFILE_URI", value: "https://github.com/libsndfile/libsndfile/releases/download/1.2.2/libsndfile-${SNDFILE_VERSION}.tar.xz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SNDFILE_HASH", value: "04e2e6f726da7c5dc87f8cf72f250d04", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SNDFILE_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SNDFILE_FILE", value: "libsndfile-${SNDFILE_VERSION}.tar.xz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SNDFILE_CPE", value: "cpe:2.3:a:libsndfile_project:libsndfile:${SNDFILE_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SNDFILE_HOMEPAGE", value: "http://libsndfile.github.io/libsndfile/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SNDFILE_LICENSE", value: "SPDX:LGPL-2.1-or-later", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SNDFILE_COPYRIGHT", value: "Copyright (C) 2011-2016 Erik de Castro Lopo <erikd@mega-nerd.com>", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WEBP_VERSION", value: "1.6.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WEBP_URI", value: "https://storage.googleapis.com/downloads.webmproject.org/releases/webp/libwebp-${WEBP_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WEBP_HASH", value: "cceb6447180f961473b181c9ef38b630", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WEBP_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WEBP_FILE", value: "libwebp-${WEBP_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WEBP_CPE", value: "cpe:2.3:a:webmproject:libwebp:${WEBP_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WEBP_HOMEPAGE", value: "https://developers.google.com/speed/webp", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WEBP_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WEBP_COPYRIGHT", value: "Copyright (c) 2010, Google Inc. All rights reserved.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPNAV_VERSION", value: "1.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPNAV_URI", value: "https://github.com/FreeSpacenav/libspnav/releases/download/v${SPNAV_VERSION}/libspnav-${SPNAV_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPNAV_HASH", value: "7c0032034672dfba3c4bb9b49a440e70", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPNAV_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPNAV_NAME", value: "FreeSpacenav", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPNAV_FILE", value: "libspnav-${SPNAV_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPNAV_HOMEPAGE", value: "https://github.com/FreeSpacenav/libspnav", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPNAV_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPNAV_COPYRIGHT", value: "Copyright (C) 2007-2022 John Tsiombikas nuclear@member.fsf.org", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JEMALLOC_VERSION", value: "5.4.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JEMALLOC_URI", value: "https://github.com/jemalloc/jemalloc/releases/download/${JEMALLOC_VERSION}/jemalloc-${JEMALLOC_VERSION}.tar.bz2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JEMALLOC_HASH", value: "200776fac271093e7c2f21edd6d62657ecd2be578d9328633f2a86bfa6ef4f1d", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JEMALLOC_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JEMALLOC_FILE", value: "jemalloc-${JEMALLOC_VERSION}.tar.bz2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JEMALLOC_HOMEPAGE", value: "https://jemalloc.net/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JEMALLOC_NAME", value: "jemalloc", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JEMALLOC_LICENSE", value: "SPDX:BSD-2-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JEMALLOC_COPYRIGHT", value: "\nCopyright (C) 2002-present Jason Evans <jasone@canonware.com>. All rights reserved.\nCopyright (C) 2007-2012 Mozilla Foundation.  All rights reserved.\nCopyright (C) 2009-present Facebook, Inc.  All rights reserved.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "XML2_VERSION", value: "2.14.6", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "XML2_URI", value: "https://download.gnome.org/sources/libxml2/2.14/libxml2-${XML2_VERSION}.tar.xz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "XML2_HASH", value: "a2bb2b6cb8fc7be1fafa14f500e4f7c5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "XML2_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "XML2_FILE", value: "libxml2-${XML2_VERSION}.tar.xz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "XML2_CPE", value: "cpe:2.3:a:xmlsoft:libxml2:${XML2_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "XML2_NAME", value: "libxml2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "XML2_HOMEPAGE", value: "https://gitlab.gnome.org/GNOME/libxml2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "XML2_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "XML2_COPYRIGHT", value: "Copyright (C) 1998-2012 Daniel Veillard. All Rights Reserved.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "YAMLCPP_VERSION", value: "0.8.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "YAMLCPP_URI", value: "https://github.com/jbeder/yaml-cpp/archive/refs/tags/${YAMLCPP_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "YAMLCPP_HASH", value: "1d2c7975edba60e995abe3c4af6480e5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "YAMLCPP_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "YAMLCPP_FILE", value: "yaml-cpp-${YAMLCPP_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "YAMLCPP", value: "cpe:2.3:a:yaml-cpp_project:yaml-cpp:${YAMLCPP_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "YAMLCPP_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "YAMLCPP_COPYRIGHT", value: "Copyright (c) 2008-2015 Jesse Beder", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYSTRING_VERSION", value: "v1.1.3", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYSTRING_URI", value: "https://codeload.github.com/imageworks/pystring/tar.gz/refs/tags/${PYSTRING_VERSION}", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYSTRING_HASH", value: "f2c68786b359f5e4e62bed53bc4fb86d", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYSTRING_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYSTRING_FILE", value: "pystring-${PYSTRING_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYSTRING_HOMEPAGE", value: "https://github.com/imageworks/pystring", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYSTRING_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYSTRING_COPYRIGHT", value: "Copyright (c) 2008-2010, Sony Pictures Imageworks Inc; All rights reserved.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EXPAT_VERSION", value: "2_7_5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EXPAT_VERSION_DOTS", value: "2.7.5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EXPAT_URI", value: "https://github.com/libexpat/libexpat/archive/R_${EXPAT_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EXPAT_HASH", value: "aecc4366ab1a5189d8f027c369305c9a", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EXPAT_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EXPAT_FILE", value: "libexpat-${EXPAT_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EXPAT_HOMEPAGE", value: "https://github.com/libexpat/libexpat/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EXPAT_CPE", value: "cpe:2.3:a:libexpat_project:libexpat:${EXPAT_VERSION_DOTS}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EXPAT_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EXPAT_COPYRIGHT", value: "\nCopyright (c) 1998-2000 Thai Open Source Software Center Ltd and Clark Cooper.\nCopyright (c) 2001-2025 Expat maintainers.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PUGIXML_VERSION", value: "1.10", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PUGIXML_URI", value: "https://github.com/zeux/pugixml/archive/v${PUGIXML_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PUGIXML_HASH", value: "0c208b0664c7fb822bf1b49ad035e8fd", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PUGIXML_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PUGIXML_FILE", value: "pugixml-${PUGIXML_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PUGIXML_CPE", value: "cpe:2.3:a:pugixml_project:pugixml:${PUGIXML_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PUGIXML_HOMEPAGE", value: "https://pugixml.org/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PUGIXML_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PUGIXML_COPYRIGHT", value: "Copyright (c) 2006-2020 Arseny Kapoulkine", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLEXBISON_VERSION", value: "2.5.24", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLEXBISON_URI", value: "http://prdownloads.sourceforge.net/winflexbison/win_flex_bison-${FLEXBISON_VERSION}.zip", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLEXBISON_HASH", value: "6b549d43e34ece0e8ed05af92daa31c4", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLEXBISON_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLEXBISON_FILE", value: "win_flex_bison-${FLEXBISON_VERSION}.zip", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLEXBISON_HOMEPAGE", value: "https://github.com/lexxmark/winflexbison", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLEXBISON_DEPSBUILDTIMEONLY", value: "This utility is used at dependency build time, but isn't shipped nor used by Blender itself", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLEX_VERSION", value: "2.6.4", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLEX_URI", value: "https://github.com/westes/flex/releases/download/v${FLEX_VERSION}/flex-${FLEX_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLEX_HASH", value: "2882e3179748cc9f9c23ec593d6adc8d", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLEX_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLEX_FILE", value: "flex-${FLEX_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FLEX_DEPSBUILDTIMEONLY", value: "This utility is used at dependency build time, but isn't shipped nor used by Blender itself", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BZIP2_VERSION", value: "1.0.8", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BZIP2_URI", value: "http://http.debian.net/debian/pool/main/b/bzip2/bzip2_${BZIP2_VERSION}.orig.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BZIP2_HASH", value: "ab5a03176ee106d3f0fa90e381da478ddae405918153cca248e682cd0c4a2269", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BZIP2_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BZIP2_FILE", value: "bzip2_${BZIP2_VERSION}.orig.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BZIP2_CPE", value: "cpe:2.3:a:bzip:bzip2:${BZIP2_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BZIP2_HOMEPAGE", value: "https://sourceware.org/bzip2/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BZIP2_LICENSE", value: "SPDX:bzip2-1.0.6", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BZIP2_COPYRIGHT", value: "Copyright (C) 1996-2019 Julian R Seward. All rights reserved.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFI_VERSION", value: "3.5.2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFI_NAME", value: "libffi", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFI_URI", value: "https://github.com/libffi/libffi/releases/download/v${FFI_VERSION}/libffi-${FFI_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFI_HASH", value: "f3a3082a23b37c293a4fcd1053147b371f2ff91fa7ea1b2a52e335676bac82dc", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFI_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFI_FILE", value: "libffi-${FFI_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFI_CPE", value: "cpe:2.3:a:libffi_project:libffi:${FFI_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFI_HOMEPAGE", value: "https://github.com/libffi/libffi/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFI_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FFI_COPYRIGHT", value: "Copyright (c) 1996-2025  Anthony Green, Red Hat, Inc and others.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LZMA_VERSION", value: "5.2.5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LZMA_URI", value: "https://tukaani.org/xz/xz-${LZMA_VERSION}.tar.bz2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LZMA_HASH", value: "5117f930900b341493827d63aa910ff5e011e0b994197c3b71c08a20228a42df", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LZMA_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LZMA_FILE", value: "xz-${LZMA_VERSION}.tar.bz2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LZMA_NAME", value: "XZ (LZMA)", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LZMA_HOMEPAGE", value: "https://tukaani.org/xz/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LZMA_LICENSE", value: "SPDX:0BSD", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LZMA_COPYRIGHT", value: "Copyright (C) The XZ Utils authors and contributors", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SSL_VERSION", value: "3.5.6", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SSL_URI", value: "https://www.openssl.org/source/openssl-${SSL_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SSL_HASH", value: "deae7c80cba99c4b4f940ecadb3c3338b13cb77418409238e57d7f31f2a3b736", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SSL_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SSL_FILE", value: "openssl-${SSL_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SSL_CPE", value: "cpe:2.3:a:openssl:openssl:${SSL_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SSL_HOMEPAGE", value: "https://www.openssl.org", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SSL_NAME", value: "OpenSSL", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SSL_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SSL_COPYRIGHT", value: "\nCopyright (c) 1998-2026 The OpenSSL Project Authors.\nCopyright (c) 1995-1998 Eric A. Young, Tim J. Hudson; All rights reserved.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SQLITE_VERSION", value: "3.51.3", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SQLLITE_LONG_VERSION", value: "3510300", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SQLITE_URI", value: "https://www.sqlite.org/2026/sqlite-autoconf-${SQLLITE_LONG_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SQLITE_HASH", value: "d917ad1cde07987643571f0f5b55dd954fa8dee3", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SQLITE_HASH_TYPE", value: "SHA1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SQLITE_FILE", value: "sqlite-autoconf-${SQLLITE_LONG_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SQLITE_CPE", value: "cpe:2.3:a:sqlite:sqlite:${SQLITE_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SQLITE_HOMEPAGE", value: "https://www.sqlite.org", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SQLITE_LICENSE", value: "Public Domain", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EMBREE_VERSION", value: "4.4.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EMBREE_URI", value: "https://github.com/RenderKit/embree/archive/v${EMBREE_VERSION}.zip", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EMBREE_HASH", value: "6e2eecafb312d8cf1f1ff555702637cf", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EMBREE_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EMBREE_FILE", value: "embree-v${EMBREE_VERSION}.zip", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EMBREE_HOMEPAGE", value: "https://github.com/RenderKit/embree", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EMBREE_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EMBREE_COPYRIGHT", value: "Copyright 2009-2024 Intel Corporation", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "USD_VERSION", value: "26.08", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "USD_NAME", value: "USD", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "USD_URI", value: "https://github.com/PixarAnimationStudios/OpenUSD/archive/v${USD_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "USD_HASH", value: "333b9530b83bf74036af45d25bdaa4a0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "USD_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "USD_FILE", value: "usd-v${USD_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "USD_CPE", value: "cpe:2.3:a:pixar:openusd:${USD_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "USD_HOMEPAGE", value: "https://openusd.org/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "USD_LICENSE", value: "TOST-1.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "USD_COPYRIGHT", value: "\nUniversal Scene Description\nCopyright 2016 Pixar\nAll rights reserved.\nThis product includes software developed at:\nPixar (http://www.pixar.com/).\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MATERIALX_VERSION", value: "1.39.4", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MATERIALX_NAME", value: "MaterialX", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MATERIALX_URI", value: "https://github.com/AcademySoftwareFoundation/MaterialX/archive/refs/tags/v${MATERIALX_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MATERIALX_HASH", value: "4704716b93e4c2d6b3693aa56a13b71b", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MATERIALX_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MATERIALX_FILE", value: "materialx-v${MATERIALX_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MATERIALX_CPE", value: "cpe:2.3:a:linuxfoundation:materialx:${MATERIALX_VERSION}:-:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MATERIALX_HOMEPAGE", value: "https://github.com/AcademySoftwareFoundation/MaterialX", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MATERIALX_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MATERIALX_COPYRIGHT", value: "Copyright Contributors to the MaterialX Project", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OIDN_VERSION", value: "2.5.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OIDN_NAME", value: "OpenImageDenoise", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OIDN_URI", value: "https://github.com/RenderKit/oidn/releases/download/v${OIDN_VERSION}/oidn-${OIDN_VERSION}.src.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OIDN_HASH", value: "ae984ce4cc4c81ec152ab81b241a8738", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OIDN_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OIDN_FILE", value: "oidn-${OIDN_VERSION}.src.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OIDN_CPE", value: "cpe:2.3:a:intel:open_image_denoise:${OIDN_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OIDN_HOMEPAGE", value: "https://www.openimagedenoise.org/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OIDN_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OIDN_COPYRIGHT", value: "Copyright 2018-2026 Intel Corporation", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NASM_VERSION", value: "2.15.02", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NASM_URI", value: "https://github.com/netwide-assembler/nasm/archive/nasm-${NASM_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NASM_HASH", value: "aded8b796c996a486a56e0515c83e414116decc3b184d88043480b32eb0a8589", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NASM_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NASM_FILE", value: "nasm-${NASM_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NASM_CPE", value: "cpe:2.3:a:nasm:nasm:${NASM_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "NASM_DEPSBUILDTIMEONLY", value: "This assembler is used at dependency build time, but isn't shipped nor used by Blender itself", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "XR_OPENXR_SDK_VERSION", value: "1.1.53", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "XR_OPENXR_SDK_URI", value: "https://github.com/KhronosGroup/OpenXR-SDK/archive/release-${XR_OPENXR_SDK_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "XR_OPENXR_SDK_HASH", value: "e2e1b25fd480947ddc2f2c68423d47e5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "XR_OPENXR_SDK_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "XR_OPENXR_SDK_FILE", value: "OpenXR-SDK-${XR_OPENXR_SDK_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "XR_OPENXR_SDK_NAME", value: "OpenXR", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "XR_OPENXR_SDK_HOMEPAGE", value: "https://khronos.org/openxr/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "XR_OPENXR_SDK_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "XR_OPENXR_SDK_COPYRIGHT", value: "\nCopyright (c) 2017-2025 The Khronos Group Inc.\nCopyright (c) 2017-2019 Valve Corporation.\nCopyright (c) 2017-2019 LunarG, Inc.\nCopyright (c) 2019 Collabora, Ltd.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WL_PROTOCOLS_VERSION", value: "1.44", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WL_PROTOCOLS_NAME", value: "Wayland-Protocols", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WL_PROTOCOLS_FILE", value: "wayland-protocols-${WL_PROTOCOLS_VERSION}.tar.xz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WL_PROTOCOLS_URI", value: "https://gitlab.freedesktop.org/wayland/wayland-protocols/-/releases/${WL_PROTOCOLS_VERSION}/downloads/${WL_PROTOCOLS_FILE}", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WL_PROTOCOLS_HASH", value: "bbf053c2d62cf11e253cf2cc151c2df0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WL_PROTOCOLS_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WL_PROTOCOLS_HOMEPAGE", value: "https://gitlab.freedesktop.org/wayland/wayland-protocols", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WL_PROTOCOLS_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WL_PROTOCOLS_COPYRIGHT", value: "\nCopyright © 2008-2013 Kristian Høgsberg.\nCopyright © 2010-2013 Intel Corporation.\nCopyright © 2013 Rafael Antognolli.\nCopyright © 2013 Jasper St. Pierre.\nCopyright © 2014 Jonas Ådahl.\nCopyright © 2014 Jason Ekstrand.\nCopyright © 2014-2015 Collabora, Ltd.\nCopyright © 2015 Red Hat Inc.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WAYLAND_VERSION", value: "1.24.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WAYLAND_FILE", value: "wayland-${WAYLAND_VERSION}.tar.xz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WAYLAND_URI", value: "https://gitlab.freedesktop.org/wayland/wayland/-/releases/${WAYLAND_VERSION}/downloads/wayland-${WAYLAND_VERSION}.tar.xz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WAYLAND_HASH", value: "fda0b2a73ea2716f61d75767e02008e1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WAYLAND_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WAYLAND_CPE", value: "cpe:2.3:a:wayland:wayland:${WAYLAND_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WAYLAND_HOMEPAGE", value: "https://gitlab.freedesktop.org/wayland/wayland", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WAYLAND_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WAYLAND_COPYRIGHT", value: "\nCopyright (c) 2017, NVIDIA CORPORATION. All rights reserved.\nCopyright © 2011 Kristian Høgsberg.\nCopyright © 2011 Benjamin Franzke.\nCopyright © 2010-2012 Intel Corporation.\nCopyright © 2012 Collabora, Ltd.\nCopyright © 2015 Giulio Camuffo.\nCopyright © 2016 Klarälvdalens Datakonsult AB, a KDAB Group company, info@kdab.com.\nCopyright © 2012 Jason Ekstrand.\nCopyright (c) 2014 Red Hat, Inc.\nCopyright © 2013 Marek Chalupa.\nCopyright © 2014 Jonas Ådahl.\nCopyright © 2016 Yong Bakos.\nCopyright © 2017 Samsung Electronics Co., Ltd.\nCopyright © 2002 Keith Packard.\nCopyright 1999 SuSE, Inc.\nCopyright © 2012 Philipp Brüschweiler.\nCopyright (c) 2020 Simon Ser.\nCopyright (c) 2006, 2008 Junio C Hamano.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WAYLAND_WESTON_VERSION", value: "14.0.2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WAYLAND_WESTON_FILE", value: "weston-${WAYLAND_WESTON_VERSION}.tar.xz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WAYLAND_WESTON_URI", value: "https://gitlab.freedesktop.org/wayland/weston/-/releases/${WAYLAND_WESTON_VERSION}/downloads/weston-${WAYLAND_WESTON_VERSION}.tar.xz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WAYLAND_WESTON_HASH", value: "4575a052e2ff3ea7819cfbf33868f8f5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WAYLAND_WESTON_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WAYLAND_WESTON_CPE", value: "cpe:2.3:a:wayland:weston:${WAYLAND_WESTON_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WAYLAND_WESTON_HOMEPAGE", value: "https://gitlab.freedesktop.org/wayland/weston", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WAYLAND_WESTON_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "WAYLAND_WESTON_COPYRIGHT", value: "\nCopyright © 2008-2012 Kristian Høgsberg.\nCopyright © 2010-2012 Intel Corporation.\nCopyright © 2010-2011 Benjamin Franzke.\nCopyright © 2011-2012 Collabora, Ltd.\nCopyright © 2010 Red Hat <mjg@redhat.com>.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ISPC_VERSION", value: "v1.30.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ISPC_URI", value: "https://github.com/ispc/ispc/archive/${ISPC_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ISPC_HASH", value: "97efadfb848ef585b8f02cebd9da93e7", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ISPC_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ISPC_FILE", value: "ispc-${ISPC_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ISPC_DEPSBUILDTIMEONLY", value: "This compiler is used at dependency build time, but isn't shipped nor used by Blender itself", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "GMP_VERSION", value: "6.3.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "GMP_URI", value: "https://gmplib.org/download/gmp/gmp-${GMP_VERSION}.tar.xz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "GMP_HASH", value: "956dc04e864001a9c22429f761f2c283", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "GMP_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "GMP_FILE", value: "gmp-${GMP_VERSION}.tar.xz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "GMP_CPE", value: "cpe:2.3:a:gmplib:gmp:${GMP_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "GMP_NAME", value: "GMP", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "GMP_HOMEPAGE", value: "https://gmplib.org/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "GMP_LICENSE", value: "SPDX:GPL-2.0-or-later", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "GMP_COPYRIGHT", value: "Copyright 1996-2020 Free Software Foundation, Inc.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "POTRACE_VERSION", value: "1.16", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "POTRACE_URI", value: "http://potrace.sourceforge.net/download/${POTRACE_VERSION}/potrace-${POTRACE_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "POTRACE_HASH", value: "5f0bd87ddd9a620b0c4e65652ef93d69", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "POTRACE_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "POTRACE_FILE", value: "potrace-${POTRACE_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "POTRACE_CPE", value: "cpe:2.3:a:icoasoft:potrace:${POTRACE_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "POTRACE_HOMEPAGE", value: "https://potrace.sourceforge.net/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "POTRACE_LICENSE", value: "SPDX:GPL-2.0-or-later", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "POTRACE_COPYRIGHT", value: "Copyright © 2001-2019 Peter Selinger.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HARU_VERSION", value: "2.4.5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HARU_URI", value: "https://github.com/libharu/libharu/archive/refs/tags/v${HARU_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HARU_HASH", value: "d5633fb741079a7675bb3e9e8e8a58ce", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HARU_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HARU_FILE", value: "libharu-${HARU_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HARU_HOMEPAGE", value: "http://libharu.org/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HARU_LICENSE", value: "SPDX:Zlib", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HARU_COPYRIGHT", value: "\nCopyright (C) 1999-2006 Takeshi Kanno.\nCopyright (C) 2007-2009 Antony Dovgal.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZSTD_VERSION", value: "1.5.7", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZSTD_URI", value: "https://github.com/facebook/zstd/releases/download/v${ZSTD_VERSION}/zstd-${ZSTD_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZSTD_HASH", value: "eb33e51f49a15e023950cd7825ca74a4a2b43db8354825ac24fc1b7ee09e6fa3", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZSTD_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZSTD_FILE", value: "zstd-${ZSTD_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZSTD_CPE", value: "cpe:2.3:a:facebook:zstandard:${ZSTD_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZSTD_HOMEPAGE", value: "https://github.com/facebook/zstd", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZSTD_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ZSTD_COPYRIGHT", value: "Copyright (c) 2016-present, Facebook, Inc. All rights reserved.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SSE2NEON_VERSION", value: "227cc413fb2d50b2a10073087be96b59d5364aea", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SSE2NEON_URI", value: "https://github.com/DLTcollab/sse2neon/archive/${SSE2NEON_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SSE2NEON_HASH", value: "3427a495743bb6fd1b5f9f806b80f57d67b1ac7ccf39a5f44aedd487fd7e6da1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SSE2NEON_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SSE2NEON_FILE", value: "sse2neon-${SSE2NEON_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SSE2NEON_NAME", value: "sse2neon", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SSE2NEON_HOMEPAGE", value: "https://github.com/DLTcollab/sse2neon", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SSE2NEON_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SSE2NEON_COPYRIGHT", value: "Copyright sse2neon contributors", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BROTLI_VERSION", value: "1.0.10", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BROTLI_URI", value: "https://github.com/google/brotli/archive/refs/tags/v${BROTLI_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BROTLI_HASH", value: "b517ebdb5266b963d28d6e639b973479874ec72086deb6ee4a2d639e1b13606b", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BROTLI_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BROTLI_FILE", value: "brotli-v${BROTLI_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BROTLI_CPE", value: "cpe:2.3:a:google:brotli:${BROTLI_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BROTLI_HOMEPAGE", value: "https://github.com/google/brotli", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BROTLI_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "BROTLI_COPYRIGHT", value: "Copyright (c) 2009, 2010, 2013-2016 by the Brotli Authors.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENPGL_VERSION", value: "v0.7.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENPGL_SHORT_VERSION", value: "0.7.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENPGL_URI", value: "https://github.com/OpenPathGuidingLibrary/openpgl/archive/refs/tags/${OPENPGL_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENPGL_HASH", value: "d62d24241232a526491328f341df9add274fc84ae9818470d3edb5ae6141ac63", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENPGL_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENPGL_FILE", value: "openpgl-${OPENPGL_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENPGL_NAME", value: "Open PGL", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENPGL_HOMEPAGE", value: "http://www.openpgl.org/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENPGL_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENPGL_COPYRIGHT", value: "Copyright 2020 Intel Corporation.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DPCPP_VERSION", value: "v7.1.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DPCPP_URI", value: "https://github.com/intel/llvm/archive/${DPCPP_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DPCPP_HASH", value: "574cb3ebc34e253cea1e8acbf62a5bbaff4a46e6c125274c7101dfdeefce711d", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DPCPP_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DPCPP_FILE", value: "DPCPP-${DPCPP_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DPCPP_NAME", value: "DPC++", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DPCPP_HOMEPAGE", value: "https://github.com/intel/llvm#oneapi-dpc-compiler", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DPCPP_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DPCPP_COPYRIGHT", value: "Copyright (C) 2021-2026 Intel Corporation", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LEVEL_ZERO_VERSION", value: "v1.29.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LEVEL_ZERO_NAME", value: "oneAPI Level Zero", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LEVEL_ZERO_URI", value: "https://github.com/oneapi-src/level-zero/archive/${LEVEL_ZERO_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LEVEL_ZERO_HASH", value: "c65a8d0944fbf762ea917d3094ef5f17c54a097cfb9e10f347dabafe50b2fe20", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LEVEL_ZERO_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LEVEL_ZERO_FILE", value: "level-zero-${LEVEL_ZERO_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LEVEL_ZERO_HOMEPAGE", value: "https://github.com/oneapi-src/level-zero", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LEVEL_ZERO_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LEVEL_ZERO_COPYRIGHT", value: "Copyright (C) 2019-2024 Intel Corporation", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VCINTRINSICS_VERSION", value: "60cea7590bd022d95f5cf336ee765033bd114d69", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VCINTRINSICS_URI", value: "https://github.com/intel/vc-intrinsics/archive/${VCINTRINSICS_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VCINTRINSICS_HASH", value: "1cfd91a9178f1f8f01abca5815831ca7aa91d6b5e88cb77b6c7c71d1ff6982f4", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VCINTRINSICS_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VCINTRINSICS_FILE", value: "vc-intrinsics-${VCINTRINSICS_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VCINTRINSICS_HOMEPAGE", value: "https://github.com/intel/vc-intrinsics", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VCINTRINSICS_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VCINTRINSICS_COPYRIGHT", value: "Copyright (c) 2019-2024 Intel Corporation", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENCLHEADERS_VERSION", value: "v2025.07.22", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENCLHEADERS_URI", value: "https://github.com/KhronosGroup/OpenCL-Headers/archive/${OPENCLHEADERS_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENCLHEADERS_HASH", value: "98f0a3ea26b4aec051e533cb1750db2998ab8e82eda97269ed6efe66ec94a240", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENCLHEADERS_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENCLHEADERS_FILE", value: "opencl_headers-${OPENCLHEADERS_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENCLHEADERS_NAME", value: "OpenCL-Headers", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENCLHEADERS_HOMEPAGE", value: "https://github.com/KhronosGroup/OpenCL-Headers", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENCLHEADERS_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENCLHEADERS_COPYRIGHT", value: "Copyright (c) 2023 The Khronos Group Inc.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ICDLOADER_VERSION", value: "v2025.07.22", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ICDLOADER_URI", value: "https://github.com/KhronosGroup/OpenCL-ICD-Loader/archive/${ICDLOADER_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ICDLOADER_HASH", value: "dff7a0b11ad5b63a669358e3476e3dc889a4a361674e5b69b267b944d0794142", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ICDLOADER_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ICDLOADER_FILE", value: "icdloader-${ICDLOADER_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ICDLOADER_HOMEPAGE", value: "https://github.com/KhronosGroup/OpenCL-ICD-Loader", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ICDLOADER_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ICDLOADER_COPYRIGHT", value: " Copyright (c) 2020 The Khronos Group Inc.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EMHASH_VERSION", value: "5e131ba09a5290823fe71099d9c35eb5df5345b6", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EMHASH_URI", value: "https://github.com/ktprime/emhash/archive/${EMHASH_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EMHASH_HASH", value: "9cfa84367b4687b8ff662557362c48af883a6587657b6265e00061407c01ce68", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EMHASH_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EMHASH_FILE", value: "emhash-${EMHASH_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EMHASH_HOMEPAGE", value: "https://github.com/ktprime/emhash", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EMHASH_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EMHASH_COPYRIGHT", value: "Copyright (c) 2019 hyb", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DPCPP_SPIRV_HEADERS_VERSION", value: "9268f3057354a2cb65991ba5f38b16d81e803692", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DPCPP_SPIRV_HEADERS_URI", value: "https://github.com/KhronosGroup/SPIRV-Headers/archive/${DPCPP_SPIRV_HEADERS_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DPCPP_SPIRV_HEADERS_HASH", value: "045027dfcc738b6d970c49b92bae30cdb22c30a9f3e8419c3d81921355004b94", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DPCPP_SPIRV_HEADERS_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DPCPP_SPIRV_HEADERS_FILE", value: "DPCPP-SPIR-V-Headers-${DPCPP_SPIRV_HEADERS_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DPCPP_SPIRV_HEADERS_HOMEPAGE", value: "https://github.com/KhronosGroup/SPIRV-Headers", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DPCPP_SPIRV_HEADERS_LICENSE", value: "SPDX:MIT-Khronos-old", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DPCPP_SPIRV_HEADERS_COPYRIGHT", value: "Copyright (c) 2015-2024 The Khronos Group Inc.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "UNIFIED_MEMORY_FRAMEWORK_VERSION", value: "v1.1.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "UNIFIED_MEMORY_FRAMEWORK_URI", value: "https://github.com/oneapi-src/unified-memory-framework/archive/${UNIFIED_MEMORY_FRAMEWORK_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "UNIFIED_MEMORY_FRAMEWORK_HASH", value: "c08ec0e673f78b10b166c390aee50d83b3a99c666679f34d5b3a781b8f323dbd", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "UNIFIED_MEMORY_FRAMEWORK_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "UNIFIED_MEMORY_FRAMEWORK_FILE", value: "unified-memory-framework-${UNIFIED_MEMORY_FRAMEWORK_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "UNIFIED_MEMORY_FRAMEWORK_HOMEPAGE", value: "https://github.com/oneapi-src/unified-memory-framework", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "UNIFIED_MEMORY_FRAMEWORK_LICENSE", value: "SPDX:Apache-2.0 WITH LLVM-exception", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "UNIFIED_MEMORY_FRAMEWORK_COPYRIGHT", value: "Copyright (C) 2023-2024 Intel Corporation", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PARALLEL_HASHMAP_VERSION", value: "8a889d3699b3c09ade435641fb034427f3fd12b6", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PARALLEL_HASHMAP_URI", value: "https://github.com/greg7mdp/parallel-hashmap/archive/${PARALLEL_HASHMAP_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PARALLEL_HASHMAP_HASH", value: "da853a4a2cee32b1563391a3661cff3cf48af5e76e320c004d5520835eb9e5f6", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PARALLEL_HASHMAP_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PARALLEL_HASHMAP_FILE", value: "parallel-hashmap-${PARALLEL_HASHMAP_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PARALLEL_HASHMAP_HOMEPAGE", value: "https://github.com/greg7mdp/parallel-hashmap", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PARALLEL_HASHMAP_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PARALLEL_HASHMAP_COPYRIGHT", value: "Copyright (c) 2019, Gregory Popovitch - greg7mdp@gmail.com", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HWLOC_VERSION", value: "2.10.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HWLOC_URI", value: "https://github.com/open-mpi/hwloc/archive/refs/tags/hwloc-${HWLOC_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HWLOC_HASH", value: "9c5279b16b84c30e789b630568a62e9787d081f6b1932c9010f1e6db2b058489", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HWLOC_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HWLOC_FILE", value: "hwloc-${HWLOC_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HWLOC_HOMEPAGE", value: "https://github.com/open-mpi/hwloc", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HWLOC_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HWLOC_COPYRIGHT", value: "Copyright (c) 2004-2016 The hwloc contributors", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_VERSION", value: "2.30.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_URI", value: "https://github.com/intel/intel-graphics-compiler/archive/refs/tags/v${IGC_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_HASH", value: "4e5f46b20ec5c055f3cbfed16cfa9739b67f0d05786d736f3d10b09b11b171a3", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_FILE", value: "intel-graphics-compiler-${IGC_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_NAME", value: "IGC", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_HOMEPAGE", value: "https://github.com/intel/intel-graphics-compiler", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_COPYRIGHT", value: "Copyright (C) 2019-2026 Intel Corporation", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_LLVM_VERSION", value: "llvmorg-16.0.6", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_LLVM_URI", value: "https://github.com/llvm/llvm-project/archive/refs/tags/${IGC_LLVM_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_LLVM_HASH", value: "56b2f75fdaa95ad5e477a246d3f0d164964ab066b4619a01836ef08e475ec9d5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_LLVM_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_LLVM_FILE", value: "${IGC_LLVM_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_LLVM_HOMEPAGE", value: "https://github.com/llvm/llvm-project/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_LLVM_LICENSE", value: "SPDX:Apache-2.0 WITH LLVM-exception", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_LLVM_COPYRIGHT", value: "Copyright (c) 2003-2019 University of Illinois at Urbana-Champaign. All rights reserved.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_OPENCL_CLANG_VERSION", value: "v16.0.10", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_OPENCL_CLANG_URI", value: "https://github.com/intel/opencl-clang/archive/${IGC_OPENCL_CLANG_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_OPENCL_CLANG_HASH", value: "24946cb5031d4a5fb8838d913d40724690b0fc455e0d21d00e6ada00824a4167", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_OPENCL_CLANG_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_OPENCL_CLANG_FILE", value: "opencl-clang-${IGC_OPENCL_CLANG_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_OPENCL_CLANG_HOMEPAGE", value: "https://github.com/intel/opencl-clang/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_OPENCL_CLANG_LICENSE", value: "SPDX:Apache-2.0 WITH LLVM-exception", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_OPENCL_CLANG_COPYRIGHT", value: "Copyright (c) Intel Corporation (2009-2017).", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_VCINTRINSICS_VERSION", value: "0.25.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_VCINTRINSICS_URI", value: "https://github.com/intel/vc-intrinsics/archive/refs/tags/v${IGC_VCINTRINSICS_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_VCINTRINSICS_HASH", value: "83d6e0528feb6a47f7818e7c1dd3305dd8a48fb1103d279571dad517a93a8d39", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_VCINTRINSICS_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_VCINTRINSICS_FILE", value: "vc-intrinsics-${IGC_VCINTRINSICS_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_VCINTRINSICS_NAME", value: "VC Intrinsics", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_VCINTRINSICS_HOMEPAGE", value: "https://github.com/intel/vc-intrinsics", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_VCINTRINSICS_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_VCINTRINSICS_COPYRIGHT", value: "Copyright (C) 2020-2021 Intel Corporation", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_HEADERS_VERSION", value: "9268f3057354a2cb65991ba5f38b16d81e803692", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_HEADERS_URI", value: "https://github.com/KhronosGroup/SPIRV-Headers/archive/${IGC_SPIRV_HEADERS_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_HEADERS_HASH", value: "045027dfcc738b6d970c49b92bae30cdb22c30a9f3e8419c3d81921355004b94", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_HEADERS_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_HEADERS_FILE", value: "SPIR-V-Headers-${IGC_SPIRV_HEADERS_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_HEADERS_NAME", value: "SPIR-V Headers", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_HEADERS_HOMEPAGE", value: "https://github.com/KhronosGroup/SPIRV-Headers", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_HEADERS_LICENSE", value: "SPDX:MIT-Khronos-old", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_HEADERS_COPYRIGHT", value: "Copyright (c) 2015-2024 The Khronos Group Inc.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_TOOLS_VERSION", value: "28a883ba4c67f58a9540fb0651c647bb02883622", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_TOOLS_URI", value: "https://github.com/KhronosGroup/SPIRV-Tools/archive/${IGC_SPIRV_TOOLS_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_TOOLS_HASH", value: "27c81a2f90dffdb18026bb62f455284c364ab25431df117816d55b9d944f880b", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_TOOLS_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_TOOLS_FILE", value: "SPIR-V-Tools-${IGC_SPIRV_TOOLS_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_TOOLS_NAME", value: "SPIR-V Tools", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_TOOLS_HOMEPAGE", value: "https://github.com/KhronosGroup/SPIRV-Tools/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_TOOLS_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_TOOLS_COPYRIGHT", value: "Copyright (c) 2015-2016 The Khronos Group Inc.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_TRANSLATOR_VERSION", value: "v16.0.10", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_TRANSLATOR_URI", value: "https://github.com/KhronosGroup/SPIRV-LLVM-Translator/archive/${IGC_SPIRV_TRANSLATOR_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_TRANSLATOR_HASH", value: "6fd18c8aca59ccbc6809a0e4d159d8f2af82f6a6a46e85988737c6b2aaf459a6", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_TRANSLATOR_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_TRANSLATOR_FILE", value: "SPIR-V-Translator-${IGC_SPIRV_TRANSLATOR_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_TRANSLATOR_NAME", value: "LLVM/SPIR-V Bi-Directional Translator", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_TRANSLATOR_HOMEPAGE", value: "https://github.com/KhronosGroup/SPIRV-LLVM-Translator", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_TRANSLATOR_LICENSE", value: "SPDX:NCSA", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "IGC_SPIRV_TRANSLATOR_COPYRIGHT", value: "\nCopyright (c) 2003-2014 University of Illinois at Urbana-Champaign.\nAll rights reserved.\n\nDeveloped by:\nLLVM Team\nUniversity of Illinois at Urbana-Champaign\nhttp://llvm.org\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "GMMLIB_VERSION", value: "intel-gmmlib-22.8.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "GMMLIB_URI", value: "https://github.com/intel/gmmlib/archive/refs/tags/${GMMLIB_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "GMMLIB_HASH", value: "9b8eac1891650021ded26b72585e7a2c702a3ba47565c968feabd14ab38d18f7", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "GMMLIB_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "GMMLIB_NAME", value: "Intel(R) Graphics Memory Management Library", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "GMMLIB_FILE", value: "${GMMLIB_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "GMMLIB_HOMEPAGE", value: "https://github.com/intel/gmmlib", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "GMMLIB_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "GMMLIB_COPYRIGHT", value: "\nCopyright (c) 2017 Intel Corporation.\nCopyright (c) 2016 Gabi Melman.\nCopyright 2008, Google Inc. All rights reserved.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OCLOC_VERSION", value: "25.31.34666.3", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OCLOC_URI", value: "https://github.com/intel/compute-runtime/archive/refs/tags/${OCLOC_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OCLOC_HASH", value: "c307ec9d0296bcfa0bc4f93a9f0955d9a8ca479a00a731fda5a61eee3ed76489", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OCLOC_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OCLOC_FILE", value: "ocloc-${OCLOC_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OCLOC_HOMEPAGE", value: "https://github.com/intel/compute-runtime", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OCLOC_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OCLOC_COPYRIGHT", value: "Copyright (C) 2018-2023 Intel Corporation", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "AOM_VERSION", value: "3.13.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "AOM_URI", value: "https://storage.googleapis.com/aom-releases/libaom-${AOM_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "AOM_HASH", value: "19e45a5a7192d690565229983dad900e76b513a02306c12053fb9a262cbeca7d", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "AOM_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "AOM_FILE", value: "libaom-${AOM_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "AOM_CPE", value: "cpe:2.3:a:aomedia:aomedia:${AOM_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "AOM_HOMEPAGE", value: "https://aomedia.googlesource.com/aom/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "AOM_LICENSE", value: "SPDX:BSD-2-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "AOM_COPYRIGHT", value: "Copyright (c) 2016, Alliance for Open Media. All rights reserved.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FRIBIDI_VERSION", value: "v1.0.12", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FRIBIDI_URI", value: "https://github.com/fribidi/fribidi/archive/refs/tags/${FRIBIDI_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FRIBIDI_HASH", value: "2e9e859876571f03567ac91e5ed3b5308791f31cda083408c2b60fa1fe00a39d", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FRIBIDI_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FRIBIDI_FILE", value: "fribidi-${FRIBIDI_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FRIBIDI_CPE", value: "cpe:2.3:a:gnu:fribidi:${FRIBIDI_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FRIBIDI_HOMEPAGE", value: "https://github.com/fribidi/fribidi", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FRIBIDI_LICENSE", value: "SPDX:LGPL-2.1-or-later", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "FRIBIDI_COPYRIGHT", value: "Copyright (c) 2004-2012 Behdad Esfahbod, Dov Grobgeld, Roozbeh Pournader", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HARFBUZZ_VERSION", value: "10.0.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HARFBUZZ_URI", value: "https://github.com/harfbuzz/harfbuzz/archive/refs/tags/${HARFBUZZ_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HARFBUZZ_HASH", value: "e7358ea86fe10fb9261931af6f010d4358dac64f7074420ca9bc94aae2bdd542", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HARFBUZZ_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HARFBUZZ_FILE", value: "harfbuzz-${HARFBUZZ_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HARFBUZZ_CPE", value: "cpe:2.3:a:harfbuzz_project:harfbuzz:${HARFBUZZ_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HARFBUZZ_DEPSBUILDTIMEONLY", value: "UI module asked for preliminary libs so they could work on integrating it", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HARFBUZZ_HOMEPAGE", value: "https://github.com/harfbuzz/harfbuzz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SHADERC_VERSION", value: "v2025.4", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SHADERC_URI", value: "https://github.com/google/shaderc/archive/${SHADERC_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SHADERC_HASH", value: "02208e374e610808c4ca3b1e7627b82d", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SHADERC_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SHADERC_FILE", value: "shaderc-${SHADERC_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SHADERC_NAME", value: "ShaderC", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SHADERC_HOMEPAGE", value: "https://github.com/google/shaderc", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SHADERC_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SHADERC_COPYRIGHT", value: "Copyright 2015 The Shaderc Authors. All rights reserved.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SHADERC_GLSLANG_VERSION", value: "d213562e35573012b6348b2d584457c3704ac09b", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SHADERC_GLSLANG_URI", value: "https://github.com/KhronosGroup/glslang/archive/${SHADERC_GLSLANG_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SHADERC_GLSLANG_HASH", value: "ac98b61f77ffade6bf819e342dc40c4c", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SHADERC_GLSLANG_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SHADERC_GLSLANG_FILE", value: "glslang-${SHADERC_GLSLANG_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SHADERC_GLSLANG_HOMEPAGE", value: "https://github.com/KhronosGroup/glslang", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SHADERC_GLSLANG_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SHADERC_GLSLANG_COPYRIGHT", value: "\nCopyright 2020 The Khronos Group Inc.\nCopyright (C) 2015-2018 Google, Inc.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_VERSION", value: "1.4.341", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_CPE", value: "cpe:2.3:a:khronos:vulkan:${VULKAN_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_HEADERS_VERSION", value: "${VULKAN_VERSION}", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_HEADERS_NAME", value: "Vulkan-Headers", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_HEADERS_URI", value: "https://github.com/KhronosGroup/Vulkan-Headers/archive/refs/tags/v${VULKAN_HEADERS_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_HEADERS_HASH", value: "57f17871ef2c43fc9ac01708a4bd3c82", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_HEADERS_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_HEADERS_FILE", value: "Vulkan-Headers-${VULKAN_HEADERS_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_HEADERS_HOMEPAGE", value: "https://github.com/KhronosGroup/Vulkan-Headers", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_HEADERS_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_HEADERS_COPYRIGHT", value: "Copyright 2015-2023 The Khronos Group Inc.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_LOADER_VERSION", value: "${VULKAN_VERSION}", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_LOADER_NAME", value: "Vulkan-Loader", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_LOADER_URI", value: "https://github.com/KhronosGroup/Vulkan-Loader/archive/refs/tags/v${VULKAN_LOADER_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_LOADER_HASH", value: "30c6850af7ed0e4af5c57002253c0138", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_LOADER_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_LOADER_FILE", value: "Vulkan-Loader-${VULKAN_LOADER_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_LOADER_HOMEPAGE", value: "https://github.com/KhronosGroup/Vulkan-Loader", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_LOADER_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_LOADER_COPYRIGHT", value: "\nCopyright (c) 2019 The Khronos Group Inc.\nCopyright (c) 2019 Valve Corporation.\nCopyright (c) 2019 LunarG, Inc.\nCopyright (c) 2019 Google Inc.\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_UTILITY_LIBRARIES_VERSION", value: "${VULKAN_VERSION}", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_UTILITY_LIBRARIES_URI", value: "https://github.com/KhronosGroup/Vulkan-Utility-Libraries/archive/refs/tags/v${VULKAN_UTILITY_LIBRARIES_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_UTILITY_LIBRARIES_HASH", value: "7b0980463b271b6e78269b3828841bb6", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_UTILITY_LIBRARIES_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_UTILITY_LIBRARIES_FILE", value: "Vulkan-Utility-Libraries-${VULKAN_UTILITY_LIBRARIES_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_UTILITY_LIBRARIES_HOMEPAGE", value: "https://github.com/KhronosGroup/Vulkan-Utility-Libraries", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_UTILITY_LIBRARIES_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_UTILITY_LIBRARIES_COPYRIGHT", value: "Copyright 2015-2025 The Khronos Group Inc.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_MEMORY_ALLOCATOR_VERSION", value: "3.2.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_MEMORY_ALLOCATOR_NAME", value: "Vulkan-Memory-Allocator", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_MEMORY_ALLOCATOR_URI", value: "https://github.com/GPUOpen-LibrariesAndSDKs/VulkanMemoryAllocator/archive/refs/tags/v${VULKAN_MEMORY_ALLOCATOR_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_MEMORY_ALLOCATOR_HASH", value: "f32b8374858566854e5f77564ea2e16d", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_MEMORY_ALLOCATOR_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_MEMORY_ALLOCATOR_FILE", value: "Vulkan-Memory-Allocator-${VULKAN_MEMORY_ALLOCATOR_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_MEMORY_ALLOCATOR_HOMEPAGE", value: "https://github.com/GPUOpen-LibrariesAndSDKs/VulkanMemoryAllocator", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_MEMORY_ALLOCATOR_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "VULKAN_MEMORY_ALLOCATOR_COPYRIGHT", value: "Copyright (c) 2017-2025 Advanced Micro Devices, Inc. All rights reserved.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_HEADERS_VERSION", value: "${VULKAN_VERSION}", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_HEADERS_URI", value: "https://github.com/KhronosGroup/SPIRV-Headers/archive/refs/tags/vulkan-sdk-${SPIRV_HEADERS_VERSION}.0.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_HEADERS_HASH", value: "38bcd69036ec1443ac19b417bef8685e", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_HEADERS_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_HEADERS_FILE", value: "SPIRV-Headers-${SPIRV_HEADERS_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_HEADERS_NAME", value: "SPIR-V Headers", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_HEADERS_HOMEPAGE", value: "https://github.com/KhronosGroup/SPIRV-Headers/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_HEADERS_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_HEADERS_COPYRIGHT", value: "Copyright (c) 2015-2014 The Khronos Group Inc.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_REFLECT_VERSION", value: "${VULKAN_VERSION}", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_REFLECT_NAME", value: "SPIRV-Reflect", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_REFLECT_URI", value: "https://github.com/KhronosGroup/SPIRV-Reflect/archive/refs/tags/vulkan-sdk-${SPIRV_REFLECT_VERSION}.0.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_REFLECT_HASH", value: "a604577ed56b6687a3bbfa88ab3a6712", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_REFLECT_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_REFLECT_FILE", value: "SPIRV-Reflect-${SPIRV_REFLECT_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_REFLECT_HOMEPAGE", value: "https://github.com/KhronosGroup/SPIRV-Reflect", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_REFLECT_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_REFLECT_COPYRIGHT", value: "Copyright 2017-2018 Google Inc.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_TOOLS_VERSION", value: "v2026.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_TOOLS_URI", value: "https://github.com/KhronosGroup/SPIRV-Tools/archive/refs/tags/${SPIRV_TOOLS_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_TOOLS_HASH", value: "35dc16cf2dc64be5b6bbbe86d210e6f4a82b070cffd751605a3365cd8bce2d7e", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_TOOLS_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_TOOLS_FILE", value: "SPIR-V-Tools-${SPIRV_TOOLS_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_TOOLS_NAME", value: "SPIR-V Tools", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_TOOLS_HOMEPAGE", value: "https://github.com/KhronosGroup/SPIRV-Tools/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_TOOLS_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "SPIRV_TOOLS_COPYRIGHT", value: "Copyright (c) 2015-2016 The Khronos Group Inc.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYBIND11_VERSION", value: "3.0.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYBIND11_URI", value: "https://github.com/pybind/pybind11/archive/refs/tags/v${PYBIND11_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYBIND11_HASH", value: "81399a5277559163b3ee912b41de1b76", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYBIND11_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYBIND11_FILE", value: "pybind-v${PYBIND11_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYBIND11_HOMEPAGE", value: "https://github.com/pybind/pybind11", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYBIND11_LICENSE", value: "SPDX:BSD-2-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "PYBIND11_COPYRIGHT", value: "Copyright (c) 2016 Wenzel Jakob <wenzel.jakob@epfl.ch>, All rights reserved.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HIPRT_VERSION", value: "606b4886efabce918dd0634ef71c06615a47c83b", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HIPRT_LIBRARY_VERSION", value: "02005", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HIPRT_URI", value: "https://github.com/GPUOpen-LibrariesAndSDKs/HIPRT/archive/${HIPRT_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HIPRT_HASH", value: "4bb933c2cf284257625b782d571c02a0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HIPRT_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HIPRT_FILE", value: "hiprt-${HIPRT_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HIPRT_HOMEPAGE", value: "https://github.com/GPUOpen-LibrariesAndSDKs/HIPRT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HIPRT_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "HIPRT_COPYRIGHT", value: "Copyright (C) 2024 Advanced Micro Devices, Inc. All Rights Reserved. ", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "THORVG_VERSION", value: "v1.0.3", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "THORVG_SHORT_VERSION", value: "1.0.3", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "THORVG_URI", value: "https://github.com/thorvg/thorvg/releases/download/${THORVG_VERSION}/thorvg-${THORVG_SHORT_VERSION}.tar.xz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "THORVG_HASH", value: "6cc2f5ce0225a71265a86f0b88a52c75", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "THORVG_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "THORVG_FILE", value: "thorvg-${THORVG_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "THORVG_HOMEPAGE", value: "https://www.thorvg.org/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "THORVG_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "THORVG_COPYRIGHT", value: "Copyright (c) 2020 - 2026 ThorVG Project", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LIBHEIF_VERSION", value: "1.20.2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LIBHEIF_URI", value: "https://github.com/strukturag/libheif/releases/download/v${LIBHEIF_VERSION}/libheif-${LIBHEIF_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LIBHEIF_HASH", value: "68ac9084243004e0ef3633f184eeae85d615fe7e4444373a0a21cebccae9d12a", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LIBHEIF_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LIBHEIF_FILE", value: "libheif-${LIBHEIF_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LIBHEIF_CPE", value: "cpe:2.3:a:struktur:libheif:${LIBHEIF_VERSION}:*:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LIBHEIF_HOMEPAGE", value: "https://github.com/strukturag/libheif", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LIBHEIF_LICENSE", value: "SPDX:LGPL-3.0-or-later", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "LIBHEIF_COPYRIGHT", value: "\nCopyright (c) 2017-2020 Struktur AG\nCopyright (c) 2017-2025 Dirk Farin\n", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ABSEIL_VERSION", value: "20250814.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ABSEIL_URI", value: "https://github.com/abseil/abseil-cpp/releases/download/${ABSEIL_VERSION}/abseil-cpp-${ABSEIL_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ABSEIL_HASH", value: "1692f77d1739bacf3f94337188b78583cf09bab7e420d2dc6c5605a4f86785a1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ABSEIL_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ABSEIL_FILE", value: "abseil-cpp-${ABSEIL_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ABSEIL_CPE", value: "cpe:2.3:a:abseil:common_libraries:${ABSEIL_VERSION}:-:*:*:*:*:*:*", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ABSEIL_HOMEPAGE", value: "https://abseil.io/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ABSEIL_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "ABSEIL_COPYRIGHT", value: "Copyright 2023 The Abseil Authors.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EIGEN_VERSION", value: "8a1083e9bf41b91fdea6546681f806154efdc25a", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EIGEN_URI", value: "https://gitlab.com/libeigen/eigen/-/archive/${EIGEN_VERSION}/eigen-${EIGEN_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EIGEN_HASH", value: "cc28a84fdec496c6777596350ea805519bf10f717d21044ae6ba3dd562183a26", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EIGEN_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EIGEN_FILE", value: "eigen-${EIGEN_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EIGEN_HOMEPAGE", value: "http://eigen.tuxfamily.org", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EIGEN_LICENSE", value: "SPDX:MPL-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "EIGEN_COPYRIGHT", value: "Copyright (C) 2008-2010 Gael Guennebaud <gael.guennebaud@inria.fr>. Copyright (C) 2006-2008 Benoit Jacob <jacob.benoit.1@gmail.com", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "CERES_VERSION", value: "0c70ed3a1a2d6ba47c06c7e8b3b040880bc474db", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "CERES_URI", value: "https://github.com/ceres-solver/ceres-solver/archive/${CERES_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "CERES_HASH", value: "bf0bcc78fae884e59dd893693e52510da7cc6866a7444fdae9ba8f19eae266cd", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "CERES_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "CERES_FILE", value: "ceres-${CERES_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "CERES_HOMEPAGE", value: "http://ceres-solver.org/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "CERES_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "CERES_COPYRIGHT", value: "Copyright 2023 Google Inc. All rights reserved.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DRACO_VERSION", value: "1.5.7", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DRACO_URI", value: "https://github.com/google/draco/archive/refs/tags/${DRACO_VERSION}.zip", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DRACO_HASH", value: "27b72ba2d5ff3d0a9814ad40d4cb88f8dc89a35491c0866d952473f8f9416b77", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DRACO_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DRACO_FILE", value: "draco-v${DRACO_VERSION}.zip", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DRACO_HOMEPAGE", value: "https://google.github.io/draco/", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DRACO_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "DRACO_COPYRIGHT", value: "Copyright 2022 The Draco Authors.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MESHOPTIMIZER_VERSION", value: "1.1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MESHOPTIMIZER_URI", value: "https://github.com/zeux/meshoptimizer/archive/refs/tags/v${MESHOPTIMIZER_VERSION}.zip", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MESHOPTIMIZER_HASH", value: "6aecc2d3b4328f1f5f4127fb16a144de80cc9eb35c32387807c8c04b0b6dbbf3", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MESHOPTIMIZER_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MESHOPTIMIZER_FILE", value: "meshoptimizer-v${MESHOPTIMIZER_VERSION}.zip", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MESHOPTIMIZER_HOMEPAGE", value: "https://meshoptimizer.org", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MESHOPTIMIZER_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "MESHOPTIMIZER_COPYRIGHT", value: "Copyright (c) 2016-2026 Arseny Kapoulkine", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TRACY_VERSION", value: "a64b9a20294d59421a2f57aeca3c6383d8c48169", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TRACY_URI", value: "https://github.com/wolfpld/tracy/archive/${TRACY_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TRACY_HASH", value: "d316eea1b4bdc265725661c9d5ff67da", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TRACY_HASH_TYPE", value: "MD5", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TRACY_FILE", value: "tracy-${TRACY_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TRACY_HOMEPAGE", value: "https://github.com/wolfpld/tracy", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TRACY_LICENSE", value: "SPDX:BSD-3-Clause", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "TRACY_COPYRIGHT", value: "Copyright (c) 2017-2026, Bartosz Taudul <wolf@nereid.pl>", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JOLT_VERSION", value: "5.6.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JOLT_URI", value: "https://github.com/jrouwe/JoltPhysics/archive/refs/tags/v${JOLT_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JOLT_HASH", value: "6e069ee0172478cc78182047aac87e5310ba14a67a53348ae14cc37801fd3f8e", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JOLT_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JOLT_FILE", value: "jolt-${JOLT_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JOLT_HOMEPAGE", value: "https://github.com/jrouwe/JoltPhysics", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JOLT_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "JOLT_COPYRIGHT", value: "Copyright 2021 Jorrit Rouwe", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "RAPIDJSON_VERSION", value: "24b5e7a8b27f42fa16b96fc70aade9106cf7102f", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "RAPIDJSON_URI", value: "https://github.com/Tencent/rapidjson/archive/${RAPIDJSON_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "RAPIDJSON_HASH", value: "2d2601a82d2d3b7e143a3c8d43ef616671391034bc46891a9816b79cf2d3e7a8", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "RAPIDJSON_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "RAPIDJSON_FILE", value: "rapidjson-${RAPIDJSON_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "RAPIDJSON_HOMEPAGE", value: "http://rapidjson.org", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "RAPIDJSON_LICENSE", value: "SPDX:MIT", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "RAPIDJSON_COPYRIGHT", value: "Copyright (C) 2015 THL A29 Limited, a Tencent company, and Milo Yip. All rights reserved.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENTIMELINEIO_VERSION", value: "31e3101e750be2aa992274ac02c0679077872e57", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENTIMELINEIO_URI", value: "https://github.com/AcademySoftwareFoundation/OpenTimelineIO/archive/${OPENTIMELINEIO_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENTIMELINEIO_HASH", value: "e24df04cc0b4bc266d3859c212f7d97e5198f99d49ea889d57f8fb21d8e350e1", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENTIMELINEIO_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENTIMELINEIO_FILE", value: "OpenTimelineIO-${OPENTIMELINEIO_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENTIMELINEIO_HOMEPAGE", value: "https://github.com/AcademySoftwareFoundation/OpenTimelineIO", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENTIMELINEIO_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "OPENTIMELINEIO_COPYRIGHT", value: "Copyright Contributors to the OpenTimelineIO project.", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "KTX_VERSION", value: "4.4.2", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "KTX_URI", value: "https://github.com/KhronosGroup/KTX-Software/archive/refs/tags/v${KTX_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "KTX_HASH", value: "9412cb45045a503005acd47d98f9e8b47154634a50b4df21e17a1dfa8971d323", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "KTX_HASH_TYPE", value: "SHA256", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "KTX_FILE", value: "ktx-${KTX_VERSION}.tar.gz", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "KTX_HOMEPAGE", value: "https://github.com/KhronosGroup/KTX-Software", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "KTX_LICENSE", value: "SPDX:Apache-2.0", mode: "set", condition: "", scope: "", cache: "" },
    Assignment { name: "KTX_COPYRIGHT", value: "Copyright Mark Callow, The Khronos Group Inc.", mode: "set", condition: "", scope: "", cache: "" },
];

/// Every non-assignment command in the original, in source order,
/// recorded as an action rather than executed.
pub const ACTIONS: &[Action] = &[
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_identity() {
        assert_eq!(ORIGINAL_PATH, "build_files/build_environment/cmake/versions.cmake");
        assert_eq!(ORIGINAL_LINES, 1594);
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
        assert!(env.contains_key("RELEASE_GCC_VERSION"));
    }

    #[test]
    fn pinned_versions_lookup() {
        let env = resolved_assignments(&Env::new(), &BTreeSet::new());
        assert_eq!(dependency_version("ZLIB", &env).as_deref(), Some("1.3.1"));
        assert!(versioned_prefixes().len() > 50);
    }
}
