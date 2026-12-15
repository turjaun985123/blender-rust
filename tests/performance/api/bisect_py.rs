//! Bisect a performance regression over a commit range.
//! Rust conversion of upstream Blender `tests/performance/api/bisect.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/performance/api/bisect.py";
pub const ORIGINAL_LINES: u32 = 290;
pub const STATUS: &str = "written-partial: git commit queries and build/run callback are injected stand-ins";


use std::collections::HashMap;
pub const SECONDS_PER_DAY: i64 = 86400;
/// Format Unix timestamp as `YYYY-MM-DD HH:MM:SS` in UTC (civil-date algorithm).
pub fn date_str(ts: i64) -> String {
    let days = ts.div_euclid(SECONDS_PER_DAY);
    let secs = ts.rem_euclid(SECONDS_PER_DAY);
    let (h, m, s) = (secs / 3600, (secs % 3600) / 60, secs % 60);
    // Howard Hinnant civil_from_days.
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe/1460 + doe/36524 - doe/146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365*yoe + yoe/4 - yoe/100);
    let mp = (5*doy + 2) / 153;
    let d = doy - (153*mp + 2)/5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if mo <= 2 { y + 1 } else { y };
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{m:02}:{s:02}")
}
pub fn passes_threshold(value: f64, success: &str, threshold: f64) -> bool {
    match success { "greater_than" => value > threshold, "less_than" => value < threshold, _ => false }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct BisectProgress { pub min_index: usize, pub max_index: usize }
impl BisectProgress { pub fn remaining(&self) -> usize { self.max_index.saturating_sub(self.min_index) } }

pub type Commit = (String, i64);
/// Outcome of testing one commit: (average value, status).
/// Statuses: pass/fail/skip/build_error/no_output/run_error.
pub struct Bisect<F: FnMut(&str, i64) -> (Option<f64>, String)> {
    pub test_commit_cb: F, pub start_ts: i64, pub end_ts: i64,
    pub commit_status: HashMap<String, String>,
    pub last_good: Option<String>, pub first_bad: Option<String>,
    /// Commits in window, supplied by the environment stand-in.
    pub commits: Vec<Commit>,
}
impl<F: FnMut(&str, i64) -> (Option<f64>, String)> Bisect<F> {
    pub fn new(cb: F, start_ts: i64, end_ts: i64, commits: Vec<Commit>) -> Self {
        Self { test_commit_cb: cb, start_ts, end_ts, commit_status: HashMap::new(), last_good: None, first_bad: None, commits }
    }
    fn update_progress(progress: &mut Option<BisectProgress>, min: usize, max: usize) {
        if let Some(p) = progress { p.min_index = min; p.max_index = max; }
    }
    pub fn run(&mut self, progress: &mut Option<BisectProgress>) {
        self.run_per_day(progress);
        if self.first_bad.is_some() { self.run_single_day(progress); }
    }
    fn test_one(&mut self, hash: &str, ts: i64) -> String {
        let (_, status) = (self.test_commit_cb)(hash, ts);
        match status.as_str() {
            "pass" => { self.last_good = Some(hash.into()); self.commit_status.insert(hash.into(), "pass".into()); }
            "fail" => { self.first_bad = Some(hash.into()); self.commit_status.insert(hash.into(), "fail".into()); }
            _ => {}
        }
        status
    }
    fn run_per_day(&mut self, progress: &mut Option<BisectProgress>) {
        // Day windows, up to three tested commits per day, stop a day once
        // a known-status commit is reached.
        let mut windows: Vec<Vec<Commit>> = Vec::new();
        let mut day_ts = self.start_ts;
        while day_ts < self.end_ts {
            let next = day_ts + SECONDS_PER_DAY;
            windows.push(self.commits.iter().filter(|(_, ts)| *ts >= day_ts && *ts < next).cloned().collect());
            day_ts = next;
        }
        let total: usize = windows.iter().map(|w| w.len()).sum();
        Self::update_progress(progress, 0, total);
        let mut consumed = 0usize; let mut last_tested: Option<String> = None;
        for window in windows {
            Self::update_progress(progress, consumed, total);
            consumed += window.len();
            let mut attempts = 0;
            for (hash, ts) in window {
                if Some(&hash) == last_tested.as_ref() || attempts >= 3 { break; }
                if self.commit_status.contains_key(&hash) { break; }
                attempts += 1;
                let status = self.test_one(&hash, ts);
                if matches!(status.as_str(), "build_error"|"no_output"|"run_error"|"skip") { continue; }
                last_tested = Some(hash);
            }
        }
    }
    fn run_single_day(&mut self, progress: &mut Option<BisectProgress>) {
        // Binary search between last_good (exclusive) and first_bad (inclusive)
        // over the ordered commit list; falls back to a forward scan when
        // midpoints keep failing to build/run.
        let hashes: Vec<Commit> = self.commits.clone();
        let mut lo = self.last_good.as_ref().and_then(|g| hashes.iter().position(|(h,_)| h == g)).map(|i| i + 1).unwrap_or(0);
        let mut hi = self.first_bad.as_ref().and_then(|b| hashes.iter().position(|(h,_)| h == b)).unwrap_or(hashes.len().saturating_sub(1));
        Self::update_progress(progress, lo, hi);
        let mut scan_failures = 0;
        while lo < hi {
            let mid = (lo + hi) / 2;
            let (hash, ts) = hashes[mid].clone();
            if self.commit_status.contains_key(&hash) { lo = mid + 1; continue; }
            let status = self.test_one(&hash, ts);
            match status.as_str() {
                "pass" => lo = mid + 1,
                "fail" => hi = mid,
                _ => {
                    scan_failures += 1;
                    if scan_failures >= 3 {
                        if let (Some(a), Some(b)) = self.forward_scan(&hashes, lo, hi) { lo = a; hi = b; } else { break; }
                        scan_failures = 0;
                    } else { lo = mid + 1; }
                }
            }
            Self::update_progress(progress, lo, hi);
        }
    }
    fn forward_scan(&mut self, hashes: &[Commit], start: usize, max: usize) -> (Option<usize>, Option<usize>) {
        for i in start..=max.min(hashes.len().saturating_sub(1)) {
            let (hash, ts) = hashes[i].clone();
            if self.commit_status.contains_key(&hash) { continue; }
            match self.test_one(&hash, ts).as_str() {
                "fail" => return (Some(start), Some(i)),
                "pass" => return (Some(i + 1), Some(max)),
                _ => continue,
            }
        }
        (None, None)
    }
    /// Build+run one commit via injected closures; classify the outcome.
    pub fn run_commit<B, R>(build_ok: B, run: R, success: &str, threshold: f64) -> (Option<f64>, &'static str)
    where B: FnOnce() -> Option<&'static str>, R: FnOnce() -> Result<Vec<f64>, &'static str> {
        if let Some(err) = build_ok() { return (None, err); } // "skip" / "build_error"
        match run() {
            Err(e) => (None, e), // "no_output" / "run_error"
            Ok(values) if values.is_empty() => (None, "no_output"),
            Ok(values) => {
                let avg = values.iter().sum::<f64>() / values.len() as f64;
                (Some(avg), if passes_threshold(avg, success, threshold) { "pass" } else { "fail" })
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn dates() { assert_eq!(date_str(0), "1970-01-01 00:00:00"); assert_eq!(date_str(1700000000), "2023-11-14 22:13:20"); }
    #[test] fn thresholds() { assert!(passes_threshold(2.0,"greater_than",1.0)); assert!(passes_threshold(0.5,"less_than",1.0)); assert!(!passes_threshold(2.0,"?",1.0)); }
    #[test] fn finds_first_bad() {
        let commits: Vec<Commit> = (0..8).map(|i| (format!("c{i}"), i * 3600)).collect();
        let mut b = Bisect::new(|h: &str, _| {
            let n: i64 = h[1..].parse().unwrap();
            (Some(n as f64), if n < 5 { "pass".into() } else { "fail".into() })
        }, 0, SECONDS_PER_DAY, commits);
        let mut p = Some(BisectProgress::default());
        b.run(&mut p);
        assert_eq!(b.first_bad.as_deref(), Some("c5"));
        assert_eq!(b.last_good.as_deref(), Some("c4"));
    }
    #[test] fn run_commit_classifies() {
        assert_eq!(Bisect::<fn(&str,i64)->(Option<f64>,String)>::run_commit(|| Some("build_error"), || Ok(vec![1.0]), "less_than", 2.0).1, "build_error");
        assert_eq!(Bisect::<fn(&str,i64)->(Option<f64>,String)>::run_commit(|| None, || Ok(vec![1.0,3.0]), "less_than", 3.0), (Some(2.0), "pass"));
    }
}
