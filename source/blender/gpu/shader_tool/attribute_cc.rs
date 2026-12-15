//! Rust mirror of `source/blender/gpu/shader_tool/attribute.cc`.
//! Attribute linting (token and AST variants), noop-attribute lowering
//! and attribute-sequence merging, over token/AST stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/attribute.cc";
pub const ORIGINAL_LINES: u32 = 331;
pub const STATUS: &str =
    "written-partial: parser token/scope/AST mutation machinery replaced by stand-in token lists and attribute records";

/// Attributes requiring no argument (token lint).
pub const NO_ARG_ATTRIBUTES: &[&str] = &["base_instance", "clip_distance", "force_inline", "compilation_constant", "compute", "shared", "early_fragment_tests", "flat", "frag_coord", "frag_stencil_ref", "fragment", "front_facing", "bary_coord", "global_invocation_id", "in", "instance_id", "instance_index", "layer", "local_invocation_id", "local_invocation_index", "no_perspective", "num_work_groups", "out", "subpass_in", "point_coord", "point_size", "position", "push_constant", "resource_table", "smooth", "vertex_id", "legacy_info", "legacy_iface", "vertex", "viewport_index", "work_group_id", "maybe_unused", "fallthrough", "nodiscard", "node", "clip_control", "texture_atomic"];
/// Attributes requiring exactly one argument (token lint).
pub const ONE_ARG_ATTRIBUTES: &[&str] = &["acceleration_structure", "attribute", "index", "frag_color", "frag_depth", "uniform", "condition", "raster_order_group", "frequency", "sampler", "specialization_constant"];
/// Attributes requiring two arguments.
pub const TWO_ARG_ATTRIBUTES: &[&str] = &["storage", "subpass_input"];
/// Attributes requiring three arguments.
pub const THREE_ARG_ATTRIBUTES: &[&str] = &["image"];
/// Attributes requiring at least one argument.
pub const AT_LEAST_ONE_ARG_ATTRIBUTES: &[&str] =
    &["local_size", "metal_max_total_threads_per_threadgroup"];

/// AST lint argument range: `size == 0` no args, `size == 1` exactly
/// `start` args, `size > 1` between `start` and `start + size - 1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArgCount { pub start: i32, pub size: i32 }
impl ArgCount {
    pub fn last(&self) -> i32 { self.start + self.size - 1 }
}
pub const AST_ATTRIBUTE_ARGS: &[(&str, ArgCount)] = &[
    ("base_instance", ArgCount { start: 0, size: 0 }),
    ("clip_control", ArgCount { start: 0, size: 0 }),
    ("clip_distance", ArgCount { start: 0, size: 0 }),
    ("compilation_constant", ArgCount { start: 0, size: 0 }),
    ("compute", ArgCount { start: 0, size: 0 }),
    ("early_fragment_tests", ArgCount { start: 0, size: 0 }),
    ("fallthrough", ArgCount { start: 0, size: 0 }),
    ("flat", ArgCount { start: 0, size: 0 }),
    ("force_inline", ArgCount { start: 0, size: 0 }),
    ("frag_coord", ArgCount { start: 0, size: 0 }),
    ("frag_stencil_ref", ArgCount { start: 0, size: 0 }),
    ("fragment", ArgCount { start: 0, size: 0 }),
    ("front_facing", ArgCount { start: 0, size: 0 }),
    ("bary_coord", ArgCount { start: 0, size: 0 }),
    ("global_invocation_id", ArgCount { start: 0, size: 0 }),
    ("host_shared", ArgCount { start: 0, size: 0 }),
    ("in", ArgCount { start: 0, size: 0 }),
    ("instance_id", ArgCount { start: 0, size: 0 }),
    ("instance_index", ArgCount { start: 0, size: 0 }),
    ("layer", ArgCount { start: 0, size: 0 }),
    ("legacy_info", ArgCount { start: 0, size: 0 }),
    ("legacy_iface", ArgCount { start: 0, size: 0 }),
    ("local_invocation_id", ArgCount { start: 0, size: 0 }),
    ("local_invocation_index", ArgCount { start: 0, size: 0 }),
    ("maybe_unused", ArgCount { start: 0, size: 0 }),
    ("no_perspective", ArgCount { start: 0, size: 0 }),
    ("node", ArgCount { start: 0, size: 0 }),
    ("nodiscard", ArgCount { start: 0, size: 0 }),
    ("no_fast_math", ArgCount { start: 0, size: 0 }),
    ("num_work_groups", ArgCount { start: 0, size: 0 }),
    ("out", ArgCount { start: 0, size: 0 }),
    ("point_coord", ArgCount { start: 0, size: 0 }),
    ("point_size", ArgCount { start: 0, size: 0 }),
    ("position", ArgCount { start: 0, size: 0 }),
    ("push_constant", ArgCount { start: 0, size: 0 }),
    ("resource_table", ArgCount { start: 0, size: 0 }),
    ("shared", ArgCount { start: 0, size: 0 }),
    ("smooth", ArgCount { start: 0, size: 0 }),
    ("static_branch", ArgCount { start: 0, size: 0 }),
    ("subpass_in", ArgCount { start: 0, size: 0 }),
    ("texture_atomic", ArgCount { start: 0, size: 0 }),
    ("unroll", ArgCount { start: 0, size: 0 }),
    ("vertex", ArgCount { start: 0, size: 0 }),
    ("vertex_id", ArgCount { start: 0, size: 0 }),
    ("viewport_index", ArgCount { start: 0, size: 0 }),
    ("work_group_id", ArgCount { start: 0, size: 0 }),
    ("attribute", ArgCount { start: 1, size: 1 }),
    ("capacity", ArgCount { start: 1, size: 1 }),
    ("condition", ArgCount { start: 1, size: 1 }),
    ("frag_color", ArgCount { start: 1, size: 1 }),
    ("frag_depth", ArgCount { start: 1, size: 1 }),
    ("frequency", ArgCount { start: 1, size: 1 }),
    ("unroll_n", ArgCount { start: 1, size: 1 }),
    ("index", ArgCount { start: 1, size: 1 }),
    ("metal_max_total_threads_per_threadgroup", ArgCount { start: 1, size: 1 }),
    ("raster_order_group", ArgCount { start: 1, size: 1 }),
    ("sampler", ArgCount { start: 1, size: 1 }),
    ("specialization_constant", ArgCount { start: 1, size: 1 }),
    ("uniform", ArgCount { start: 1, size: 1 }),
    ("acceleration_structure", ArgCount { start: 1, size: 1 }),
    ("storage", ArgCount { start: 2, size: 1 }),
    ("subpass_input", ArgCount { start: 2, size: 1 }),
    ("image", ArgCount { start: 3, size: 1 }),
    ("local_size", ArgCount { start: 1, size: 3 }),
];
pub fn ast_arg_count(name: &str) -> Option<ArgCount> {
    AST_ATTRIBUTE_ARGS.iter().find(|(n, _)| *n == name).map(|(_, c)| *c)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LintError { pub attribute: String, pub message: String }
fn err(attribute: &str, message: impl Into<String>) -> LintError {
    LintError { attribute: attribute.into(), message: message.into() }
}

/// One attribute occurrence in a `[[...]]` list (token stand-in).
#[derive(Clone, Debug)]
pub struct AttributeUse {
    pub name: String,
    pub has_args: bool,
    pub arg_count: usize,
}
/// Context around an attribute list for placement checks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Placement {
    /// Preceded by a declaration-start token / preprocessor / nothing.
    #[default] DeclarationStart,
    /// Preceded by something else (mid-declaration).
    MidDeclaration,
    /// List directly follows `struct`/`enum` (host_shared).
    AfterStructOrEnum,
    /// List follows a `for` header (unroll).
    AfterFor,
    /// List follows an `if` condition (static_branch).
    AfterIf,
}

/// `lower_noop_attributes`: erase `maybe_unused`/`fallthrough` from
/// attribute lists, with the neighbouring comma, or the whole list when
/// it becomes empty. Returns remaining lists.
pub fn lower_noop_attributes(lists: Vec<Vec<String>>) -> Vec<Vec<String>> {
    lists.into_iter().filter_map(|list| {
        let kept: Vec<String> = list.into_iter()
            .filter(|a| a != "maybe_unused" && a != "fallthrough").collect();
        if kept.is_empty() { None } else { Some(kept) }
    }).collect()
}

/// `lint_attributes` (token variant) for one attribute list. Returns
/// errors; a non-empty result means upstream erases the whole list.
pub fn lint_attributes(list: &[AttributeUse], placement: Placement) -> Vec<LintError> {
    let mut errors = Vec::new();
    for attr in list {
        let name = attr.name.as_str();
        if NO_ARG_ATTRIBUTES.contains(&name) {
            if attr.has_args {
                errors.push(err(name, "This attribute requires no argument"));
            }
        } else if ONE_ARG_ATTRIBUTES.contains(&name) {
            if !attr.has_args {
                errors.push(err(name, "This attribute requires 1 argument"));
            }
        } else if TWO_ARG_ATTRIBUTES.contains(&name) {
            if !attr.has_args {
                errors.push(err(name, "This attribute requires 2 arguments"));
            }
        } else if THREE_ARG_ATTRIBUTES.contains(&name) {
            if !attr.has_args {
                errors.push(err(name, "This attribute requires 3 arguments"));
            }
        } else if AT_LEAST_ONE_ARG_ATTRIBUTES.contains(&name) {
            if !attr.has_args {
                errors.push(err(name, "This attribute requires at least 1 argument"));
            }
        } else if name == "host_shared" {
            if placement != Placement::AfterStructOrEnum {
                errors.push(err(name,
                    "host_shared attributes must be placed after a struct or an enum definition"));
            }
            continue;
        } else if name == "unroll" || name == "unroll_n" {
            if placement != Placement::AfterFor {
                errors.push(err(name,
                    "[[unroll]] attribute must be declared after a 'for' statement"));
            }
            continue;
        } else if name == "static_branch" {
            if placement != Placement::AfterIf {
                errors.push(err(name,
                    "[[static_branch]] attribute must be declared after a 'if' condition"));
            }
            continue;
        } else {
            errors.push(err(name, "Unrecognized attribute"));
            continue;
        }
        if name == "fallthrough" { continue; } // placement unchecked
        if placement == Placement::MidDeclaration {
            errors.push(err(name, "attribute must be declared at a start of a declaration"));
        }
    }
    errors
}
/// Whether a declaration-start predecessor token is acceptable.
pub fn placement_token_ok(prev: Option<char>, prev_is_preprocessor: bool) -> bool {
    match prev {
        None => true,
        Some(c) => "({;,}) \n>".contains(c) || prev_is_preprocessor,
    }
}

/// Parent node kinds the AST lint checks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ParentNode { #[default] Other, ClassDecl, ForLoop, IfStmt, ElseIfStmt }

/// `lint_attributes_ast` for one attribute.
pub fn lint_attribute_ast(attr: &AttributeUse, parent: ParentNode) -> Option<LintError> {
    let name = attr.name.as_str();
    let Some(range) = ast_arg_count(name) else {
        return Some(err(name, "Unrecognized attribute"));
    };
    if range.size == 0 && attr.has_args {
        return Some(err(name, "This attribute requires no argument"));
    }
    let arg_count = attr.arg_count as i32;
    if range.size == 1 && arg_count != range.start {
        return Some(err(name,
            format!("This attribute requires {} argument(s)", range.start)));
    }
    if range.size > 1 && (arg_count < range.start || arg_count > range.last()) {
        return Some(err(name, format!(
            "This attribute requires between {} and {} argument(s)",
            range.start, range.last())));
    }
    if name == "host_shared" && parent != ParentNode::ClassDecl {
        return Some(err(name,
            "host_shared attribute must be inside a struct or an enum definition"));
    }
    if (name == "unroll" || name == "unroll_n") && parent != ParentNode::ForLoop {
        return Some(err(name, "unroll attribute must be declared after a for loop statement"));
    }
    if name == "static_branch"
        && !matches!(parent, ParentNode::IfStmt | ParentNode::ElseIfStmt) {
        return Some(err(name, "static_branch attribute must be declared after a condition"));
    }
    None
}

/// `lower_attribute_sequences` / `_ast`: merge adjacent `[[a]] [[b]]`
/// into `[[a, b]]`, repeatedly.
/// Token-string form: `[[a]] [[b]]` becomes `[[a, b]]`, repeated
/// until no adjacent attribute sequences remain. Whitespace between
/// sequences is allowed; anything else between them stops the merge.
pub fn lower_attribute_sequences(source: &str) -> String {
    let mut current = source.to_string();
    loop {
        let Some(merged) = merge_once(&current) else { return current };
        current = merged;
    }
}
fn merge_once(source: &str) -> Option<String> {
    let bytes = source.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if &source[i..i + 2] == "[[" {
            // Find the matching `]]` (no nesting in attribute lists
            // except parentheses, tracked for safety).
            let mut j = i + 2;
            let mut depth = 0i32;
            let mut close = None;
            while j + 1 < bytes.len() {
                match &source[j..j + 2] {
                    "((" | "[[" => { depth += 1; j += 2; }
                    "))" | "]]" if depth == 0 => { close = Some(j); break; }
                    "))" | "]]" => { depth -= 1; j += 2; }
                    _ => j += 1,
                }
            }
            let close = close?;
            let mut k = close + 2;
            while k < bytes.len() && bytes[k].is_ascii_whitespace() { k += 1; }
            if k + 1 < bytes.len() && &source[k..k + 2] == "[[" {
                let inner_a = source[i + 2..close].trim();
                // Re-emit `[[a, ` and let the next pass merge further;
                // drop the second `[[` and the first `]]`.
                let mut out = String::with_capacity(source.len());
                out.push_str(&source[..i]);
                out.push_str("[[");
                out.push_str(inner_a);
                out.push_str(", ");
                out.push_str(&source[k + 2..]);
                return Some(out);
            }
            i = close + 2;
        } else {
            i += 1;
        }
    }
    None
}
pub fn merge_adjacent(lists: Vec<Vec<String>>, adjacent: &[bool]) -> Vec<Vec<String>> {
    let mut out: Vec<Vec<String>> = Vec::new();
    for (i, list) in lists.into_iter().enumerate() {
        if i > 0 && adjacent.get(i - 1).copied().unwrap_or(false) {
            if let Some(last) = out.last_mut() {
                last.extend(list);
                continue;
            }
        }
        out.push(list);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn attr(name: &str, args: usize) -> AttributeUse {
        AttributeUse { name: name.into(), has_args: args > 0, arg_count: args }
    }
    #[test]
    fn noop_lowering() {
        let lists = vec![vec!["maybe_unused".into(), "flat".into()],
                         vec!["fallthrough".into()]];
        assert_eq!(lower_noop_attributes(lists), vec![vec!["flat".to_string()]]);
    }
    #[test]
    fn token_lint() {
        assert!(lint_attributes(&[attr("flat", 0)], Placement::DeclarationStart).is_empty());
        assert_eq!(lint_attributes(&[attr("flat", 1)], Placement::DeclarationStart)
            .len(), 1);
        assert_eq!(lint_attributes(&[attr("sampler", 0)], Placement::DeclarationStart)
            [0].message, "This attribute requires 1 argument");
        assert_eq!(lint_attributes(&[attr("bogus", 0)], Placement::DeclarationStart)
            [0].message, "Unrecognized attribute");
        assert_eq!(lint_attributes(&[attr("unroll", 0)], Placement::DeclarationStart)
            .len(), 1);
        assert!(lint_attributes(&[attr("unroll", 0)], Placement::AfterFor).is_empty());
        assert_eq!(lint_attributes(&[attr("in", 0)], Placement::MidDeclaration).len(), 1);
        assert!(placement_token_ok(Some(';'), false));
        assert!(!placement_token_ok(Some('x'), false));
    }
    #[test]
    fn ast_lint_ranges_and_placement() {
        assert!(lint_attribute_ast(&attr("local_size", 3), ParentNode::Other).is_none());
        assert!(lint_attribute_ast(&attr("local_size", 4), ParentNode::Other).is_some());
        assert!(lint_attribute_ast(&attr("image", 3), ParentNode::Other).is_none());
        assert!(lint_attribute_ast(&attr("storage", 1), ParentNode::Other).is_some());
        assert!(lint_attribute_ast(&attr("host_shared", 0), ParentNode::ClassDecl).is_none());
        assert!(lint_attribute_ast(&attr("host_shared", 0), ParentNode::Other).is_some());
        assert!(lint_attribute_ast(&attr("static_branch", 0), ParentNode::ElseIfStmt).is_none());
        // AST-only names exist in the AST table but not the token table.
        assert!(ast_arg_count("capacity").is_some());
        assert!(ast_arg_count("no_fast_math").is_some());
    }
    #[test]
    fn sequence_merging() {
        let lists = vec![vec!["a".into()], vec!["b".into()], vec!["c".into()]];
        assert_eq!(merge_adjacent(lists, &[true, false]),
                   vec![vec!["a".to_string(), "b".into()], vec!["c".into()]]);
        assert_eq!(lower_attribute_sequences("[[a]] [[b]] [[c]] int x;"),
                   "[[a, b, c]] int x;");
        assert_eq!(lower_attribute_sequences("[[a]] int x; [[b]]"),
                   "[[a]] int x; [[b]]");
    }
}
