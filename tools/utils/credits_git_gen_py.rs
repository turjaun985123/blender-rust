//! Generate the credits HTML page from git history: canonicalize
//! authors, count commits and year ranges, list individuals and
//! companies. Converted from upstream Blender
//! `tools/utils/credits_git_gen.py` (GPL-2.0-or-later).
//! Git subprocesses and file writes are recorded as actions /
//! caller-supplied commits; nothing is executed here. Unicode
//! NFC/NFD normalization is approximated (named in STATUS).

use std::collections::{BTreeMap, HashMap};

pub const ORIGINAL_PATH: &str = "tools/utils/credits_git_gen.py";
pub const ORIGINAL_LINES: u32 = 441;
pub const STATUS: &str =
    "written-partial: git log subprocesses and credits.html/AUTHORS file access recorded as actions/caller data, multiprocessing pool not reproduced, Unicode NFC/NFD normalization approximated";

#[derive(Debug, Clone, Default)]
pub struct Commit {
    pub sha1: Vec<u8>,
    pub author: String,
    pub co_authors: Vec<String>,
    pub files: Vec<Vec<u8>>,
    pub year: i32,
}

#[derive(Debug, Clone, Default)]
pub struct CreditUser {
    pub commit_total: i64,
    pub year_min: i32,
    pub year_max: i32,
}

#[derive(Debug, Clone, Default)]
pub struct Config {
    pub author_table: HashMap<String, String>,
    pub author_override_table: HashMap<Vec<u8>, Vec<String>>,
}

pub const IGNORE_DIRS: &[&[u8]] = &[b"blender/extern/", b"blender/intern/opennl/"];

#[derive(Debug, Default)]
pub struct Credits {
    pub users: BTreeMap<String, CreditUser>,
    pub process_commits_count: usize,
}

impl Credits {
    pub fn commit_authors_get(config: &Config, commit: &Commit) -> Vec<String> {
        if let Some(overwrite) = config.author_override_table.get(&commit.sha1) {
            return overwrite
                .iter()
                .map(|author| {
                    config
                        .author_table
                        .get(author)
                        .cloned()
                        .unwrap_or_else(|| author.clone())
                })
                .collect();
        }
        let mut authors = vec![commit.author.clone()];
        authors.extend(commit.co_authors.iter().cloned());
        authors
            .iter()
            .map(|author| {
                config
                    .author_table
                    .get(author)
                    .cloned()
                    .unwrap_or_else(|| author.clone())
            })
            .collect()
    }

    pub fn is_credit_commit_valid(commit: &Commit) -> bool {
        commit
            .files
            .iter()
            .any(|file| !IGNORE_DIRS.iter().any(|skip| file.starts_with(skip)))
    }

    pub fn merge(&mut self, other: &mut Credits) {
        for (key, user_other) in std::mem::take(&mut other.users) {
            match self.users.get_mut(&key) {
                None => {
                    self.users.insert(key, user_other);
                }
                Some(user) => {
                    user.commit_total += user_other.commit_total;
                    user.year_min = user.year_min.min(user_other.year_min);
                    user.year_max = user.year_max.max(user_other.year_max);
                }
            }
        }
    }

    pub fn process_commit(&mut self, config: &Config, commit: &Commit) {
        self.process_commits_count += 1;
        if !Self::is_credit_commit_valid(commit) {
            return;
        }
        for author in Self::commit_authors_get(config, commit) {
            let user = self.users.entry(author).or_insert(CreditUser {
                commit_total: 0,
                year_min: commit.year,
                year_max: commit.year,
            });
            user.commit_total += 1;
            user.year_min = user.year_min.min(commit.year);
            user.year_max = user.year_max.max(commit.year);
        }
    }

    pub fn process(&mut self, config: &Config, commits: &[Commit]) {
        for commit in commits {
            self.process_commit(config, commit);
        }
    }

    /// Render the credits HTML. `generated_date` is (year, month, day).
    pub fn write_object(
        &self,
        is_main_credits: bool,
        contrib_companies: &[String],
        sort: &str,
        use_email: bool,
        generated_date: (i32, u32, u32),
        script_name: &str,
    ) -> String {
        let mut sorted: Vec<(&String, &CreditUser)> = self.users.iter().collect();
        if sort == "commit" {
            sorted.sort_by(|a, b| {
                a.1.commit_total
                    .cmp(&b.1.commit_total)
                    .then(a.0.to_lowercase().cmp(&b.0.to_lowercase()))
            });
        } else {
            sorted.sort_by(|a, b| {
                a.0.to_lowercase()
                    .cmp(&b.0.to_lowercase())
                    .then(a.1.commit_total.cmp(&b.1.commit_total))
            });
        }
        let mut out = String::from("<h3>Individual Contributors</h3>\n\n");
        for (author, user) in sorted {
            let display = if use_email {
                author.clone()
            } else {
                author.split('<').next().unwrap_or("").trim_end().to_string()
            };
            let commit_word = if user.commit_total > 1 { "commits" } else { "commit" };
            let years = if !is_main_credits {
                String::new()
            } else if user.year_min == user.year_max {
                format!("- {}", user.year_min)
            } else {
                format!("({} - {})", user.year_min, user.year_max)
            };
            out.push_str(&format!(
                "{}, {} {commit_word} {years}<br />\n",
                html_escape(&display),
                format_thousands(user.commit_total)
            ));
        }
        if is_main_credits {
            out.push_str("<h3>Contributions from Companies & Organizations</h3>\n<p>\n");
            for line in contrib_companies {
                out.push_str(&format!("{line}<br />\n"));
            }
            out.push_str("</p>\n");
            let (year, month, day) = generated_date;
            out.push_str(&format!(
                "<p><center><i>Generated by '{script_name}' {year}/{month:02}/{day:02}</i></center></p>\n"
            ));
        }
        out
    }

    /// Duplicate name/email report lines printed by `main`.
    pub fn duplicate_report(&self) -> Vec<String> {
        let mut names: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut emails: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for author in self.users.keys() {
            if let Some((name, email)) = author.rsplit_once('<') {
                let name = name.trim_end().to_string();
                let email = format!("<{email}");
                names.entry(name.clone()).or_default().push(email.clone());
                emails.entry(email).or_default().push(name);
            }
        }
        let mut out = Vec::new();
        for (name, mut list) in names {
            if list.len() > 1 {
                list.sort();
                out.push(format!("More than one entry for {name}:"));
                for email in list {
                    out.push(format!("            \"{name} {email}\","));
                }
            }
        }
        for (email, mut list) in emails {
            if list.len() > 1 {
                list.sort();
                out.push(format!("More than one entry for {email}:"));
                for name in list {
                    out.push(format!("            \"{name} {email}\","));
                }
            }
        }
        out
    }
}

pub fn html_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

pub fn format_thousands(value: i64) -> String {
    let sign = if value < 0 { "-" } else { "" };
    let digits = value.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    format!("{sign}{out}")
}

pub fn value_as_percentage(value_partial: usize, value_final: usize) -> String {
    let percent = if value_final == 0 {
        0.0
    } else {
        value_partial as f64 / value_final as f64
    };
    format!("{:6.2}%", percent * 100.0)
}

pub fn progress_output(partial: usize, total: usize, info: &str, is_atty: bool) -> String {
    if is_atty {
        format!("\r\u{1b}[K[{}]: {info}", value_as_percentage(partial, total))
    } else {
        format!("[{}]: {info}\n", value_as_percentage(partial, total))
    }
}

pub fn chunk_commits(commits: Vec<Commit>) -> Vec<Vec<Commit>> {
    commits.chunks(256).map(|chunk| chunk.to_vec()).collect()
}

/// Parse the organizations section of AUTHORS contents into sorted,
/// unique `<b>Name</b>` lines.
pub fn parse_organizations(contents: &str) -> Result<Vec<String>, String> {
    let section_begin = "# BEGIN organizations section";
    let section_end = "# END organizations section";
    let mut orgs = Vec::new();
    let mut in_section = false;
    let mut found_end = false;
    for line in contents.lines() {
        if line.starts_with(section_begin) {
            in_section = true;
            continue;
        }
        if line.starts_with(section_end) {
            found_end = true;
            break;
        }
        if in_section && !line.is_empty() && !line.starts_with('#') {
            let org_name = line.split('<').next().unwrap_or("").trim();
            orgs.push(format!("<b>{}</b>", html_escape(org_name)));
        }
    }
    if !in_section {
        return Err(format!(
            "Error: Could not find \"{section_begin}\" in AUTHORS file"
        ));
    }
    if !found_end {
        return Err(format!(
            "Error: Could not find \"{section_end}\" in AUTHORS file"
        ));
    }
    orgs.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
    orgs.dedup();
    Ok(orgs)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub source_dir: String,
    pub range_sha1: String,
    pub sort: String,
    pub use_email: bool,
    pub jobs: i64,
}

impl Default for Args {
    fn default() -> Self {
        Args {
            source_dir: String::new(),
            range_sha1: "HEAD".to_string(),
            sort: "name".to_string(),
            use_email: false,
            jobs: 0,
        }
    }
}

pub fn parse_args(argv: &[String], default_source: &str) -> Result<Args, String> {
    let mut args = Args {
        source_dir: default_source.to_string(),
        ..Default::default()
    };
    let mut i = 0;
    while i < argv.len() {
        let (flag, inline) = match argv[i].split_once('=') {
            Some((f, v)) => (f.to_string(), Some(v.to_string())),
            None => (argv[i].clone(), None),
        };
        let mut value = |i: &mut usize| -> Result<String, String> {
            if let Some(v) = &inline {
                return Ok(v.clone());
            }
            *i += 1;
            argv.get(*i).cloned().ok_or_else(|| format!("{flag} needs a value"))
        };
        match flag.as_str() {
            "--source" => args.source_dir = value(&mut i)?,
            "--range" => args.range_sha1 = value(&mut i)?,
            "--sort" => args.sort = value(&mut i)?,
            "--use-email" => args.use_email = true,
            "--jobs" => args.jobs = value(&mut i)?.parse().map_err(|_| "jobs must be int")?,
            other => return Err(format!("unrecognized argument: {other}")),
        }
        i += 1;
    }
    Ok(args)
}

pub fn effective_jobs(requested: i64, cpu_count: usize) -> usize {
    if requested <= 0 {
        cpu_count.min(400)
    } else {
        requested as usize
    }
}

/// Recorded file actions for `main`.
pub fn main_actions(args: &Args) -> Vec<String> {
    vec![
        format!("read {}/AUTHORS (organizations)", args.source_dir),
        "write credits.html (ascii, xmlcharrefreplace)".to_string(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn commit(author: &str, year: i32) -> Commit {
        Commit {
            sha1: b"abc".to_vec(),
            author: author.to_string(),
            co_authors: vec![],
            files: vec![b"source/a.c".to_vec()],
            year,
        }
    }

    #[test]
    fn credits_html() {
        let config = Config::default();
        let mut credits = Credits::default();
        credits.process(
            &config,
            &[
                commit("Zed <zed@x>", 2020),
                commit("Zed <zed@x>", 2024),
                commit("Amy & Co <amy@x>", 2024),
            ],
        );
        let html = credits.write_object(
            true,
            &["<b>Blender Foundation</b>".to_string()],
            "name",
            false,
            (2026, 12, 15),
            "credits_git_gen.py",
        );
        assert!(html.contains("Amy &amp; Co, 1 commit - 2024<br />"));
        assert!(html.contains("Zed, 2 commits (2020 - 2024)<br />"));
        assert!(html.contains("Generated by 'credits_git_gen.py' 2026/12/15"));
    }

    #[test]
    fn organizations_parse() {
        let contents = "# BEGIN organizations section\nBlender Foundation <x>\n# comment\nApple <y>\n# END organizations section\n";
        let orgs = parse_organizations(contents).unwrap();
        assert_eq!(orgs, vec!["<b>Apple</b>", "<b>Blender Foundation</b>"]);
        assert!(parse_organizations("nothing").is_err());
    }

    #[test]
    fn duplicate_report() {
        let config = Config::default();
        let mut credits = Credits::default();
        credits.process(
            &config,
            &[commit("Zed <a@x>", 2020), commit("Zed <b@x>", 2020)],
        );
        let report = credits.duplicate_report();
        assert!(report.iter().any(|l| l.contains("More than one entry for Zed:")));
    }
}
