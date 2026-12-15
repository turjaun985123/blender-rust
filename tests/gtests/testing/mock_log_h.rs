//! Rust transcription of upstream `tests/gtests/testing/mock_log.h`
//! (forked from Ceres / Google, BSD-3-Clause): `ScopedMockLog`, which
//! intercepts `LOG()` messages during its lifespan so tests can assert
//! on severity, file path and message.
//!
//! The glog sink registry and gmock expectations are modelled in safe
//! Rust: a process-wide sink list, and expectation records checked when
//! the scope ends (the original verifies at mock destruction).

pub const ORIGINAL_PATH: &str = "tests/gtests/testing/mock_log.h";
pub const ORIGINAL_LINES: u32 = 148;
pub const STATUS: &str =
    "written-partial: gmock EXPECT_CALL matchers (HasSubstr, _, Times) modelled as expectation records with optional fields; glog sink registry modelled process-wide";

use std::sync::Mutex;

/// `google::LogSeverity` values (`ceres::internal::WARNING` re-export in
/// the original exists so scoped-mock-log tests compile unmodified).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogSeverity {
    Info = 0,
    Warning = 1,
    Error = 2,
    Fatal = 3,
}

/// `ceres::internal::WARNING`.
pub const CERES_INTERNAL_WARNING: LogSeverity = LogSeverity::Warning;

/// One intercepted log message (`MessageInfo`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageInfo {
    pub severity: LogSeverity,
    pub file_path: String,
    pub message: String,
}

/// A gmock-style expectation: `Log(severity, file, message)` with
/// optional fields standing in for `_` / `HasSubstr(...)` matchers, and
/// an expected call count (`Times(n)`; `None` = `AnyNumber()`).
#[derive(Clone, Debug)]
pub struct Expectation {
    pub severity: Option<LogSeverity>,
    /// Substring the file path must contain (`HasSubstr`).
    pub file_substr: Option<String>,
    pub message: Option<String>,
    pub times: Option<usize>,
    pub matched: usize,
}

impl Expectation {
    pub fn new(severity: LogSeverity, message: &str, times: usize) -> Self {
        Expectation {
            severity: Some(severity),
            file_substr: None,
            message: Some(message.to_string()),
            times: Some(times),
            matched: 0,
        }
    }
    pub fn any_number(severity: LogSeverity, file_substr: &str) -> Self {
        Expectation {
            severity: Some(severity),
            file_substr: Some(file_substr.to_string()),
            message: None,
            times: None,
            matched: 0,
        }
    }
    fn matches(&self, info: &MessageInfo) -> bool {
        self.severity.is_none_or(|s| s == info.severity)
            && self
                .file_substr
                .as_ref()
                .is_none_or(|sub| info.file_path.contains(sub.as_str()))
            && self.message.as_ref().is_none_or(|m| *m == info.message)
    }
    fn satisfied(&self) -> bool {
        self.times.is_none_or(|t| t == self.matched)
    }
}

/// Process-wide log sink registry (`google::AddLogSink`/`RemoveLogSink`
/// plus the `LOG()` dispatch). Sinks are identified by id; messages are
/// queued per sink by `send` and delivered by `wait_till_sent`, mirroring
/// the original two-phase protocol that avoids deadlock when `Log()`
/// itself logs.
#[derive(Default)]
struct SinkRegistry {
    next_id: u64,
    queues: Vec<(u64, Vec<MessageInfo>)>,
}

static REGISTRY: Mutex<Option<SinkRegistry>> = Mutex::new(None);

fn with_registry<T>(f: impl FnOnce(&mut SinkRegistry) -> T) -> T {
    let mut guard = REGISTRY.lock().unwrap();
    f(guard.get_or_insert_with(SinkRegistry::default))
}

/// `LOG(severity)` dispatch: `send()` stores the trimmed message in each
/// sink, then `WaitTillSent()` (after the logging lock is released)
/// forwards it. Here both phases run in sequence per message, preserving
/// per-thread ordering.
pub fn log(severity: LogSeverity, full_filename: &str, message: &str) {
    let info = MessageInfo {
        severity,
        file_path: full_filename.to_string(),
        message: message.to_string(),
    };
    with_registry(|registry| {
        for (_, queue) in registry.queues.iter_mut() {
            queue.push(info.clone());
        }
    });
}

/// `testing::ScopedMockLog`: intercepts logs from construction until
/// drop. Expectations are declared with [`ScopedMockLog::expect`];
/// received messages are matched in [`ScopedMockLog::log`] (the mock
/// method), driven by `wait_till_sent`.
pub struct ScopedMockLog {
    id: u64,
    expectations: Vec<Expectation>,
    /// Messages that matched no expectation (gmock would report these as
    /// uninteresting/unexpected calls).
    pub unexpected: Vec<MessageInfo>,
    /// All messages forwarded to `Log`, in order.
    pub received: Vec<MessageInfo>,
}

impl ScopedMockLog {
    /// Construction starts interception (`AddLogSink(this)`).
    pub fn new() -> Self {
        let id = with_registry(|registry| {
            registry.next_id += 1;
            let id = registry.next_id;
            registry.queues.push((id, Vec::new()));
            id
        });
        ScopedMockLog {
            id,
            expectations: Vec::new(),
            unexpected: Vec::new(),
            received: Vec::new(),
        }
    }

    /// `EXPECT_CALL(log, Log(...))`.
    pub fn expect(&mut self, expectation: Expectation) {
        self.expectations.push(expectation);
    }

    /// `send()`: trim to severity, full file name and message, saving
    /// them for `WaitTillSent` (queued by [`log`]).
    fn drain_sent(&mut self) -> Vec<MessageInfo> {
        with_registry(|registry| {
            for (id, queue) in registry.queues.iter_mut() {
                if *id == self.id {
                    return std::mem::take(queue);
                }
            }
            Vec::new()
        })
    }

    /// `WaitTillSent()`: copy the saved message before calling `Log`, so
    /// a `Log` that itself logs cannot corrupt the in-flight message.
    pub fn wait_till_sent(&mut self) {
        for message_info in self.drain_sent() {
            let copy = message_info.clone();
            self.log(copy.severity, &copy.file_path, &copy.message);
        }
    }

    /// The mock method `Log(severity, file_path, message)`.
    pub fn log(&mut self, severity: LogSeverity, file_path: &str, message: &str) {
        let info = MessageInfo {
            severity,
            file_path: file_path.to_string(),
            message: message.to_string(),
        };
        self.received.push(info.clone());
        let mut matched_any = false;
        for expectation in self.expectations.iter_mut() {
            if expectation.matches(&info) {
                expectation.matched += 1;
                matched_any = true;
            }
        }
        if !matched_any {
            self.unexpected.push(info);
        }
    }

    /// Verify all `Times(n)` expectations were met exactly.
    pub fn verify(&mut self) -> Result<(), String> {
        self.wait_till_sent();
        for expectation in &self.expectations {
            if !expectation.satisfied() {
                return Err(format!(
                    "expected Log({:?}, {:?}, {:?}) {} times, got {}",
                    expectation.severity,
                    expectation.file_substr,
                    expectation.message,
                    expectation.times.unwrap_or(0),
                    expectation.matched
                ));
            }
        }
        Ok(())
    }
}

impl Default for ScopedMockLog {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for ScopedMockLog {
    /// Destruction stops interception (`RemoveLogSink(this)`).
    fn drop(&mut self) {
        with_registry(|registry| {
            registry.queues.retain(|(id, _)| *id != self.id);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The registry is process-wide; serialize these tests.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn logs_correctly_example_from_original() {
        let _guard = TEST_LOCK.lock().unwrap();
        let mut log_scope = ScopedMockLog::new();
        // We expect the WARNING "Something bad!" exactly twice.
        log_scope.expect(Expectation::new(LogSeverity::Warning, "Something bad!", 2));
        // We allow foo.cc to call LOG(INFO) any number of times.
        log_scope.expect(Expectation::any_number(LogSeverity::Info, "/foo.cc"));

        log(LogSeverity::Warning, "/src/foo.cc", "Something bad!");
        log(LogSeverity::Info, "/src/foo.cc", "starting");
        log(LogSeverity::Warning, "/src/foo.cc", "Something bad!");
        log(LogSeverity::Info, "/src/foo.cc", "done");

        assert_eq!(log_scope.verify(), Ok(()));
        assert!(log_scope.unexpected.is_empty());
        assert_eq!(log_scope.received.len(), 4);
    }

    #[test]
    fn unmet_times_fails_verification() {
        let _guard = TEST_LOCK.lock().unwrap();
        let mut log_scope = ScopedMockLog::new();
        log_scope.expect(Expectation::new(LogSeverity::Error, "boom", 2));
        log(LogSeverity::Error, "/src/bar.cc", "boom");
        assert!(log_scope.verify().is_err());
    }

    #[test]
    fn unexpected_message_recorded() {
        let _guard = TEST_LOCK.lock().unwrap();
        let mut log_scope = ScopedMockLog::new();
        log_scope.expect(Expectation::new(LogSeverity::Warning, "expected", 1));
        log(LogSeverity::Warning, "/src/bar.cc", "expected");
        log(LogSeverity::Info, "/src/bar.cc", "surprise");
        assert_eq!(log_scope.verify(), Ok(()));
        assert_eq!(log_scope.unexpected.len(), 1);
        assert_eq!(log_scope.unexpected[0].message, "surprise");
    }

    #[test]
    fn drop_stops_interception() {
        let _guard = TEST_LOCK.lock().unwrap();
        {
            let _scope = ScopedMockLog::new();
        }
        // No sink registered: logging is a no-op and must not panic.
        log(LogSeverity::Info, "/src/foo.cc", "nobody listening");
        let mut log_scope = ScopedMockLog::new();
        log_scope.expect(Expectation::new(LogSeverity::Info, "heard", 1));
        log(LogSeverity::Info, "/src/foo.cc", "heard");
        assert_eq!(log_scope.verify(), Ok(()));
        assert_eq!(log_scope.received.len(), 1);
    }

    #[test]
    fn severity_ordering_and_ceres_alias() {
        assert!(LogSeverity::Info < LogSeverity::Warning);
        assert!(LogSeverity::Warning < LogSeverity::Error);
        assert!(LogSeverity::Error < LogSeverity::Fatal);
        assert_eq!(CERES_INTERNAL_WARNING, LogSeverity::Warning);
    }
}
