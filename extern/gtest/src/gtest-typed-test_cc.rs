//! Rust port of `extern/gtest/src/gtest-typed-test.cc`.
//! Third-party license: BSD-3-Clause (Copyright 2008, Google Inc.).
//! The C++ abort on verification errors becomes a returned error string
//! (same messages); `RegisterTypeParameterizedTestSuite` is a callback.
#![allow(dead_code)]
use std::collections::{BTreeMap, BTreeSet};
pub const ORIGINAL_PATH: &str = "extern/gtest/src/gtest-typed-test.cc";
pub const ORIGINAL_LINES: u32 = 108;
pub const STATUS: &str = "written";

fn is_space(c: char) -> bool { c.is_ascii_whitespace() }
pub fn skip_spaces(s: &str) -> &str { s.trim_start_matches(is_space) }
fn get_prefix_until_comma(s: &str) -> &str {
    match s.find(',') { Some(i) => &s[..i], None => s }
}
fn skip_comma(s: &str) -> Option<&str> {
    s.find(',').map(|i| skip_spaces(&s[i + 1..]))
}
fn strip_trailing_spaces(s: &str) -> &str { s.trim_end_matches(is_space) }

/// SplitIntoTestNames: comma-separated, surrounding spaces stripped.
pub fn split_into_test_names(src: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut cur = Some(skip_spaces(src));
    while let Some(s) = cur {
        names.push(strip_trailing_spaces(get_prefix_until_comma(s)).to_string());
        cur = skip_comma(s);
    }
    names
}

pub fn format_file_location(file: &str, line: i32) -> String { format!("{file}:{line}:") }

/// TypedTestSuitePState (the part exercised by this translation unit).
#[derive(Default, Debug)]
pub struct TypedTestSuitePState {
    pub registered: bool,
    /// Names actually defined via TYPED_TEST_P, in registration order map.
    pub registered_tests: BTreeMap<String, ()>,
}
impl TypedTestSuitePState {
    pub fn new() -> Self { Self::default() }
    pub fn add_test(&mut self, name: &str) {
        self.registered_tests.insert(name.to_string(), ());
    }
    /// VerifyRegisteredTestNames. On success returns `registered_tests`
    /// unchanged; on failure returns `"<file>:<line>: <errors>"` where the
    /// original printed that to stderr and aborted.
    pub fn verify_registered_test_names<F: FnMut(&str, &str, i32)>(
        &mut self,
        test_suite_name: &str,
        file: &str,
        line: i32,
        registered_tests: &str,
        mut register_suite: F,
    ) -> Result<String, String> {
        register_suite(test_suite_name, file, line);
        self.registered = true;
        let name_vec = split_into_test_names(registered_tests);
        let mut errors = String::new();
        let mut tests: BTreeSet<String> = BTreeSet::new();
        for name in &name_vec {
            if tests.contains(name) {
                errors.push_str(&format!("Test {name} is listed more than once.\n"));
                continue;
            }
            if self.registered_tests.contains_key(name) {
                tests.insert(name.clone());
            } else {
                errors.push_str(&format!("No test named {name} can be found in this test suite.\n"));
            }
        }
        for name in self.registered_tests.keys() {
            if !tests.contains(name) {
                errors.push_str(&format!("You forgot to list test {name}.\n"));
            }
        }
        if errors.is_empty() {
            Ok(registered_tests.to_string())
        } else {
            Err(format!("{} {}", format_file_location(file, line), errors))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verify() {
        assert_eq!(split_into_test_names(" A, B ,C"), vec!["A", "B", "C"]);
        let mut st = TypedTestSuitePState::new();
        st.add_test("A"); st.add_test("B");
        let mut seen = String::new();
        let ok = st.verify_registered_test_names("Suite", "f.cc", 9, "A, B",
            |n, _, _| seen = n.to_string());
        assert_eq!(ok.as_deref(), Ok("A, B"));
        assert_eq!(seen, "Suite");
        assert!(st.registered);
        let err = st.verify_registered_test_names("Suite", "f.cc", 9, "A, A, Z", |_, _, _| {})
            .unwrap_err();
        assert!(err.contains("listed more than once"), "{err}");
        assert!(err.contains("No test named Z"), "{err}");
        assert!(err.contains("You forgot to list test B."), "{err}");
    }
}
