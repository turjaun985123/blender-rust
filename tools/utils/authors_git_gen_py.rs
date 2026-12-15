//! Generate the AUTHORS file from git history: canonicalize authors,
//! count commits and changed lines, filter, sort, and splice the list
//! into the individuals section. Converted from upstream Blender
//! `tools/utils/authors_git_gen.py` (GPL-2.0-or-later).
//! Git subprocesses and file writes are recorded as actions /
//! caller-supplied commits; nothing is executed here. Unicode NFC/NFD
//! normalization is approximated by the caller-supplied canonical
//! table plus case-folded sorting (named in STATUS).

use std::collections::{BTreeMap, HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "tools/utils/authors_git_gen.py";
pub const ORIGINAL_LINES: u32 = 458;
pub const STATUS: &str =
    "written-partial: git log/diff subprocesses and AUTHORS file write recorded as actions/caller commits, multiprocessing pool not reproduced, Unicode NFC/NFD normalization approximated";

pub const AUTHOR_LINES_SKIP: i64 = 4;
pub const AUTHOR_LINES_LIMIT: i64 = 100;

pub const AUTHOR_DIRECTORIES_SKIP: &[&[u8]] = &[
    b"blender/extern/",
    b"blender/intern/opennl/",
    b"intern/cycles/",
    b"intern/libmv/libmv/",
];

pub const AUTHOR_EXCLUDE_INDIVIDUALS: &[&str] = &[
    "Jason Fielder <jason-fielder@noreply.localhost>",
    "LLM Assistant <llm-assistant>",
    "Michael B Johnson <wave@noreply.localhost>",
];

pub const AUTHOR_EXCLUDE_GLOB: &[&str] = &["* <*@apple.com>"];

#[derive(Debug, Clone, Default)]
pub struct Commit {
    pub sha1: Vec<u8>,
    pub author: String,
    pub co_authors: Vec<String>,
    pub files: Vec<Vec<u8>>,
    pub diff: String,
}

#[derive(Debug, Clone)]
pub struct CreditUser {
    pub commit_total: i64,
    pub lines_change: i64,
}

impl Default for CreditUser {
    fn default() -> Self {
        CreditUser {
            commit_total: 0,
            lines_change: -1,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Config {
    pub directories_skip: Vec<Vec<u8>>,
    pub lines_skip: i64,
    pub lines_limit: i64,
    /// alias -> canonical author
    pub author_table: HashMap<String, String>,
    /// sha1 -> replacement authors
    pub author_override_table: HashMap<Vec<u8>, Vec<String>>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            directories_skip: AUTHOR_DIRECTORIES_SKIP.iter().map(|d| d.to_vec()).collect(),
            lines_skip: AUTHOR_LINES_SKIP,
            lines_limit: AUTHOR_LINES_LIMIT,
            author_table: HashMap::new(),
            author_override_table: HashMap::new(),
        }
    }
}

impl Config {
    /// `--all-authors`: no path/count/size skipping.
    pub fn all_authors(&mut self) {
        self.directories_skip.clear();
        self.lines_skip = 0;
        self.lines_limit = 0;
    }
}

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

    pub fn is_credit_commit_valid(config: &Config, commit: &Commit) -> bool {
        commit.files.iter().any(|file| {
            !config
                .directories_skip
                .iter()
                .any(|skip| file.starts_with(skip))
        })
    }

    pub fn merge(&mut self, other: &mut Credits) {
        for (key, user_other) in std::mem::take(&mut other.users) {
            match self.users.get_mut(&key) {
                None => {
                    self.users.insert(key, user_other);
                }
                Some(user) => {
                    user.commit_total += user_other.commit_total;
                    user.lines_change += user_other.lines_change;
                }
            }
        }
    }

    pub fn process_commit(&mut self, config: &Config, commit: &Commit) {
        self.process_commits_count += 1;
        if !Self::is_credit_commit_valid(config, commit) {
            return;
        }
        let mut lines_change: i64 = -1;
        for author in Self::commit_authors_get(config, commit) {
            let user = self.users.entry(author).or_default();
            user.commit_total += 1;
            if user.lines_change < config.lines_limit {
                if user.lines_change == -1 {
                    user.lines_change = 0;
                }
                if lines_change == -1 {
                    lines_change = commit.diff.matches("\n-").count() as i64
                        + commit.diff.matches("\n+").count() as i64;
                }
                user.lines_change += lines_change;
            }
        }
    }

    pub fn process(&mut self, config: &Config, commits: &[Commit]) {
        for commit in commits {
            self.process_commit(config, commit);
        }
    }

    /// Sorted, filtered author lines. Also returns verbose skip notes.
    pub fn iter_authors(
        &self,
        config: &Config,
        use_metadata: bool,
        verbose: bool,
    ) -> (Vec<String>, Vec<String>) {
        let mut sorted: Vec<(&String, &CreditUser)> = self.users.iter().collect();
        sorted.sort_by(|a, b| {
            a.0.to_lowercase()
                .cmp(&b.0.to_lowercase())
                .then(a.1.commit_total.cmp(&b.1.commit_total))
        });
        let mut out = Vec::new();
        let mut notes = Vec::new();
        for (author, user) in sorted {
            if author.ends_with(" <>") {
                if verbose {
                    notes.push(format!("Skipping: {author} (no email)"));
                }
                continue;
            }
            if user.lines_change <= config.lines_skip {
                if verbose {
                    notes.push(format!(
                        "Skipping: {author} {} line(s) changed.",
                        user.lines_change
                    ));
                }
                continue;
            }
            if AUTHOR_EXCLUDE_INDIVIDUALS.contains(&author.as_str()) {
                if verbose {
                    notes.push(format!("Skipping: {author} explicit exclusion requested."));
                }
                continue;
            }
            if let Some(glob) = AUTHOR_EXCLUDE_GLOB
                .iter()
                .find(|glob| glob_match(glob, author))
            {
                if verbose {
                    notes.push(format!(
                        "Skipping: {author} glob exclusion \"{glob}\" requested."
                    ));
                }
                continue;
            }
            if use_metadata {
                let margin = 79usize;
                let padding = " ".repeat(margin.saturating_sub(author.len()).max(1));
                let commit_word = if user.commit_total > 1 { "commits" } else { "commit" };
                out.push(format!(
                    "{author}{padding}# lines={} ({}), {} {commit_word}",
                    format_thousands(user.lines_change.min(config.lines_limit)),
                    if user.lines_change >= config.lines_limit {
                        ""
                    } else {
                        "<SKIP?>"
                    },
                    format_thousands(user.commit_total),
                ));
            } else {
                out.push(author.clone());
            }
        }
        (out, notes)
    }

    /// Warn about authors sharing an email.
    pub fn report_warnings(&self, config: &Config) -> Vec<String> {
        let (authors, _) = self.iter_authors(config, false, false);
        let mut emails: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for author in authors {
            let trimmed = author.trim_end_matches('>');
            if let Some((name, email)) = trimmed.rsplit_once(" <") {
                emails
                    .entry(email.to_string())
                    .or_default()
                    .push(name.to_string());
            }
        }
        emails
            .into_iter()
            .filter(|(_, names)| names.len() > 1)
            .map(|(email, names)| {
                format!("Warning: multiple names for an email '{email}' {names:?}")
            })
            .collect()
    }
}

/// fnmatch-style glob: `*`, `?`, `[...]` (subset used by exclusions).
pub fn glob_match(pattern: &str, text: &str) -> bool {
    let pat: Vec<char> = pattern.chars().collect();
    let txt: Vec<char> = text.chars().collect();
    glob_match_here(&pat, &txt)
}

fn glob_match_here(pat: &[char], txt: &[char]) -> bool {
    if pat.is_empty() {
        return txt.is_empty();
    }
    match pat[0] {
        '*' => {
            for skip in 0..=txt.len() {
                if glob_match_here(&pat[1..], &txt[skip..]) {
                    return true;
                }
            }
            false
        }
        '?' => !txt.is_empty() && glob_match_here(&pat[1..], &txt[1..]),
        '[' => {
            if txt.is_empty() {
                return false;
            }
            let mut i = 1;
            let negate = pat.get(i) == Some(&'!');
            if negate {
                i += 1;
            }
            let mut matched = false;
            while i < pat.len() && pat[i] != ']' {
                if i + 2 < pat.len() && pat[i + 1] == '-' && pat[i + 2] != ']' {
                    if pat[i] <= txt[0] && txt[0] <= pat[i + 2] {
                        matched = true;
                    }
                    i += 3;
                } else {
                    if pat[i] == txt[0] {
                        matched = true;
                    }
                    i += 1;
                }
            }
            if i >= pat.len() {
                return false;
            }
            (matched != negate) && glob_match_here(&pat[i + 1..], &txt[1..])
        }
        c => !txt.is_empty() && txt[0] == c && glob_match_here(&pat[1..], &txt[1..]),
    }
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

/// Chunk commits for multiprocessing (chunk size 256).
pub fn chunk_commits(commits: Vec<Commit>) -> Vec<Vec<Commit>> {
    commits.chunks(256).map(|chunk| chunk.to_vec()).collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub source_dir: String,
    pub output_filepath: String,
    pub range_sha1: String,
    pub jobs: i64,
    pub use_metadata: bool,
    pub all_authors: bool,
}

impl Default for Args {
    fn default() -> Self {
        Args {
            source_dir: String::new(),
            output_filepath: String::new(),
            range_sha1: "HEAD".to_string(),
            jobs: 0,
            use_metadata: false,
            all_authors: false,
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
            "--output" => args.output_filepath = value(&mut i)?,
            "--range" => args.range_sha1 = value(&mut i)?,
            "--jobs" => args.jobs = value(&mut i)?.parse().map_err(|_| "jobs must be int")?,
            "--use-metadata" => args.use_metadata = true,
            "--all-authors" => args.all_authors = true,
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

pub const AUTHORS_BEGIN: &str = "# BEGIN individuals section.\n";
pub const AUTHORS_END: &str = "# Please DO NOT APPEND here. See comments at the top of the file.\n";

/// Splice the generated author list into AUTHORS contents.
pub fn splice_authors(contents: &str, authors_text: &str) -> Result<String, String> {
    let begin = contents
        .find(AUTHORS_BEGIN)
        .ok_or_else(|| format!("Text: {AUTHORS_BEGIN:?} not found"))?
        + AUTHORS_BEGIN.len();
    let end = contents
        .find(AUTHORS_END)
        .ok_or_else(|| format!("Text: {AUTHORS_END:?} not found"))?;
    Ok(format!(
        "{}{authors_text}{}",
        &contents[..begin],
        &contents[end..]
    ))
}

/// Recorded file actions for `main`.
pub fn main_actions(args: &Args) -> Vec<String> {
    if !args.output_filepath.is_empty() {
        vec![format!("write authors to {:?}", args.output_filepath)]
    } else {
        vec![
            format!("read {}/AUTHORS", args.source_dir),
            format!("write {}/AUTHORS (individuals section)", args.source_dir),
        ]
    }
}

pub fn excluded_individuals_set() -> HashSet<&'static str> {
    AUTHOR_EXCLUDE_INDIVIDUALS.iter().copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn commit(author: &str, files: &[&str], diff_lines: usize) -> Commit {
        Commit {
            sha1: b"abc".to_vec(),
            author: author.to_string(),
            co_authors: vec![],
            files: files.iter().map(|f| f.as_bytes().to_vec()).collect(),
            diff: "\n+".repeat(diff_lines),
        }
    }

    #[test]
    fn counting_filtering_sorting() {
        let config = Config::default();
        let mut credits = Credits::default();
        credits.process(
            &config,
            &[
                commit("Zed <zed@x>", &["source/a.c"], 50),
                commit("Amy <amy@x>", &["source/b.c"], 3),
                commit("Extern <e@x>", &["intern/cycles/c.cpp"], 500),
                commit("Apple Dev <dev@apple.com>", &["source/d.c"], 500),
            ],
        );
        let (authors, notes) = credits.iter_authors(&config, false, true);
        assert_eq!(authors, vec!["Zed <zed@x>".to_string()]);
        assert_eq!(notes.len(), 2);
    }

    #[test]
    fn glob_and_splice() {
        assert!(glob_match("* <*@apple.com>", "Dev <dev@apple.com>"));
        assert!(!glob_match("* <*@apple.com>", "Dev <dev@x>"));
        let contents = format!("head\n{AUTHORS_BEGIN}old\n{AUTHORS_END}tail\n");
        let spliced = splice_authors(&contents, "New <n@x>\n").unwrap();
        assert!(spliced.contains("New <n@x>"));
        assert!(!spliced.contains("old"));
    }

    #[test]
    fn metadata_format() {
        let config = Config::default();
        let mut credits = Credits::default();
        credits.process(&config, &[commit("Zed <zed@x>", &["source/a.c"], 150)]);
        let (lines, _) = credits.iter_authors(&config, true, false);
        assert!(lines[0].contains("# lines=100 (), 1 commit"));
    }
}
