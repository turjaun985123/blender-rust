//! Rust conversion of upstream Blender tool `tools/utils/git_log_review_commits_advanced.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils/git_log_review_commits_advanced.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 772;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: raw terminal key reading, git subprocess and review/release-log file appends recorded as actions, not executed";

pub const USE_COLOR: bool = true;

pub fn color_code(color: &str) -> &'static str {
    match color {
        "black" => "\x1b[0;30m", "bright_gray" => "\x1b[0;37m",
        "blue" => "\x1b[0;34m", "white" => "\x1b[1;37m",
        "green" => "\x1b[0;32m", "bright_blue" => "\x1b[1;34m",
        "cyan" => "\x1b[0;36m", "bright_green" => "\x1b[1;32m",
        "red" => "\x1b[0;31m", "bright_cyan" => "\x1b[1;36m",
        "purple" => "\x1b[0;35m", "bright_red" => "\x1b[1;31m",
        "yellow" => "\x1b[0;33m", "bright_purple" => "\x1b[1;35m",
        "dark_gray" => "\x1b[1;30m", "bright_yellow" => "\x1b[1;33m",
        _ => "\x1b[0m",
    }
}

pub fn colorize(msg: &str, color: &str) -> String {
    if USE_COLOR { format!("{}{}{}", color_code(color), msg, color_code("normal")) }
    else { msg.to_string() }
}

/// A commit as supplied by the `git_log` helper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    pub sha1: String,
    pub author: String,
    pub date: String,
    pub body: String,
    pub files_status: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    ClearScreen,
    /// `git --git-dir <dir> show <sha1> --format=%n`
    GitShow { git_dir: String, sha1: String },
    Print(String),
    ReadKey,
    AppendFile { path: String, contents: String },
}

use std::collections::{BTreeMap, BTreeSet};

pub const ACCEPT_FILE: &str = "review_accept.txt";
pub const REJECT_FILE: &str = "review_reject.txt";
pub const ACCEPT_LOG_FILE: &str = "review_accept_log.txt";
pub const ACCEPT_PRETTY_FILE: &str = "review_accept_pretty.txt";
pub const ACCEPT_RELEASELOG_FILE: &str = "review_accept_release_log.txt";
pub const IGNORE_START_LINE: &str = "<!-- IGNORE_START -->";
pub const IGNORE_END_LINE: &str = "<!-- IGNORE_END -->";

pub const BUGFIX_CATEGORIES: &[(&str, &[&str])] = &[
    ("Objects / Animation / GP",
     &["Animation", "Constraints", "Grease Pencil", "Objects", "Dependency Graph"]),
    ("Data / Geometry",
     &["Armatures", "Curve/Text Editing", "Mesh Editing", "Meta Editing",
       "Modifiers", "Material / Texture"]),
    ("Physics / Simulations / Sculpt / Paint",
     &["Particles", "Physics / Hair / Simulations", "Sculpting / Painting"]),
    ("Image / Video / Render",
     &["Image / UV Editing", "Masking", "Motion Tracking", "Movie Clip Editor",
       "Nodes / Compositor", "Render", "Render: Cycles", "Render: Freestyle", "Sequencer"]),
    ("UI / Spaces / Transform",
     &["3D View", "Input (NDOF / 3D Mouse)", "Outliner", "Text Editor",
       "Transform", "User Interface"]),
    ("Game Engine", &[]),
    ("System / Misc", &["Audio", "File I/O", "Other", "Python", "System"]),
];

pub fn gen_commit_summary(c: &Commit) -> String {
    c.body.split("\n\n").next().unwrap_or("")
        .trim_matches(|ch| " :.;-\n".contains(ch)).replace('\n', " ")
}

pub fn print_commit(c: &Commit) -> String {
    let mut out = String::from(
        "------------------------------------------------------------------------------\n");
    out.push_str(&format!("{} {} {}\n\n",
        colorize(&c.sha1, "green"), colorize(&c.date, "purple"),
        colorize(&c.author, "bright_blue")));
    out.push_str(&format!("{}\n\n", colorize(&c.body, "normal")));
    out.push_str(&format!("{}\n", colorize(&format!("Files: ({})", c.files_status.len()), "yellow")));
    for (status, path) in &c.files_status {
        out.push_str(&format!("{}\n", colorize(&format!("  {status} {path}"), "yellow")));
    }
    out.push('\n');
    out
}

pub fn gen_commit_log(c: &Commit) -> String {
    format!("rB{}   {}   {:<30}   {}",
        &c.sha1[..c.sha1.len().min(10)], c.date, c.author, gen_commit_summary(c))
}

/// Replace `T123` bug references with wiki markup.
fn bugify(text: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == 'T' && i + 1 < chars.len() && chars[i + 1].is_ascii_digit() {
            let mut j = i + 1;
            while j < chars.len() && chars[j].is_ascii_digit() { j += 1; }
            out.push_str("{{BugReport|");
            out.extend(&chars[i + 1..j]);
            out.push_str("}}");
            i = j;
        } else { out.push(chars[i]); i += 1; }
    }
    out
}

/// Replace `rB<hex>` style references with wiki markup.
fn commitify(text: &str) -> String {
    let mut out = String::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < text.len() {
        let rest = &text[i..];
        let prefix_len = ["rBAC", "rBTS", "rBA", "rB"].iter()
            .find(|p| rest.starts_with(**p)).map(|p| p.len());
        if i > 0 && !bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'_'
            || i == 0 && prefix_len.is_some() && false
        {
            // fallthrough handled below
        }
        if let Some(plen) = prefix_len {
            let hex_len = rest[plen..].chars()
                .take_while(|c| c.is_ascii_hexdigit()).count();
            let prev_ok = i > 0 && !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
            if prev_ok && hex_len >= 6 {
                out.push_str("{{GitCommit|");
                out.push_str(&rest[..plen + hex_len]);
                out.push_str("}}");
                i += plen + hex_len;
                continue;
            }
        }
        let ch_len = rest.chars().next().unwrap().len_utf8();
        out.push_str(&rest[..ch_len]);
        i += ch_len;
    }
    out
}

/// `Fix T123: summary` style prettification. Sets `unreported` when no
/// bug reference was found in a leading fix phrase.
pub fn gen_commit_message_pretty(c: &Commit, unreported: &mut bool) -> String {
    let body = gen_commit_summary(c);
    let lower = body.to_lowercase();
    let mut tbody: Option<String> = None;
    for verb in ["fixing", "fixes", "fix"] {
        if let Some(pos) = lower.find(verb) {
            if pos > 20 { continue; }
            let after = &body[pos + verb.len()..];
            let after_trim = after.trim_start();
            let after_for = after_trim.strip_prefix("for ")
                .or_else(|| after_trim.strip_prefix("for\t"))
                .unwrap_or(after_trim).trim_start();
            if let Some(rest) = after_for.strip_prefix('T') {
                let digits: String = rest.chars().take_while(|ch| ch.is_ascii_digit()).collect();
                if !digits.is_empty() {
                    let tail = rest[digits.len()..]
                        .trim_start_matches(|ch| " \t-:, ".contains(ch));
                    let head = body[..pos].trim_end();
                    tbody = Some(if head.is_empty() {
                        format!("Fix {{{{BugReport|{digits}}}}}: {tail}")
                    } else {
                        format!("Fix {{{{BugReport|{digits}}}}}: {head} {tail}")
                    });
                    break;
                }
            }
        }
    }
    let tbody = match tbody {
        Some(t) => t,
        None => { *unreported = true; format!("Fix unreported: {body}") }
    };
    commitify(&bugify(&tbody))
}

pub fn gen_commit_pretty(c: &Commit, unreported: &mut bool, rstate: Option<&str>) -> String {
    let body = gen_commit_message_pretty(c, unreported);
    let sha = &c.sha1[..c.sha1.len().min(10)];
    match rstate {
        Some(state) => format!("* [{state}] {body} ({{{{GitCommit|rB{sha}}}}})."),
        None => format!("* {body} ({{{{GitCommit|rB{sha}}}}})."),
    }
}

pub fn gen_commit_unprettify(body: &str) -> String {
    let mut body = body.to_string();
    if body.starts_with("* [") {
        if let Some(end) = body.find(']') {
            if end > 0 { body = body[end + 2..].to_string(); }
        }
    }
    if let Some(start) = body.rfind("({{GitCommit|rB") {
        if start > 0 { body = body[..start - 1].to_string(); }
    }
    body
}

pub fn categories_tree() -> String {
    let mut out = String::new();
    for (i, (main, subs)) in BUGFIX_CATEGORIES.iter().enumerate() {
        out.push_str(&format!("\t[{i}] {main}\n"));
        for (j, sub) in subs.iter().enumerate() {
            out.push_str(&format!("\t\t[{j}] {sub}\n"));
        }
    }
    out
}

/// Messages already present in a release log (outside IGNORE blocks).
pub fn release_log_extract_messages(contents: &str) -> BTreeSet<String> {
    let mut messages = BTreeSet::new();
    let (mut ignore, mut header) = (false, true);
    for line in contents.lines() {
        if line.contains(IGNORE_END_LINE) { ignore = false; continue; }
        if ignore || line.contains(IGNORE_START_LINE) { ignore = true; continue; }
        let l = line.trim_matches(|c| c == ' ' || c == '\n');
        if header && !l.starts_with("==") { continue; }
        header = false;
        if !l.starts_with("==") && l.contains("Fix ") {
            messages.insert(gen_commit_unprettify(l));
        }
    }
    messages
}

/// In-memory release log: header, counts, per-state entries and
/// reported/unreported entries by (main, sub) category.
#[derive(Debug, Clone, Default)]
pub struct ReleaseLog {
    pub header: String,
    pub count: [usize; 2],
    pub rstates: BTreeMap<String, Vec<String>>,
    pub reported: BTreeMap<(Option<String>, Option<String>), Vec<String>>,
    pub unreported: BTreeMap<(Option<String>, Option<String>), Vec<String>>,
}

pub fn release_log_header(blender_rev: &str, start_sha1: &str, end_sha1: &str,
                          rstate: Option<&str>) -> String {
    let (start, end) = (&start_sha1[..start_sha1.len().min(10)],
                        &end_sha1[..end_sha1.len().min(10)]);
    match rstate {
        Some(state) => format!(
            "= Blender {blender_rev}: Bug Fixes =\n\n[{state}] Changes from revision \
             {{{{GitCommit|rB{start}}}}} to {{{{GitCommit|rB{end}}}}}, inclusive.\n\n"),
        None => format!(
            "= Blender {blender_rev}: Bug Fixes =\n\nChanges from revision \
             {{{{GitCommit|rB{start}}}}} to {{{{GitCommit|rB{end}}}}}, inclusive.\n\n"),
    }
}

/// Parse an existing release log back into a `ReleaseLog`.
pub fn release_log_parse(contents: &str, rstate_list: &[String]) -> ReleaseLog {
    let mut log = ReleaseLog::default();
    for state in rstate_list { log.rstates.insert(state.clone(), Vec::new()); }
    let sub_to_main: BTreeMap<&str, &str> = BUGFIX_CATEGORIES.iter()
        .flat_map(|(main, subs)| subs.iter().map(move |s| (*s, *main))).collect();
    let main_cats: BTreeSet<&str> = BUGFIX_CATEGORIES.iter().map(|(m, _)| *m).collect();
    let (mut main_cat, mut sub_cat): (Option<String>, Option<String>) = (None, None);
    let mut ignore = false;
    for line in contents.lines() {
        if line.contains(IGNORE_END_LINE) { ignore = false; continue; }
        if ignore || line.contains(IGNORE_START_LINE) { ignore = true; continue; }
        let l = line.trim();
        if let Some(rest) = l.strip_prefix("===") {
            let name = rest.trim_matches(|c| c == ' ' || c == '=').to_string();
            if let Some(main) = sub_to_main.get(name.as_str()) {
                main_cat = Some(main.to_string()); sub_cat = Some(name);
            } else if main_cats.contains(name.as_str()) {
                main_cat = Some(name); sub_cat = None;
            } else { main_cat = None; sub_cat = Some(name); }
        } else if let Some(rest) = l.strip_prefix("==") {
            let name = rest.trim_matches(|c| c == ' ' || c == '=').to_string();
            if main_cats.contains(name.as_str()) {
                main_cat = Some(name); sub_cat = None;
            } else {
                sub_cat = Some(name.clone());
                main_cat = sub_to_main.get(name.as_str()).map(|m| m.to_string());
            }
        } else if l.contains("Fix ") {
            let key = (main_cat.clone(), sub_cat.clone());
            if l.contains("Fix {{BugReport|") {
                log.reported.entry(key).or_default().push(l.to_string());
                log.count[0] += 1;
            } else {
                log.unreported.entry(key).or_default().push(l.to_string());
                log.count[1] += 1;
            }
            let stripped = l.trim_start_matches(|c| c == '*' || c == ' ');
            if let Some(rest) = stripped.strip_prefix('[') {
                if let Some(end) = rest.find(']') {
                    let state = &rest[..end];
                    if let Some(entries) = log.rstates.get_mut(state) {
                        entries.push(format!("* {}", rest[end + 1..].trim()));
                    }
                }
            }
        }
    }
    log
}

/// Add one accepted commit under category indices and render the file.
pub fn write_release_log(log: &mut ReleaseLog, c: &Commit,
                         cat: (usize, Option<usize>),
                         rstate: Option<&str>, rstate_list: &[String]) -> String {
    let (main_cat, sub_cats) = BUGFIX_CATEGORIES[cat.0];
    let sub_cat = cat.1.map(|j| sub_cats[j].to_string());
    let mut unreported = false;
    let entry = gen_commit_pretty(c, &mut unreported, rstate);
    let key = (Some(main_cat.to_string()), sub_cat);
    if unreported {
        log.unreported.entry(key).or_default().push(entry);
        log.count[1] += 1;
    } else {
        log.reported.entry(key).or_default().push(entry);
        log.count[0] += 1;
    }
    if let Some(state) = rstate {
        if log.rstates.contains_key(state) {
            let mut u = false;
            let pretty = gen_commit_pretty(c, &mut u, None);
            log.rstates.get_mut(state).unwrap().push(pretty);
        }
    }
    render_release_log(log, rstate_list)
}

pub fn render_release_log(log: &ReleaseLog, rstate_list: &[String]) -> String {
    let mut out = log.header.clone();
    out.push_str(&format!("{IGNORE_START_LINE}\n"));
    out.push_str(&format!(
        "Total fixed bugs: {} ({} from tracker, {} reported/found by other ways).\n\n",
        log.count[0] + log.count[1], log.count[0], log.count[1]));
    out.push_str(concat!(
        "{{Note|Note|Before RC1 (i.e. during regular development of next version in main ",
        "branch), only fixes of issues which already existed in previous official releases are ",
        "listed here. Fixes for regressions introduced since last release, or for new ",
        "features, are '\'\'not'\'\' listed here.<br/>For following RCs and final release, ",
        "'\'\'all'\'\' back-ported fixes are listed.}}\n"));
    out.push_str(&format!("{IGNORE_END_LINE}\n\n"));
    let mut lines: Vec<String> = Vec::new();
    for (main_cat, sub_cats) in BUGFIX_CATEGORIES {
        let mut main_lines = vec![format!("== {main_cat} ==")];
        for map in [&log.reported, &log.unreported] {
            if let Some(entries) = map.get(&(Some(main_cat.to_string()), None)) {
                main_lines.extend(entries.iter().cloned());
                main_lines.push(String::new());
            }
        }
        if main_lines.len() == 1 { main_lines.push(String::new()); }
        for sub in *sub_cats {
            let mut sub_lines = vec![format!("=== {sub} ===")];
            for map in [&log.reported, &log.unreported] {
                if let Some(entries) = map.get(
                    &(Some(main_cat.to_string()), Some(sub.to_string()))) {
                    sub_lines.extend(entries.iter().cloned());
                    sub_lines.push(String::new());
                }
            }
            if sub_lines.len() > 2 { main_lines.extend(sub_lines); }
        }
        if main_lines.len() > 2 { lines.extend(main_lines); }
    }
    out.push_str(&lines.join("\n"));
    out.push('\n');
    out.push_str(&format!("\n{IGNORE_START_LINE}\n\n<hr/>\n\n"));
    for state in rstate_list {
        if let Some(entries) = log.rstates.get(state) {
            if !entries.is_empty() {
                out.push_str(&format!("== {state} ==\nFor {state}, {} bugs were fixed:\n\n",
                                      entries.len()));
                out.push_str(&entries.join("\n"));
                out.push_str("\n\n");
            }
        }
    }
    out.push_str(&format!("{IGNORE_END_LINE}\n"));
    out
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Args {
    pub source_dir: String,
    pub range_sha1: Option<String>,
    pub author: Option<String>,
    pub filter_type: Option<String>,
    pub filter_exclude_sha1_list: Vec<String>,
    pub filter_exclude_sha1_filepaths: Vec<String>,
    pub filter_exclude_releaselogs: Vec<String>,
    pub accept_log: bool,
    pub accept_pretty: bool,
    pub accept_releaselog: bool,
    pub blender_rev: Option<String>,
    pub blender_rstate: String,
    pub blender_rstate_list: Vec<String>,
}

pub fn argparse_create(args: &[String]) -> Result<Args, String> {
    let mut parsed = Args { blender_rstate: "alpha".into(), ..Args::default() };
    let mut i = 0;
    while i < args.len() {
        let (flag, inline) = match args[i].split_once('=') {
            Some((f, v)) => (f.to_string(), Some(v.to_string())),
            None => (args[i].clone(), None),
        };
        let mut value = |i: &mut usize| -> Result<String, String> {
            if let Some(v) = &inline { return Ok(v.clone()); }
            *i += 1;
            args.get(*i).cloned().ok_or_else(|| format!("{flag} requires a value"))
        };
        let mut values = |i: &mut usize| -> Vec<String> {
            let mut out = Vec::new();
            if let Some(v) = &inline { out.push(v.clone()); }
            while args.get(*i + 1).map(|a| !a.starts_with("--")).unwrap_or(false) {
                *i += 1;
                out.push(args[*i].clone());
            }
            out
        };
        match flag.as_str() {
            "--source" => parsed.source_dir = value(&mut i)?,
            "--range" => parsed.range_sha1 = Some(value(&mut i)?),
            "--author" => parsed.author = Some(value(&mut i)?),
            "--filter" => parsed.filter_type = Some(value(&mut i)?),
            "--filter-exclude-sha1" =>
                parsed.filter_exclude_sha1_list = value(&mut i)?.split(',').map(str::to_string).collect(),
            "--filter-exclude-sha1-fromfiles" =>
                parsed.filter_exclude_sha1_filepaths = values(&mut i),
            "--filter-exclude-fromreleaselogs" =>
                parsed.filter_exclude_releaselogs = values(&mut i),
            "--accept-log" => parsed.accept_log = true,
            "--accept-pretty" => parsed.accept_pretty = true,
            "--accept-releaselog" => parsed.accept_releaselog = true,
            "--blender-rev" => parsed.blender_rev = Some(value(&mut i)?),
            "--blender-rstate" => parsed.blender_rstate = value(&mut i)?,
            "--blender-rstate-list" =>
                parsed.blender_rstate_list = value(&mut i)?.split(',').map(str::to_string).collect(),
            other => return Err(format!("unrecognized argument: {other}")),
        }
        i += 1;
    }
    if parsed.source_dir.is_empty() { return Err("--source is required".into()); }
    Ok(parsed)
}

pub fn match_commit(c: &Commit, args: &Args,
                    exclude_sha1: &BTreeSet<String>,
                    exclude_messages: &BTreeSet<String>) -> Result<bool, String> {
    if let Some(filter) = &args.filter_type {
        let summary = gen_commit_summary(c);
        let first_line = c.body.trim().lines().next().unwrap_or("");
        let starts = |text: &str, prefixes: &[&str]| text.split_whitespace()
            .any(|w| prefixes.iter().any(|p| w.to_lowercase().starts_with(p)));
        match filter.as_str() {
            "BUGFIX" => if !starts(&summary, &["fix", "bugfix", "bug-fix"]) { return Ok(false); },
            "NOISE" => if !starts(first_line, &["cleanup"]) { return Ok(false); },
            other => return Err(format!("Filter type {other:?} isn't known")),
        }
    }
    if let Some(author) = &args.author {
        if *author != c.author { return Ok(false); }
    }
    if exclude_sha1.contains(&c.sha1) { return Ok(false); }
    if !exclude_messages.is_empty() {
        let mut unreported = false;
        if exclude_messages.contains(&gen_commit_message_pretty(c, &mut unreported)) {
            return Ok(false);
        }
    }
    Ok(true)
}

pub fn get_cat(ch: u8, max_idx: usize) -> Option<usize> {
    let cat = (ch as char).to_digit(10)? as usize;
    if cat < max_idx { Some(cat) } else { None }
}

pub fn exit_message(accept: usize, reject: usize) -> String {
    format!("  Written {} ({}) {} ({}) {} ({}) {} ({})",
        colorize(ACCEPT_FILE, "green"), accept,
        colorize(ACCEPT_LOG_FILE, "yellow"), accept,
        colorize(ACCEPT_PRETTY_FILE, "blue"), accept,
        colorize(REJECT_FILE, "red"), reject)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn commit(body: &str) -> Commit {
        Commit { sha1: "0123456789abcdef".into(), author: "Ann".into(),
                 date: "2026/01/01".into(), body: body.into(), files_status: vec![] }
    }
    #[test] fn pretty() {
        let mut unreported = false;
        let out = gen_commit_pretty(&commit("Fix T123: crash in editor"), &mut unreported, None);
        assert_eq!(out, "* Fix {{BugReport|123}}: crash in editor ({{GitCommit|rB0123456789}}).");
        assert!(!unreported);
        let mut unreported = false;
        assert!(gen_commit_message_pretty(&commit("Cleanup: tidy"), &mut unreported)
            .starts_with("Fix unreported:"));
        assert!(unreported);
        assert_eq!(gen_commit_unprettify(&out), "Fix {{BugReport|123}}: crash in editor");
    }
    #[test] fn release_log_round_trip() {
        let mut log = ReleaseLog {
            header: release_log_header("4.0", "aaaa111111", "bbbb222222", Some("RC3")),
            ..ReleaseLog::default()
        };
        log.rstates.insert("RC3".into(), Vec::new());
        let rendered = write_release_log(
            &mut log, &commit("Fix T9: thing"), (6, Some(2)), Some("RC3"),
            &["RC3".to_string()]);
        assert!(rendered.contains("=== Other ==="));
        assert!(rendered.contains("Total fixed bugs: 1"));
        let parsed = release_log_parse(&rendered, &["RC3".to_string()]);
        assert_eq!(parsed.count, [1, 0]);
    }
}
