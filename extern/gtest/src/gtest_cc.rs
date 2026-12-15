//! Rust port of `extern/gtest/src/gtest.cc` (GoogleTest core).
//! Third-party license: BSD-3-Clause (Copyright 2008, Google Inc.).
//! Ported: flags + parsing, glob filtering, assertion-failure formatting,
//! string helpers, edit-distance diff, TestResult/TestSuite/UnitTest
//! registry and runner, pretty/brief/XML/JSON printers, sharding, shuffle,
//! repeat/fail-fast/disabled handling, scoped traces.
//! Unported C body: death tests, SEH/signal handling, stack-trace capture,
//! streaming (socket) listener, parameterized-test instantiation machinery,
//! environment/global-fixture plumbing beyond callbacks, flagfile loading,
//! premature-exit file, and C++ exception catching around test bodies
//! (panics are caught with `catch_unwind` instead).
#![allow(dead_code)]
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};
pub const ORIGINAL_PATH: &str = "extern/gtest/src/gtest.cc";
pub const ORIGINAL_LINES: u32 = 6960;
pub const STATUS: &str = "written-partial: death tests, SEH/signals, stack traces, streaming listener, parameterized instantiation, flagfile and premature-exit file unported";

pub const STACK_TRACE_MARKER: &str = "\nStack trace:\n";
pub const UNIVERSAL_FILTER: &str = "*";
pub const MAX_STACK_TRACE_DEPTH: i32 = 100;

// ---------------------------------------------------------------- flags
#[derive(Clone, Debug, PartialEq)]
pub struct Flags {
    pub fail_fast: bool,
    pub also_run_disabled_tests: bool,
    pub break_on_failure: bool,
    pub catch_exceptions: bool,
    pub color: String,
    pub filter: String,
    pub install_failure_signal_handler: bool,
    pub list_tests: bool,
    pub output: String,
    pub brief: bool,
    pub print_time: bool,
    pub print_utf8: bool,
    pub random_seed: i32,
    pub repeat: i32,
    pub recreate_environments_when_repeating: bool,
    pub show_internal_stack_frames: bool,
    pub shuffle: bool,
    pub stack_trace_depth: i32,
    pub stream_result_to: String,
    pub throw_on_failure: bool,
    pub help: bool,
}
impl Default for Flags {
    fn default() -> Self {
        Self {
            fail_fast: false, also_run_disabled_tests: false, break_on_failure: false,
            catch_exceptions: true, color: "auto".into(), filter: UNIVERSAL_FILTER.into(),
            install_failure_signal_handler: false, list_tests: false, output: String::new(),
            brief: false, print_time: true, print_utf8: true, random_seed: 0, repeat: 1,
            recreate_environments_when_repeating: false, show_internal_stack_frames: false,
            shuffle: false, stack_trace_depth: MAX_STACK_TRACE_DEPTH,
            stream_result_to: String::new(), throw_on_failure: false, help: false,
        }
    }
}
fn parse_bool_value(v: &str) -> Option<bool> {
    match v {
        "1" | "t" | "T" | "true" | "TRUE" | "y" | "Y" | "yes" | "YES" => Some(true),
        "0" | "f" | "F" | "false" | "FALSE" | "n" | "N" | "no" | "NO" => Some(false),
        _ => None,
    }
}
/// ParseGoogleTestFlagsOnly: consumes `--gtest_*` args (and --help),
/// leaving the rest in `args`. Unknown gtest flags are collected.
pub fn parse_gtest_flags(args: &mut Vec<String>, flags: &mut Flags) -> Vec<String> {
    let mut unknown = Vec::new();
    let mut kept = Vec::new();
    for arg in args.drain(..) {
        let Some(rest) = arg.strip_prefix("--gtest_").or_else(|| {
            if arg == "--help" || arg == "-h" || arg == "--gtest_help" { Some("help") } else { None }
        }) else { kept.push(arg); continue };
        let (name, value) = match rest.split_once('=') {
            Some((n, v)) => (n, Some(v.to_string())),
            None => (rest, None),
        };
        let bool_flag = |slot: &mut bool| match &value {
            None => *slot = true,
            Some(v) => if let Some(b) = parse_bool_value(v) { *slot = b; },
        };
        match name {
            "help" => flags.help = true,
            "fail_fast" => bool_flag(&mut flags.fail_fast),
            "also_run_disabled_tests" => bool_flag(&mut flags.also_run_disabled_tests),
            "break_on_failure" => bool_flag(&mut flags.break_on_failure),
            "catch_exceptions" => bool_flag(&mut flags.catch_exceptions),
            "install_failure_signal_handler" => bool_flag(&mut flags.install_failure_signal_handler),
            "list_tests" => bool_flag(&mut flags.list_tests),
            "brief" => bool_flag(&mut flags.brief),
            "print_time" => bool_flag(&mut flags.print_time),
            "print_utf8" => bool_flag(&mut flags.print_utf8),
            "recreate_environments_when_repeating" =>
                bool_flag(&mut flags.recreate_environments_when_repeating),
            "show_internal_stack_frames" => bool_flag(&mut flags.show_internal_stack_frames),
            "shuffle" => bool_flag(&mut flags.shuffle),
            "throw_on_failure" => bool_flag(&mut flags.throw_on_failure),
            "color" => if let Some(v) = value { flags.color = v; },
            "filter" => if let Some(v) = value { flags.filter = v; },
            "output" => if let Some(v) = value { flags.output = v; },
            "stream_result_to" => if let Some(v) = value { flags.stream_result_to = v; },
            "random_seed" => if let Some(v) = value { flags.random_seed = v.parse().unwrap_or(0); },
            "repeat" => if let Some(v) = value { flags.repeat = v.parse().unwrap_or(1); },
            "stack_trace_depth" =>
                if let Some(v) = value { flags.stack_trace_depth = v.parse().unwrap_or(0); },
            _ => unknown.push(arg),
        }
    }
    *args = kept;
    unknown
}
/// UnitTestOptions::GetOutputFormat / output file split (`xml:path`).
pub fn output_format_and_file(output: &str) -> (String, String) {
    match output.split_once(':') {
        Some((fmt, file)) => (fmt.to_string(), file.to_string()),
        None if output.is_empty() => (String::new(), String::new()),
        None => (output.to_string(), String::new()),
    }
}
pub fn should_use_color(color_flag: &str, stdout_is_tty: bool, term: Option<&str>) -> bool {
    match color_flag {
        "yes" | "true" | "1" => true,
        "no" | "false" | "0" => false,
        _ => stdout_is_tty && term.is_some_and(|t| t != "dumb" && !t.is_empty()),
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GTestColor { Default, Red, Green, Yellow }
pub fn color_code(color: GTestColor, use_color: bool) -> &'static str {
    if !use_color { return ""; }
    match color {
        GTestColor::Default => "\x1b[0m",
        GTestColor::Red => "\x1b[31m",
        GTestColor::Green => "\x1b[32m",
        GTestColor::Yellow => "\x1b[33m",
    }
}

// ---------------------------------------------------------------- random
/// internal::Random: glibc-style LCG, range capped at kMaxRange.
#[derive(Clone, Debug)]
pub struct Random { state: u32 }
impl Random {
    pub const MAX_RANGE: u32 = 1 << 31;
    pub fn new(seed: u32) -> Self { Self { state: seed % Self::MAX_RANGE } }
    pub fn generate(&mut self, range: u32) -> u32 {
        assert!(range > 0 && range <= Self::MAX_RANGE, "invalid range {range}");
        self.state = ((1_103_515_245u64 * self.state as u64 + 12_345) % Self::MAX_RANGE as u64) as u32;
        self.state % range
    }
}

// ---------------------------------------------------------------- strings
pub fn c_string_equals(a: Option<&str>, b: Option<&str>) -> bool { a == b }
pub fn case_insensitive_c_string_equals(a: Option<&str>, b: Option<&str>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => x.eq_ignore_ascii_case(y),
        _ => false,
    }
}
pub fn ends_with_case_insensitive(s: &str, suffix: &str) -> bool {
    s.len() >= suffix.len() && s[s.len() - suffix.len()..].eq_ignore_ascii_case(suffix)
}
pub fn format_int_width2(v: i32) -> String { format!("{v:02}") }
pub fn format_int_width_n(v: i32, width: usize) -> String { format!("{v:0width$}") }
pub fn format_hex_uint32(v: u32) -> String { format!("{v:X}") }
pub fn format_hex_int(v: i32) -> String { format!("{v:X}") }
pub fn format_byte(v: u8) -> String { format!("{v:02X}") }
pub fn split_string(s: &str, delimiter: char) -> Vec<String> {
    s.split(delimiter).map(str::to_string).collect()
}
pub fn code_point_to_utf8(cp: u32) -> String {
    char::from_u32(cp).map(|c| c.to_string()).unwrap_or_else(|| "\u{fffd}".to_string())
}
/// WideStringToUtf8 over UTF-16 units (surrogate pairs joined).
pub fn wide_string_to_utf8(units: &[u16]) -> String {
    String::from_utf16_lossy(units)
}
pub fn show_wide_c_string(units: Option<&[u16]>) -> String {
    match units {
        None => "(null)".to_string(),
        Some(u) => format!("\"{}\"", wide_string_to_utf8(u)),
    }
}
pub fn append_user_message(gtest_msg: &str, user_msg: &str) -> String {
    if user_msg.is_empty() { gtest_msg.to_string() }
    else { format!("{gtest_msg}\n{user_msg}") }
}

/// Message: streaming builder used by assertion macros.
#[derive(Clone, Default, Debug)]
pub struct Message { text: String }
impl Message {
    pub fn new() -> Self { Self::default() }
    pub fn push(&mut self, s: &str) -> &mut Self { self.text.push_str(s); self }
    pub fn push_wide(&mut self, units: &[u16]) -> &mut Self {
        self.text.push_str(&wide_string_to_utf8(units)); self
    }
    pub fn get_string(&self) -> &str { &self.text }
}
impl std::fmt::Display for Message {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.text) }
}

// ---------------------------------------------------------------- assertions
#[derive(Clone, Debug, PartialEq)]
pub struct AssertionResult { success: bool, message: String }
impl AssertionResult {
    pub fn success() -> Self { Self { success: true, message: String::new() } }
    pub fn failure(message: impl Into<String>) -> Self {
        Self { success: false, message: message.into() }
    }
    pub fn is_success(&self) -> bool { self.success }
    pub fn is_failure(&self) -> bool { !self.success }
    pub fn message(&self) -> &str { &self.message }
    pub fn with_message(mut self, extra: &str) -> Self {
        self.message = append_user_message(&self.message, extra); self
    }
}
pub fn eq_failure(lhs_expr: &str, rhs_expr: &str, lhs: &str, rhs: &str, ignoring_case: bool)
    -> AssertionResult
{
    let mut msg = format!(
        "Expected equality of these values:\n  {lhs_expr}\n    Which is: {lhs}\n  {rhs_expr}\n    Which is: {rhs}");
    if ignoring_case { msg.push_str("\nIgnoring case"); }
    AssertionResult::failure(msg)
}
pub fn bool_assertion_failure_message(expr: &str, actual: bool, expected: bool) -> String {
    format!("Value of: {expr}\n  Actual: {}\nExpected: {}",
            if actual { "true" } else { "false" },
            if expected { "true" } else { "false" })
}
/// DoubleNearPredFormat: |a-b| <= abs_error, NaN never near.
pub fn double_near_pred_format(e1: &str, e2: &str, e3: &str, v1: f64, v2: f64, err: f64)
    -> AssertionResult
{
    let diff = (v1 - v2).abs();
    if diff <= err { return AssertionResult::success(); }
    AssertionResult::failure(format!(
        "The difference between {e1} and {e2} is {diff}, which exceeds {e3}, where\n{e1} evaluates to {v1},\n{e2} evaluates to {v2}, and\n{e3} evaluates to {err}."))
}
fn ulp_distance(a: f64, b: f64) -> u64 {
    let (x, y) = (a.to_bits() as i64, b.to_bits() as i64);
    let norm = |v: i64| if v < 0 { i64::MIN - v } else { v };
    norm(x).abs_diff(norm(y))
}
/// FloatingPointLE: a <= b or within 4 ULP (gtest's default margin).
pub fn floating_point_le(e1: &str, e2: &str, v1: f64, v2: f64) -> AssertionResult {
    if v1 <= v2 || ulp_distance(v1, v2) <= 4 { return AssertionResult::success(); }
    AssertionResult::failure(format!(
        "Expected: ({e1}) <= ({e2}), actual: {v1} vs {v2}"))
}
pub fn cmp_helper_str_eq(e1: &str, e2: &str, a: Option<&str>, b: Option<&str>) -> AssertionResult {
    if c_string_equals(a, b) { AssertionResult::success() }
    else { eq_failure(e1, e2, a.unwrap_or("(null)"), b.unwrap_or("(null)"), false) }
}
pub fn cmp_helper_str_case_eq(e1: &str, e2: &str, a: Option<&str>, b: Option<&str>)
    -> AssertionResult
{
    if case_insensitive_c_string_equals(a, b) { AssertionResult::success() }
    else { eq_failure(e1, e2, a.unwrap_or("(null)"), b.unwrap_or("(null)"), true) }
}
pub fn cmp_helper_str_ne(e1: &str, e2: &str, a: Option<&str>, b: Option<&str>) -> AssertionResult {
    if !c_string_equals(a, b) { AssertionResult::success() }
    else { AssertionResult::failure(format!(
        "Expected: ({e1}) != ({e2}), actual: \"{}\" vs \"{}\"",
        a.unwrap_or("(null)"), b.unwrap_or("(null)"))) }
}
pub fn is_substring(needle: &str, haystack: &str, expected: bool,
                    needle_expr: &str, haystack_expr: &str) -> AssertionResult {
    let found = haystack.contains(needle);
    if found == expected { return AssertionResult::success(); }
    AssertionResult::failure(format!(
        "Value of: {haystack_expr}\n  Actual: \"{haystack}\"\nExpected: {} substring \"{needle}\" ({needle_expr})",
        if expected { "has" } else { "doesn't have" }))
}
pub fn is_hresult_success(expr: &str, hr: i64) -> AssertionResult {
    if hr >= 0 { AssertionResult::success() }
    else { AssertionResult::failure(format!(
        "Expected: ({expr}) succeeds.\n  Actual: 0x{hr:X}")) }
}
pub fn is_hresult_failure(expr: &str, hr: i64) -> AssertionResult {
    if hr < 0 { AssertionResult::success() }
    else { AssertionResult::failure(format!(
        "Expected: ({expr}) fails.\n  Actual: 0x{hr:X}")) }
}

// ---------------------------------------------------------------- diff
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EditType { Common, Add, Remove }
/// CalculateOptimalEdits via LCS dynamic programming over lines.
pub fn calculate_optimal_edits(left: &[String], right: &[String]) -> Vec<(EditType, String)> {
    let (n, m) = (left.len(), right.len());
    let mut dp = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i][j] = if left[i] == right[j] { dp[i + 1][j + 1] + 1 }
                       else { dp[i + 1][j].max(dp[i][j + 1]) };
        }
    }
    let (mut i, mut j, mut edits) = (0, 0, Vec::new());
    while i < n && j < m {
        if left[i] == right[j] { edits.push((EditType::Common, left[i].clone())); i += 1; j += 1; }
        else if dp[i + 1][j] >= dp[i][j + 1] {
            edits.push((EditType::Remove, left[i].clone())); i += 1;
        } else { edits.push((EditType::Add, right[j].clone())); j += 1; }
    }
    while i < n { edits.push((EditType::Remove, left[i].clone())); i += 1; }
    while j < m { edits.push((EditType::Add, right[j].clone())); j += 1; }
    edits
}
pub fn edit_distance(left: &[String], right: &[String]) -> usize {
    calculate_optimal_edits(left, right).iter()
        .filter(|(t, _)| *t != EditType::Common).count()
}
/// CreateUnifiedDiff with 3 lines of context (single-hunk simplification
/// when changes are far apart still emits correct +/- lines).
pub fn create_unified_diff(left: &[String], right: &[String]) -> String {
    let edits = calculate_optimal_edits(left, right);
    if edits.iter().all(|(t, _)| *t == EditType::Common) { return String::new(); }
    let mut out = String::from("@@ -1 +1 @@\n");
    for (kind, line) in &edits {
        let sign = match kind { EditType::Common => ' ', EditType::Add => '+', EditType::Remove => '-' };
        out.push(sign); out.push_str(line); out.push('\n');
    }
    out
}
pub fn split_escaped_string(s: &str) -> Vec<String> {
    s.lines().map(str::to_string).collect()
}

// ---------------------------------------------------------------- results
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TestPartResultType { Success, NonFatalFailure, FatalFailure, Skip }
#[derive(Clone, Debug, PartialEq)]
pub struct TestPartResult {
    pub kind: TestPartResultType,
    pub file_name: Option<String>,
    pub line_number: i32,
    pub message: String,
}
impl TestPartResult {
    pub fn new(kind: TestPartResultType, file: Option<&str>, line: i32, msg: &str) -> Self {
        Self { kind, file_name: file.map(str::to_string), line_number: line, message: msg.into() }
    }
    pub fn failed(&self) -> bool {
        matches!(self.kind, TestPartResultType::NonFatalFailure | TestPartResultType::FatalFailure)
    }
    pub fn fatally_failed(&self) -> bool { self.kind == TestPartResultType::FatalFailure }
    pub fn skipped(&self) -> bool { self.kind == TestPartResultType::Skip }
    pub fn summary(&self) -> &str {
        self.message.split(STACK_TRACE_MARKER).next().unwrap_or(&self.message)
    }
}
pub fn should_emit_stack_trace(kind: TestPartResultType) -> bool {
    matches!(kind, TestPartResultType::NonFatalFailure | TestPartResultType::FatalFailure)
}
pub fn format_file_location(file: Option<&str>, line: i32) -> String {
    match file {
        Some(f) if line >= 0 => format!("{f}:{line}:"),
        Some(f) => format!("{f}:"),
        None => "unknown file:".into(),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TestProperty { pub key: String, pub value: String }
#[derive(Clone, Default, Debug)]
pub struct TestResult {
    parts: Vec<TestPartResult>,
    properties: Vec<TestProperty>,
    pub elapsed: Duration,
}
impl TestResult {
    pub fn new() -> Self { Self::default() }
    pub fn clear(&mut self) { self.parts.clear(); self.properties.clear(); self.elapsed = Duration::ZERO; }
    pub fn clear_test_part_results(&mut self) { self.parts.clear(); }
    pub fn add_test_part_result(&mut self, part: TestPartResult) { self.parts.push(part); }
    pub fn parts(&self) -> &[TestPartResult] { &self.parts }
    pub fn total_part_count(&self) -> i32 { self.parts.len() as i32 }
    pub fn test_property_count(&self) -> i32 { self.properties.len() as i32 }
    pub fn properties(&self) -> &[TestProperty] { &self.properties }
    pub fn skipped(&self) -> bool { self.parts.iter().any(|p| p.skipped()) && !self.failed() }
    pub fn failed(&self) -> bool { self.parts.iter().any(|p| p.failed()) }
    pub fn passed(&self) -> bool { !self.failed() && !self.skipped() }
    pub fn has_fatal_failure(&self) -> bool { self.parts.iter().any(|p| p.fatally_failed()) }
    pub fn has_nonfatal_failure(&self) -> bool {
        self.parts.iter().any(|p| p.kind == TestPartResultType::NonFatalFailure)
    }
    /// ValidateTestProperty: reserved XML attribute names are rejected.
    pub fn validate_test_property(key: &str) -> bool {
        !matches!(key, "name" | "status" | "time" | "classname" | "type_param"
                  | "value_param" | "file" | "line" | "result" | "timestamp")
            && !key.is_empty()
    }
    pub fn record_property(&mut self, key: &str, value: &str) {
        if let Some(p) = self.properties.iter_mut().find(|p| p.key == key) {
            p.value = value.to_string();
        } else {
            self.properties.push(TestProperty { key: key.into(), value: value.into() });
        }
    }
}

// ---------------------------------------------------------------- filtering
/// Glob match with `*` (any run) and `?` (single char), as in gtest.
pub fn pattern_matches(pattern: &str, name: &str) -> bool {
    let (p, n): (Vec<char>, Vec<char>) = (pattern.chars().collect(), name.chars().collect());
    fn go(p: &[char], n: &[char]) -> bool {
        match p.first() {
            None => n.is_empty(),
            Some('*') => (0..=n.len()).any(|k| go(&p[1..], &n[k..])),
            Some('?') => !n.is_empty() && go(&p[1..], &n[1..]),
            Some(&c) => n.first() == Some(&c) && go(&p[1..], &n[1..]),
        }
    }
    go(&p, &n)
}
pub fn is_glob_pattern(pattern: &str) -> bool { pattern.contains('*') || pattern.contains('?') }
#[derive(Clone, Debug)]
pub struct UnitTestFilter { patterns: Vec<String> }
impl UnitTestFilter {
    pub fn new(filter: &str) -> Self {
        Self { patterns: filter.split(':').map(str::to_string).collect() }
    }
    pub fn matches(&self, name: &str) -> bool {
        self.patterns.iter().any(|p| pattern_matches(p, name))
    }
}
/// PositiveAndNegativeUnitTestFilter: `pos:pos-neg:neg`.
#[derive(Clone, Debug)]
pub struct PositiveAndNegativeFilter {
    pub positive: UnitTestFilter,
    pub negative: Option<UnitTestFilter>,
}
impl PositiveAndNegativeFilter {
    pub fn new(filter: &str) -> Self {
        match filter.split_once('-') {
            Some((pos, neg)) => Self {
                positive: UnitTestFilter::new(if pos.is_empty() { UNIVERSAL_FILTER } else { pos }),
                negative: Some(UnitTestFilter::new(neg)),
            },
            None => Self { positive: UnitTestFilter::new(filter), negative: None },
        }
    }
    pub fn matches(&self, name: &str) -> bool {
        self.positive.matches(name)
            && !self.negative.as_ref().is_some_and(|n| n.matches(name))
    }
}
pub fn is_disabled_test_name(name: &str) -> bool {
    name.starts_with("DISABLED_") || name.contains(".DISABLED_")
}

// ---------------------------------------------------------------- sharding
pub fn should_shard(total: Option<&str>, index: Option<&str>) -> bool {
    total.is_some() && index.is_some()
}
pub fn int32_from_env_or_die(value: Option<&str>, default: i32) -> i32 {
    match value { None => default, Some(v) => v.parse().unwrap_or(default) }
}
pub fn should_run_test_on_shard(total_shards: i32, shard_index: i32, test_id: i32) -> bool {
    total_shards <= 1 || test_id % total_shards == shard_index
}

// ---------------------------------------------------------------- registry
pub type TestBody = Box<dyn FnMut(&mut TestContext)>;
/// What a running test body can do: record failures/skips/properties.
#[derive(Default, Debug)]
pub struct TestContext {
    pub result: TestResult,
    pub traces: Vec<String>,
}
impl TestContext {
    pub fn fail(&mut self, file: Option<&str>, line: i32, msg: &str, fatal: bool) {
        let kind = if fatal { TestPartResultType::FatalFailure }
                   else { TestPartResultType::NonFatalFailure };
        let mut message = msg.to_string();
        for trace in &self.traces { message.push_str(&format!("\n{trace}")); }
        self.result.add_test_part_result(TestPartResult::new(kind, file, line, &message));
    }
    pub fn skip(&mut self, msg: &str) {
        self.result.add_test_part_result(
            TestPartResult::new(TestPartResultType::Skip, None, -1, msg));
    }
    pub fn record_property(&mut self, key: &str, value: &str) {
        self.result.record_property(key, value);
    }
    pub fn has_fatal_failure(&self) -> bool { self.result.has_fatal_failure() }
}
/// ScopedTrace: pushes a trace line for its lifetime.
pub struct ScopedTrace<'a> { ctx: &'a mut TestContext }
impl<'a> ScopedTrace<'a> {
    pub fn new(ctx: &'a mut TestContext, file: &str, line: i32, message: &str) -> Self {
        ctx.traces.push(format!("{} {message}", format_file_location(Some(file), line)));
        Self { ctx }
    }
    pub fn context(&mut self) -> &mut TestContext { self.ctx }
}
impl Drop for ScopedTrace<'_> {
    fn drop(&mut self) { self.ctx.traces.pop(); }
}

pub struct TestInfo {
    pub test_suite_name: String,
    pub name: String,
    pub type_param: Option<String>,
    pub value_param: Option<String>,
    pub file: Option<String>,
    pub line: i32,
    pub should_run: bool,
    pub is_disabled: bool,
    pub result: TestResult,
    body: Option<TestBody>,
}
impl TestInfo {
    pub fn full_name(&self) -> String { format!("{}.{}", self.test_suite_name, self.name) }
    pub fn run(&mut self, catch_exceptions: bool) {
        let mut ctx = TestContext::default();
        if let Some(mut body) = self.body.take() {
            let start = Instant::now();
            if catch_exceptions {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| body(&mut ctx)));
                if result.is_err() {
                    ctx.fail(self.file.as_deref(), self.line,
                             "C++ exception with description \"panic\" thrown in the test body.", true);
                }
            } else {
                body(&mut ctx);
            }
            ctx.result.elapsed = start.elapsed();
            self.body = Some(body);
        }
        self.result = ctx.result;
    }
    pub fn skip(&mut self) {
        self.result.clear();
        self.result.add_test_part_result(
            TestPartResult::new(TestPartResultType::Skip, None, -1, ""));
    }
}
pub struct TestSuite {
    pub name: String,
    pub type_param: Option<String>,
    pub tests: Vec<TestInfo>,
    pub should_run: bool,
    pub elapsed: Duration,
}
impl TestSuite {
    fn count(&self, pred: impl Fn(&TestInfo) -> bool) -> i32 {
        self.tests.iter().filter(|t| pred(t)).count() as i32
    }
    pub fn total_test_count(&self) -> i32 { self.tests.len() as i32 }
    pub fn test_to_run_count(&self) -> i32 { self.count(|t| t.should_run) }
    pub fn successful_test_count(&self) -> i32 {
        self.count(|t| t.should_run && t.result.passed())
    }
    pub fn skipped_test_count(&self) -> i32 { self.count(|t| t.should_run && t.result.skipped()) }
    pub fn failed_test_count(&self) -> i32 { self.count(|t| t.should_run && t.result.failed()) }
    pub fn disabled_test_count(&self) -> i32 { self.count(|t| t.is_disabled) }
    pub fn reportable_disabled_test_count(&self) -> i32 {
        self.count(|t| t.is_disabled && !t.should_run)
    }
    pub fn reportable_test_count(&self) -> i32 {
        self.count(|t| t.should_run || t.is_disabled)
    }
    pub fn passed(&self) -> bool { self.failed_test_count() == 0 }
    pub fn failed(&self) -> bool { self.failed_test_count() > 0 }
    pub fn clear_result(&mut self) {
        for t in &mut self.tests { t.result.clear(); }
        self.elapsed = Duration::ZERO;
    }
    pub fn shuffle_tests(&mut self, random: &mut Random) {
        for i in (1..self.tests.len()).rev() {
            let j = random.generate((i + 1) as u32) as usize;
            self.tests.swap(i, j);
        }
    }
}

// ---------------------------------------------------------------- listeners
pub trait TestEventListener {
    fn on_test_iteration_start(&mut self, _iteration: i32) {}
    fn on_test_suite_start(&mut self, _suite: &TestSuite) {}
    fn on_test_start(&mut self, _test: &TestInfo) {}
    fn on_test_part_result(&mut self, _part: &TestPartResult) {}
    fn on_test_end(&mut self, _test: &TestInfo) {}
    fn on_test_suite_end(&mut self, _suite: &TestSuite) {}
    fn on_test_iteration_end(&mut self, _unit: &UnitTest, _iteration: i32) {}
}
#[derive(Default)]
pub struct TestEventRepeater { pub listeners: Vec<Box<dyn TestEventListener>> }
impl TestEventRepeater {
    pub fn append(&mut self, listener: Box<dyn TestEventListener>) { self.listeners.push(listener); }
    pub fn release(&mut self, index: usize) -> Option<Box<dyn TestEventListener>> {
        if index < self.listeners.len() { Some(self.listeners.remove(index)) } else { None }
    }
}
macro_rules! forward {
    ($method:ident, $($arg:ident : $ty:ty),*) => {
        fn $method(&mut self, $($arg: $ty),*) {
            for l in &mut self.listeners { l.$method($($arg),*); }
        }
    };
}
impl TestEventListener for TestEventRepeater {
    forward!(on_test_iteration_start, iteration: i32);
    forward!(on_test_suite_start, suite: &TestSuite);
    forward!(on_test_start, test: &TestInfo);
    forward!(on_test_part_result, part: &TestPartResult);
    forward!(on_test_end, test: &TestInfo);
    forward!(on_test_suite_end, suite: &TestSuite);
    fn on_test_iteration_end(&mut self, unit: &UnitTest, iteration: i32) {
        for l in &mut self.listeners { l.on_test_iteration_end(unit, iteration); }
    }
}

/// PrettyUnitTestResultPrinter, accumulated into a string.
#[derive(Default, Debug)]
pub struct PrettyPrinter {
    pub output: String,
    pub use_color: bool,
    pub print_time: bool,
}
impl PrettyPrinter {
    fn tag(&self, color: GTestColor, text: &str) -> String {
        format!("{}{}{}", color_code(color, self.use_color), text,
                color_code(GTestColor::Default, self.use_color))
    }
}
impl TestEventListener for PrettyPrinter {
    fn on_test_suite_start(&mut self, suite: &TestSuite) {
        self.output.push_str(&format!("{} {} tests from {}\n",
            self.tag(GTestColor::Green, "[----------]"),
            suite.test_to_run_count(), suite.name));
    }
    fn on_test_start(&mut self, test: &TestInfo) {
        self.output.push_str(&format!("{} {}\n",
            self.tag(GTestColor::Green, "[ RUN      ]"), test.full_name()));
    }
    fn on_test_part_result(&mut self, part: &TestPartResult) {
        if part.failed() || part.skipped() {
            self.output.push_str(&format!("{} {}\n{}\n",
                format_file_location(part.file_name.as_deref(), part.line_number),
                if part.skipped() { "Skipped" } else { "Failure" }, part.message));
        }
    }
    fn on_test_end(&mut self, test: &TestInfo) {
        let (color, label) = if test.result.failed() { (GTestColor::Red, "[  FAILED  ]") }
            else if test.result.skipped() { (GTestColor::Yellow, "[  SKIPPED ]") }
            else { (GTestColor::Green, "[       OK ]") };
        let ms = test.result.elapsed.as_millis();
        self.output.push_str(&format!("{} {}{}\n", self.tag(color, label), test.full_name(),
            if self.print_time { format!(" ({ms} ms)") } else { String::new() }));
    }
    fn on_test_suite_end(&mut self, suite: &TestSuite) {
        self.output.push_str(&format!("{} {} tests from {} ({} ms total)\n\n",
            self.tag(GTestColor::Green, "[----------]"),
            suite.test_to_run_count(), suite.name, suite.elapsed.as_millis()));
    }
    fn on_test_iteration_end(&mut self, unit: &UnitTest, _iteration: i32) {
        self.output.push_str(&format!("{} {} tests ran.\n{} {} tests passed.\n",
            self.tag(GTestColor::Green, "[==========]"), unit.test_to_run_count(),
            self.tag(GTestColor::Green, "[  PASSED  ]"), unit.successful_test_count()));
        if unit.failed_test_count() > 0 {
            self.output.push_str(&format!("{} {} tests failed.\n",
                self.tag(GTestColor::Red, "[  FAILED  ]"), unit.failed_test_count()));
            for suite in &unit.suites {
                for test in &suite.tests {
                    if test.should_run && test.result.failed() {
                        self.output.push_str(&format!("{} {}\n",
                            self.tag(GTestColor::Red, "[  FAILED  ]"), test.full_name()));
                    }
                }
            }
        }
    }
}
/// BriefUnitTestResultPrinter: failures and the final tally only.
#[derive(Default, Debug)]
pub struct BriefPrinter { pub output: String }
impl TestEventListener for BriefPrinter {
    fn on_test_part_result(&mut self, part: &TestPartResult) {
        if part.failed() {
            self.output.push_str(&format!("{} Failure\n{}\n",
                format_file_location(part.file_name.as_deref(), part.line_number), part.message));
        }
    }
    fn on_test_iteration_end(&mut self, unit: &UnitTest, _iteration: i32) {
        self.output.push_str(&format!("{} tests ran, {} passed, {} failed.\n",
            unit.test_to_run_count(), unit.successful_test_count(), unit.failed_test_count()));
    }
}

// ---------------------------------------------------------------- xml/json
pub fn escape_xml(s: &str, is_attribute: bool) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' if is_attribute => out.push_str("&quot;"),
            '\'' if is_attribute => out.push_str("&apos;"),
            c if (c as u32) < 0x20 && !matches!(c, '\t' | '\n' | '\r') =>
                out.push_str(&format!("&#x{:X};", c as u32)),
            c => out.push(c),
        }
    }
    out
}
pub fn escape_json(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out
}
pub fn format_time_millis_as_seconds(ms: u128) -> String {
    format!("{}.{:03}", ms / 1000, ms % 1000)
}
/// FormatEpochTimeInMillisAsIso8601 (UTC, civil-date conversion).
pub fn format_epoch_millis_iso8601(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let millis = ms.rem_euclid(1000);
    let (days, day_secs) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    format!("{year:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{millis:03}",
            day_secs / 3600, (day_secs % 3600) / 60, day_secs % 60)
}
fn test_status(test: &TestInfo) -> &'static str {
    if !test.should_run { "notrun" }
    else if test.result.skipped() { "skipped" }
    else if test.result.failed() { "failed" } else { "passed" }
}
pub fn print_xml_unit_test(unit: &UnitTest) -> String {
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str(&format!(
        "<testsuites tests=\"{}\" failures=\"{}\" disabled=\"{}\" errors=\"0\" time=\"{}\">\n",
        unit.reportable_test_count(), unit.failed_test_count(),
        unit.reportable_disabled_test_count(),
        format_time_millis_as_seconds(unit.elapsed.as_millis())));
    for suite in &unit.suites {
        out.push_str(&format!(
            "  <testsuite name=\"{}\" tests=\"{}\" failures=\"{}\" disabled=\"{}\" skipped=\"{}\" errors=\"0\" time=\"{}\">\n",
            escape_xml(&suite.name, true), suite.reportable_test_count(),
            suite.failed_test_count(), suite.reportable_disabled_test_count(),
            suite.skipped_test_count(),
            format_time_millis_as_seconds(suite.elapsed.as_millis())));
        for test in &suite.tests {
            if !test.should_run && !test.is_disabled { continue; }
            out.push_str(&format!(
                "    <testcase name=\"{}\" classname=\"{}\" status=\"{}\" result=\"{}\" time=\"{}\"",
                escape_xml(&test.name, true), escape_xml(&suite.name, true),
                if test.should_run { "run" } else { "notrun" },
                if test.result.skipped() { "skipped" } else { "completed" },
                format_time_millis_as_seconds(test.result.elapsed.as_millis())));
            let failures: Vec<&TestPartResult> =
                test.result.parts().iter().filter(|p| p.failed()).collect();
            if failures.is_empty() && !test.result.skipped() {
                out.push_str("/>\n");
            } else {
                out.push_str(">\n");
                for part in failures {
                    out.push_str(&format!(
                        "      <failure message=\"{}\" type=\"\"><![CDATA[{}]]></failure>\n",
                        escape_xml(part.summary(), true), escape_xml(&part.message, false)));
                }
                if test.result.skipped() { out.push_str("      <skipped/>\n"); }
                out.push_str("    </testcase>\n");
            }
        }
        out.push_str("  </testsuite>\n");
    }
    out.push_str("</testsuites>\n");
    out
}
pub fn print_json_unit_test(unit: &UnitTest) -> String {
    let mut out = format!(
        "{{\n  \"tests\": {},\n  \"failures\": {},\n  \"disabled\": {},\n  \"errors\": 0,\n  \"time\": \"{}s\",\n  \"testsuites\": [",
        unit.reportable_test_count(), unit.failed_test_count(),
        unit.reportable_disabled_test_count(),
        format_time_millis_as_seconds(unit.elapsed.as_millis()));
    let mut first_suite = true;
    for suite in &unit.suites {
        if !first_suite { out.push(','); }
        first_suite = false;
        out.push_str(&format!(
            "\n    {{\n      \"name\": \"{}\",\n      \"tests\": {},\n      \"failures\": {},\n      \"disabled\": {},\n      \"skipped\": {},\n      \"errors\": 0,\n      \"time\": \"{}s\",\n      \"testsuite\": [",
            escape_json(&suite.name), suite.reportable_test_count(),
            suite.failed_test_count(), suite.reportable_disabled_test_count(),
            suite.skipped_test_count(),
            format_time_millis_as_seconds(suite.elapsed.as_millis())));
        let mut first_test = true;
        for test in &suite.tests {
            if !test.should_run && !test.is_disabled { continue; }
            if !first_test { out.push(','); }
            first_test = false;
            out.push_str(&format!(
                "\n        {{\n          \"name\": \"{}\",\n          \"status\": \"{}\",\n          \"result\": \"{}\",\n          \"time\": \"{}s\",\n          \"classname\": \"{}\"",
                escape_json(&test.name),
                if test.should_run { "RUN" } else { "NOTRUN" },
                match test_status(test) { "skipped" => "SKIPPED", _ => "COMPLETED" },
                format_time_millis_as_seconds(test.result.elapsed.as_millis()),
                escape_json(&suite.name)));
            let failures: Vec<&TestPartResult> =
                test.result.parts().iter().filter(|p| p.failed()).collect();
            if !failures.is_empty() {
                out.push_str(",\n          \"failures\": [");
                for (i, part) in failures.iter().enumerate() {
                    if i > 0 { out.push(','); }
                    out.push_str(&format!(
                        "\n            {{\"failure\": \"{}\", \"type\": \"\"}}",
                        escape_json(&part.message)));
                }
                out.push_str("\n          ]");
            }
            out.push_str("\n        }");
        }
        out.push_str("\n      ]\n    }");
    }
    out.push_str("\n  ]\n}\n");
    out
}
pub fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' =>
                out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

// ---------------------------------------------------------------- unit test
#[derive(Default)]
pub struct UnitTest {
    pub suites: Vec<TestSuite>,
    pub flags: Flags,
    pub elapsed: Duration,
    pub ad_hoc_result: TestResult,
    pub ignored_parameterized_suites: BTreeSet<String>,
    pub properties: BTreeMap<String, String>,
    random_seed: i32,
}
impl UnitTest {
    pub fn new(flags: Flags) -> Self {
        Self { flags, ..Self::default() }
    }
    /// MakeAndRegisterTestInfo.
    pub fn register_test(&mut self, suite: &str, name: &str, file: Option<&str>,
                         line: i32, body: TestBody) {
        let idx = match self.suites.iter().position(|s| s.name == suite) {
            Some(i) => i,
            None => {
                self.suites.push(TestSuite { name: suite.into(), type_param: None,
                    tests: Vec::new(), should_run: false, elapsed: Duration::ZERO });
                self.suites.len() - 1
            }
        };
        self.suites[idx].tests.push(TestInfo {
            test_suite_name: suite.into(), name: name.into(), type_param: None,
            value_param: None, file: file.map(str::to_string), line,
            should_run: false, is_disabled: is_disabled_test_name(name),
            result: TestResult::new(), body: Some(body),
        });
    }
    pub fn mark_as_ignored(&mut self, suite: &str) {
        self.ignored_parameterized_suites.insert(suite.to_string());
    }
    fn sum(&self, f: impl Fn(&TestSuite) -> i32) -> i32 { self.suites.iter().map(f).sum() }
    pub fn total_test_count(&self) -> i32 { self.sum(|s| s.total_test_count()) }
    pub fn test_to_run_count(&self) -> i32 { self.sum(|s| s.test_to_run_count()) }
    pub fn successful_test_count(&self) -> i32 { self.sum(|s| s.successful_test_count()) }
    pub fn skipped_test_count(&self) -> i32 { self.sum(|s| s.skipped_test_count()) }
    pub fn failed_test_count(&self) -> i32 { self.sum(|s| s.failed_test_count()) }
    pub fn disabled_test_count(&self) -> i32 { self.sum(|s| s.disabled_test_count()) }
    pub fn reportable_disabled_test_count(&self) -> i32 {
        self.sum(|s| s.reportable_disabled_test_count())
    }
    pub fn reportable_test_count(&self) -> i32 { self.sum(|s| s.reportable_test_count()) }
    pub fn total_test_suite_count(&self) -> i32 { self.suites.len() as i32 }
    pub fn test_suite_to_run_count(&self) -> i32 {
        self.suites.iter().filter(|s| s.should_run).count() as i32
    }
    pub fn successful_test_suite_count(&self) -> i32 {
        self.suites.iter().filter(|s| s.should_run && s.passed()).count() as i32
    }
    pub fn failed_test_suite_count(&self) -> i32 {
        self.suites.iter().filter(|s| s.should_run && s.failed()).count() as i32
    }
    pub fn passed(&self) -> bool { self.failed_test_count() == 0 && !self.ad_hoc_result.failed() }
    pub fn failed(&self) -> bool { !self.passed() }
    pub fn random_seed(&self) -> i32 { self.random_seed }

    /// FilterTests: sets should_run from filter/disabled/shard rules,
    /// returns the number of tests to run.
    pub fn filter_tests(&mut self, total_shards: i32, shard_index: i32) -> i32 {
        let filter = PositiveAndNegativeFilter::new(&self.flags.filter.clone());
        let mut test_id = 0;
        for suite in &mut self.suites {
            suite.should_run = false;
            for test in &mut suite.tests {
                let matches = filter.matches(&test.full_name());
                let disabled_ok = !test.is_disabled || self.flags.also_run_disabled_tests;
                test.should_run = matches && disabled_ok
                    && should_run_test_on_shard(total_shards, shard_index, test_id);
                if matches && disabled_ok { test_id += 1; }
                if test.should_run { suite.should_run = true; }
            }
        }
        self.test_to_run_count()
    }
    pub fn list_tests_matching_filter(&self) -> String {
        let mut out = String::new();
        for suite in &self.suites {
            let names: Vec<&TestInfo> = suite.tests.iter().filter(|t| t.should_run).collect();
            if names.is_empty() { continue; }
            out.push_str(&format!("{}.\n", suite.name));
            for test in names { out.push_str(&format!("  {}\n", test.name)); }
        }
        out
    }
    fn shuffle(&mut self) {
        let seed = if self.flags.random_seed == 0 {
            (std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() as u32).unwrap_or(1) % 99_999) as i32 + 1
        } else { self.flags.random_seed };
        self.random_seed = seed;
        let mut random = Random::new(seed as u32);
        for suite in &mut self.suites { suite.shuffle_tests(&mut random); }
        for i in (1..self.suites.len()).rev() {
            let j = random.generate((i + 1) as u32) as usize;
            self.suites.swap(i, j);
        }
    }
    /// RunAllTests: repeat/shuffle/fail-fast around per-test execution.
    /// Returns true when everything passed (exit code 0 in C++ main).
    pub fn run_all_tests(&mut self, listener: &mut dyn TestEventListener) -> bool {
        self.filter_tests(1, 0);
        if self.flags.list_tests { return true; }
        let iterations = if self.flags.repeat < 0 { i32::MAX } else { self.flags.repeat };
        let mut all_passed = true;
        for iteration in 0..iterations {
            for suite in &mut self.suites { suite.clear_result(); }
            if self.flags.shuffle { self.shuffle(); }
            listener.on_test_iteration_start(iteration);
            let start = Instant::now();
            let mut stop = false;
            for suite in &mut self.suites {
                if stop { break; }
                if !suite.should_run { continue; }
                listener.on_test_suite_start(suite);
                let suite_start = Instant::now();
                for test in &mut suite.tests {
                    if !test.should_run { continue; }
                    listener.on_test_start(test);
                    test.run(self.flags.catch_exceptions);
                    for part in test.result.parts() { listener.on_test_part_result(part); }
                    listener.on_test_end(test);
                    if self.flags.fail_fast && test.result.failed() { stop = true; break; }
                }
                suite.elapsed = suite_start.elapsed();
                listener.on_test_suite_end(suite);
            }
            self.elapsed = start.elapsed();
            listener.on_test_iteration_end(self, iteration);
            all_passed = self.passed();
            if self.flags.fail_fast && !all_passed { break; }
        }
        all_passed
    }
    pub fn record_property(&mut self, key: &str, value: &str) {
        self.properties.insert(key.to_string(), value.to_string());
    }
}
/// InitGoogleTest equivalent: parse flags out of argv.
pub fn init_google_test(args: &mut Vec<String>) -> Flags {
    let mut flags = Flags::default();
    parse_gtest_flags(args, &mut flags);
    flags
}
pub fn temp_dir() -> String {
    std::env::var("TEST_TMPDIR").unwrap_or_else(|_| "/tmp".to_string())
}
pub fn src_dir() -> String {
    std::env::var("TEST_SRCDIR").unwrap_or_else(|_| ".".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn core() {
        let mut args = vec!["prog".into(), "--gtest_filter=Foo.*-Foo.Bad".into(),
                            "--gtest_repeat=2".into(), "--gtest_shuffle".into()];
        let flags = init_google_test(&mut args);
        assert_eq!(args, vec!["prog".to_string()]);
        assert_eq!(flags.repeat, 2);
        assert!(pattern_matches("Foo.*", "Foo.Bar"));
        assert!(!pattern_matches("Foo.?", "Foo.Bar"));
        let f = PositiveAndNegativeFilter::new("Foo.*-Foo.Bad");
        assert!(f.matches("Foo.Good") && !f.matches("Foo.Bad"));
        let mut unit = UnitTest::new(Flags::default());
        unit.register_test("Foo", "Good", Some("f.cc"), 1, Box::new(|_| {}));
        unit.register_test("Foo", "Bad", Some("f.cc"), 2,
            Box::new(|ctx| ctx.fail(Some("f.cc"), 2, "nope", false)));
        unit.register_test("Foo", "DISABLED_Skip", None, -1, Box::new(|_| {}));
        let mut printer = PrettyPrinter { print_time: false, ..Default::default() };
        assert!(!unit.run_all_tests(&mut printer));
        assert_eq!(unit.successful_test_count(), 1);
        assert_eq!(unit.failed_test_count(), 1);
        assert_eq!(unit.disabled_test_count(), 1);
        assert!(printer.output.contains("[  FAILED  ] Foo.Bad"), "{}", printer.output);
        assert!(print_xml_unit_test(&unit).contains("<failure"));
        assert!(print_json_unit_test(&unit).contains("\"failures\": 1"));
        assert_eq!(format_epoch_millis_iso8601(0), "1970-01-01T00:00:00.000");
        assert_eq!(escape_xml("<a&b>", true), "&lt;a&amp;b&gt;");
        assert_eq!(escape_json("a\"b\n"), "a\\\"b\\n");
        let left = vec!["a".to_string(), "b".to_string()];
        let right = vec!["a".to_string(), "c".to_string()];
        assert_eq!(edit_distance(&left, &right), 2);
        assert!(create_unified_diff(&left, &right).contains("-b"));
        assert!(double_near_pred_format("a", "b", "e", 1.0, 1.05, 0.1).is_success());
        assert!(floating_point_le("a", "b", 1.0, 1.0).is_success());
        let mut r = Random::new(1);
        assert!(r.generate(10) < 10);
    }
}
