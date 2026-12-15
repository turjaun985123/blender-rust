//! Mini RST doctree: extract directives with indent nesting for doc completeness checks.
pub const ORIGINAL_PATH: &str = "tests/python/rst_to_doctree_mini.py";
pub const ORIGINAL_LINES: u32 = 79;
pub const STATUS: &str = "written-partial: file reading replaced by line input; directive tree logic preserved";
#[derive(Clone, Debug, PartialEq)]
pub struct Directive { pub directive_type: String, pub value: String,
    pub value_strip: String, pub line: usize, pub indent: usize,
    pub members: Vec<Directive> }

/// `^\.\.\s([a-zA-Z09\-]+)::\s*(.*)\s*$` on the lstripped line
/// (note the original character class: letters, 0, 9 and hyphen).
pub fn match_directive(line_strip: &str) -> Option<(String, String)> {
    let rest = line_strip.strip_prefix("..")?;
    let rest = rest.strip_prefix(|c: char| c.is_whitespace())?;
    let (name, value) = rest.split_once("::")?;
    if name.is_empty() || !name.chars().all(|c|
        c.is_ascii_alphabetic() || c == '0' || c == '9' || c == '-') {
        return None;
    }
    Some((name.to_string(), value.trim().to_string()))
}
/// Parse directives into a tree by indentation; returns top-level items.
/// literalinclude directives are not followed.
pub fn parse_rst_py(lines: &[&str]) -> Vec<Directive> {
    // Flat list with parent links, assembled into a tree at the end.
    struct Node { directive: Directive, parent: Option<usize> }
    let mut nodes: Vec<Node> = Vec::new();
    let mut indent_map: std::collections::BTreeMap<usize, usize> = Default::default();
    let mut indent_prev = 0usize;
    let mut last_at_indent: std::collections::BTreeMap<usize, usize> = Default::default();
    for (i, line) in lines.iter().enumerate() {
        let line_strip = line.trim_start();
        let Some((directive, value)) = match_directive(line_strip) else { continue };
        let indent = line.len() - line_strip.len();
        let value_strip = value.replace('(', " ").split_whitespace()
            .next().unwrap_or("").to_string();
        if indent_prev < indent { indent_map.insert(indent, indent_prev); }
        let parent = if indent > 0 {
            indent_map.get(&indent)
                .and_then(|parent_indent| last_at_indent.get(parent_indent).copied())
        } else { None };
        nodes.push(Node {
            directive: Directive { directive_type: directive, value,
                value_strip, line: i, indent, members: Vec::new() },
            parent,
        });
        last_at_indent.insert(indent, nodes.len() - 1);
        indent_prev = indent;
    }
    fn build(nodes: &[Node], parent: Option<usize>) -> Vec<Directive> {
        nodes.iter().enumerate()
            .filter(|(_, n)| n.parent == parent)
            .map(|(idx, n)| {
                let mut d = n.directive.clone();
                d.members = build(nodes, Some(idx));
                d
            }).collect()
    }
    build(&nodes, None)
}
pub fn main_files(argv: &[String]) -> Vec<&String> {
    argv.iter().filter(|arg| {
        let lower = arg.to_lowercase();
        lower.ends_with(".txt") || lower.ends_with(".rst")
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn parses_nested_directives() {
        let tree = parse_rst_py(&[
            ".. class:: MyClass",
            "",
            "   .. method:: draw(context)",
            "   .. attribute:: name",
            ".. function:: helper()",
            "not a directive",
        ]);
        assert_eq!(tree.len(), 2);
        assert_eq!(tree[0].directive_type, "class");
        assert_eq!(tree[0].value_strip, "MyClass");
        assert_eq!(tree[0].members.len(), 2);
        assert_eq!(tree[0].members[0].value_strip, "draw");
        assert_eq!(tree[0].members[0].line, 2);
        assert_eq!(tree[1].directive_type, "function");
    }
    #[test] fn directive_name_charset() {
        assert!(match_directive(".. data:: x").is_some());
        assert!(match_directive(".. my-directive:: x").is_some());
        assert!(match_directive(".. bad_name:: x").is_none()); // '_' not in class
        assert!(match_directive("..class:: x").is_none()); // needs whitespace
    }
    #[test] fn main_picks_rst_files() {
        let argv = vec!["prog".into(), "a.rst".into(), "b.py".into(), "C.TXT".into()];
        assert_eq!(main_files(&argv).len(), 2);
    }
}
