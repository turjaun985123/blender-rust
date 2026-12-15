//! Report `*DEPRECATED* YYYY/MM/DD info` markers, flagging those whose removal date has passed.
//!
//! Converted from upstream Blender `tools/check_source/check_deprecated.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_source/check_deprecated.py";
pub const ORIGINAL_LINES: u32 = 179;
pub const STATUS: &str = "written";


pub const SKIP_DIRS: &[&str] = &["extern", "lib", "tests"];
pub const DEPRECATED_ID: &str = "*DEPRECATED*";

pub mod term_colors {
    pub const HEADER: &str = "\u{1b}[95m";
    pub const OKBLUE: &str = "\u{1b}[94m";
    pub const OKCYAN: &str = "\u{1b}[96m";
    pub const OKGREEN: &str = "\u{1b}[92m";
    pub const WARNING: &str = "\u{1b}[93m";
    pub const FAIL: &str = "\u{1b}[91m";
    pub const ENDC: &str = "\u{1b}[0m";
    pub const BOLD: &str = "\u{1b}[1m";
    pub const UNDERLINE: &str = "\u{1b}[4m";
}

pub fn extension(filename: &str) -> &str {
    match filename.rfind('.') {
        Some(i) if !filename[i..].contains('/') => &filename[i..],
        _ => "",
    }
}

pub fn is_c_header(filename: &str) -> bool {
    matches!(extension(filename), ".h" | ".hh" | ".hpp" | ".hxx")
}

pub fn is_c(filename: &str) -> bool {
    matches!(extension(filename), ".c" | ".cc" | ".cpp" | ".cxx" | ".m" | ".mm" | ".rc" | ".inl")
}

pub fn is_c_any(filename: &str) -> bool {
    is_c(filename) || is_c_header(filename)
}

pub fn is_py(filename: &str) -> bool {
    extension(filename) == ".py"
}

pub fn is_source_any(filename: &str) -> bool {
    is_c_any(filename) || is_py(filename)
}

/// Walk decision: hidden directories are pruned, files filtered by the
/// caller's predicate (upstream `source_list`).
pub fn keep_dir(name: &str) -> bool {
    !name.starts_with('.')
}

pub fn is_skipped(rel_path: &str) -> bool {
    SKIP_DIRS.iter().any(|d| {
        rel_path == *d || rel_path.starts_with(&format!("{d}/"))
    })
}

/// A calendar date (proleptic Gregorian) with day arithmetic, standing
/// in for `datetime` without an external crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    pub year: i64,
    pub month: u32,
    pub day: u32,
}

impl Date {
    pub fn new(year: i64, month: u32, day: u32) -> Option<Self> {
        if !(1..=12).contains(&month) || day == 0 || day > Self::days_in_month(year, month) {
            return None;
        }
        Some(Self { year, month, day })
    }
    fn is_leap(year: i64) -> bool {
        (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
    }
    fn days_in_month(year: i64, month: u32) -> u32 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 => if Self::is_leap(year) { 29 } else { 28 },
            _ => 0,
        }
    }
    /// Days since civil epoch (Howard Hinnant's algorithm).
    pub fn to_days(self) -> i64 {
        let y = if self.month <= 2 { self.year - 1 } else { self.year };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let mp = ((self.month + 9) % 12) as i64;
        let doy = (153 * mp + 2) / 5 + self.day as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146097 + doe - 719468
    }
    pub fn days_until(self, other: Date) -> i64 {
        other.to_days() - self.to_days()
    }
}

impl std::fmt::Display for Date {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:04}/{:02}/{:02}", self.year, self.month, self.day)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deprecation {
    pub date: Date,
    pub file: String,
    pub line: usize,
    pub info: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanIssue {
    PoorlyFormatted { file: String, line: usize, parts: Vec<String> },
    Error { file: String, line: usize },
}

/// Scan one file's text for deprecation markers. The marker line is
/// `*DEPRECATED* YYYY/MM/DD info`, with a trailing `*/` stripped.
pub fn scan_text(file: &str, text: &str) -> (Vec<Deprecation>, Vec<ScanIssue>) {
    let mut found = Vec::new();
    let mut issues = Vec::new();
    let mut index = 0usize;
    while let Some(rel) = text[index..].find(DEPRECATED_ID) {
        let at = index + rel;
        let end = text[at..].find('\n').map(|e| at + e).unwrap_or(text.len());
        let line_number = text[..at].matches('\n').count() + 1;
        let rest = text[at + DEPRECATED_ID.len()..end].trim();
        let mut parts: Vec<String> = rest.splitn(3, '/').map(|w| w.trim().to_string()).collect();
        let parsed = (|| {
            if parts.len() != 3 {
                return None;
            }
            let (day, info) = parts[2].split_once(' ')?;
            let info = info.split("*/").next().unwrap_or("").trim().to_string();
            let date = Date::new(parts[0].parse().ok()?, parts[1].parse().ok()?, day.trim().parse().ok()?)?;
            parts[2] = day.trim().to_string();
            Some((date, info))
        })();
        match parsed {
            Some((date, info)) => found.push(Deprecation {
                date,
                file: file.to_string(),
                line: line_number,
                info,
            }),
            None => {
                if parts.len() != 3 {
                    issues.push(ScanIssue::PoorlyFormatted {
                        file: file.to_string(),
                        line: line_number,
                        parts,
                    });
                } else {
                    issues.push(ScanIssue::Error { file: file.to_string(), line: line_number });
                }
            }
        }
        index = end;
    }
    (found, issues)
}

/// Scan a whole tree: caller supplies `(relative path, text)` for
/// candidate files; skipped dirs and the checker itself are excluded
/// by the caller/`is_skipped`. Returns deprecations, issues, and the
/// number of files scanned.
pub fn deprecations<'a>(
    files: impl Iterator<Item = (&'a str, &'a str)>,
) -> (Vec<Deprecation>, Vec<ScanIssue>, usize) {
    let mut all = Vec::new();
    let mut issues = Vec::new();
    let mut scan_count = 0usize;
    for (file, text) in files {
        if is_skipped(file) || !is_source_any(file) {
            continue;
        }
        let (mut found, mut file_issues) = scan_text(file, text);
        all.append(&mut found);
        issues.append(&mut file_issues);
        scan_count += 1;
    }
    (all, issues, scan_count)
}

/// One report line: past-due entries are `[REMOVE]`, future `[OK]`.
pub fn format_deprecation(dep: &Deprecation, now: Date) -> String {
    let days_old = dep.date.days_until(now);
    let info = format!("{}{}{}", term_colors::BOLD, dep.info, term_colors::ENDC);
    let info = if days_old > 0 {
        format!("[{}REMOVE{}] {info}", term_colors::FAIL, term_colors::ENDC)
    } else {
        format!("[{}OK{}] {info}", term_colors::OKBLUE, term_colors::ENDC)
    };
    format!("{}: days-old({days_old}), {}:{} {info}", dep.date, dep.file, dep.line)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scanning() {
        let text = "/* *DEPRECATED* 2011/7/17 ``bgl.Buffer.list`` info text. */\n# *DEPRECATED* 2999/1/2 later\n";
        let (found, issues) = scan_text("a.py", text);
        assert_eq!(found.len(), 2);
        assert!(issues.is_empty());
        assert_eq!(found[0].date, Date::new(2011, 7, 17).unwrap());
        assert!(format_deprecation(&found[0], Date::new(2020, 1, 1).unwrap()).contains("REMOVE"));
        assert!(format_deprecation(&found[1], Date::new(2020, 1, 1).unwrap()).contains("OK"));
        assert_eq!(Date::new(2024, 2, 29).unwrap().days_until(Date::new(2024, 3, 1).unwrap()), 1);
        assert!(is_skipped("extern/foo.c"));
        assert!(is_source_any("x.hh") && is_source_any("x.py") && !is_source_any("x.txt"));
    }
}
