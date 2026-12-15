//! Rust port of `extern/gtest/include/gtest/internal/gtest-port.h`.
//! Third-party: GoogleTest, Copyright Google Inc., BSD-3-Clause.
//! Portability layer: platform detection, logging, regex (`RE`), threads,
//! mutexes, thread-locals, character classification, type-with-size.
pub const ORIGINAL_PATH: &str = "extern/gtest/include/gtest/internal/gtest-port.h";
pub const ORIGINAL_LINES: u32 = 2540;
pub const STATUS: &str = "written-partial: POSIX/Windows RE engine internals, Windows/Fuchsia threading and handle types, absl type aliases unported";

use std::sync::{Mutex as StdMutex, MutexGuard, OnceLock};
use std::time::Duration;

/// Platform flags mirroring the `GTEST_OS_*` macro family.
pub mod os {
    pub const IS_LINUX: bool = cfg!(target_os = "linux");
    pub const IS_MAC: bool = cfg!(target_os = "macos");
    pub const IS_WINDOWS: bool = cfg!(target_os = "windows");
    pub const IS_ANDROID: bool = cfg!(target_os = "android");
    pub const IS_IOS: bool = cfg!(target_os = "ios");
    pub const IS_FUCHSIA: bool = cfg!(target_os = "fuchsia");
    pub const IS_POSIX: bool = cfg!(unix);
    pub const HAS_PTHREAD: bool = cfg!(unix);
    pub const HAS_DEATH_TEST: bool = cfg!(any(unix, windows));
    pub const HAS_STREAM_REDIRECTION: bool = cfg!(unix);
    pub const HAS_CLONE: bool = cfg!(target_os = "linux");
}

/// `GTestLogSeverity`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum GTestLogSeverity { Info, Warning, Error, Fatal }

/// `GTestLog`: severity-tagged log line; `Fatal` aborts in the original
/// after flushing — here it is recorded and the caller decides.
#[derive(Clone, Debug)]
pub struct GTestLog {
    pub severity: GTestLogSeverity,
    pub file: String,
    pub line: i32,
    pub message: String,
}
impl GTestLog {
    pub fn new(severity: GTestLogSeverity, file: &str, line: i32, message: String) -> Self {
        Self { severity, file: file.to_owned(), line, message }
    }
    pub fn format(&self) -> String {
        let tag = match self.severity {
            GTestLogSeverity::Info => "INFO",
            GTestLogSeverity::Warning => "WARNING",
            GTestLogSeverity::Error => "ERROR",
            GTestLogSeverity::Fatal => "FATAL",
        };
        format!("[{tag}] {}:{}: {}", self.file, self.line, self.message)
    }
    pub fn emit(&self) { eprintln!("{}", self.format()); }
}

/// Character classification (`IsAlpha`, `IsAlNum`, `IsDigit`, ...),
/// ASCII-only and locale-independent like the originals.
pub fn is_alpha(c: char) -> bool { c.is_ascii_alphabetic() }
pub fn is_alnum(c: char) -> bool { c.is_ascii_alphanumeric() }
pub fn is_digit(c: char) -> bool { c.is_ascii_digit() }
pub fn is_space(c: char) -> bool { matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0b' | '\x0c') }
pub fn is_ascii_punct(c: char) -> bool { c.is_ascii_punctuation() }
pub fn is_ascii_word_char(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }
pub fn to_lower(c: char) -> char { c.to_ascii_lowercase() }
pub fn to_upper(c: char) -> char { c.to_ascii_uppercase() }

/// `TypeWithSize<N>`: integer type of exactly N bytes.
pub trait TypeWithSize<const N: usize> { type Type; }
impl TypeWithSize<1> for () { type Type = u8; }
impl TypeWithSize<2> for () { type Type = u16; }
impl TypeWithSize<4> for () { type Type = u32; }
impl TypeWithSize<8> for () { type Type = u64; }
pub type BiggestInt = i64;
pub type TimeInMillis = i64;

/// `RE`: regular expression with `FullMatch`/`PartialMatch`. Supports the
/// POSIX-ERE subset GoogleTest documents for death-test output matching:
/// literals, `.`, `*`, `+`, `?`, `[...]`, `^`, `$`, `|`, `(...)`, escapes.
/// Implemented as a backtracking matcher over a tiny AST.
#[derive(Clone, Debug)]
pub struct Re { pattern: String, ast: Node }

#[derive(Clone, Debug)]
enum Node {
    Empty,
    Char(char),
    AnyChar,
    Class { negated: bool, ranges: Vec<(char, char)> },
    Concat(Vec<Node>),
    Alt(Vec<Node>),
    Repeat { node: Box<Node>, min: u32, max: Option<u32> },
    AnchorStart,
    AnchorEnd,
}

struct Parser<'a> { chars: Vec<char>, pos: usize, _src: &'a str }
impl Parser<'_> {
    fn peek(&self) -> Option<char> { self.chars.get(self.pos).copied() }
    fn bump(&mut self) -> Option<char> {
        let c = self.peek();
        if c.is_some() { self.pos += 1; }
        c
    }
    fn parse_alt(&mut self) -> Result<Node, String> {
        let mut alts = vec![self.parse_concat()?];
        while self.peek() == Some('|') {
            self.bump();
            alts.push(self.parse_concat()?);
        }
        Ok(if alts.len() == 1 { alts.pop().unwrap() } else { Node::Alt(alts) })
    }
    fn parse_concat(&mut self) -> Result<Node, String> {
        let mut seq = Vec::new();
        while let Some(c) = self.peek() {
            if c == '|' || c == ')' { break; }
            let atom = self.parse_atom()?;
            seq.push(match self.peek() {
                Some('*') => { self.bump(); Node::Repeat { node: Box::new(atom), min: 0, max: None } }
                Some('+') => { self.bump(); Node::Repeat { node: Box::new(atom), min: 1, max: None } }
                Some('?') => { self.bump(); Node::Repeat { node: Box::new(atom), min: 0, max: Some(1) } }
                _ => atom,
            });
        }
        Ok(match seq.len() {
            0 => Node::Empty,
            1 => seq.pop().unwrap(),
            _ => Node::Concat(seq),
        })
    }
    fn parse_atom(&mut self) -> Result<Node, String> {
        match self.bump() {
            None => Err("unexpected end of pattern".into()),
            Some('.') => Ok(Node::AnyChar),
            Some('^') => Ok(Node::AnchorStart),
            Some('$') => Ok(Node::AnchorEnd),
            Some('(') => {
                let inner = self.parse_alt()?;
                if self.bump() != Some(')') { return Err("missing )".into()); }
                Ok(inner)
            }
            Some('[') => {
                let negated = if self.peek() == Some('^') { self.bump(); true } else { false };
                let mut ranges = Vec::new();
                loop {
                    let lo = self.bump().ok_or("missing ]")?;
                    if lo == ']' && !ranges.is_empty() { break; }
                    if self.peek() == Some('-')
                        && self.chars.get(self.pos + 1).is_some_and(|&c| c != ']')
                    {
                        self.bump();
                        let hi = self.bump().ok_or("missing ]")?;
                        ranges.push((lo, hi));
                    } else {
                        ranges.push((lo, lo));
                    }
                }
                Ok(Node::Class { negated, ranges })
            }
            Some('\\') => match self.bump() {
                Some('d') => Ok(Node::Class { negated: false, ranges: vec![('0', '9')] }),
                Some('w') => Ok(Node::Class {
                    negated: false,
                    ranges: vec![('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')],
                }),
                Some('s') => Ok(Node::Class {
                    negated: false,
                    ranges: vec![(' ', ' '), ('\t', '\t'), ('\n', '\n')],
                }),
                Some(c) => Ok(Node::Char(c)),
                None => Err("trailing backslash".into()),
            },
            Some(c) => Ok(Node::Char(c)),
        }
    }
}

/// Match `node` against `text[pos..]`, calling `k(end)` for each success;
/// returns true if any continuation succeeds (backtracking).
fn match_node(node: &Node, text: &[char], pos: usize, k: &mut dyn FnMut(usize) -> bool) -> bool {
    match node {
        Node::Empty => k(pos),
        Node::Char(c) => pos < text.len() && text[pos] == *c && k(pos + 1),
        Node::AnyChar => pos < text.len() && text[pos] != '\n' && k(pos + 1),
        Node::Class { negated, ranges } => {
            pos < text.len()
                && (ranges.iter().any(|(lo, hi)| *lo <= text[pos] && text[pos] <= *hi) != *negated)
                && k(pos + 1)
        }
        Node::AnchorStart => pos == 0 && k(pos),
        Node::AnchorEnd => pos == text.len() && k(pos),
        Node::Alt(alts) => alts.iter().any(|a| match_node(a, text, pos, k)),
        Node::Concat(seq) => match_seq(seq, 0, text, pos, k),
        Node::Repeat { node, min, max } => {
            match_repeat(node, *min, *max, 0, text, pos, k)
        }
    }
}
fn match_seq(seq: &[Node], idx: usize, text: &[char], pos: usize,
             k: &mut dyn FnMut(usize) -> bool) -> bool {
    if idx == seq.len() { return k(pos); }
    match_node(&seq[idx], text, pos, &mut |next| match_seq(seq, idx + 1, text, next, k))
}
fn match_repeat(node: &Node, min: u32, max: Option<u32>, count: u32,
                text: &[char], pos: usize, k: &mut dyn FnMut(usize) -> bool) -> bool {
    // Greedy: try consuming one more first, then stopping.
    if max.is_none_or(|m| count < m) {
        let progressed = match_node(node, text, pos, &mut |next| {
            next > pos && match_repeat(node, min, max, count + 1, text, next, k)
        });
        if progressed { return true; }
    }
    count >= min && k(pos)
}

impl Re {
    pub fn new(pattern: &str) -> Result<Self, String> {
        let mut parser = Parser { chars: pattern.chars().collect(), pos: 0, _src: pattern };
        let ast = parser.parse_alt()?;
        if parser.pos != parser.chars.len() {
            return Err(format!("unexpected character in pattern {pattern:?}"));
        }
        Ok(Self { pattern: pattern.to_owned(), ast })
    }
    pub fn pattern(&self) -> &str { &self.pattern }
    /// Whole string matches (original `RE::FullMatch`).
    pub fn full_match(&self, text: &str) -> bool {
        let chars: Vec<char> = text.chars().collect();
        match_node(&self.ast, &chars, 0, &mut |end| end == chars.len())
    }
    /// Some substring matches (original `RE::PartialMatch`).
    pub fn partial_match(&self, text: &str) -> bool {
        let chars: Vec<char> = text.chars().collect();
        (0..=chars.len()).any(|start| match_node(&self.ast, &chars, start, &mut |_| true))
    }
}

/// `Mutex` / `GTestMutexLock`: RAII lock over a std mutex.
pub struct GTestMutex<T> { inner: StdMutex<T> }
impl<T> GTestMutex<T> {
    pub const fn new(value: T) -> Self { Self { inner: StdMutex::new(value) } }
    pub fn lock(&self) -> MutexGuard<'_, T> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }
}
pub type MutexLock<'a, T> = MutexGuard<'a, T>;

/// `Notification`: one-shot event (original wraps a condition variable).
#[derive(Default)]
pub struct Notification {
    state: StdMutex<bool>,
    condvar: std::sync::Condvar,
}
impl Notification {
    pub fn new() -> Self { Self::default() }
    pub fn notify(&self) {
        *self.state.lock().unwrap() = true;
        self.condvar.notify_all();
    }
    pub fn has_been_notified(&self) -> bool { *self.state.lock().unwrap() }
    pub fn wait_for_notification(&self) {
        let mut guard = self.state.lock().unwrap();
        while !*guard { guard = self.condvar.wait(guard).unwrap(); }
    }
    pub fn wait_for_notification_with_timeout(&self, timeout: Duration) -> bool {
        let guard = self.state.lock().unwrap();
        let (guard, _) = self.condvar
            .wait_timeout_while(guard, timeout, |notified| !*notified)
            .unwrap();
        *guard
    }
}

/// `ThreadWithParam<T>`: spawn a thread running `func(param)`, joinable.
pub struct ThreadWithParam<T> {
    handle: Option<std::thread::JoinHandle<T>>,
}
impl<T: Send + 'static> ThreadWithParam<T> {
    pub fn new<P: Send + 'static>(param: P, func: impl FnOnce(P) -> T + Send + 'static) -> Self {
        Self { handle: Some(std::thread::spawn(move || func(param))) }
    }
    pub fn join(mut self) -> std::thread::Result<T> {
        self.handle.take().expect("joined twice").join()
    }
}

/// Thread-safe lazy initialisation (`ThreadSafeLazyInit`): run `init` once.
pub fn thread_safe_lazy_init<T: Send + Sync>(
    cell: &OnceLock<T>, init: impl FnOnce() -> T,
) -> &T {
    cell.get_or_init(init)
}

/// Sleep helper (`SleepMilliseconds`).
pub fn sleep_milliseconds(ms: u64) { std::thread::sleep(Duration::from_millis(ms)); }

/// Elapsed-time helper (`GetTimeInMillis`): monotonic milliseconds.
pub fn get_time_in_millis() -> TimeInMillis {
    static START: OnceLock<std::time::Instant> = OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_millis() as TimeInMillis
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn regex_full_and_partial() {
        let re = Re::new(r"a[0-9]+b").unwrap();
        assert!(re.full_match("a123b"));
        assert!(!re.full_match("xa123b"));
        assert!(re.partial_match("xa123by"));
        assert!(Re::new("^(foo|bar)$").unwrap().full_match("bar"));
        assert!(Re::new("ab*c").unwrap().full_match("ac"));
        assert!(Re::new("[^0-9]+").unwrap().full_match("abc"));
        assert!(Re::new("(").is_err());
    }
    #[test]
    fn notification_and_thread() {
        let n = Notification::new();
        assert!(!n.has_been_notified());
        n.notify();
        assert!(n.wait_for_notification_with_timeout(Duration::from_millis(1)));
        let t = ThreadWithParam::new(21, |v| v * 2);
        assert_eq!(t.join().unwrap(), 42);
        assert!(is_alpha('x') && is_digit('3') && is_ascii_word_char('_'));
    }
}
