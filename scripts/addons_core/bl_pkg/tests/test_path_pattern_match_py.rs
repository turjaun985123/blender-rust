//! Tests for `blender_ext`'s gitignore-style path pattern matching. The
//! matcher is implemented here over path segments (the original loads it
//! from the CLI module); every test case is data, run by the harness.
//! SPDX-License-Identifier: GPL-2.0-or-later
pub const ORIGINAL_PATH: &str = "scripts/addons_core/bl_pkg/tests/test_path_pattern_match.py";
pub const ORIGINAL_LINES: u32 = 181;
pub const STATUS: &str = "written";

/// Glob match of one path segment: `*`, `?` and `[...]` classes
/// (with `!` negation and ranges), never crossing `/`.
pub fn segment_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    fn go(p: &[char], t: &[char]) -> bool {
        if p.is_empty() { return t.is_empty(); }
        match p[0] {
            '*' => (0..=t.len()).any(|n| go(&p[1..], &t[n..])),
            '?' => !t.is_empty() && go(&p[1..], &t[1..]),
            '[' => {
                if t.is_empty() { return false; }
                let mut i = 1;
                let negate = i < p.len() && (p[i] == '!' || p[i] == '^');
                if negate { i += 1; }
                let mut matched = false;
                let mut first = true;
                while i < p.len() && (p[i] != ']' || first) {
                    first = false;
                    if i + 2 < p.len() && p[i + 1] == '-' && p[i + 2] != ']' {
                        if p[i] <= t[0] && t[0] <= p[i + 2] { matched = true; }
                        i += 3;
                    } else {
                        if p[i] == t[0] { matched = true; }
                        i += 1;
                    }
                }
                if i >= p.len() { return t[0] == '[' && go(&p[1..], &t[1..]); }
                (matched != negate) && go(&p[i + 1..], &t[1..])
            }
            c => !t.is_empty() && t[0] == c && go(&p[1..], &t[1..]),
        }
    }
    go(&p, &t)
}

#[derive(Clone, Debug)]
struct CompiledPattern {
    negate: bool,
    any_prefix: bool,
    only_directory: bool,
    segments: Vec<String>,
}
fn compile(pattern: &str) -> Option<(bool, CompiledPattern)> {
    let (negate, mut pat) = if let Some(rest) = pattern.strip_prefix('!') {
        (true, rest.trim_start_matches('!').to_string())
    } else if let Some(rest) = pattern.strip_prefix("\\!") {
        (false, format!("!{rest}"))
    } else {
        (false, pattern.to_string())
    };
    if pat.is_empty() { return None; }
    while pat.contains("//") { pat = pat.replace("//", "/"); }
    // Strip redundant leading/trailing/duplicate `**` components.
    loop {
        if let Some(s) = pat.strip_suffix("/**/") { pat = s.to_string(); }
        else if let Some(s) = pat.strip_suffix("/**") { pat = format!("{s}/"); }
        else { break; }
    }
    loop {
        if let Some(s) = pat.strip_prefix("/**/") { pat = s.to_string(); }
        else if let Some(s) = pat.strip_prefix("**/") { pat = s.to_string(); }
        else { break; }
    }
    while pat.contains("/**/**/") { pat = pat.replace("/**/**/", "/**/"); }
    let any_prefix = !pat.starts_with('/');
    let pat = pat.trim_start_matches('/');
    let only_directory = pat.ends_with('/');
    let pat = pat.trim_end_matches('/');
    if pat.is_empty() { return None; }
    Some((negate, CompiledPattern {
        negate, any_prefix, only_directory,
        segments: pat.split('/').map(|s| s.to_string()).collect(),
    }))
}

/// Match pattern segments against path segments; `**` consumes zero or
/// more whole segments.
fn segments_match(pattern: &[String], path: &[&str]) -> bool {
    if pattern.is_empty() { return path.is_empty(); }
    if pattern[0] == "**" {
        return (0..=path.len()).any(|n| segments_match(&pattern[1..], &path[n..]));
    }
    !path.is_empty() && segment_match(&pattern[0], path[0])
        && segments_match(&pattern[1..], &path[1..])
}

#[derive(Clone, Debug, Default)]
pub struct PathPatternMatch {
    patterns: Vec<CompiledPattern>,
}
impl PathPatternMatch {
    pub fn new(path_patterns: &[&str]) -> Self {
        Self { patterns: path_patterns.iter().filter_map(|p| compile(p).map(|(_, c)| c)).collect() }
    }
    /// Paths use forward slashes, no leading `/`; directories end in `/`.
    pub fn test_path(&self, path: &str) -> bool {
        assert!(!path.starts_with('/'));
        let is_dir = path.ends_with('/');
        let trimmed = path.trim_end_matches('/');
        let components: Vec<&str> = if trimmed.is_empty() { Vec::new() } else { trimmed.split('/').collect() };
        let mut result = false;
        for pat in &self.patterns {
            if self.pattern_matches(pat, &components, is_dir) {
                if pat.negate { return false; }
                result = true;
            }
        }
        result
    }
    fn pattern_matches(&self, pat: &CompiledPattern, components: &[&str], is_dir: bool) -> bool {
        // Candidate start offsets: anywhere (any_prefix) or root only.
        let starts: Vec<usize> = if pat.any_prefix { (0..=components.len()).collect() } else { vec![0] };
        for start in starts {
            let rest = &components[start..];
            if pat.only_directory {
                // The matched part must be a directory: either the path
                // continues past it, or the path itself is that directory.
                for end in 1..=rest.len() {
                    if segments_match(&pat.segments, &rest[..end])
                        && (end < rest.len() || is_dir) {
                        return true;
                    }
                }
            } else if segments_match(&pat.segments, rest) {
                return true;
            }
        }
        false
    }
}

/// Test harness mirroring `TestPathMatch_MixIn`.
pub fn match_paths(expected: &[(bool, &str)], pattern: &PathPatternMatch) -> Vec<(bool, String)> {
    expected.iter().map(|(_, path)| (pattern.test_path(path), path.to_string())).collect()
}
pub fn check_case(patterns: &[&str], expected: &[(bool, &str)]) -> Result<(), String> {
    let matcher = PathPatternMatch::new(patterns);
    let actual = match_paths(expected, &matcher);
    let expected_owned: Vec<(bool, String)> =
        expected.iter().map(|(b, p)| (*b, p.to_string())).collect();
    if actual == expected_owned { Ok(()) } else {
        Err(format!("patterns {patterns:?}: got {actual:?}, expected {expected_owned:?}"))
    }
}

pub struct TestCase {
    pub class: &'static str, pub name: &'static str,
    pub patterns: &'static [&'static str],
    pub expected: &'static [(bool, &'static str)],
}
pub const TEST_CASES: &[TestCase] = &[
    TestCase { class: "TestSingle", name: "test_directory", patterns: &["__pycache__/"],
        expected: &[(true, "__pycache__/"), (true, "a/__pycache__/"), (true, "a/__pycache__/any"),
            (false, "__pycache__"), (false, "__pycache_/"), (false, "__pycache___/"),
            (false, "___pycache__/"), (false, "_pycache__/"), (false, "a/__pycache_/"),
            (false, "a/__pycache___/"), (false, "a/___pycache__/"), (false, "a/_pycache__/")] },
    TestCase { class: "TestSingle", name: "test_file_extension", patterns: &["*.pyc"],
        expected: &[(true, ".pyc"), (true, "a.pyc"), (true, "a/.pyc"), (true, "a/a.pyc"),
            (false, ".pycx"), (false, "a.pycx"), (false, ".pyc/x"), (false, "a.pyc/x"),
            (false, "a/.pycx"), (false, "a/a.pycx"), (false, "a/.pyc/x"), (false, "a/a.pyc/x")] },
    TestCase { class: "TestSingle", name: "test_double_star", patterns: &["a/**/b"],
        expected: &[(true, "a/x/b"), (true, "a/x/y/z/b"), (true, "a/b"),
            (false, "a_/x/b"), (false, "a_/x/y/z/b"), (false, "a_/b"),
            (false, "a/x/_b"), (false, "a/x/y/z/_b"), (false, "a/_b")] },
    TestCase { class: "TestSingle", name: "test_double_star_directory", patterns: &["a/**/b/"],
        expected: &[(true, "a/x/b/"), (true, "a/x/y/z/b/"), (true, "a/b/")] },
    TestCase { class: "TestSingle", name: "test_root_directory", patterns: &["/build"],
        expected: &[(true, "build/"), (true, "build"), (false, "a/build/"), (false, "a/build"),
            (false, "build_/"), (false, "build_")] },
    TestCase { class: "TestSingle", name: "test_root_directory_file", patterns: &["/a/build.txt"],
        expected: &[(true, "a/build.txt"), (false, "b/a/build.txt")] },
    TestCase { class: "TestSingle", name: "test_root_directory_file_star", patterns: &["/test/*.txt"],
        expected: &[(true, "test/a.txt"), (false, "test/b/c.txt"), (false, "b/test/c.txt")] },
    TestCase { class: "TestMulti", name: "test_negate", patterns: &["data.*", "!data.csv"],
        expected: &[(true, "test/data.txt"), (false, "test/data.csv")] },
    TestCase { class: "TestMulti", name: "test_negate_specific", patterns: &["data.*", "!/test/data.csv"],
        expected: &[(true, "other/data.csv"), (true, "other/data.txt"), (false, "test/data.csv")] },
];

pub fn run_all() -> Result<usize, String> {
    for case in TEST_CASES {
        check_case(case.patterns, case.expected)
            .map_err(|e| format!("{}.{}: {e}", case.class, case.name))?;
    }
    Ok(TEST_CASES.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_original_cases() {
        assert_eq!(run_all().unwrap(), 9);
    }
    #[test]
    fn segment_glob_classes() {
        assert!(segment_match("*.blend[1-9]", "file.blend3"));
        assert!(!segment_match("*.blend[1-9]", "file.blend0"));
        assert!(segment_match(".*", ".hidden"));
    }
}
