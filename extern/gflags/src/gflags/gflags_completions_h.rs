//! Rust mirror of `extern/gflags/src/gflags/gflags_completions.h`.
//! Upstream: gflags 2.2.1, BSD-3-Clause, Copyright (c) 2008 Google Inc.
//! Header declares only `google::HandleCommandLineCompletions()`; the
//! documented completion semantics are implemented here as pure logic
//! over a flag catalog (process hijack/termination stays with caller):
//! `--foo<TAB>` prefix, `--foo?` substring in name, `??` also module
//! path, `???` also description, trailing `+` forces exhaustive list.
pub const ORIGINAL_PATH: &str = "extern/gflags/src/gflags/gflags_completions.h";
pub const ORIGINAL_LINES: u32 = 121;
pub const STATUS: &str = "written";
pub const NAMESPACE: &str = "google";
pub const TAB_COMPLETION_WORD_FLAG: &str = "tab_completion_word";
pub const TAB_COMPLETION_COLUMNS_FLAG: &str = "tab_completion_columns";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlagInfo {
    pub name: String, pub module: String, pub description: String,
    pub default_value: String, pub flag_type: String,
}
impl FlagInfo {
    pub fn new(name: &str, module: &str, description: &str, default: &str) -> Self {
        Self { name: name.into(), module: module.into(),
               description: description.into(), default_value: default.into(),
               flag_type: String::new() } }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchMode { Prefix, SubstringName, SubstringModule, SubstringDescription }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionRequest {
    pub word: String, pub mode: MatchMode, pub exhaustive: bool,
}
/// Parse the cursor word: strips leading dashes, counts trailing `?`,
/// detects trailing `+` (exhaustive) before/after the `?` run.
pub fn parse_completion_word(raw: &str) -> CompletionRequest {
    let mut w = raw.trim_start_matches('-').to_string();
    let mut exhaustive = false;
    if w.ends_with('+') { exhaustive = true; w.pop(); }
    let questions = w.chars().rev().take_while(|&c| c == '?').count();
    for _ in 0..questions { w.pop(); }
    if w.ends_with('+') { exhaustive = true; w.pop(); }
    let mode = match questions {
        0 => MatchMode::Prefix, 1 => MatchMode::SubstringName,
        2 => MatchMode::SubstringModule, _ => MatchMode::SubstringDescription };
    CompletionRequest { word: w, mode, exhaustive }
}
fn matches(flag: &FlagInfo, req: &CompletionRequest) -> bool {
    match req.mode {
        MatchMode::Prefix => flag.name.starts_with(&req.word),
        MatchMode::SubstringName => flag.name.contains(&req.word),
        MatchMode::SubstringModule =>
            flag.name.contains(&req.word) || flag.module.contains(&req.word),
        MatchMode::SubstringDescription =>
            flag.name.contains(&req.word) || flag.module.contains(&req.word)
                || flag.description.contains(&req.word),
    }
}
/// Ranked completions: exact/prefix name matches first, then shorter
/// names (most useful at top, per upstream strategy), then alpha.
pub fn complete_flags<'a>(flags: &'a [FlagInfo], req: &CompletionRequest) -> Vec<&'a FlagInfo> {
    let mut hits: Vec<&FlagInfo> = flags.iter().filter(|f| matches(f, req)).collect();
    hits.sort_by(|a, b| {
        let rank = |f: &FlagInfo| if f.name == req.word { 0 }
            else if f.name.starts_with(&req.word) { 1 } else { 2 };
        rank(a).cmp(&rank(b))
            .then(a.name.len().cmp(&b.name.len()))
            .then(a.name.cmp(&b.name))
    });
    hits
}
/// Common prefix of all hits; when it extends the cursor word, bash
/// completes to it directly instead of listing.
pub fn common_prefix(flags: &[&FlagInfo]) -> String {
    let Some(first) = flags.first() else { return String::new() };
    let mut prefix = first.name.clone();
    for f in &flags[1..] {
        while !f.name.starts_with(&prefix) {
            if prefix.pop().is_none() { return String::new(); }
        }
    }
    prefix
}
/// One display line: `--name=default  description`, truncated to the
/// terminal width (`--tab_completion_columns`), never splitting the
/// flag name itself.
pub fn format_completion(flag: &FlagInfo, columns: usize) -> String {
    let head = format!("--{}={}", flag.name, flag.default_value);
    if columns == 0 || head.len() + 2 + flag.description.len() <= columns {
        return format!("{head}  {}", flag.description);
    }
    if head.len() >= columns { return head; }
    let room = columns - head.len() - 2;
    let desc: String = flag.description.chars().take(room.saturating_sub(1)).collect();
    format!("{head}  {desc}…")
}
/// `HandleCommandLineCompletions` core: empty word = do nothing
/// (`None`); otherwise the lines to print before terminating.
pub fn handle_command_line_completions(flags: &[FlagInfo], tab_word: &str,
        columns: usize, max_listed: usize) -> Option<Vec<String>> {
    if tab_word.is_empty() { return None; }
    let req = parse_completion_word(tab_word);
    let hits = complete_flags(flags, &req);
    let prefix = common_prefix(&hits);
    if hits.len() > 1 && prefix.len() > req.word.len() && req.mode == MatchMode::Prefix {
        return Some(vec![format!("--{prefix}")]);
    }
    let limit = if req.exhaustive { hits.len() } else { hits.len().min(max_listed.max(1)) };
    Some(hits[..limit].iter().map(|f| format_completion(f, columns)).collect())
}
/// Bash hook line documented in the header.
pub fn bash_complete_command(script: &str, columns: usize, binaries: &[&str]) -> String {
    format!("complete -o bashdefault -o default -o nospace -C \\\n \
             '{script} --tab_completion_columns {columns}' \\\n  {}", binaries.join(" "))
}
#[cfg(test)]
mod tests { use super::*;
    fn catalog() -> Vec<FlagInfo> { vec![
        FlagInfo::new("verbose", "logging.cc", "chatty output", "false"),
        FlagInfo::new("version", "gflags.cc", "print version", "false"),
        FlagInfo::new("vmodule", "logging.cc", "per-module verbosity", "")] }
    #[test] fn modes() {
        let c = catalog();
        assert_eq!(parse_completion_word("--verb?").mode, MatchMode::SubstringName);
        assert!(parse_completion_word("--v+").exhaustive);
        let hits = complete_flags(&c, &parse_completion_word("--ver"));
        assert_eq!(hits.len(), 2);
        assert_eq!(common_prefix(&hits), "ver");
        assert!(handle_command_line_completions(&c, "", 80, 10).is_none());
        let lines = handle_command_line_completions(&c, "--verb", 80, 10).unwrap();
        assert!(lines[0].starts_with("--verbose=false")); } }
