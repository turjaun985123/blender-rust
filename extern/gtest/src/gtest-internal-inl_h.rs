//! Rust port of `extern/gtest/src/gtest-internal-inl.h`.
//! Third-party: GoogleTest, Copyright Google Inc., BSD-3-Clause.
//! Internal runner state: flag save/restore, sharding, seed handling,
//! test-part result reporting, trace points, and small container helpers.
pub const ORIGINAL_PATH: &str = "extern/gtest/src/gtest-internal-inl.h";
pub const ORIGINAL_LINES: u32 = 1230;
pub const STATUS: &str = "written-partial: StreamingListener socket protocol, OS stack-trace capture, and full UnitTestImpl runner unported";

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// The flag set saved/restored around a test run (`GTestFlagSaver`).
#[derive(Clone, Debug, PartialEq)]
pub struct GTestFlags {
    pub filter: String,
    pub repeat: i32,
    pub shuffle: bool,
    pub random_seed: i32,
    pub color: String,
    pub print_time: bool,
    pub throw_on_failure: bool,
    pub break_on_failure: bool,
    pub list_tests: bool,
    pub output: String,
}
impl Default for GTestFlags {
    fn default() -> Self {
        Self {
            filter: "*".into(), repeat: 1, shuffle: false, random_seed: 0,
            color: "auto".into(), print_time: true, throw_on_failure: false,
            break_on_failure: false, list_tests: false, output: String::new(),
        }
    }
}

fn global_flags() -> &'static Mutex<GTestFlags> {
    static FLAGS: OnceLock<Mutex<GTestFlags>> = OnceLock::new();
    FLAGS.get_or_init(|| Mutex::new(GTestFlags::default()))
}
pub fn flags() -> GTestFlags { global_flags().lock().unwrap().clone() }
pub fn set_flags(new_flags: GTestFlags) {
    *global_flags().lock().unwrap() = new_flags;
}

/// RAII flag saver: restores the previous flags on drop.
pub struct GTestFlagSaver { saved: GTestFlags }
impl GTestFlagSaver {
    pub fn new() -> Self { Self { saved: flags() } }
}
impl Default for GTestFlagSaver {
    fn default() -> Self { Self::new() }
}
impl Drop for GTestFlagSaver {
    fn drop(&mut self) { set_flags(self.saved.clone()); }
}

/// Reserved test-property keys (`TestPropertyKeyIs` checks these).
pub const RESERVED_PROPERTY_KEYS: &[&str] = &[
    "name", "status", "time", "timestamp", "classname", "result",
];
pub fn test_property_key_is_reserved(key: &str) -> bool {
    RESERVED_PROPERTY_KEYS.contains(&key)
}

/// A scoped trace point (`TraceInfo`): file/line/message pushed by
/// `SCOPED_TRACE`, reported with failures inside the scope.
#[derive(Clone, Debug)]
pub struct TraceInfo {
    pub file: String,
    pub line: i32,
    pub message: String,
}
impl TraceInfo {
    pub fn format(&self) -> String {
        format!("{}:{}: {}", self.file, self.line, self.message)
    }
}

thread_local! {
    static TRACE_STACK: std::cell::RefCell<Vec<TraceInfo>> =
        const { std::cell::RefCell::new(Vec::new()) };
}
/// Push a trace; the returned guard pops it on drop.
pub struct ScopedTrace;
pub fn push_trace(info: TraceInfo) -> ScopedTrace {
    TRACE_STACK.with(|s| s.borrow_mut().push(info));
    ScopedTrace
}
impl Drop for ScopedTrace {
    fn drop(&mut self) {
        TRACE_STACK.with(|s| { s.borrow_mut().pop(); });
    }
}
pub fn current_traces() -> Vec<TraceInfo> {
    TRACE_STACK.with(|s| s.borrow().clone())
}

/// Test part outcome kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestPartResultType { Success, NonFatalFailure, FatalFailure, Skip }

#[derive(Clone, Debug)]
pub struct TestPartResult {
    pub kind: TestPartResultType,
    pub file: String,
    pub line: i32,
    pub summary: String,
    pub message: String,
}
impl TestPartResult {
    pub fn passed(&self) -> bool { self.kind == TestPartResultType::Success }
    pub fn failed(&self) -> bool {
        matches!(self.kind,
                 TestPartResultType::NonFatalFailure | TestPartResultType::FatalFailure)
    }
    pub fn skipped(&self) -> bool { self.kind == TestPartResultType::Skip }
}

/// Reporter interface (`TestPartResultReporterInterface`).
pub trait TestPartResultReporter {
    fn report_test_part_result(&mut self, result: &TestPartResult);
}

/// Default reporter collecting results (`DefaultGlobalTestPartResultReporter`
/// / per-thread variant share this behaviour).
#[derive(Default, Debug)]
pub struct DefaultTestPartResultReporter {
    pub results: Vec<TestPartResult>,
}
impl TestPartResultReporter for DefaultTestPartResultReporter {
    fn report_test_part_result(&mut self, result: &TestPartResult) {
        self.results.push(result.clone());
    }
}
impl DefaultTestPartResultReporter {
    pub fn failure_count(&self) -> usize {
        self.results.iter().filter(|r| r.failed()).count()
    }
}

/// How the runner reacts to sharding environment variables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReactionToSharding { HonorShardingProtocol, IgnoreShardingProtocol }

/// Shard assignment from `GTEST_TOTAL_SHARDS` / `GTEST_SHARD_INDEX`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShardInfo { pub total_shards: usize, pub shard_index: usize }
impl ShardInfo {
    pub fn from_env() -> Option<Self> {
        let total: usize = std::env::var("GTEST_TOTAL_SHARDS").ok()?.parse().ok()?;
        let index: usize = std::env::var("GTEST_SHARD_INDEX").ok()?.parse().ok()?;
        (total > 0 && index < total).then_some(Self {
            total_shards: total, shard_index: index,
        })
    }
    /// Whether test number `n` (in registration order) runs on this shard.
    pub fn should_run(&self, n: usize) -> bool { n % self.total_shards == self.shard_index }
}

/// Seed handling (`GetRandomSeedFromFlag` / `GetNextRandomSeed`): seed 0
/// means "pick from the clock"; the sequence advances deterministically.
pub fn get_random_seed_from_flag(flag_seed: i32, clock_millis: i64) -> u32 {
    if flag_seed != 0 {
        flag_seed.unsigned_abs()
    } else {
        (clock_millis.unsigned_abs() % 99_999) as u32 + 1
    }
}
pub fn get_next_random_seed(seed: u32) -> u32 {
    // Original: seed = (seed + 1) % 100000, avoiding 0.
    let next = (seed + 1) % 100_000;
    if next == 0 { 1 } else { next }
}

/// Parse a natural number flag value (`ParseNaturalNumber`): digits only,
/// bounded, no sign or whitespace.
pub fn parse_natural_number(text: &str, max: i64) -> Option<i64> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let value: i64 = text.parse().ok()?;
    (value <= max).then_some(value)
}

/// Container helpers (`CountIf`, `ForEach`, `GetElementOr`, `Shuffle`).
pub fn count_if<T>(items: &[T], pred: impl Fn(&T) -> bool) -> usize {
    items.iter().filter(|i| pred(i)).count()
}
pub fn get_element_or<'a, K: std::hash::Hash + Eq, V>(
    map: &'a HashMap<K, V>, key: &K, default: &'a V,
) -> &'a V {
    map.get(key).unwrap_or(default)
}
/// Fisher-Yates shuffle driven by a simple LCG seeded like `Random`.
pub fn shuffle<T>(items: &mut [T], seed: u32) {
    let mut state = if seed == 0 { 1 } else { seed };
    let mut next = |range: usize| -> usize {
        state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (((state >> 16) & 0x7fff) as usize) % range
    };
    for i in (1..items.len()).rev() {
        let j = next(i + 1);
        items.swap(i, j);
    }
}

/// Elapsed time formatting for the console printer (`FormatTimeInMillisAsSeconds`).
pub fn format_time_in_millis_as_seconds(ms: i64) -> String {
    format!("{:.3}", ms as f64 / 1000.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seeds_shards_and_parsing() {
        assert_eq!(get_next_random_seed(99_999), 1);
        assert_eq!(get_random_seed_from_flag(-5, 0), 5);
        let shard = ShardInfo { total_shards: 3, shard_index: 1 };
        assert!(shard.should_run(4) && !shard.should_run(3));
        assert_eq!(parse_natural_number("42", 100), Some(42));
        assert_eq!(parse_natural_number("-1", 100), None);
        assert_eq!(parse_natural_number("101", 100), None);
        assert!(test_property_key_is_reserved("name"));
    }
    #[test]
    fn shuffle_is_permutation() {
        let mut v: Vec<i32> = (0..20).collect();
        shuffle(&mut v, 7);
        let mut sorted = v.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..20).collect::<Vec<_>>());
        assert_eq!(format_time_in_millis_as_seconds(1500), "1.500");
    }
}
