//! gflags tab-completion: candidate generation and layout.
//!
//! Third-party: BSD-3-Clause (Google Inc., see extern COPYING). Original C/C++ body not copied; this is an
//! independent Rust reimplementation of its public surface/behaviour.
//! Upstream Blender commit 7d892b4e; mirrors upstream layout 1:1.

pub const ORIGINAL_PATH: &str = "extern/gflags/src/gflags_completions.cc";
pub const ORIGINAL_LINES: u32 = 768;
pub const STATUS: &str = "written-partial: shell-specific completion script emission and notable-flag grouping heuristics simplified";

#[derive(Clone, Debug, PartialEq)]
pub struct FlagCandidate { pub name: String, pub help: String, pub is_bool: bool, pub default_value: String }

#[derive(Clone, Debug)]
pub struct CompletionOptions {
    pub word: String,
    pub columns: usize,
    pub show_help: bool,
}
impl Default for CompletionOptions {
    fn default() -> Self { Self { word: String::new(), columns: 80, show_help: true } }
}

/// Flags whose name starts with the typed prefix (dashes stripped).
/// Bool flags also offer the --no<name> form, as upstream does.
pub fn complete(candidates: &[FlagCandidate], word: &str) -> Vec<String> {
    let prefix = word.trim_start_matches('-');
    let mut out = Vec::new();
    for c in candidates {
        if c.name.starts_with(prefix) { out.push(format!("--{}", c.name)); }
        if c.is_bool {
            let neg = format!("no{}", c.name);
            if neg.starts_with(prefix) { out.push(format!("--{neg}")); }
        }
    }
    out.sort();
    out.dedup();
    out
}
/// Longest common prefix of completions, for shell prefix extension.
pub fn common_prefix(items: &[String]) -> String {
    let Some(first) = items.first() else { return String::new() };
    let mut end = first.len();
    for item in &items[1..] {
        end = end.min(item.bytes().zip(first.bytes()).take_while(|(a, b)| a == b).count());
    }
    first[..end].to_string()
}
/// Group candidates by defining module file ("notable" vs rest upstream).
pub fn group_by_file<'a>(items: &'a [(String, FlagCandidate)]) -> Vec<(String, Vec<&'a FlagCandidate>)> {
    let mut groups: Vec<(String, Vec<&FlagCandidate>)> = Vec::new();
    for (file, cand) in items {
        match groups.iter_mut().find(|(f, _)| f == file) {
            Some((_, v)) => v.push(cand),
            None => groups.push((file.clone(), vec![cand])),
        }
    }
    for (_, v) in &mut groups { v.sort_by(|a, b| a.name.cmp(&b.name)); }
    groups.sort_by(|a, b| a.0.cmp(&b.0));
    groups
}
/// Lay completions out in columns fitting `width` (tab_completion_columns).
pub fn format_columns(items: &[String], width: usize) -> String {
    if items.is_empty() { return String::new(); }
    let cell = items.iter().map(|s| s.len()).max().unwrap_or(0) + 2;
    let cols = (width / cell.max(1)).max(1);
    let mut out = String::new();
    for (i, item) in items.iter().enumerate() {
        out.push_str(item);
        if (i + 1) % cols == 0 || i + 1 == items.len() { out.push('\n'); }
        else { out.push_str(&" ".repeat(cell - item.len())); }
    }
    out
}
/// One-line display: --name (help) [default], truncated to width.
pub fn display_line(c: &FlagCandidate, width: usize) -> String {
    let mut s = format!("--{} ({})", c.name, c.help);
    if !c.default_value.is_empty() { s.push_str(&format!(" default: {}", c.default_value)); }
    if s.len() > width && width > 3 { s.truncate(width - 3); s.push_str("..."); }
    s
}
/// Entry point mirroring HandleCommandLineCompletions: returns the text
/// to print, or None when no completion was requested (empty word and
/// the special --tab_completion_word flag unset).
pub fn handle_completions(candidates: &[FlagCandidate], opts: &CompletionOptions) -> Option<String> {
    if opts.word.is_empty() { return None; }
    let matches = complete(candidates, &opts.word);
    if matches.is_empty() { return Some(String::new()); }
    if opts.show_help && matches.len() <= 20 {
        let prefix = opts.word.trim_start_matches('-');
        let lines: Vec<String> = candidates.iter()
            .filter(|c| c.name.starts_with(prefix))
            .map(|c| display_line(c, opts.columns)).collect();
        Some(lines.join("\n") + "\n")
    } else {
        Some(format_columns(&matches, opts.columns))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cands() -> Vec<FlagCandidate> {
        vec![
            FlagCandidate { name: "verbose".into(), help: "loud".into(), is_bool: true, default_value: "false".into() },
            FlagCandidate { name: "version".into(), help: "ver".into(), is_bool: false, default_value: String::new() },
            FlagCandidate { name: "count".into(), help: "n".into(), is_bool: false, default_value: "1".into() },
        ]
    }
    #[test]
    fn completes_with_negation() {
        assert_eq!(complete(&cands(), "--ver"), vec!["--verbose", "--version"]);
        assert_eq!(complete(&cands(), "--nov"), vec!["--noverbose"]);
        assert_eq!(common_prefix(&complete(&cands(), "--ver")), "--ver");
    }
    #[test]
    fn columns_wrap() {
        let items: Vec<String> = (0..6).map(|i| format!("--f{i}")).collect();
        assert_eq!(format_columns(&items, 14).lines().count(), 3);
    }
}
