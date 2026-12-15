//! Rust port of upstream Blender file `source/blender/makesrna/rna_cleanup/rna_cleaner_merge.py`.
//!
//! Merge tool for RNA cleanup work files: matches entries between two files, takes comment and target name from the incoming file, and reports lost entries.
//!
//! Upstream commit: 7d892b4e. Write-only conversion phase: this file is
//! self-contained, neighbouring types are duplicated locally, and module
//! wiring/deduplication happens in a later phase.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/rna_cleanup/rna_cleaner_merge.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 65;

/// Conversion status of this file.
pub const STATUS: &str = "written";

// Merge tool for RNA cleanup work files.
//
// Each work file holds a list of tuples describing one RNA property
// rename: (comment, changed, class, from, to, keyword-check, type,
// description) in the full form, though this merger only relies on
// positions 0, 2, 3 and 4. Two files are merged by matching entries on
// (last `|`-separated part of the class field, from-name); the merged
// entry keeps the base file's fields except comment and target name,
// which come from the incoming file. Entries that only exist in the
// incoming file are reported as "lost".

use std::collections::BTreeMap;

/// One work-file entry, kept as its tuple fields.
pub type WorkLine = Vec<String>;

/// Identity of an entry: the part of the class field after the last
/// `|`, plus the original property name.
pub fn work_line_id(line: &[String]) -> (String, String) {
    let class = line.get(2).map(String::as_str).unwrap_or("");
    let tail = class.rsplit('|').next().unwrap_or("").to_string();
    let from = line.get(3).cloned().unwrap_or_default();
    (tail, from)
}

/// Outcome of a merge: the merged entries plus any incoming entries that
/// had no counterpart in the base file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeResult {
    pub merged: Vec<WorkLine>,
    pub lost: Vec<WorkLine>,
}

/// Merge `from_lines` into `to_lines`. Later duplicates within one file
/// win, matching the dictionary construction upstream. Iteration order
/// of the result follows the base dictionary's insertion order.
pub fn merge_work_lines(to_lines: &[WorkLine], from_lines: &[WorkLine]) -> MergeResult {
    let mut from_dict: BTreeMap<(String, String), WorkLine> = BTreeMap::new();
    let mut from_order: Vec<(String, String)> = Vec::new();
    for line in from_lines {
        let key = work_line_id(line);
        if !from_dict.contains_key(&key) {
            from_order.push(key.clone());
        }
        from_dict.insert(key, line.clone());
    }
    let mut to_dict: BTreeMap<(String, String), WorkLine> = BTreeMap::new();
    let mut to_order: Vec<(String, String)> = Vec::new();
    for line in to_lines {
        let key = work_line_id(line);
        if !to_dict.contains_key(&key) {
            to_order.push(key.clone());
        }
        to_dict.insert(key, line.clone());
    }

    let mut merged = Vec::new();
    for key in &to_order {
        let base = to_dict.get(key).expect("key from order list").clone();
        let incoming = from_dict.remove(key).unwrap_or_else(|| base.clone());
        let mut entry = base;
        if entry.len() > 4 && incoming.len() > 4 {
            entry[0] = incoming[0].clone();
            entry[4] = incoming[4].clone();
        }
        merged.push(entry);
    }
    let lost = from_order
        .iter()
        .filter_map(|key| from_dict.get(key).cloned())
        .collect();
    MergeResult { merged, lost }
}

/// Render entries as a Python work file: sorted by entry identity, one
/// tuple literal per line inside an `rna_api` list.
pub fn render_work_file(lines: &[WorkLine]) -> String {
    let mut sorted: Vec<WorkLine> = lines.to_vec();
    sorted.sort_by_key(|line| work_line_id(line));
    let mut out = String::from("rna_api = [\n");
    for line in &sorted {
        out.push_str("    ");
        out.push_str(&python_tuple_repr(line));
        out.push_str(",\n");
    }
    out.push_str("]\n");
    out
}

/// Python `repr` of a tuple of strings.
pub fn python_tuple_repr(fields: &[String]) -> String {
    let parts: Vec<String> = fields.iter().map(|field| python_str_repr(field)).collect();
    if parts.len() == 1 {
        format!("({},)", parts[0])
    } else {
        format!("({})", parts.join(", "))
    }
}

/// Python `repr` of one string: single quotes unless the string contains
/// a single quote but no double quote, with the usual escapes.
pub fn python_str_repr(value: &str) -> String {
    let quote = if value.contains('\'') && !value.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::new();
    out.push(quote);
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 => out.push_str(&format!("\\x{:02x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

/// Parse a Python work file's `rna_api` list of string tuples. This is a
/// small literal parser, not a Python interpreter: it accepts the format
/// [`render_work_file`] and the upstream tool produce (a list of tuples
/// of quoted strings, with comments and trailing commas).
pub fn parse_work_file(text: &str) -> Result<Vec<WorkLine>, String> {
    let mut lines = Vec::new();
    let mut chars = text.chars().peekable();
    // Skip everything up to the opening bracket of the list.
    for ch in chars.by_ref() {
        if ch == '[' {
            break;
        }
    }
    loop {
        skip_space_and_comments(&mut chars);
        match chars.peek() {
            None => return Err("unexpected end of file inside rna_api list".to_string()),
            Some(']') => {
                chars.next();
                break;
            }
            Some('(') => {
                chars.next();
                let mut fields = Vec::new();
                loop {
                    skip_space_and_comments(&mut chars);
                    match chars.peek() {
                        Some(')') => {
                            chars.next();
                            break;
                        }
                        Some(',') => {
                            chars.next();
                        }
                        Some(_) => fields.push(parse_python_string(&mut chars)?),
                        None => return Err("unexpected end of file inside tuple".to_string()),
                    }
                }
                lines.push(fields);
            }
            Some(',') => {
                chars.next();
            }
            Some(other) => return Err(format!("unexpected character '{other}' in rna_api list")),
        }
    }
    Ok(lines)
}

fn skip_space_and_comments(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
    loop {
        match chars.peek() {
            Some(ch) if ch.is_whitespace() => {
                chars.next();
            }
            Some('#') => {
                for ch in chars.by_ref() {
                    if ch == '\n' {
                        break;
                    }
                }
            }
            _ => break,
        }
    }
}

fn parse_python_string(
    chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
) -> Result<String, String> {
    let quote = match chars.next() {
        Some(q @ ('\'' | '"')) => q,
        other => return Err(format!("expected string literal, found {other:?}")),
    };
    let mut out = String::new();
    loop {
        match chars.next() {
            None => return Err("unterminated string literal".to_string()),
            Some(ch) if ch == quote => break,
            Some('\\') => match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('\\') => out.push('\\'),
                Some('\'') => out.push('\''),
                Some('"') => out.push('"'),
                Some('x') => {
                    let hex: String = chars.by_ref().take(2).collect();
                    let value = u32::from_str_radix(&hex, 16)
                        .map_err(|_| format!("invalid hex escape \\x{hex}"))?;
                    out.push(char::from_u32(value).ok_or("invalid hex escape value")?);
                }
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => return Err("unterminated escape".to_string()),
            },
            Some(ch) => out.push(ch),
        }
    }
    Ok(out)
}

/// File names the merger writes, derived from the base (`to`) file name:
/// `<base>_merged.py`, plus `<base>_lost.py` when entries were lost.
pub fn output_file_names(to_file: &str, lost_count: usize) -> (String, Option<String>) {
    let stem = to_file.strip_suffix(".py").unwrap_or(to_file);
    let merged = format!("{stem}_merged.py");
    let lost = if lost_count > 0 {
        Some(format!("{stem}_lost.py"))
    } else {
        None
    };
    (merged, lost)
}

/// Validate the two positional arguments: both must name `.py` files.
/// The last argument is the incoming file, the second-to-last the base.
pub fn check_arguments(args: &[String]) -> Result<(String, String), String> {
    if args.len() < 2 {
        return Err("Only accepts 2 py files as arguments.".to_string());
    }
    let from_file = &args[args.len() - 1];
    let to_file = &args[args.len() - 2];
    if !(from_file.ends_with(".py") && to_file.ends_with(".py")) {
        return Err("Only accepts 2 py files as arguments.".to_string());
    }
    Ok((to_file.clone(), from_file.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(comment: &str, class: &str, from: &str, to: &str) -> WorkLine {
        vec![
            comment.into(),
            "changed".into(),
            class.into(),
            from.into(),
            to.into(),
            "".into(),
            "boolean".into(),
            "desc".into(),
        ]
    }

    #[test]
    fn identity_uses_class_tail_and_from_name() {
        let entry = line("", "note|ToolSettings", "snap", "use_snap");
        assert_eq!(work_line_id(&entry), ("ToolSettings".into(), "snap".into()));
    }

    #[test]
    fn merge_takes_comment_and_target_from_incoming() {
        let base = vec![
            line("old", "ToolSettings", "snap", "use_snap"),
            line("", "Object", "hide", "hide"),
        ];
        let incoming = vec![
            line("new", "x|ToolSettings", "snap", "use_snap_align"),
            line("", "Scene", "frame", "frame_current"),
        ];
        let result = merge_work_lines(&base, &incoming);
        assert_eq!(result.merged.len(), 2);
        assert_eq!(result.merged[0][0], "new");
        assert_eq!(result.merged[0][4], "use_snap_align");
        // Class field stays with the base entry.
        assert_eq!(result.merged[0][2], "ToolSettings");
        assert_eq!(result.lost.len(), 1);
        assert_eq!(result.lost[0][2], "Scene");
    }

    #[test]
    fn render_and_parse_round_trip() {
        let lines = vec![
            line("", "Object", "hide", "hide"),
            line("it's", "ToolSettings", "snap", "use_snap"),
        ];
        let text = render_work_file(&lines);
        assert!(text.starts_with("rna_api = [\n"));
        let parsed = parse_work_file(&text).unwrap();
        // Sorted by identity: Object before ToolSettings.
        assert_eq!(parsed[0][2], "Object");
        assert_eq!(parsed[1][0], "it's");
        assert_eq!(parsed[1][4], "use_snap");
    }

    #[test]
    fn output_names_and_argument_check() {
        assert_eq!(
            output_file_names("out_work.py", 0),
            ("out_work_merged.py".into(), None)
        );
        assert_eq!(
            output_file_names("out_work.py", 2).1.as_deref(),
            Some("out_work_lost.py")
        );
        let args = vec!["prog".into(), "out_work.py".into(), "rna_booleans_work.py".into()];
        assert_eq!(
            check_arguments(&args).unwrap(),
            ("out_work.py".into(), "rna_booleans_work.py".into())
        );
        assert!(check_arguments(&["prog".into(), "a.txt".into(), "b.py".into()]).is_err());
    }
}
