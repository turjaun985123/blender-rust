//! Clang-based static checks over the build; currently struct initializer member-name comments must match the declaration.
//!
//! Converted from upstream Blender `tools/check_source/static_check_clang.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_source/static_check_clang.py";
pub const ORIGINAL_LINES: u32 = 591;
pub const STATUS: &str = "written-partial: libclang AST traversal is caller-supplied as node trees; struct-comment checking, filtering, CLI and run planning are implemented";


use std::collections::BTreeMap;

pub const CHECKER_IGNORE_PREFIX: &[&str] = &["extern"];
pub const CHECKER_EXCLUDE_SOURCE_FILES: &[&str] = &[
    "source/blender/editors/space_text/text_format_pov.cc",
    "source/blender/editors/space_text/text_format_pov_ini.cc",
];

pub fn env_warnings(bind_dir: Option<&str>, lib_dir: Option<&str>) -> Vec<String> {
    let mut warnings = Vec::new();
    if bind_dir.is_none() {
        warnings.push("$CLANG_BIND_DIR python binding dir not set".to_string());
    }
    if lib_dir.is_none() {
        warnings.push("$CLANG_LIB_DIR clang lib dir not set".to_string());
    }
    warnings
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceLocation {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub offset: usize,
}

impl std::fmt::Display for SourceLocation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}:{}:", self.file, self.line, self.column)
    }
}

/// AST node kinds the checker distinguishes (caller maps libclang).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    StructDecl,
    TypedefDecl,
    FieldDecl,
    InitListExpr,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub kind: NodeKind,
    pub spelling: String,
    pub type_spelling: String,
    pub location: SourceLocation,
    pub tokens: Vec<String>,
    pub children: Vec<Node>,
}

impl Node {
    pub fn new(kind: NodeKind, spelling: &str, file: &str) -> Self {
        Self {
            kind,
            spelling: spelling.to_string(),
            type_spelling: String::new(),
            location: SourceLocation { file: file.to_string(), line: 1, column: 1, offset: 0 },
            tokens: Vec::new(),
            children: Vec::new(),
        }
    }
}

/// Checker registry entry: id plus documentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckerInfo {
    pub id: &'static str,
    pub doc: &'static str,
}

pub const CHECKERS: &[CheckerInfo] = &[CheckerInfo {
    id: "struct_comments",
    doc: "Ensure comments in struct declarations match the members of the struct, e.g:\n\n   SomeStruct var = {\n       /*name*/ \"Text\",\n       /*children*/ nullptr,\n       /*flag*/ 0,\n   };\n\nWill generate a warning if any of the names in the prefix comments don't match the struct member names.",
}];

pub fn check_function_get_all() -> Vec<&'static str> {
    let mut names: Vec<&str> = CHECKERS.iter().map(|c| c.id).collect();
    names.sort();
    names
}

pub fn check_docstring_from_id(name: &str) -> Option<String> {
    CHECKERS.iter().find(|c| c.id == name).map(|c| format!("{}\n", c.doc.trim_matches('\n')))
}

/// Struct/member combinations whose comment mismatch is suppressed:
/// `(parent type, comment name, allowed member names)`. `PyTypeObject`
/// uses compile-time members that vary.
pub const STRUCT_COMMENTS_IGNORE: &[(&str, &str, &[&str])] =
    &[("PyTypeObject", "ob_base", &["ob_size"])];

fn suppress_warning(parent_type: &str, comment: &str, member: &str) -> bool {
    STRUCT_COMMENTS_IGNORE.iter().any(|(ty, name, members)| {
        *ty == parent_type && *name == comment && members.contains(&member)
    })
}

/// Extract the comment text preceding a child initializer, mirroring
/// upstream's backward scan over `file_data`: skip a trailing
/// `name::space::` qualifier and whitespace (noting newlines), stop at
/// line start or `{`, then keep only a leading `/* ... */` comment.
/// Returns `(comment_text, had_newline_before_value)`.
pub fn preceding_comment(file_data: &[u8], child_offset: usize) -> (String, bool) {
    let mut end = child_offset.min(file_data.len());
    while end > 0 {
        let ch = file_data[end - 1];
        if ch.is_ascii_alphabetic() || ch == b':' {
            end -= 1;
        } else {
            break;
        }
    }
    let mut has_newline = false;
    while end > 0 {
        match file_data[end - 1] {
            b'\t' | b' ' => end -= 1,
            b'\n' => {
                end -= 1;
                has_newline = true;
            }
            _ => break,
        }
    }
    let mut beg = end.saturating_sub(1);
    while beg != 0 && !matches!(file_data[beg], b'\n' | b'{') {
        beg -= 1;
    }
    // Snip a trailing comment-end that belongs to code after it.
    if end > beg {
        if let Some(pos) = find_last(&file_data[beg..end], b"*/") {
            // Upstream searches rfind("*/", end + 1, beg) which is an
            // empty range in Python; keep behaviour: no adjustment.
            let _ = pos;
        }
    }
    let text = String::from_utf8_lossy(&file_data[beg..end]).into_owned();
    if text.trim_start().starts_with("/*") {
        (text, has_newline)
    } else {
        (String::new(), has_newline)
    }
}

fn find_last(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).rposition(|w| w == needle)
}

/// The struct_comments check over a caller-supplied AST.
pub struct StructComments {
    pub verbose: bool,
}

impl StructComments {
    pub fn check_source(&self, filepath: &str, file_data: &[u8], root: &Node) -> Vec<String> {
        let mut struct_decl_map: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut struct_type_map: BTreeMap<String, String> = BTreeMap::new();
        let mut output = Vec::new();
        self.recurse(
            filepath,
            file_data,
            root,
            None,
            &mut struct_decl_map,
            &mut struct_type_map,
            &mut output,
        );
        output
    }

    fn recurse(
        &self,
        filepath: &str,
        file_data: &[u8],
        node: &Node,
        parent: Option<&Node>,
        struct_decl_map: &mut BTreeMap<String, Vec<String>>,
        struct_type_map: &mut BTreeMap<String, String>,
        output: &mut Vec<String>,
    ) {
        if node.kind == NodeKind::StructDecl && !node.children.is_empty() {
            let mut struct_type = node.spelling.trim().to_string();
            if struct_type.is_empty() {
                if let Some(parent) = parent {
                    if parent.kind == NodeKind::TypedefDecl
                        && parent.tokens.first().map(|t| t.as_str()) == Some("typedef")
                    {
                        if let Some(last) = parent.tokens.last() {
                            struct_type = last.clone();
                        }
                    }
                }
            }
            let members: Vec<String> = node
                .children
                .iter()
                .filter(|c| c.kind == NodeKind::FieldDecl)
                .map(|c| c.spelling.clone())
                .collect();
            struct_decl_map.insert(struct_type, members);
        }

        if node.location.file == filepath && node.kind == NodeKind::InitListExpr {
            self.check_init_list(
                node,
                parent,
                file_data,
                struct_decl_map,
                struct_type_map,
                output,
            );
        }

        for child in &node.children {
            self.recurse(filepath, file_data, child, Some(node), struct_decl_map, struct_type_map, output);
        }
    }

    fn check_init_list(
        &self,
        node: &Node,
        parent: Option<&Node>,
        file_data: &[u8],
        struct_decl_map: &BTreeMap<String, Vec<String>>,
        struct_type_map: &BTreeMap<String, String>,
        output: &mut Vec<String>,
    ) {
        // `const struct Foo` / array suffixes: last word is the type.
        let mut struct_type = node
            .type_spelling
            .split_whitespace()
            .last()
            .unwrap_or("")
            .to_string();
        let mut member_names = struct_decl_map.get(&struct_type);
        if member_names.is_none() {
            if let Some(mapped) = struct_type_map.get(&struct_type) {
                struct_type = mapped.clone();
                member_names = struct_decl_map.get(&struct_type);
            }
        }
        let Some(member_names) = member_names else { return };

        let children = &node.children;
        let mut comment_names: Vec<String> = Vec::new();
        // A comment directly before a value (no newline) signals the
        // member-name comment style is in use.
        let mut comment_names_prefix_any = false;
        for child in children {
            let (text, has_newline) = preceding_comment(file_data, child.location.offset);
            if !text.is_empty() && !has_newline {
                comment_names_prefix_any = true;
            }
            comment_names.push(text);
        }

        let total = member_names.len().min(comment_names.len());
        if total == 0 || !comment_names_prefix_any {
            return;
        }
        let mut result = vec![String::new(); total];
        let mut count_found = 0usize;
        let mut count_invalid = 0usize;
        for i in 0..total {
            let comment = &comment_names[i];
            if comment.contains("/*") && comment.contains("*/") {
                let name = comment.trim().trim_matches('/').trim_matches('*').trim();
                if name == member_names[i] {
                    count_found += 1;
                } else {
                    let parent_type = parent.map(|p| p.type_spelling.as_str()).unwrap_or("");
                    if !suppress_warning(parent_type, name, &member_names[i]) {
                        result[i] = format!(
                            "Incorrect! found \"{name}\" expected \"{}\"",
                            member_names[i]
                        );
                        count_invalid += 1;
                    }
                }
            } else {
                result[i] = format!("No comment for \"{}\"", member_names[i]);
            }
        }
        if count_found == 0 && count_invalid == 0 {
            output.push(format!("NONE: {} {}", node.location, node.type_spelling));
        } else if count_found != total {
            for (i, message) in result.iter().enumerate() {
                if !message.is_empty() {
                    output.push(format!("FAIL: {} {message}", children[i].location));
                }
            }
        } else {
            output.push(format!("OK: {} {}", node.location, node.type_spelling));
        }
    }
}

/// Filter build info to checkable sources: under `source/` or
/// `intern/ghost`, not excluded, matching at least one pattern
/// (caller supplies the compiled `--match` test). Missing excluded
/// files are an error, as upstream.
pub fn source_info_filter(
    source_info: &[(String, Vec<String>, Vec<String>)],
    source_dir: &str,
    matches: impl Fn(&str) -> bool,
) -> Result<Vec<(String, Vec<String>, Vec<String>)>, String> {
    let prefix = if source_dir.ends_with('/') {
        source_dir.to_string()
    } else {
        format!("{source_dir}/")
    };
    let mut excluded_remaining: Vec<&str> = CHECKER_EXCLUDE_SOURCE_FILES.to_vec();
    let mut result = Vec::new();
    for item in source_info {
        let filepath = &item.0;
        let Some(rel) = filepath.strip_prefix(&prefix) else {
            continue; // Generated/build-dir files are skipped.
        };
        if let Some(pos) = excluded_remaining.iter().position(|e| *e == rel) {
            excluded_remaining.remove(pos);
            continue;
        }
        if !(rel.starts_with("intern/ghost/") || rel.starts_with("source/")) {
            continue;
        }
        if !matches(rel) {
            continue;
        }
        result.push(item.clone());
    }
    if !excluded_remaining.is_empty() {
        excluded_remaining.sort();
        return Err(format!("Error: exclude file(s) are missing: {excluded_remaining:?}"));
    }
    Ok(result)
}

/// One planned per-file check (upstream runs these through a pool).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileCheck {
    pub filepath: String,
    pub args: Vec<String>,
    pub check_ids: Vec<String>,
}

pub fn plan_checks(
    source_info: &[(String, Vec<String>, Vec<String>)],
    source_defines: &[String],
    check_ids: &[String],
) -> Vec<FileCheck> {
    source_info
        .iter()
        .map(|(filepath, inc_dirs, defs)| {
            let mut args: Vec<String> = inc_dirs.iter().map(|i| format!("-I{i}")).collect();
            args.extend(defs.iter().map(|d| format!("-D{d}")));
            args.extend(source_defines.iter().cloned());
            FileCheck { filepath: filepath.clone(), args, check_ids: check_ids.to_vec() }
        })
        .collect()
}

/// Join per-checker output for one file; empty when nothing reported.
pub fn join_output(parts: &[Vec<String>]) -> String {
    let lines: Vec<&String> = parts.iter().flatten().collect();
    if lines.is_empty() {
        String::new()
    } else {
        lines.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n")
    }
}

pub fn parse_error_line(filepath: &str, error: &str) -> String {
    format!("PARSE_ERROR: {filepath} {error}")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub match_patterns: Vec<String>,
    pub checks: Vec<String>,
    pub jobs: i64,
}

/// `--match REGEX... --checks a,b --jobs N` (match/checks required).
pub fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut match_patterns = Vec::new();
    let mut checks: Option<Vec<String>> = None;
    let mut jobs: i64 = 0;
    let mut i = 0;
    while i < argv.len() {
        let arg = &argv[i];
        let (flag, inline) = match arg.split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f.to_string(), Some(v.to_string())),
            _ => (arg.clone(), None),
        };
        match flag.as_str() {
            "--match" => {
                if let Some(v) = inline {
                    match_patterns.push(v);
                } else {
                    let mut took = false;
                    while i + 1 < argv.len() && !argv[i + 1].starts_with("--") {
                        i += 1;
                        match_patterns.push(argv[i].clone());
                        took = true;
                    }
                    if !took {
                        return Err("argument --match: expected at least one argument".into());
                    }
                }
            }
            "--checks" => {
                let value = match inline {
                    Some(v) => v,
                    None => {
                        i += 1;
                        argv.get(i).cloned().ok_or("argument --checks: expected one argument")?
                    }
                };
                checks = Some(value.split(',').map(|s| s.to_string()).collect());
            }
            "--jobs" => {
                let value = match inline {
                    Some(v) => v,
                    None => {
                        i += 1;
                        argv.get(i).cloned().ok_or("argument --jobs: expected one argument")?
                    }
                };
                jobs = value.parse().map_err(|_| format!("argument --jobs: invalid int value: {value:?}"))?;
            }
            _ => return Err(format!("unrecognized argument: {flag}")),
        }
        i += 1;
    }
    if match_patterns.is_empty() {
        return Err("the following arguments are required: --match".into());
    }
    let checks = checks.ok_or("the following arguments are required: --checks")?;
    for check in &checks {
        if !CHECKERS.iter().any(|c| c.id == check) {
            return Err(format!("unknown checker: {check}"));
        }
    }
    Ok(Args { match_patterns, checks, jobs })
}

/// Effective worker count: `<= 0` means CPU count.
pub fn effective_jobs(jobs: i64, cpu_count: usize) -> usize {
    if jobs <= 0 {
        cpu_count.max(1)
    } else {
        jobs as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn struct_comment_check() {
        let data = b"Foo f = {\n  /*name*/ \"x\",\n  /*wrong*/ 0,\n};\n";
        let mut decl = Node::new(NodeKind::StructDecl, "Foo", "a.c");
        decl.children = vec![
            Node::new(NodeKind::FieldDecl, "name", "a.c"),
            Node::new(NodeKind::FieldDecl, "flag", "a.c"),
        ];
        let mut init = Node::new(NodeKind::InitListExpr, "", "a.c");
        init.type_spelling = "struct Foo".into();
        let mut c0 = Node::new(NodeKind::Other, "", "a.c");
        c0.location.offset = data.windows(3).position(|w| w == b"\"x\"").unwrap();
        let mut c1 = Node::new(NodeKind::Other, "", "a.c");
        c1.location.offset = data.iter().rposition(|b| *b == b'0').unwrap();
        init.children = vec![c0, c1];
        let mut root = Node::new(NodeKind::Other, "", "a.c");
        root.children = vec![decl, init];
        let out = StructComments { verbose: false }.check_source("a.c", data, &root);
        assert_eq!(out.len(), 1);
        assert!(out[0].contains("Incorrect! found \"wrong\" expected \"flag\""), "{out:?}");
    }
    #[test]
    fn args_and_filter() {
        let args = parse_args(&["--match=.*".into(), "--checks=struct_comments".into(), "--jobs".into(), "2".into()]).unwrap();
        assert_eq!(args.jobs, 2);
        assert!(parse_args(&["--checks=struct_comments".into()]).is_err());
        let info = vec![
            ("/src/source/a.c".to_string(), vec![], vec![]),
            ("/build/gen.c".to_string(), vec![], vec![]),
        ];
        // Excluded files missing from the list is an upstream error.
        assert!(source_info_filter(&info, "/src", |_| true).is_err());
    }
}
