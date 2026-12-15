//! Check every C/C++ source/header is referenced by some CMake SRC list, every reference exists, and sources are UTF-8.
//!
//! Converted from upstream Blender `tools/check_source/check_cmake_consistency.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_source/check_cmake_consistency.py";
pub const ORIGINAL_LINES: u32 = 425;
pub const STATUS: &str = "written";


use std::collections::{BTreeMap, BTreeSet};

pub fn extension(filename: &str) -> &str {
    match filename.rfind('.') {
        Some(i) if !filename[i..].contains('/') => &filename[i..],
        _ => "",
    }
}

pub fn is_cmake(filename: &str) -> bool {
    extension(filename) == ".cmake" || filename == "CMakeLists.txt" || filename.ends_with("/CMakeLists.txt")
}

pub fn is_c_header(filename: &str) -> bool {
    matches!(extension(filename), ".h" | ".hpp" | ".hxx" | ".hh")
}

pub fn is_c(filename: &str) -> bool {
    matches!(
        extension(filename),
        ".c" | ".cpp" | ".cxx" | ".m" | ".mm" | ".rc" | ".cc" | ".inl" | ".metal" | ".msl"
    )
}

/// Preserve a line's leading whitespace while replacing its content
/// (used by the optional in-place fix-up of over-relative INC paths).
pub fn replaced_line(original: &str, text: &str) -> String {
    let ws_len = original.len() - original.trim_start().len();
    format!("{}{text}\n", &original[..ws_len])
}

/// Is `line` the start of a `set(NAME ...)` / `list(APPEND NAME ...)`
/// definition? Returns `(is_definition, single_line_offset)` where the
/// offset is -1 for a multi-line list, else the byte index just past
/// the first space after the variable name on a one-line definition.
pub fn is_definition(line: &str, name: &str) -> (bool, i64) {
    if line.starts_with("unset(") {
        return (false, -1);
    }
    for prefix in ["set(", "list(APPEND "] {
        let name_test = format!("{prefix}{name}");
        let found_at = line.find(&name_test);
        if found_at.is_some() || (line.contains(prefix) && line.ends_with(name)) {
            let mut offset: i64 = -1;
            if let Some(i) = found_at {
                offset = (i + name_test.len()) as i64;
            }
            if line.ends_with(')') {
                if offset >= 0 {
                    let bytes = line.as_bytes();
                    while (offset as usize) < line.len() && bytes[offset as usize] != b' ' {
                        offset += 1;
                    }
                }
            } else {
                offset = -1;
            }
            return (true, offset);
        }
    }
    (false, -1)
}

/// One token from a SRC/INC list with its 1-based line number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub text: String,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListBlock {
    /// "SRC" or "INC".
    pub context: String,
    pub tokens: Vec<Token>,
    pub warnings: Vec<String>,
}

/// Extract every `set(SRC/INC ...)` / `list(APPEND SRC/INC ...)` block
/// from CMake text, following upstream's strict formatting rules:
/// comments skipped, inline ` # ` comments stripped, a closing `)` on
/// its own line, one entry per line.
pub fn cmake_lists(text: &str, filepath: &str) -> Result<Vec<ListBlock>, String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut blocks = Vec::new();
    let mut i = 0usize;
    while i < lines.len() {
        let line = lines[i].trim();
        i += 1;
        if line.starts_with('#') {
            continue;
        }
        let mut found: Option<(&str, i64)> = None;
        for var in ["SRC", "INC"] {
            let (is_def, offset) = is_definition(line, var);
            if is_def {
                found = Some((var, offset));
                break;
            }
        }
        let Some((context, single_line_offset)) = found else { continue };
        let mut tokens = Vec::new();
        let mut warnings = Vec::new();
        if single_line_offset != -1 {
            let mut end = false;
            for w in line[single_line_offset as usize..].split_whitespace() {
                if w.starts_with('#') {
                    break;
                }
                let mut w = w;
                if let Some(stripped) = w.strip_suffix(')') {
                    w = stripped.trim_end();
                    end = true;
                }
                tokens.push(Token { text: w.to_string(), line: i });
                if end {
                    break;
                }
            }
            if tokens.len() > 1 {
                warnings.push(format!(
                    "Expect multi-variable to be split across multiple lines! '{line}' {filepath}:{i}"
                ));
            }
        } else {
            while i < lines.len() {
                let raw = lines[i].trim();
                i += 1;
                if raw.starts_with('#') {
                    continue;
                }
                let l = raw.split(" # ").next().unwrap_or("").trim_end();
                if l.contains(')') {
                    if l.trim() != ")" {
                        return Err(format!("strict formatting not kept '*)' {filepath}:{i}"));
                    }
                    break;
                }
                tokens.push(Token { text: l.to_string(), line: i });
            }
        }
        blocks.push(ListBlock { context: context.to_string(), tokens, warnings });
    }
    Ok(blocks)
}

/// Classification of one resolved SRC token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SrcKind {
    Header,
    Source,
    /// Known non-C payload (`.list`, `.def`, shaders, `.natvis`, PARENT_SCOPE).
    Ignored,
    Unknown,
}

pub fn classify_src(token: &str, resolved: &str) -> SrcKind {
    if is_c_header(resolved) {
        SrcKind::Header
    } else if is_c(resolved) {
        SrcKind::Source
    } else if token == "PARENT_SCOPE"
        || [".list", ".def", ".cl", ".cu", ".osl", ".glsl", ".natvis"]
            .iter()
            .any(|ext| resolved.ends_with(ext))
    {
        SrcKind::Ignored
    } else {
        SrcKind::Unknown
    }
}

/// Expand the CMake directory variables in a token and strip quotes and
/// visibility keywords (`PUBLIC`/`PRIVATE`/`INTERFACE`).
pub fn expand_token(token: &str, source_dir: &str, cmake_base: &str, cmake_base_bin: &str) -> String {
    let mut l = token
        .replace("${CMAKE_SOURCE_DIR}", source_dir)
        .replace("${CMAKE_CURRENT_SOURCE_DIR}", cmake_base)
        .replace("${CMAKE_CURRENT_BINARY_DIR}", cmake_base_bin)
        .trim_matches('"')
        .to_string();
    for prefix in ["PUBLIC ", "PRIVATE ", "INTERFACE "] {
        if let Some(rest) = l.strip_prefix(prefix) {
            l = rest.trim_start().to_string();
        }
    }
    l
}

/// Accumulated scan state (upstream's globals, made explicit).
#[derive(Debug, Default)]
pub struct Scan {
    pub headers: BTreeSet<String>,
    pub sources: BTreeSet<String>,
    /// Referenced file -> `(cmake file, line)` references.
    pub refs: BTreeMap<String, Vec<(String, usize)>>,
    /// Remaining allowed-missing entries per CMake file (stale check).
    pub ignore_source_missing: BTreeMap<String, Vec<String>>,
    pub messages: Vec<String>,
}

impl Scan {
    pub fn new(ignore_source_missing: &[(&str, &[&str])]) -> Self {
        Self {
            ignore_source_missing: ignore_source_missing
                .iter()
                .map(|(k, v)| (k.to_string(), v.iter().map(|s| s.to_string()).collect()))
                .collect(),
            ..Default::default()
        }
    }

    /// Fold one CMake file's lists into the scan. `resolve` joins a
    /// token onto the CMake dir and normalises it; `is_dir` probes INC
    /// entries. Errors mirror upstream's hard failures.
    pub fn add_cmake_file(
        &mut self,
        cmake_file: &str,
        cmake_rel_key: &str,
        text: &str,
        source_dir: &str,
        cmake_base: &str,
        cmake_base_bin: &str,
        build_dir: &str,
        resolve: impl Fn(&str) -> String,
        is_dir: impl Fn(&str) -> bool,
    ) -> Result<(), String> {
        for block in cmake_lists(text, cmake_file)? {
            self.messages.extend(block.warnings);
            for token in &block.tokens {
                let l = expand_token(&token.text, source_dir, cmake_base, cmake_base_bin);
                if l.is_empty() {
                    continue;
                }
                if let Some(allowed) = self.ignore_source_missing.get_mut(cmake_rel_key) {
                    if let Some(pos) = allowed.iter().position(|a| a == &l) {
                        allowed.remove(pos);
                        continue;
                    }
                }
                if l.starts_with('$') {
                    if block.context == "SRC"
                        && !l.split('}').next().unwrap_or("").ends_with(&block.context)
                    {
                        self.messages.push(format!("Can't use var '{l}' {cmake_file}:{}", token.line));
                    }
                    continue;
                }
                if l.split_whitespace().count() > 1 {
                    return Err(format!("Multi-line define '{l}' {cmake_file}:{}", token.line));
                }
                let new_file = resolve(&l);
                if block.context == "SRC" {
                    match classify_src(&l, &new_file) {
                        SrcKind::Header => {
                            self.headers.insert(new_file.clone());
                            self.refs.entry(new_file).or_default().push((cmake_file.into(), token.line));
                        }
                        SrcKind::Source => {
                            self.sources.insert(new_file.clone());
                            self.refs.entry(new_file).or_default().push((cmake_file.into(), token.line));
                        }
                        SrcKind::Ignored => {}
                        SrcKind::Unknown => {
                            return Err(format!("unknown file type - not c or h {cmake_file} -> {new_file}"));
                        }
                    }
                } else if block.context == "INC" {
                    if new_file.starts_with(build_dir) {
                        // Generated path, assumed fine.
                    } else if is_dir(&new_file) {
                        // Over-relative check needs path relativisation;
                        // recorded for the caller via messages when the
                        // resolved form differs textually from the token
                        // joined naively.
                        let naive = format!("{cmake_base}/{l}");
                        if naive != new_file && !l.starts_with('/') {
                            self.messages.push(format!(
                                "overly relative path:\n  {cmake_file}:{}\n  {l}\n  {new_file}",
                                token.line
                            ));
                        }
                    } else {
                        return Err(format!("non existent include {cmake_file}:{} -> {new_file}", token.line));
                    }
                }
            }
        }
        Ok(())
    }
}

pub fn is_ignore(path: &str, ignore_list: &[&str], ignore_used: &mut [bool]) -> bool {
    for (index, ignore_path) in ignore_list.iter().enumerate() {
        if path.contains(ignore_path) {
            ignore_used[index] = true;
            return true;
        }
    }
    false
}

/// Referenced-but-missing files as sorted `(cmake file, line)` errors,
/// skipping build-dir (generated) references.
pub fn missing_references(scan: &Scan, build_dir: &str, exists: impl Fn(&str) -> bool) -> Vec<(String, usize)> {
    let mut errs = Vec::new();
    for f in scan.headers.iter().chain(scan.sources.iter()) {
        if f.starts_with(build_dir) || exists(f) {
            continue;
        }
        if let Some(refs) = scan.refs.get(f) {
            errs.extend(refs.iter().cloned());
        }
    }
    errs.sort();
    errs.reverse();
    errs
}

/// On-disk files CMake does not know about (`missing_c:`/`missing_h:`).
pub fn unaccounted<'a>(
    files: impl Iterator<Item = &'a str>,
    known: &BTreeSet<String>,
    ignore_list: &[&str],
    ignore_used: &mut [bool],
) -> Vec<String> {
    files
        .filter(|f| !is_ignore(f, ignore_list, ignore_used))
        .filter(|f| !known.contains(*f))
        .map(|f| f.to_string())
        .collect()
}

/// UTF-8 validation pass: first invalid line per non-extern file.
pub fn utf8_errors<'a>(files: impl Iterator<Item = &'a str>, read: impl Fn(&str) -> Option<Vec<u8>>) -> Vec<String> {
    let mut errors = Vec::new();
    for f in files {
        if f.contains("extern") {
            continue;
        }
        if let Some(data) = read(f) {
            if let Err(e) = std::str::from_utf8(&data) {
                let line = data[..e.valid_up_to()].iter().filter(|b| **b == b'\n').count() + 1;
                errors.push(format!("Non utf8: {f}:{line}"));
            }
        }
    }
    errors
}

/// Stale-ignore report lines for all three ignore tables.
pub fn unused_ignores(
    ignore_source: &[&str],
    used_source: &[bool],
    ignore_cmake: &[&str],
    used_cmake: &[bool],
    scan: &Scan,
) -> Vec<String> {
    let mut out = Vec::new();
    for (i, p) in ignore_source.iter().enumerate() {
        if !used_source.get(i).copied().unwrap_or(false) {
            out.push(format!("unused ignore: {p:?}"));
        }
    }
    for (k, v) in &scan.ignore_source_missing {
        for p in v {
            out.push(format!("unused ignore: {p:?} -> {k:?}"));
        }
    }
    for (i, p) in ignore_cmake.iter().enumerate() {
        if !used_cmake.get(i).copied().unwrap_or(false) {
            out.push(format!("unused ignore: {p:?}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn definitions_and_lists() {
        assert_eq!(is_definition("unset(SRC)", "SRC"), (false, -1));
        assert!(is_definition("set(SRC", "SRC").0);
        let text = "set(SRC\n  a.c\n  b.hh # comment\n)\nlist(APPEND INC\n  ../include\n)\n";
        let blocks = cmake_lists(text, "CMakeLists.txt").unwrap();
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].tokens[0].text, "a.c");
        assert_eq!(blocks[1].context, "INC");
    }
    #[test]
    fn scan_flow() {
        let mut scan = Scan::new(&[("CMakeLists.txt", &["missing.h"][..])]);
        scan.add_cmake_file(
            "CMakeLists.txt", "CMakeLists.txt",
            "set(SRC\n  a.c\n  missing.h\n)\n",
            "/src", "/src", "/build", "/build",
            |l| format!("/src/{l}"), |_| true,
        ).unwrap();
        assert!(scan.sources.contains("/src/a.c"));
        assert!(scan.ignore_source_missing["CMakeLists.txt"].is_empty());
        assert!(missing_references(&scan, "/build", |_| false).len() == 1);
        assert_eq!(classify_src("x.glsl", "/src/x.glsl"), SrcKind::Ignored);
        assert_eq!(expand_token("PUBLIC ${CMAKE_CURRENT_SOURCE_DIR}/a.c", "/s", "/c", "/b"), "/c/a.c");
    }
}
