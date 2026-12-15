//! Generate SVN-revision <-> git-SHA1 mapping modules from git log dates and the fossils file.
//!
//! Converted from upstream Blender `tools/git/git_sh1_to_svn_rev.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/git/git_sh1_to_svn_rev.py";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written";


use std::collections::BTreeMap;

/// Command that dumps `sha1 date` for all commits (recorded action).
pub fn git_log_command(current_dir: &str) -> String {
    format!("git log --all --format=\"%H %cd\" --date=iso > \"{current_dir}/git_log.txt\"")
}

/// Parse git-log lines into `time -> sha1`: sha1 is the first 40
/// chars, time the next 19 (`YYYY-MM-DD HH:MM:SS`).
pub fn parse_git_log(text: &str) -> BTreeMap<String, String> {
    let mut time_to_sha1 = BTreeMap::new();
    for line in text.lines() {
        if line.len() >= 60 {
            let sha1 = &line[..40];
            let time = &line[41..60];
            time_to_sha1.insert(time.to_string(), sha1.to_string());
        }
    }
    time_to_sha1
}

/// Parse one fossils line `SVN:<rev>\t<iso-time>Z...` into
/// `(rev, "YYYY-MM-DD HH:MM:SS")`.
pub fn parse_fossil_line(line: &str) -> Option<(String, String)> {
    let rest = line.get(4..)?;
    let (rev, time) = rest.split_once('\t')?;
    let time = time.split('Z').next().unwrap_or(time).replacen('T', " ", 1);
    Some((rev.to_string(), time))
}

/// Match fossils entries to SHA1s by commit time; unmatched entries
/// are dropped, order preserved.
pub fn build_mapping(
    time_to_sha1: &BTreeMap<String, String>,
    fossils_text: &str,
) -> Vec<(String, String)> {
    let mut mapping = Vec::new();
    for line in fossils_text.lines() {
        if let Some((rev, time)) = parse_fossil_line(line) {
            if let Some(sha1) = time_to_sha1.get(&time) {
                mapping.push((rev, sha1.clone()));
            }
        }
    }
    mapping
}

/// Render `rev_to_sha1.py` content.
pub fn render_rev_to_sha1(mapping: &[(String, String)]) -> String {
    let mut out = String::from("data = {\n");
    for (rev, sha1) in mapping {
        out.push_str(&format!("{rev}: \"{sha1}\",\n"));
    }
    out.push_str("}\n");
    out
}

/// Render `sha1_to_rev.py` content.
pub fn render_sha1_to_rev(mapping: &[(String, String)]) -> String {
    let mut out = String::from("data = {\n");
    for (rev, sha1) in mapping {
        out.push_str(&format!("\"{sha1}\": {rev},\n"));
    }
    out.push_str("}\n");
    out
}

pub const OUTPUT_FILES: &[&str] = &["rev_to_sha1.py", "sha1_to_rev.py"];
pub const FOSSILS_FILE: &str = "git_sh1_to_svn_rev.fossils";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mapping() {
        let sha = "a".repeat(40);
        let log = format!("{sha} 2020-01-02 03:04:05 +0100\n");
        let times = parse_git_log(&log);
        assert_eq!(times["2020-01-02 03:04:05"], sha);
        let fossils = "SVN:12345\t2020-01-02T03:04:05Z\nSVN:999\t1999-01-01T00:00:00Z\n";
        let mapping = build_mapping(&times, fossils);
        assert_eq!(mapping.len(), 1);
        assert!(render_rev_to_sha1(&mapping).contains("12345:"));
        assert!(render_sha1_to_rev(&mapping).contains(": 12345,"));
    }
}
