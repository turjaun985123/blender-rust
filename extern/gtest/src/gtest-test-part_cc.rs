//! Rust port of `extern/gtest/src/gtest-test-part.cc`.
//! Third-party license: BSD-3-Clause (Copyright 2008, Google Inc.).
#![allow(dead_code)]
use std::fmt;
pub const ORIGINAL_PATH: &str = "extern/gtest/src/gtest-test-part.cc";
pub const ORIGINAL_LINES: u32 = 106;
pub const STATUS: &str = "written";

pub const STACK_TRACE_MARKER: &str = "\nStack trace:\n";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TestPartResultType { Success, NonFatalFailure, FatalFailure, Skip }

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TestPartResult {
    pub kind: TestPartResultType,
    pub file_name: Option<String>,
    pub line_number: i32,
    pub message: String,
}
impl TestPartResult {
    pub fn new(kind: TestPartResultType, file: Option<&str>, line: i32, message: &str) -> Self {
        Self { kind, file_name: file.map(str::to_string), line_number: line,
               message: message.to_string() }
    }
    pub fn succeeded(&self) -> bool { self.kind == TestPartResultType::Success }
    pub fn skipped(&self) -> bool { self.kind == TestPartResultType::Skip }
    pub fn failed(&self) -> bool {
        matches!(self.kind, TestPartResultType::NonFatalFailure | TestPartResultType::FatalFailure)
    }
    pub fn fatally_failed(&self) -> bool { self.kind == TestPartResultType::FatalFailure }
    pub fn nonfatally_failed(&self) -> bool { self.kind == TestPartResultType::NonFatalFailure }
    /// ExtractSummary: message up to the stack-trace marker.
    pub fn extract_summary(message: &str) -> &str {
        match message.find(STACK_TRACE_MARKER) {
            Some(i) => &message[..i],
            None => message,
        }
    }
    pub fn summary(&self) -> &str { Self::extract_summary(&self.message) }
}
pub fn format_file_location(file: Option<&str>, line: i32) -> String {
    match file {
        Some(f) if line >= 0 => format!("{f}:{line}:"),
        Some(f) => format!("{f}:"),
        None => "unknown file:".to_string(),
    }
}
impl fmt::Display for TestPartResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self.kind {
            TestPartResultType::Success => "Success",
            TestPartResultType::Skip => "Skipped",
            TestPartResultType::FatalFailure => "Fatal failure",
            TestPartResultType::NonFatalFailure => "Non-fatal failure",
        };
        write!(f, "{} {}:\n{}", format_file_location(self.file_name.as_deref(), self.line_number),
               label, self.message)
    }
}

#[derive(Clone, Default, Debug)]
pub struct TestPartResultArray { array: Vec<TestPartResult> }
impl TestPartResultArray {
    pub fn new() -> Self { Self::default() }
    pub fn append(&mut self, result: TestPartResult) { self.array.push(result); }
    /// Original aborts on an out-of-range index; here that is a panic with
    /// the same diagnostic text (no process abort from library code).
    pub fn get_test_part_result(&self, index: i32) -> &TestPartResult {
        if index < 0 || index as usize >= self.array.len() {
            panic!("\nInvalid index ({index}) into TestPartResultArray.");
        }
        &self.array[index as usize]
    }
    pub fn size(&self) -> i32 { self.array.len() as i32 }
    pub fn iter(&self) -> impl Iterator<Item = &TestPartResult> { self.array.iter() }
    pub fn clear(&mut self) { self.array.clear(); }
}

pub trait TestPartResultReporter {
    fn report_test_part_result(&mut self, result: &TestPartResult);
}
/// HasNewFatalFailureHelper: wraps the previous reporter, records whether
/// a new fatal failure arrived, and forwards every result. The C++ RAII
/// install/restore in UnitTestImpl becomes explicit `into_inner`.
pub struct HasNewFatalFailureHelper<R: TestPartResultReporter> {
    has_new_fatal_failure: bool,
    original_reporter: R,
}
impl<R: TestPartResultReporter> HasNewFatalFailureHelper<R> {
    pub fn new(original_reporter: R) -> Self {
        Self { has_new_fatal_failure: false, original_reporter }
    }
    pub fn has_new_fatal_failure(&self) -> bool { self.has_new_fatal_failure }
    pub fn into_inner(self) -> R { self.original_reporter }
}
impl<R: TestPartResultReporter> TestPartResultReporter for HasNewFatalFailureHelper<R> {
    fn report_test_part_result(&mut self, result: &TestPartResult) {
        if result.fatally_failed() { self.has_new_fatal_failure = true; }
        self.original_reporter.report_test_part_result(result);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Collect(Vec<TestPartResultType>);
    impl TestPartResultReporter for Collect {
        fn report_test_part_result(&mut self, r: &TestPartResult) { self.0.push(r.kind); }
    }
    #[test]
    fn parts() {
        assert_eq!(TestPartResult::extract_summary("boom\nStack trace:\n#0"), "boom");
        assert_eq!(TestPartResult::extract_summary("boom"), "boom");
        let r = TestPartResult::new(TestPartResultType::FatalFailure, Some("a.cc"), 3, "x");
        assert_eq!(r.to_string(), "a.cc:3: Fatal failure:\nx");
        let mut a = TestPartResultArray::new();
        a.append(r.clone());
        assert_eq!(a.size(), 1);
        assert_eq!(a.get_test_part_result(0), &r);
        let mut h = HasNewFatalFailureHelper::new(Collect::default());
        h.report_test_part_result(&TestPartResult::new(TestPartResultType::Success, None, -1, ""));
        assert!(!h.has_new_fatal_failure());
        h.report_test_part_result(&r);
        assert!(h.has_new_fatal_failure());
        assert_eq!(h.into_inner().0.len(), 2);
    }
}
