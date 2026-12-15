//! Rust port of `extern/gtest/src/gtest-death-test.cc`.
//! Third-party: GoogleTest, Copyright Google Inc., BSD-3-Clause.
//! Death-test evaluation: run a statement in a child process, classify how
//! it died, and match its stderr against a regex. The child is spawned by
//! re-executing a helper command (the portable core of the original's
//! fork/exec styles); outcome classification and message formatting follow
//! the original.
pub const ORIGINAL_PATH: &str = "extern/gtest/src/gtest-death-test.cc";
pub const ORIGINAL_LINES: u32 = 1587;
pub const STATUS: &str = "written-partial: fork/no-exec and Windows/Fuchsia death-test child implementations, signal-handler plumbing unported";

use std::io::Read;
use std::process::{Command, Stdio};

/// How a death test child terminated (`DeathTestOutcome` in the original,
/// refined by `ExitedUnsuccessfully`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeathTestOutcome {
    /// Child died as expected and stderr matched.
    Passed,
    /// Child returned normally instead of dying.
    Returned,
    /// Child threw an exception (modelled as exit code 70 / marker).
    Threw,
    /// Child died but stderr did not match the regex.
    DiedButOutputMismatch,
    /// Child died but with a different status than expected.
    DiedButWrongStatus,
    /// Internal error running the child.
    InternalError,
}

impl DeathTestOutcome {
    pub fn passed(self) -> bool { self == DeathTestOutcome::Passed }
}

/// Exit status summary (`ExitSummary`): either an exit code or a signal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExitSummary {
    Exited(i32),
    Signaled(i32),
    Unknown,
}

impl ExitSummary {
    pub fn from_status(status: &std::process::ExitStatus) -> Self {
        if let Some(code) = status.code() {
            return ExitSummary::Exited(code);
        }
        #[cfg(unix)]
        {
            use std::os::unix::process::ExitStatusExt;
            if let Some(signal) = status.signal() {
                return ExitSummary::Signaled(signal);
            }
        }
        ExitSummary::Unknown
    }
    /// Original `ExitedUnsuccessfully`: non-zero exit or death by signal.
    pub fn exited_unsuccessfully(&self) -> bool {
        match self {
            ExitSummary::Exited(code) => *code != 0,
            ExitSummary::Signaled(_) => true,
            ExitSummary::Unknown => false,
        }
    }
    pub fn describe(&self) -> String {
        match self {
            ExitSummary::Exited(code) => format!("exited with status {code}"),
            ExitSummary::Signaled(sig) => format!("terminated by signal {sig}"),
            ExitSummary::Unknown => "terminated with unknown status".into(),
        }
    }
}

/// Expected death predicate: any unsuccessful exit, a specific exit code,
/// or a specific signal (original `ExitedWithCode` / `KilledBySignal`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeathPredicate {
    AnyUnsuccessful,
    ExitedWithCode(i32),
    KilledBySignal(i32),
}

impl DeathPredicate {
    pub fn matches(&self, summary: &ExitSummary) -> bool {
        match (self, summary) {
            (DeathPredicate::AnyUnsuccessful, s) => s.exited_unsuccessfully(),
            (DeathPredicate::ExitedWithCode(code), ExitSummary::Exited(actual)) => {
                code == actual
            }
            (DeathPredicate::KilledBySignal(sig), ExitSummary::Signaled(actual)) => {
                sig == actual
            }
            _ => false,
        }
    }
}

/// Minimal regex check for death-test stderr: the original uses `RE`
/// partial match. Supports literals, `.`, `*`, `+`, `?`, `[...]`, `^`, `$`
/// via a small backtracking matcher (full engine lives in gtest-port).
pub fn stderr_matches(pattern: &str, text: &str) -> bool {
    // Anchored search at every offset, like RE::PartialMatch.
    let pat: Vec<char> = pattern.chars().collect();
    let txt: Vec<char> = text.chars().collect();
    (0..=txt.len()).any(|start| match_here(&pat, 0, &txt, start))
}

fn match_here(pat: &[char], mut pi: usize, txt: &[char], mut ti: usize) -> bool {
    while pi < pat.len() {
        match pat[pi] {
            '$' if pi == pat.len() - 1 => return ti == txt.len(),
            '^' if pi == 0 => {
                if ti != 0 { return false; }
                pi += 1;
            }
            c => {
                // Determine the atom matcher and optional quantifier.
                let (atom_len, matches): (usize, Box<dyn Fn(char) -> bool>) = match c {
                    '.' => (1, Box::new(|ch| ch != '\n')),
                    '[' => {
                        let mut j = pi + 1;
                        let negated = j < pat.len() && pat[j] == '^';
                        if negated { j += 1; }
                        let start = j;
                        while j < pat.len() && pat[j] != ']' { j += 1; }
                        let class: Vec<char> = pat[start..j].to_vec();
                        (j - pi + 1, Box::new(move |ch| {
                            let mut hit = false;
                            let mut k = 0;
                            while k < class.len() {
                                if k + 2 < class.len() && class[k + 1] == '-' {
                                    hit |= class[k] <= ch && ch <= class[k + 2];
                                    k += 3;
                                } else {
                                    hit |= class[k] == ch;
                                    k += 1;
                                }
                            }
                            hit != negated
                        }))
                    }
                    '\\' if pi + 1 < pat.len() => {
                        let lit = pat[pi + 1];
                        (2, Box::new(move |ch| ch == lit))
                    }
                    lit => (1, Box::new(move |ch| ch == lit)),
                };
                let quantifier = pat.get(pi + atom_len).copied();
                match quantifier {
                    Some('*') | Some('+') | Some('?') => {
                        let min = usize::from(quantifier == Some('+'));
                        let max = if quantifier == Some('?') { 1 } else { usize::MAX };
                        let mut count = 0;
                        while count < max && ti + count < txt.len()
                            && matches(txt[ti + count])
                        {
                            count += 1;
                        }
                        // Backtrack from greedy down to min.
                        let mut take = count;
                        loop {
                            if take >= min
                                && match_here(pat, pi + atom_len + 1, txt, ti + take)
                            {
                                return true;
                            }
                            if take == 0 { return false; }
                            take -= 1;
                        }
                    }
                    _ => {
                        if ti >= txt.len() || !matches(txt[ti]) { return false; }
                        ti += 1;
                        pi += atom_len;
                    }
                }
            }
        }
    }
    true
}

/// Result of running one death test.
#[derive(Clone, Debug)]
pub struct DeathTestResult {
    pub outcome: DeathTestOutcome,
    pub summary: ExitSummary,
    pub stderr: String,
    pub message: String,
}

/// Format the failure message the way `FormatDeathTestOutput` does:
/// statement outcome first, then the captured stderr indented.
pub fn format_death_test_output(statement: &str, result: &DeathTestResult) -> String {
    let mut out = format!(
        "Death test: {statement}\n    Result: {}\n",
        match result.outcome {
            DeathTestOutcome::Passed => "died as expected",
            DeathTestOutcome::Returned => "returned",
            DeathTestOutcome::Threw => "threw an exception",
            DeathTestOutcome::DiedButOutputMismatch => {
                "died but not with expected error"
            }
            DeathTestOutcome::DiedButWrongStatus => "died but not with expected status",
            DeathTestOutcome::InternalError => "internal error",
        }
    );
    out.push_str(&format!("    {}\n", result.summary.describe()));
    out.push_str("Error msg:\n");
    for line in result.stderr.lines() {
        out.push_str(&format!("[  DEATH   ] {line}\n"));
    }
    out
}

/// Run `command` as the death-test child and evaluate it against
/// `predicate` and the stderr `pattern`.
pub fn run_death_test(
    statement: &str,
    command: &mut Command,
    predicate: DeathPredicate,
    pattern: &str,
) -> DeathTestResult {
    let spawned = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(e) => {
            return DeathTestResult {
                outcome: DeathTestOutcome::InternalError,
                summary: ExitSummary::Unknown,
                stderr: String::new(),
                message: format!("failed to spawn death test child: {e}"),
            };
        }
    };
    let mut stderr = String::new();
    if let Some(mut pipe) = child.stderr.take() {
        let _ = pipe.read_to_string(&mut stderr);
    }
    let status = child.wait();
    let summary = match &status {
        Ok(s) => ExitSummary::from_status(s),
        Err(_) => ExitSummary::Unknown,
    };
    let outcome = if status.is_err() {
        DeathTestOutcome::InternalError
    } else if !summary.exited_unsuccessfully() {
        DeathTestOutcome::Returned
    } else if !predicate.matches(&summary) {
        DeathTestOutcome::DiedButWrongStatus
    } else if !stderr_matches(pattern, &stderr) {
        DeathTestOutcome::DiedButOutputMismatch
    } else {
        DeathTestOutcome::Passed
    };
    let mut result = DeathTestResult {
        outcome,
        summary,
        stderr,
        message: String::new(),
    };
    result.message = format_death_test_output(statement, &result);
    result
}

/// `DeathTestThreadWarning`: death tests with other threads running are
/// unsafe under fork; the original warns. Returns the warning if needed.
pub fn death_test_thread_warning(thread_count: usize) -> Option<String> {
    (thread_count > 1).then(|| {
        format!(
            "[  WARNING ] Death tests use fork(), which is unsafe particularly \
             in a threaded context. For this test, Google Test detected \
             {thread_count} threads."
        )
    })
}

/// Flag value selecting the death-test style (`--gtest_death_test_style`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeathTestStyle { Fast, Threadsafe }
impl DeathTestStyle {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "fast" => Some(DeathTestStyle::Fast),
            "threadsafe" => Some(DeathTestStyle::Threadsafe),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn outcome_classification() {
        assert!(ExitSummary::Exited(1).exited_unsuccessfully());
        assert!(!ExitSummary::Exited(0).exited_unsuccessfully());
        assert!(ExitSummary::Signaled(6).exited_unsuccessfully());
        assert!(DeathPredicate::ExitedWithCode(3).matches(&ExitSummary::Exited(3)));
        assert!(!DeathPredicate::KilledBySignal(6).matches(&ExitSummary::Exited(6)));
        assert!(stderr_matches("fatal.*error", "a fatal error occurred"));
        assert!(!stderr_matches("^fatal", "a fatal error"));
        assert!(death_test_thread_warning(1).is_none());
        assert!(death_test_thread_warning(4).is_some());
    }
}
