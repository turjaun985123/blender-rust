//! Rust conversion of upstream Blender tool `tools/utils_maintenance/code_clean.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_maintenance/code_clean.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2303;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: compiler subprocess test builds, ninja/make build-arg capture, multiprocessing pool and in-place source writes recorded as actions/callback, not executed; regex patterns reimplemented as hand scanners";

use std::collections::{BTreeMap, BTreeSet};

pub const VERBOSE_INFO: &[(&str, &str)] = &[
    ("compile", "Print the compiler output (noisy).\nTry setting '--jobs=1' for usable output.\n"),
    ("edit_actions", "Print the result of each attempted edit, useful for troubleshooting:\n- Causes code not to compile.\n- Compiles but changes the resulting behavior.\n- Succeeds.\n"),
];

pub const BUILT_IN_NUMERIC_TYPES: &[&str] = &[
    "bool", "char", "char32_t", "double", "float", "int", "int16_t",
    "int32_t", "int64_t", "int8_t", "intptr_t", "long", "off_t",
    "ptrdiff_t", "short", "size_t", "ssize_t", "uchar", "uint",
    "uint16_t", "uint32_t", "uint64_t", "uint8_t", "uintptr_t",
    "ulong", "ushort",
];

pub fn is_identifier_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

pub fn line_from_span(text: &str, start: usize, end: usize) -> &str {
    let mut start = start;
    let mut end = end;
    while start > 0 && !text[..start].ends_with('\n') { start -= 1; }
    while end < text.len() && !text[end..].starts_with('\n') { end += 1; }
    &text[start..end]
}

/// Filter a walked listing by extension, skipping hidden directories.
pub fn files_recursive_with_ext(entries: &[String], ext: &[&str]) -> Vec<String> {
    entries.iter()
        .filter(|p| !p.split('/').any(|part| part.starts_with('.')))
        .filter(|p| ext.iter().any(|e| p.ends_with(e)))
        .cloned().collect()
}

pub fn text_matching_bracket_forward(data: &str, pos_beg: usize, pos_limit: usize,
                                     beg: char, end: char) -> Option<usize> {
    let bytes = data.as_bytes();
    let mut level = 1i64;
    let limit = (pos_beg + pos_limit).min(data.len());
    let mut pos = pos_beg + 1;
    while pos < limit {
        let c = bytes[pos] as char;
        if c == beg { level += 1; }
        else if c == end {
            level -= 1;
            if level == 0 { return Some(pos); }
        }
        pos += 1;
    }
    None
}

pub fn text_matching_bracket_backward(data: &str, pos_end: usize, pos_limit: usize,
                                      beg: char, end: char) -> Option<usize> {
    let bytes = data.as_bytes();
    let mut level = 1i64;
    let mut pos = pos_end as i64 - 1;
    while pos >= pos_limit as i64 {
        let c = bytes[pos as usize] as char;
        if c == end { level += 1; }
        else if c == beg {
            level -= 1;
            if level == 0 { return Some(pos as usize); }
        }
        pos -= 1;
    }
    None
}

pub fn text_prev_bol(data: &str, pos: usize, limit: usize) -> usize {
    if pos == 0 { return pos; }
    if data[..pos].ends_with('\n') { return pos; }
    match data[limit..pos].rfind('\n') {
        None => limit,
        Some(i) => limit + i + 1,
    }
}

pub fn text_next_eol(data: &str, pos: usize, limit: usize, step_over: bool) -> usize {
    if pos + 1 >= data.len() { return pos; }
    if data[pos..].starts_with('\n') { return pos + usize::from(step_over); }
    match data[pos..limit.min(data.len())].find('\n') {
        None => limit,
        Some(i) => pos + i + usize::from(step_over),
    }
}

pub fn text_prev_eol_nonblank(data: &str, pos: usize, limit: usize) -> usize {
    if pos == 0 { return pos; }
    let pos_next = match data[limit..pos].rfind('\n') {
        None => return limit,
        Some(i) => limit + i,
    };
    let mut pos_next = pos_next as i64 - 1;
    if pos_next <= limit as i64 { return pos_next.max(0) as usize; }
    while pos_next > limit as i64
        && matches!(data.as_bytes()[pos_next as usize], b' ' | b'\t')
    { pos_next -= 1; }
    pos_next as usize
}

pub fn text_is_symbol_or_symbol_fragment(symbol: &str) -> bool {
    !symbol.is_empty() && symbol.chars().all(is_identifier_char)
}

pub fn text_symbol_begins_at(data: &str, beg: usize, symbol: &str) -> bool {
    if beg + symbol.len() <= data.len() && &data[beg..beg + symbol.len()] == symbol {
        if beg + symbol.len() == data.len() { return true; }
        if !text_is_symbol_or_symbol_fragment(&symbol[..1]) { return true; }
        let next = &data[beg + symbol.len()..beg + symbol.len() + 1];
        if !text_is_symbol_or_symbol_fragment(next) { return true; }
    }
    false
}

pub fn text_symbol_ends_at(data: &str, end: usize, symbol: &str) -> bool {
    if end >= symbol.len() && &data[end - symbol.len()..end] == symbol {
        if end == symbol.len() { return true; }
        if !text_is_symbol_or_symbol_fragment(&symbol[symbol.len() - 1..]) { return true; }
        let prev = &data[end - symbol.len() - 1..end - symbol.len()];
        if !text_is_symbol_or_symbol_fragment(prev) { return true; }
    }
    false
}

fn is_define_line(line: &str) -> bool {
    let rest = line.trim_start();
    match rest.strip_prefix('#') {
        Some(rest) => {
            let rest = rest.trim_start();
            rest.starts_with("define")
                && rest[6..].chars().next()
                    .map(|c| !is_identifier_char(c)).unwrap_or(true)
        }
        None => false,
    }
}

pub fn text_cxx_in_macro_definition(data: &str, pos: usize) -> bool {
    let mut pos_bol = text_prev_bol(data, pos, 0);
    let pos_eol = text_next_eol(data, pos, data.len(), false);
    if is_define_line(&data[pos_bol..pos_eol]) { return true; }
    loop {
        let pos_eol_prev = text_prev_eol_nonblank(data, pos_bol, 0);
        if pos_eol_prev == pos_bol { break; }
        if !data[pos_eol_prev..].starts_with('\\') { break; }
        pos_bol = text_prev_bol(data, pos_eol_prev + 1, 0);
        if is_define_line(&data[pos_bol..pos_eol_prev]) { return true; }
    }
    false
}

/// One comparison chain: (span including brackets, is_equal, args).
pub type ComparisonChain = ((usize, usize), bool, Vec<String>);

fn parse_comparison_term(term: &str, compare_fn_id: Option<&str>,
                         is_equal: bool) -> Option<(String, String)> {
    // Operands contain no brackets or `|`, and don't end with space.
    let operand_ok = |s: &str| !s.is_empty()
        && !s.contains(['(', ')', '|'])
        && !s.ends_with(|c: char| c.is_whitespace());
    match compare_fn_id {
        None => {
            let op = if is_equal { " == " } else { " != " };
            // `\s+==\s+`: allow other whitespace runs around the operator.
            let (a, b) = term.split_once(op.trim())?;
            let (a, b) = (a.trim_end(), b.trim_start());
            if a.len() == term.len() || !term[a.len()..].starts_with(|c: char| c.is_whitespace())
            { return None; }
            if operand_ok(a) && operand_ok(b) {
                Some((a.to_string(), b.to_string()))
            } else { None }
        }
        Some(fn_id) => {
            let inner = if is_equal {
                term.strip_prefix(fn_id)?.strip_prefix('(')?.strip_suffix(')')?
            } else {
                term.strip_prefix('!')?.strip_prefix(fn_id)?
                    .strip_prefix('(')?.strip_suffix(')')?
            };
            let (a, b) = inner.split_once(',')?;
            let b = b.trim_start();
            if operand_ok(a) && operand_ok(b) {
                Some((a.to_string(), b.to_string()))
            } else { None }
        }
    }
}

pub fn text_cxx_comparison_chain_iter(data: &str, compare_fn_id: Option<&str>)
    -> Vec<ComparisonChain>
{
    let mut out = Vec::new();
    for (beg, _) in data.match_indices('(') {
        let end = match text_matching_bracket_forward(data, beg, 4000, '(', ')') {
            Some(end) => end,
            None => continue,
        };
        let inner = &data[beg + 1..end];
        // Split on ` || ` / ` && ` keeping operators.
        let mut terms: Vec<&str> = Vec::new();
        let mut operators: BTreeSet<&str> = BTreeSet::new();
        let mut rest = inner;
        loop {
            let next_or = rest.find(" || ");
            let next_and = rest.find(" && ");
            let (pos, op) = match (next_or, next_and) {
                (Some(a), Some(b)) if a < b => (a, "||"),
                (Some(a), None) => (a, "||"),
                (Some(_), Some(b)) => (b, "&&"),
                (None, Some(b)) => (b, "&&"),
                (None, None) => break,
            };
            terms.push(&rest[..pos]);
            operators.insert(op);
            rest = &rest[pos + 4..];
        }
        terms.push(rest);
        if operators.len() != 1 { continue; }
        let is_equal = operators.contains("||");
        let terms: Vec<String> = if terms.iter()
            .all(|t| t.starts_with('(') && t.ends_with(')'))
        {
            terms.iter().map(|t| t[1..t.len() - 1].to_string()).collect()
        } else {
            terms.iter().map(|t| t.to_string()).collect()
        };
        let pairs: Vec<(String, String)> = terms.iter()
            .filter_map(|t| parse_comparison_term(t, compare_fn_id, is_equal))
            .collect();
        if pairs.len() != terms.len() || pairs.is_empty() { continue; }
        let var = pairs[0].0.clone();
        if !pairs.iter().all(|(a, b)| a == &var || b == &var) { continue; }
        let mut args = vec![var.clone()];
        for (a, b) in &pairs {
            args.push(if a == &var { b.clone() } else { a.clone() });
        }
        out.push(((beg, end + 1), is_equal, args));
    }
    out
}

// ---------------------------------------------------------------------
// Build system access (effects recorded)

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    RunCommand { argv: Vec<String>, cwd: Option<String>, quiet: bool },
    RunCapture { argv: Vec<String>, cwd: String },
    ReadFile(String),
    WriteFile { path: String, contents: String },
    RemoveFile(String),
    Print(String),
    Stderr(String),
}

pub fn cmake_cache_var(cache_contents: &str, var: &str) -> Option<String> {
    for line in cache_contents.lines().map(str::trim) {
        if line.is_empty() || line.starts_with("//") || line.starts_with('#') { continue; }
        if line.split(':').next() == Some(var) {
            return line.split_once('=').map(|(_, v)| v.to_string());
        }
    }
    None
}

pub fn cmake_cache_var_is_true(value: Option<&str>) -> bool {
    let value = match value { Some(v) => v.to_uppercase(), None => return false };
    if ["ON", "YES", "TRUE", "Y"].contains(&value.as_str()) { return true; }
    value.chars().all(|c| c.is_ascii_digit()) && !value.is_empty() && value != "0"
}

/// (source_file, all_arguments) pairs from build command output.
pub type ProcessedCommands = Vec<(String, String)>;

pub fn process_commands(cache_contents: &str, data: &[String])
    -> Result<ProcessedCommands, Vec<Action>>
{
    let compiler_c = cmake_cache_var(cache_contents, "CMAKE_C_COMPILER");
    let compiler_cxx = cmake_cache_var(cache_contents, "CMAKE_CXX_COMPILER");
    if compiler_c.is_none() {
        return Err(vec![Action::Stderr("Can't find C compiler in build dir\n".into())]);
    }
    if compiler_cxx.is_none() {
        return Err(vec![Action::Stderr("Can't find C++ compiler in build dir\n".into())]);
    }
    for arg in ["WITH_UNITY_BUILD", "WITH_COMPILER_CCACHE",
                "WITH_COMPILER_PRECOMPILED_HEADERS"] {
        if cmake_cache_var_is_true(cmake_cache_var(cache_contents, arg).as_deref()) {
            return Err(vec![Action::Stderr(format!(
                "The option '{arg}' must be disabled for proper functionality\n"))]);
        }
    }
    let (compiler_c, compiler_cxx) = (compiler_c.unwrap(), compiler_cxx.unwrap());
    let mut file_args = Vec::new();
    for line in data {
        if line.contains(&compiler_c) || line.contains(&compiler_cxx) {
            if let Some(pos) = line.find(" -c ") {
                let rest = &line[pos + 4..];
                let c_file = rest.split_whitespace().next().unwrap_or("");
                if !c_file.is_empty() {
                    file_args.push((c_file.to_string(), line.clone()));
                }
            }
        }
    }
    file_args.sort();
    Ok(file_args)
}

pub fn find_build_args_ninja_command(build_dir: &str) -> Action {
    Action::RunCapture {
        argv: vec!["ninja".into(), "-t".into(), "commands".into()],
        cwd: build_dir.to_string(),
    }
}

pub fn find_build_args_make_command(build_dir: &str) -> Action {
    Action::RunCapture {
        argv: ["make", "--always-make", "--dry-run", "--keep-going", "VERBOSE=1"]
            .iter().map(|s| s.to_string()).collect(),
        cwd: build_dir.to_string(),
    }
}

// ---------------------------------------------------------------------
// Edit generators

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    pub span: (usize, usize),
    pub content: String,
    pub content_fail: String,
    pub extra_build_args: Option<Vec<String>>,
}

impl Edit {
    fn new(span: (usize, usize), content: String, content_fail: &str) -> Self {
        Self { span, content, content_fail: content_fail.to_string(),
               extra_build_args: None }
    }
    fn always_fail(span: (usize, usize), content: String) -> Self {
        Self::new(span, content, "__ALWAYS_FAIL__")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EditGeneratorInfo {
    pub id: &'static str,
    pub is_default: bool,
    pub doc: &'static str,
}

pub const EDIT_GENERATORS: &[EditGeneratorInfo] = &[
    EditGeneratorInfo { id: "header_clean", is_default: false,
        doc: "Clean headers, ensuring that the headers removed are not used directly or indirectly." },
    EditGeneratorInfo { id: "parenthesis_cleanup", is_default: false,
        doc: "Remove redundant parenthesis: ((a + b)) -> (a + b), (func(a + b)) -> func(a + b)." },
    EditGeneratorInfo { id: "remove_return_parens", is_default: true,
        doc: "Remove redundant parenthesis around return arguments: return (value); -> return value;" },
    EditGeneratorInfo { id: "remove_struct_qualifier", is_default: true,
        doc: "Remove redundant struct qualifiers: struct Foo -> Foo" },
    EditGeneratorInfo { id: "sizeof_fixed_array", is_default: false,
        doc: "Use fixed size array syntax with sizeof: sizeof(float) * 4 * 4 -> sizeof(float[4][4])" },
    EditGeneratorInfo { id: "unused_arg_as_comment", is_default: true,
        doc: "Replace UNUSED(argument) in C++ code: int UNUSED(arg) -> int /*arg*/" },
    EditGeneratorInfo { id: "use_array_size_macro", is_default: true,
        doc: "Use ARRAY_SIZE macro: sizeof(foo) / sizeof(*foo) -> ARRAY_SIZE(foo)" },
    EditGeneratorInfo { id: "use_brief_types", is_default: true,
        doc: "Use less verbose unsigned types: unsigned int -> uint" },
    EditGeneratorInfo { id: "use_const", is_default: false,
        doc: "Use const variables and casts: float abc[3] -> const float abc[3], (float *) -> (const float *)" },
    EditGeneratorInfo { id: "use_const_vars", is_default: false,
        doc: "Use const where possible: float abc[3] = {0, 1, 2}; -> const float abc[3] = {0, 1, 2};" },
    EditGeneratorInfo { id: "use_elem_macro", is_default: true,
        doc: "Use ELEM macro: (a == b || a == c) -> (ELEM(a, b, c))" },
    EditGeneratorInfo { id: "use_empty_void_arg", is_default: true,
        doc: "Use () instead of (void) for C++ code: function(void) {} -> function() {}" },
    EditGeneratorInfo { id: "use_function_style_cast", is_default: true,
        doc: "Use function call style casts (C++ only): (float)(a + b) -> float(a + b)" },
    EditGeneratorInfo { id: "use_listbase_foreach_macro", is_default: false,
        doc: "Use LISTBASE_FOREACH / LISTBASE_FOREACH_BACKWARD macros for list-base loops." },
    EditGeneratorInfo { id: "use_nullptr", is_default: true,
        doc: "Use nullptr instead of NULL for C++ code." },
    EditGeneratorInfo { id: "use_std_min_max", is_default: true,
        doc: "Use std::min & std::max instead of MIN2, MAX2 macros." },
    EditGeneratorInfo { id: "use_str_elem_macro", is_default: true,
        doc: "Use STR_ELEM macro: (STREQ(a, b) || STREQ(a, c)) -> (STR_ELEM(a, b, c))" },
    EditGeneratorInfo { id: "use_str_sizeof_macros", is_default: true,
        doc: "Use STRNCPY & SNPRINTF macros: BLI_strncpy(a, b, sizeof(a)) -> STRNCPY(a, b)" },
    EditGeneratorInfo { id: "use_streq_macro", is_default: true,
        doc: "Use STREQ macro: strcmp(a, b) == 0 -> STREQ(a, b)" },
    EditGeneratorInfo { id: "use_zero_before_float_suffix", is_default: true,
        doc: "Use zero before the float suffix: 1.f -> 1.0f, 1.0F -> 1.0f" },
];

pub fn edit_function_get_all(is_default: Option<bool>) -> Vec<&'static str> {
    let mut fixes: Vec<&str> = EDIT_GENERATORS.iter()
        .filter(|g| is_default.map(|d| d == g.is_default).unwrap_or(true))
        .map(|g| g.id).collect();
    fixes.sort();
    fixes
}

pub fn edit_docstring_from_id(name: &str) -> String {
    EDIT_GENERATORS.iter().find(|g| g.id == name)
        .map(|g| format!("{}\n", g.doc)).unwrap_or_default()
}

/// Group edits whose setup/teardown differ from the previous edit;
/// only header_clean has custom setup/teardown.
pub fn edit_group_compatible(edits: &[String]) -> Vec<Vec<String>> {
    let mut grouped: Vec<Vec<String>> = Vec::new();
    let mut prev: Option<&str> = None;
    for edit in edits {
        let custom = edit == "header_clean";
        let prev_custom = prev.map(|p| p == "header_clean").unwrap_or(false);
        if prev.is_none() || custom != prev_custom {
            grouped.push(vec![edit.clone()]);
        } else {
            grouped.last_mut().unwrap().push(edit.clone());
        }
        prev = Some(edit);
    }
    grouped
}

// Scanning helpers (regex-free equivalents of the original patterns).

fn word_at(data: &str, pos: usize) -> Option<(usize, &str)> {
    let rest = &data[pos..];
    let len = rest.find(|c: char| !is_identifier_char(c)).unwrap_or(rest.len());
    if len == 0 { None } else { Some((pos + len, &rest[..len])) }
}

fn digits_at(data: &str, pos: usize) -> Option<(usize, &str)> {
    let rest = &data[pos..];
    let len = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    if len == 0 { None } else { Some((pos + len, &rest[..len])) }
}

fn is_word_boundary_before(data: &str, pos: usize) -> bool {
    pos == 0 || !is_identifier_char(data[..pos].chars().last().unwrap())
}
fn is_word_boundary_after(data: &str, pos: usize) -> bool {
    pos >= data.len() || !is_identifier_char(data[pos..].chars().next().unwrap())
}

fn is_c_or_header(source: &str) -> bool {
    let lower = source.to_lowercase();
    lower.ends_with(".h") || lower.ends_with(".c")
}

fn edit_sizeof_fixed_array(data: &str) -> Vec<Edit> {
    let mut edits = Vec::new();
    // sizeof(TYPE) * N * M, then sizeof(TYPE) * N
    for (pos, _) in data.match_indices("sizeof(") {
        if let Some((after_ty, ty)) = word_at(data, pos + 7) {
            if ty.chars().all(|c| c.is_ascii_alphabetic() || c == '_')
                && data[after_ty..].starts_with(") * ")
            {
                if let Some((after_n, n)) = digits_at(data, after_ty + 4) {
                    if data[after_n..].starts_with(" * ") {
                        if let Some((after_m, m)) = digits_at(data, after_n + 3) {
                            edits.push(Edit::always_fail((pos, after_m),
                                format!("sizeof({ty}[{n}][{m}])")));
                        }
                    }
                    edits.push(Edit::always_fail((pos, after_n),
                        format!("sizeof({ty}[{n}])")));
                }
            }
        }
    }
    // N * sizeof(TYPE)
    for (pos, _) in data.match_indices(" * sizeof(") {
        let mut start = pos;
        while start > 0 && data.as_bytes()[start - 1].is_ascii_digit() { start -= 1; }
        if start == pos || !is_word_boundary_before(data, start) { continue; }
        let n = &data[start..pos];
        if let Some((after_ty, ty)) = word_at(data, pos + 10) {
            if data[after_ty..].starts_with(')') {
                edits.push(Edit::always_fail((start, after_ty + 1),
                    format!("sizeof({ty}[{n}])")));
            }
        }
    }
    edits
}

fn edit_use_const(data: &str) -> Vec<Edit> {
    let mut edits = Vec::new();
    // (TYPE NAME[ ... = ) and (TYPE NAME[ with `(`, `, ` or two-space prefix
    for prefix in ["(", ", ", "  "] {
        for (pos, _) in data.match_indices(prefix) {
            let start = pos + prefix.len();
            if let Some((after_ty, _ty)) = word_at(data, start) {
                if data[after_ty..].starts_with(' ') {
                    if let Some((after_name, _name)) = word_at(data, after_ty + 1) {
                        if data[after_name..].starts_with('[') {
                            let decl = &data[start..=after_name];
                            if prefix == "  " {
                                // Requires `... = ` later on the line.
                                let line_end = data[after_name..].find('\n')
                                    .map(|i| after_name + i).unwrap_or(data.len());
                                if let Some(eq) = data[after_name..line_end].find(" = ") {
                                    let end = after_name + eq + 3;
                                    edits.push(Edit::always_fail((pos, end),
                                        format!("{prefix} const {decl}{}",
                                                &data[after_name + 1..end])));
                                }
                            } else {
                                edits.push(Edit::always_fail((pos, after_name + 1),
                                    format!("{prefix} const {decl}")));
                            }
                        }
                    }
                }
            }
        }
    }
    // (TYPE *) / (TYPE (*)) / (TYPE (*)[N]) casts
    for (pos, _) in data.match_indices('(') {
        if let Some((after_ty, ty)) = word_at(data, pos + 1) {
            let rest = &data[after_ty..];
            let ws = rest.len() - rest.trim_start().len();
            let rest = &rest[ws..];
            let stars_end = rest.find(|c| c != '*').unwrap_or(rest.len());
            let (tail, tail_len) = if stars_end > 0 && rest[stars_end..].starts_with(')') {
                (format!("{})", &rest[..stars_end]), ws + stars_end + 1)
            } else if rest.starts_with("(*") {
                let inner = &rest[2..];
                let inner_stars = inner.find(|c| c != '*').unwrap_or(inner.len());
                if inner[inner_stars..].starts_with("))") {
                    (format!("({}))", &rest[1..2 + inner_stars]), ws + 2 + inner_stars + 2)
                } else { continue; }
            } else { continue; };
            let mut end = after_ty + tail_len;
            let mut suffix = String::new();
            if data[end..].starts_with('[') {
                if let Some((after_idx, _)) = word_at(data, end + 1) {
                    if data[after_idx..].starts_with(']') {
                        suffix = data[end..=after_idx].to_string();
                        end = after_idx + 1;
                    }
                }
            }
            edits.push(Edit::always_fail((pos, end),
                format!("(const {ty}{}{tail}{suffix}", &data[after_ty..after_ty + ws])));
        }
    }
    edits
}

fn edit_use_zero_before_float_suffix(data: &str) -> Vec<Edit> {
    let mut edits = Vec::new();
    let bytes = data.as_bytes();
    let mut i = 0;
    while i < data.len() {
        if bytes[i].is_ascii_digit() && is_word_boundary_before(data, i) {
            if let Some((after_int, int_part)) = digits_at(data, i) {
                if data[after_int..].starts_with('.') {
                    let after_dot = after_int + 1;
                    if data[after_dot..].starts_with(['f', 'F'])
                        && is_word_boundary_after(data, after_dot + 1)
                    {
                        edits.push(Edit::always_fail((i, after_dot + 1),
                            format!("{int_part}.0{}", &data[after_dot..after_dot + 1])));
                    } else if let Some((after_frac, _)) = digits_at(data, after_dot) {
                        if data[after_frac..].starts_with('F')
                            && is_word_boundary_after(data, after_frac + 1)
                        {
                            edits.push(Edit::always_fail((i, after_frac + 1),
                                format!("{}f", &data[i..after_frac])));
                        }
                    }
                }
                i = after_int;
                continue;
            }
        }
        i += 1;
    }
    edits
}

fn typedef_unsigned_spans(data: &str) -> BTreeSet<(usize, usize)> {
    let mut spans = BTreeSet::new();
    for (pos, _) in data.match_indices("typedef") {
        if !is_word_boundary_before(data, pos) { continue; }
        let rest = &data[pos + 7..];
        let ws = rest.len() - rest.trim_start().len();
        if ws > 0 && rest[ws..].starts_with("unsigned")
            && is_word_boundary_after(data, pos + 7 + ws + 8)
        {
            spans.insert((pos + 7 + ws, pos + 7 + ws + 8));
        }
    }
    spans
}

fn edit_use_brief_types(data: &str) -> Vec<Edit> {
    let skip = typedef_unsigned_spans(data);
    let mut edits = Vec::new();
    for (pos, _) in data.match_indices("unsigned") {
        if skip.contains(&(pos, pos + 8)) { continue; }
        let rest = &data[pos + 8..];
        let ws = rest.len() - rest.trim_start().len();
        let mut handled = false;
        if ws > 0 {
            if let Some((after, ty)) = word_at(data, pos + 8 + ws) {
                if ty.chars().all(|c| c.is_ascii_lowercase()) {
                    edits.push(Edit::always_fail((pos, after), format!("u{ty}")));
                    handled = true;
                }
            }
        }
        if !handled && is_word_boundary_before(data, pos)
            && is_word_boundary_after(data, pos + 8)
        {
            edits.push(Edit::always_fail((pos, pos + 8), "uint".into()));
        }
    }
    edits
}

fn edit_use_nullptr(source: &str, data: &str) -> Vec<Edit> {
    if is_c_or_header(source) { return Vec::new(); }
    let mut edits = Vec::new();
    for (pos, _) in data.match_indices("NULL") {
        if is_word_boundary_before(data, pos) && is_word_boundary_after(data, pos + 4) {
            edits.push(Edit::always_fail((pos, pos + 4), "nullptr".into()));
        }
    }
    for (pos, _) in data.match_indices("unsigned") {
        if is_word_boundary_before(data, pos) && is_word_boundary_after(data, pos + 8) {
            edits.push(Edit::always_fail((pos, pos + 8), "uint".into()));
        }
    }
    edits
}

fn edit_use_empty_void_arg(source: &str, data: &str) -> Vec<Edit> {
    if is_c_or_header(source) { return Vec::new(); }
    let mut edits = Vec::new();
    for (pos, _) in data.match_indices("(void)") {
        let rest = &data[pos + 6..];
        let ws = rest.len() - rest.trim_start().len();
        if rest[ws..].starts_with('{') {
            let tail = &rest[..ws + 1];
            edits.push(Edit::new((pos, pos + 6 + ws + 1),
                format!("(){tail}"), "(__ALWAYS_FAIL__) {"));
        }
    }
    edits
}

fn edit_unused_arg_as_comment(source: &str, data: &str) -> Vec<Edit> {
    if is_c_or_header(source) { return Vec::new(); }
    let mut edits = Vec::new();
    for (pos, _) in data.match_indices("UNUSED(") {
        if !is_word_boundary_before(data, pos) { continue; }
        if let Some((after_id, ident)) = word_at(data, pos + 7) {
            if let Some(close) = data[after_id..].find(')') {
                let extra = &data[after_id..after_id + close];
                edits.push(Edit::new((pos, after_id + close + 1),
                    format!("/*{ident}*/{extra}"),
                    &format!("__ALWAYS_FAIL__({ident}{extra})")));
            }
        }
    }
    edits
}

fn edit_use_elem_macro(data: &str) -> Vec<Edit> {
    text_cxx_comparison_chain_iter(data, None).into_iter().map(|(span, is_equal, args)| {
        let negate = if is_equal { "" } else { "!" };
        Edit::new(span, format!("({negate}ELEM({}))", args.join(", ")),
                  &format!("({negate}__ALWAYS_FAIL__({}))", args.join(", ")))
    }).collect()
}

fn edit_use_str_elem_macro(data: &str) -> Vec<Edit> {
    text_cxx_comparison_chain_iter(data, Some("STREQ")).into_iter()
        .map(|(span, is_equal, args)| {
            let negate = if is_equal { "" } else { "!" };
            Edit::new(span, format!("({negate}STR_ELEM({}))", args.join(", ")),
                      &format!("({negate}__ALWAYS_FAIL__({}))", args.join(", ")))
        }).collect()
}

fn edit_use_const_vars(data: &str) -> Vec<Edit> {
    let mut edits = Vec::new();
    let mut offset = 0;
    for line in data.split_inclusive('\n') {
        let trimmed = line.trim_end_matches('\n');
        if let Some(rest) = trimmed.strip_prefix("  ") {
            if let Some((after_ty, _)) = word_at(rest, 0) {
                if rest[after_ty..].starts_with(' ') {
                    if let Some((after_name, _)) = word_at(rest, after_ty + 1) {
                        if rest[after_name..].starts_with(" = ")
                            && trimmed.contains(';')
                        {
                            let semi = trimmed.rfind(';').unwrap();
                            edits.push(Edit::always_fail(
                                (offset, offset + semi + 1),
                                format!("const {}", trimmed[..=semi].trim_start())));
                        }
                    }
                }
            }
        }
        offset += line.len();
    }
    edits
}

fn edit_remove_struct_qualifier(data: &str) -> Vec<Edit> {
    let mut skip: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut occurrences: Vec<(usize, Option<String>)> = Vec::new();
    for (pos, _) in data.match_indices("struct") {
        if !is_word_boundary_before(data, pos)
            || !is_word_boundary_after(data, pos + 6) { continue; }
        let rest = &data[pos + 6..];
        let ws = rest.len() - rest.trim_start().len();
        if ws == 0 { continue; }
        let after_ws = pos + 6 + ws;
        let (name_end, name) = match word_at(data, after_ws) {
            Some((end, name)) => (end, Some(name.to_string())),
            None => (after_ws, None),
        };
        let tail = data[name_end..].trim_start();
        if tail.starts_with('{') || tail.starts_with(';') {
            skip.insert((pos, pos + 6));
        }
        occurrences.push((pos, name));
    }
    occurrences.into_iter()
        .filter(|(pos, name)| !skip.contains(&(*pos, pos + 6))
            && name.as_deref() != Some("timezone")
            && name.is_some())
        .map(|(pos, _)| Edit::new((pos, pos + 6), " ".into(), " __ALWAYS_FAIL__ "))
        .collect()
}

fn edit_remove_return_parens(data: &str) -> Vec<Edit> {
    let mut edits = Vec::new();
    for (pos, _) in data.match_indices("return (") {
        if let Some((after, _)) = word_at(data, pos + 8) {
            if data[after..].starts_with(");") {
                edits.push(Edit::new((pos, after + 2),
                    format!("return {};", &data[pos + 8..after]),
                    "return __ALWAYS_FAIL__;"));
            }
        }
    }
    edits
}

fn edit_use_streq_macro(data: &str) -> Vec<Edit> {
    let mut edits = Vec::new();
    // Per line, greedy `(.*)` up to the last `)` before the suffix.
    let mut offset = 0;
    for line in data.split_inclusive('\n') {
        for (suffix, negate) in [(") == 0", ""), (") != 0", "!")] {
            for (pos, _) in line.match_indices("strcmp(") {
                if !is_word_boundary_before(line, pos) { continue; }
                if let Some(close) = line.rfind(suffix) {
                    if close > pos + 7 {
                        edits.push(Edit::always_fail(
                            (offset + pos, offset + close + suffix.len()),
                            format!("{negate}STREQ({})", &line[pos + 7..close])));
                    }
                }
            }
        }
        for (pos, _) in line.match_indices("!strcmp(") {
            if let Some(close) = line.rfind(')') {
                if close > pos + 8 {
                    edits.push(Edit::always_fail(
                        (offset + pos, offset + close + 1),
                        format!("STREQ({})", &line[pos + 8..close])));
                }
            }
        }
        for (pos, _) in line.match_indices("strcmp(") {
            if !is_word_boundary_before(line, pos) { continue; }
            if let Some(close) = line.rfind(')') {
                if close > pos + 7 {
                    edits.push(Edit::always_fail(
                        (offset + pos, offset + close + 1),
                        format!("!STREQ({})", &line[pos + 7..close])));
                }
            }
        }
        offset += line.len();
    }
    edits
}

fn edit_use_std_min_max(source: &str, data: &str) -> Vec<Edit> {
    if is_c_or_header(source) { return Vec::new(); }
    let mut edits = Vec::new();
    for (src, dst) in [("MIN2", "std::min"), ("MAX2", "std::max")] {
        for (pos, _) in data.match_indices(&format!("{src}(")) {
            if is_word_boundary_before(data, pos) {
                edits.push(Edit::always_fail((pos, pos + 4), dst.into()));
            }
        }
    }
    edits
}

fn trailing_size_arg(rest: &str) -> Option<usize> {
    // `sizeof(...)` or an identifier, followed by `)`.
    if let Some(after) = rest.strip_prefix("sizeof(") {
        let close = after.find(')')?;
        if after[..close].contains('(') { return None; }
        let end = 7 + close + 1;
        if rest[end..].starts_with(')') { return Some(end + 1); }
        return None;
    }
    let (end, _) = word_at(rest, 0)?;
    if rest[end..].starts_with(')') { Some(end + 1) } else { None }
}

fn edit_use_str_sizeof_macros(data: &str) -> Vec<Edit> {
    let mut edits = Vec::new();
    for (src, dst) in [
        ("BLI_strncpy", "STRNCPY"), ("BLI_strncpy_rlen", "STRNCPY_RLEN"),
        ("BLI_strncpy_utf8", "STRNCPY_UTF8"),
        ("BLI_strncpy_utf8_rlen", "STRNCPY_UTF8_RLEN"),
    ] {
        for (pos, _) in data.match_indices(&format!("{src}(")) {
            if !is_word_boundary_before(data, pos) { continue; }
            let inner_start = pos + src.len() + 1;
            // Two comma-free args, then the size argument.
            let inner = &data[inner_start..];
            if let Some(c1) = inner.find(',') {
                let after1 = &inner[c1 + 1..];
                let ws = after1.len() - after1.trim_start().len();
                if ws == 0 { continue; }
                if let Some(c2rel) = after1[ws..].find(',') {
                    let args = &inner[..c1 + 1 + ws + c2rel];
                    if args.contains('(') { continue; }
                    let after2 = &after1[ws + c2rel + 1..];
                    let ws2 = after2.len() - after2.trim_start().len();
                    if ws2 == 0 { continue; }
                    if let Some(tail) = trailing_size_arg(&after2[ws2..]) {
                        let end = inner_start + c1 + 1 + ws + c2rel + 1 + ws2 + tail;
                        edits.push(Edit::always_fail((pos, end),
                            format!("{dst}({args})")));
                    }
                }
            }
        }
    }
    for (src, dst) in [("BLI_strnlen", "STRNLEN"), ("BLI_strnlen_utf8", "STRNLEN_UTF8")] {
        for (pos, _) in data.match_indices(&format!("{src}(")) {
            if !is_word_boundary_before(data, pos) { continue; }
            let inner_start = pos + src.len() + 1;
            let inner = &data[inner_start..];
            if let Some(c1) = inner.find(',') {
                let arg = &inner[..c1];
                let after1 = &inner[c1 + 1..];
                let ws = after1.len() - after1.trim_start().len();
                if ws > 0 {
                    if let Some(tail) = trailing_size_arg(&after1[ws..]) {
                        let end = inner_start + c1 + 1 + ws + tail;
                        edits.push(Edit::always_fail((pos, end),
                            format!("{dst}({arg})")));
                    }
                }
            }
        }
    }
    for (src, dst) in [
        ("BLI_snprintf", "SNPRINTF"), ("BLI_snprintf_rlen", "SNPRINTF_RLEN"),
        ("BLI_vsnprintf", "VSNPRINTF"), ("BLI_vsnprintf_rlen", "VSNPRINTF_RLEN"),
        ("BLI_snprintf_utf8", "SNPRINTF_UTF8"),
        ("BLI_snprintf_utf8_rlen", "SNPRINTF_UTF8_RLEN"),
        ("BLI_vsnprintf_utf8", "VSNPRINTF_UTF8"),
        ("BLI_vsnprintf_utf8_rlen", "VSNPRINTF_UTF8_RLEN"),
    ] {
        for (pos, _) in data.match_indices(&format!("{src}(")) {
            if !is_word_boundary_before(data, pos) { continue; }
            let inner_start = pos + src.len() + 1;
            let inner = &data[inner_start..];
            if let Some(c1) = inner.find(',') {
                let arg = &inner[..c1];
                let after1 = &inner[c1 + 1..];
                let ws = after1.len() - after1.trim_start().len();
                if ws == 0 { continue; }
                if let Some(c2rel) = after1[ws..].find(',') {
                    let end = inner_start + c1 + 1 + ws + c2rel + 1;
                    edits.push(Edit::always_fail((pos, end),
                        format!("{dst}({arg},")));
                }
            }
        }
    }
    edits
}

fn edit_use_array_size_macro(data: &str) -> Vec<Edit> {
    let mut edits = Vec::new();
    let mut offset = 0;
    for line in data.split_inclusive('\n') {
        for (pos, _) in line.match_indices("sizeof(") {
            if !is_word_boundary_before(line, pos) { continue; }
            if let Some(mid) = line.rfind(") / sizeof(") {
                if mid > pos + 7 {
                    if let Some(close) = line[mid + 11..].find(')') {
                        if close > 0 {
                            edits.push(Edit::always_fail(
                                (offset + pos, offset + mid + 11 + close + 1),
                                format!("ARRAY_SIZE({})", &line[pos + 7..mid])));
                        }
                    }
                }
            }
        }
        offset += line.len();
    }
    edits
}

fn edit_use_listbase_foreach_macro(data: &str) -> Vec<Edit> {
    let mut edits = Vec::new();
    for (pos, _) in data.match_indices("->next) {").chain(data.match_indices("->prev) {")) {
        let is_forward = data[pos..].starts_with("->next");
        let for_paren_end = pos + 6;
        // Scan backwards for the matching `(`.
        let limit = for_paren_end.saturating_sub(2000);
        let mut level = 1i64;
        let mut i = for_paren_end as i64 - 1;
        let mut for_paren_beg: Option<usize> = None;
        while i >= limit as i64 {
            match data.as_bytes()[i as usize] {
                b')' => level += 1,
                b'(' => {
                    level -= 1;
                    if level == 0 { for_paren_beg = Some(i as usize); break; }
                }
                _ => {}
            }
            i -= 1;
        }
        let for_paren_beg = match for_paren_beg { Some(b) => b, None => continue };
        let content = &data[for_paren_beg..=for_paren_end];
        if content.matches('=').count() != 2 || content.matches(';').count() != 2 {
            continue;
        }
        if is_forward && !content.contains("first") { continue; }
        if !is_forward && !content.contains("last") { continue; }
        if content.contains(";;") { continue; }
        if for_paren_beg < 4 || &data[for_paren_beg - 4..for_paren_beg] != "for " {
            continue;
        }
        let parts: Vec<&str> = content.split(';').collect();
        let (content_beg, content_mid) = (parts[0], parts[1]);
        let base_full = match content_beg.rsplit_once('=') {
            Some((_, base)) => base.trim(),
            None => continue,
        };
        // Cast extraction: `name<TYPE>(base)` or `(TYPE *)base`.
        let (ty, mut base) = if let Some(lt) = base_full.find('<') {
            if base_full[..lt].chars().all(|c| c.is_ascii_lowercase() || c == '_')
                && !base_full[..lt].is_empty()
            {
                match base_full[lt..].find('>') {
                    Some(gt_rel) => {
                        let ty = &base_full[lt + 1..lt + gt_rel];
                        let after = &base_full[lt + gt_rel + 1..];
                        match after.strip_prefix('(').and_then(|a| a.strip_suffix(')')) {
                            Some(inner) => (ty.to_string(), inner.to_string()),
                            None => continue,
                        }
                    }
                    None => continue,
                }
            } else { continue; }
        } else if base_full.starts_with('(') {
            match base_full.find(')') {
                Some(close) if base_full[..close].contains('*') =>
                    (base_full[1..close].to_string(), base_full[close + 1..].to_string()),
                _ => continue,
            }
        } else { continue; };
        while base.starts_with('(') && base.ends_with(')') && base.len() >= 2 {
            base = base[1..base.len() - 1].to_string();
        }
        let (base, base_is_pointer) = if is_forward {
            if let Some(b) = base.strip_suffix("->first") { (b.to_string(), true) }
            else if let Some(b) = base.strip_suffix(".first") { (b.to_string(), false) }
            else { continue; }
        } else if let Some(b) = base.strip_suffix("->last") { (b.to_string(), true) }
        else if let Some(b) = base.strip_suffix(".last") { (b.to_string(), false) }
        else { continue; };
        let var = content_mid.trim().split(' ').next().unwrap_or("").trim();
        edits.push(Edit::always_fail(
            (for_paren_beg - 4, for_paren_end + 1),
            format!("{} ({ty}, {var}, {}{base})",
                if is_forward { "LISTBASE_FOREACH" } else { "LISTBASE_FOREACH_BACKWARD" },
                if base_is_pointer { "" } else { "&" })));
    }
    edits
}

fn edit_parenthesis_cleanup(data: &str) -> Vec<Edit> {
    let mut edits = Vec::new();
    let bracket_seek_limit = 4000;
    for (outer_beg, _) in data.match_indices('(') {
        let inner_beg = outer_beg + 1;
        if inner_beg >= data.len() || !data[inner_beg..].starts_with('(') { continue; }
        let inner_end = match text_matching_bracket_forward(
            data, inner_beg, inner_beg + bracket_seek_limit, '(', ')') {
            Some(end) => end, None => continue,
        };
        let outer_end = match text_matching_bracket_forward(
            data, outer_beg, inner_end + 1, '(', ')') {
            Some(end) => end, None => continue,
        };
        if outer_end != inner_end + 1 { continue; }
        if text_cxx_in_macro_definition(data, outer_beg) { continue; }
        edits.push(Edit::new((outer_beg, outer_end + 1),
            data[inner_beg..=inner_end].to_string(), "(__ALWAYS_FAIL__)"));
    }
    for (inner_end, _) in data.match_indices(')') {
        let outer_end = inner_end + 1;
        if outer_end >= data.len() || !data[outer_end..].starts_with(')') { continue; }
        let inner_beg = match text_matching_bracket_backward(
            data, inner_end, inner_end.saturating_sub(bracket_seek_limit), '(', ')') {
            Some(b) => b, None => continue,
        };
        let outer_beg = match text_matching_bracket_backward(
            data, outer_end, outer_end.saturating_sub(bracket_seek_limit), '(', ')') {
            Some(b) => b, None => continue,
        };
        let text = &data[outer_beg + 1..inner_beg];
        if text.is_empty() { continue; }
        if outer_beg > 0 {
            let prev = data[..outer_beg].chars().last().unwrap();
            if is_identifier_char(prev) || prev == '>' { continue; }
        }
        if text.contains(' ') { continue; }
        let prefix = data[outer_beg.saturating_sub(20)..outer_beg].trim();
        if !prefix.is_empty() {
            if let Some(last) = prefix.split_whitespace().last() {
                if ["if", "while", "switch"].contains(&last) { continue; }
            }
            if data[..outer_beg].ends_with('*') { continue; }
        }
        if text_cxx_in_macro_definition(data, outer_beg) { continue; }
        edits.push(Edit::always_fail((outer_beg, outer_end + 1),
            data[outer_beg + 1..outer_end].to_string()));
    }
    edits
}

pub fn header_exclude(f_basename: &str) -> bool {
    f_basename == "BLI_strict_flags.hh"
}

pub fn header_guard_from_filename(f: &str) -> String {
    let base = f.rsplit('/').next().unwrap_or(f);
    format!("__{}__", base.replace('.', "_").to_uppercase())
}

/// header_clean setup: replace `#pragma once` with include guards in
/// every header, recording (file, src, dst, dst_footer) for teardown.
pub fn header_clean_setup(files: &[(String, String)])
    -> (Vec<(String, String, String, String)>, Vec<Action>)
{
    let mut records = Vec::new();
    let mut actions = Vec::new();
    for (path, data) in files {
        let basename = path.rsplit('/').next().unwrap_or(path);
        if header_exclude(basename) { continue; }
        let mut offset = 0;
        for line in data.split_inclusive('\n') {
            let trimmed = line.trim_start_matches([' ', '\t']);
            if let Some(rest) = trimmed.strip_prefix('#') {
                let rest = rest.trim_start();
                if rest.starts_with("pragma") {
                    let after = rest[6..].trim_start();
                    if after.starts_with("once")
                        && is_word_boundary_after(after, 4)
                    {
                        let guard = header_guard_from_filename(path);
                        let start = offset;
                        let end = offset + (line.len() - trimmed.len())
                            + (trimmed.len() - rest.len())
                            + (rest.len() - after.len()) + 4;
                        let src = data[start..end].to_string();
                        let dst = format!("#ifndef {guard}\n#define {guard}");
                        let dst_footer = format!("\n#endif /* {guard} */\n");
                        let new_data = format!("{}{}{}{}",
                            &data[..start], dst, &data[end..], dst_footer);
                        records.push((path.clone(), src, dst, dst_footer));
                        actions.push(Action::WriteFile {
                            path: path.clone(), contents: new_data });
                        break;
                    }
                }
            }
            offset += line.len();
        }
    }
    (records, actions)
}

pub fn header_clean_teardown(records: &[(String, String, String, String)],
                             current: &BTreeMap<String, String>) -> Vec<Action> {
    records.iter().filter_map(|(path, src, dst, dst_footer)| {
        current.get(path).map(|data| Action::WriteFile {
            path: path.clone(),
            contents: data.replace(dst, src).replace(dst_footer, ""),
        })
    }).collect()
}

fn edit_header_clean(data: &str) -> Vec<Edit> {
    let mut edits = Vec::new();
    let mut offset = 0;
    for line in data.split_inclusive('\n') {
        let trimmed = line.trim_start_matches([' ', '\t']);
        let indent = &line[..line.len() - trimmed.len()];
        if let Some(rest) = trimmed.strip_prefix('#') {
            let rest_trim = rest.trim_start();
            if let Some(after) = rest_trim.strip_prefix("include") {
                let after_trim = after.trim_start();
                if let Some(quoted) = after_trim.strip_prefix('"') {
                    if let Some(close) = quoted.find('"') {
                        let header_name = &quoted[..close];
                        let basename = header_name.rsplit('/').next()
                            .unwrap_or(header_name);
                        if !header_exclude(basename) {
                            let guard = header_guard_from_filename(basename);
                            let prefix = format!("{indent}#{}include{}\"",
                                &rest[..rest.len() - rest_trim.len()],
                                &after[..after.len() - after_trim.len()]);
                            let suffix = &line[prefix.len() + header_name.len()..];
                            let mut edit = Edit::new(
                                (offset, offset + line.len()), String::new(),
                                &format!("{prefix}__ALWAYS_FAIL__{suffix}"));
                            edit.extra_build_args = Some(vec![format!("-D{guard}")]);
                            edits.push(edit);
                        }
                    }
                }
            }
        }
        offset += line.len();
    }
    edits
}

fn edit_use_function_style_cast(source: &str, data: &str) -> Vec<Edit> {
    if is_c_or_header(source) { return Vec::new(); }
    let mut edits = Vec::new();
    let ignore_prefix = ["sizeof", "alignof"];
    let ignore_suffix_chars = ['>', ')', ',', ';', '"', '`', ' ', '\'', '.'];
    for ty in BUILT_IN_NUMERIC_TYPES {
        for (pos, _) in data.match_indices(&format!("({ty})")) {
            let (beg, end) = (pos, pos + ty.len() + 2);
            if end >= data.len() { continue; }
            if data[end..].starts_with('\n') { continue; }
            if ignore_prefix.iter().any(|p| text_symbol_ends_at(data, beg, p)) {
                continue;
            }
            let char_after = data[end..].chars().next().unwrap();
            if ignore_suffix_chars.contains(&char_after) { continue; }
            if char_after == '(' {
                edits.push(Edit::always_fail((beg, end), ty.to_string()));
            } else {
                for offset_end in end + 1..data.len() {
                    if data[offset_end..].starts_with('\n') { break; }
                    let prev = data[..offset_end].chars().last().unwrap();
                    let next = data[offset_end..].chars().next().unwrap();
                    if is_identifier_char(prev) && is_identifier_char(next) {
                        continue;
                    }
                    let text_tail = format!("({})", &data[end..offset_end]);
                    edits.push(Edit::new((beg, offset_end),
                        format!("{ty}{text_tail}"),
                        &format!("(__ALWAYS_FAIL__){text_tail}")));
                }
            }
        }
        for (pos, _) in data.match_indices(&format!("static_cast<{ty}>")) {
            if is_word_boundary_before(data, pos) {
                edits.push(Edit::always_fail(
                    (pos, pos + 12 + ty.len() + 1), ty.to_string()));
            }
        }
    }
    edits
}

/// Dispatch to an edit generator by id.
pub fn edit_list_from_file(id: &str, source: &str, data: &str) -> Vec<Edit> {
    match id {
        "sizeof_fixed_array" => edit_sizeof_fixed_array(data),
        "use_const" => edit_use_const(data),
        "use_zero_before_float_suffix" => edit_use_zero_before_float_suffix(data),
        "use_brief_types" => edit_use_brief_types(data),
        "use_nullptr" => edit_use_nullptr(source, data),
        "use_empty_void_arg" => edit_use_empty_void_arg(source, data),
        "unused_arg_as_comment" => edit_unused_arg_as_comment(source, data),
        "use_elem_macro" => edit_use_elem_macro(data),
        "use_str_elem_macro" => edit_use_str_elem_macro(data),
        "use_const_vars" => edit_use_const_vars(data),
        "remove_struct_qualifier" => edit_remove_struct_qualifier(data),
        "remove_return_parens" => edit_remove_return_parens(data),
        "use_streq_macro" => edit_use_streq_macro(data),
        "use_std_min_max" => edit_use_std_min_max(source, data),
        "use_str_sizeof_macros" => edit_use_str_sizeof_macros(data),
        "use_array_size_macro" => edit_use_array_size_macro(data),
        "use_listbase_foreach_macro" => edit_use_listbase_foreach_macro(data),
        "parenthesis_cleanup" => edit_parenthesis_cleanup(data),
        "header_clean" => edit_header_clean(data),
        "use_function_style_cast" => edit_use_function_style_cast(source, data),
        _ => Vec::new(),
    }
}

// ---------------------------------------------------------------------
// Accept / reject edits

pub fn apply_edit(data: &str, text_to_replace: &str, start: usize, end: usize) -> String {
    format!("{}{}{}", &data[..start], text_to_replace, &data[end..])
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileBuildConfig {
    pub build_args: Vec<String>,
    pub build_cwd: Option<String>,
    pub output_path: String,
}

/// Outcome of one compile test, supplied by the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestOutcome {
    pub return_code: i32,
    pub output_matches: bool,
    pub output_exists: bool,
}

/// The accept/reject loop for one edit type on one file. `test`
/// records a compile of `data_test` (with extra build args) and
/// reports whether it succeeded with identical object output.
/// Returns the final source text.
pub fn wash_source_with_edit(
    source: &str, data: &str, edit_to_apply: &str, skip_test: bool,
    test: &mut impl FnMut(&str, Option<&[String]>, bool) -> TestOutcome,
) -> String {
    let mut data = data.to_string();
    let mut data_states: BTreeSet<String> = BTreeSet::new();
    let mut edit_again = true;
    while edit_again {
        edit_again = false;
        let mut edits = edit_list_from_file(edit_to_apply, source, &data);
        // Shorter spans first at the same start, descending overall.
        edits.sort_by(|a, b| (b.span.0, std::cmp::Reverse(b.span.1))
            .cmp(&(a.span.0, std::cmp::Reverse(a.span.1))));
        if edits.is_empty() { return data; }
        if skip_test {
            for edit in &edits {
                data = apply_edit(&data, &edit.content, edit.span.0, edit.span.1);
            }
            return data;
        }
        let baseline = test(&data, None, false);
        if !baseline.output_exists { return data; }
        let mut edit_prev_start = data.len() + 1;
        for edit in &edits {
            let (start, end) = edit.span;
            if end >= edit_prev_start {
                edit_again = true;
                continue;
            }
            let extra = edit.extra_build_args.as_deref();
            let data_test = apply_edit(&data, &edit.content, start, end);
            let outcome = test(&data_test, extra, false);
            if outcome.return_code == 0 && outcome.output_matches {
                let data_fail = apply_edit(&data, &edit.content_fail, start, end);
                let fail_outcome = test(&data_fail, extra, true);
                if fail_outcome.return_code == 0 && fail_outcome.output_matches {
                    // Doesn't fail: assumed ifdef'd out.
                    continue;
                }
                data = data_test;
                edit_prev_start = start;
            }
        }
        if edit_again && !data_states.insert(data.clone()) {
            edit_again = false;
        }
    }
    data
}

pub fn split_build_args_with_cwd(build_args_str: &str)
    -> (Vec<String>, Option<String>)
{
    // Minimal shlex split (quotes/escapes).
    let mut args: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut chars = build_args_str.chars();
    let mut started = false;
    while let Some(c) = chars.next() {
        match quote {
            Some(q) => {
                if c == q { quote = None; }
                else if c == '\\' && q == '"' {
                    if let Some(n) = chars.next() { cur.push(n); }
                } else { cur.push(c); }
            }
            None => match c {
                '\'' | '"' => { quote = Some(c); started = true; }
                '\\' => { if let Some(n) = chars.next() { cur.push(n); started = true; } }
                c if c.is_whitespace() => {
                    if started || !cur.is_empty() {
                        args.push(std::mem::take(&mut cur));
                        started = false;
                    }
                }
                _ => { cur.push(c); started = true; }
            },
        }
    }
    if started || !cur.is_empty() { args.push(cur); }
    let mut cwd = None;
    if args.len() > 3 && args[0] == "cd" && args[2] == "&&" {
        cwd = Some(args[1].clone());
        args.drain(..3);
    }
    (args, cwd)
}

pub fn output_from_build_args(build_args: &[String], cwd: Option<&str>) -> Option<String> {
    let i = build_args.iter().position(|a| a == "-o")?;
    let output = build_args.get(i + 1)?;
    Some(match cwd {
        Some(dir) => format!("{dir}/{output}"),
        None => output.clone(),
    })
}

/// Tiny regex matcher for `--match` patterns: `.` `*` `+` `?` `[...]`
/// `(...)` `|` `^` `$` and backslash escapes, anchored at the start
/// (like `re.match`).
pub fn regex_match(pattern: &str, text: &str) -> bool {
    fn parse_alt(pat: &[char], text: &[char]) -> bool {
        // Split top-level alternation.
        let mut depth = 0;
        let mut start = 0;
        for i in 0..pat.len() {
            match pat[i] {
                '(' => depth += 1,
                ')' => depth -= 1,
                '|' if depth == 0 => {
                    return parse_seq(&pat[start..i], text)
                        || parse_alt(&pat[i + 1..], text);
                }
                _ => {}
            }
        }
        parse_seq(pat, text)
    }
    fn atom_match(pat: &[char], c: char) -> Option<usize> {
        // Returns pattern chars consumed if atom matches `c`.
        match pat.first()? {
            '.' => Some(1),
            '\\' => {
                let esc = *pat.get(1)?;
                let ok = match esc {
                    'd' => c.is_ascii_digit(),
                    'w' => is_identifier_char(c),
                    's' => c.is_whitespace(),
                    other => c == other,
                };
                if ok { Some(2) } else { None }
            }
            '[' => {
                let mut i = 1;
                let negate = pat.get(i) == Some(&'^');
                if negate { i += 1; }
                let mut found = false;
                while i < pat.len() && pat[i] != ']' {
                    if i + 2 < pat.len() && pat[i + 1] == '-' && pat[i + 2] != ']' {
                        if pat[i] <= c && c <= pat[i + 2] { found = true; }
                        i += 3;
                    } else {
                        if pat[i] == c { found = true; }
                        i += 1;
                    }
                }
                if found != negate { Some(i + 1) } else { None }
            }
            '(' => None, // handled by caller
            other => if *other == c { Some(1) } else { None },
        }
    }
    fn parse_seq(pat: &[char], text: &[char]) -> bool {
        if pat.is_empty() { return true; }
        if pat[0] == '^' { return parse_seq(&pat[1..], text); }
        if pat[0] == '$' && pat.len() == 1 { return text.is_empty(); }
        if pat[0] == '(' {
            // Find matching close, then optional quantifier.
            let mut depth = 0;
            let mut close = None;
            for i in 0..pat.len() {
                match pat[i] {
                    '(' => depth += 1,
                    ')' => { depth -= 1; if depth == 0 { close = Some(i); break; } }
                    _ => {}
                }
            }
            let close = match close { Some(c) => c, None => return false };
            let inner = &pat[1..close];
            let rest = &pat[close + 1..];
            // Try every split point for the group.
            for split in 0..=text.len() {
                if parse_alt(inner, &text[..split]) && parse_seq(rest, &text[split..]) {
                    return true;
                }
            }
            return false;
        }
        // Atom length (for quantifier handling) even when not matching.
        let atom_len = match pat[0] {
            '\\' => 2,
            '[' => pat.iter().position(|c| *c == ']').map(|i| i + 1).unwrap_or(1),
            _ => 1,
        };
        let quantifier = pat.get(atom_len).copied();
        match quantifier {
            Some('*') | Some('+') | Some('?') => {
                let rest = &pat[atom_len + 1..];
                let min = usize::from(quantifier == Some('+'));
                let max = if quantifier == Some('?') { 1 } else { text.len() };
                let mut count = 0;
                loop {
                    if count >= min && parse_seq(rest, &text[count..]) { return true; }
                    if count >= max || count >= text.len() { return false; }
                    match atom_match(pat, text[count]) {
                        Some(_) => count += 1,
                        None => return false,
                    }
                }
            }
            _ => {
                if text.is_empty() { return false; }
                match atom_match(pat, text[0]) {
                    Some(_) => parse_seq(&pat[atom_len..], &text[1..]),
                    None => false,
                }
            }
        }
    }
    let pat: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    parse_alt(&pat, &text)
}

pub const SOURCE_PATHS: &[&str] = &["intern/ghost", "intern/guardedalloc", "source"];

pub fn test_path(path: &str, build_dir: &str, exists: bool,
                 match_patterns: &[String]) -> Result<bool, String> {
    if path.starts_with(build_dir) { return Ok(false); }
    if !exists { return Err(format!("Missing source file: {path}")); }
    for source_path in SOURCE_PATHS {
        if let Some(index) = path.rfind(source_path) {
            let stripped = &path[index..];
            if match_patterns.iter().any(|p| regex_match(p, stripped)) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    pub build_dir: String,
    pub match_patterns: Vec<String>,
    pub edits: String,
    pub verbose: String,
    pub skip_test: bool,
    pub jobs: i64,
}

pub fn create_parser_help() -> String {
    let mut out = String::from(
        "usage: code_clean.py [-h] [--match REGEX [REGEX ...]] [--edits EDITS] \
         [--verbose VERBOSE] [--skip-test] [--jobs JOBS] build_dir\n\n");
    for edit in edit_function_get_all(None) {
        out.push_str(&format!("  {edit}\n    {}", edit_docstring_from_id(edit)));
    }
    for (id, doc) in VERBOSE_INFO {
        out.push_str(&format!("  {id}\n    {doc}"));
    }
    out
}

pub fn parse_args(args: &[String]) -> Result<Args, String> {
    let mut parsed = Args {
        build_dir: String::new(),
        match_patterns: vec![r".*\.(c|cc|cpp)$".to_string()],
        edits: edit_function_get_all(Some(true)).join(","),
        verbose: String::new(),
        skip_test: false,
        jobs: 0,
    };
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if let Some(v) = arg.strip_prefix("--edits=") {
            parsed.edits = v.to_string();
        } else if let Some(v) = arg.strip_prefix("--verbose=") {
            parsed.verbose = v.to_string();
        } else if let Some(v) = arg.strip_prefix("--jobs=") {
            parsed.jobs = v.parse().map_err(|_| "invalid --jobs")?;
        } else {
            match arg.as_str() {
                "--match" => {
                    parsed.match_patterns.clear();
                    while args.get(i + 1).map(|a| !a.starts_with("--")).unwrap_or(false) {
                        i += 1;
                        parsed.match_patterns.push(args[i].clone());
                    }
                }
                "--edits" => { i += 1; parsed.edits = args.get(i).cloned()
                    .ok_or("--edits requires a value")?; }
                "--verbose" => { i += 1; parsed.verbose = args.get(i).cloned()
                    .ok_or("--verbose requires a value")?; }
                "--skip-test" => parsed.skip_test = true,
                "--jobs" => { i += 1; parsed.jobs = args.get(i)
                    .and_then(|v| v.parse().ok()).ok_or("invalid --jobs")?; }
                _ if parsed.build_dir.is_empty() => parsed.build_dir = arg.clone(),
                other => return Err(format!("unrecognized argument: {other}")),
            }
        }
        i += 1;
    }
    if parsed.build_dir.is_empty() { return Err("build_dir is required".into()); }
    Ok(parsed)
}

/// Validate parsed args; returns (edits, verbose_compile, verbose_edit_actions).
pub fn validate_args(args: &Args) -> Result<(Vec<String>, bool, bool), String> {
    let edits_all = edit_function_get_all(None);
    let edits: Vec<String> = args.edits.split(',').map(str::to_string).collect();
    if edits.is_empty() {
        return Err("Error, no '--edits' arguments given!".into());
    }
    for edit in &edits {
        if !edits_all.contains(&edit.as_str()) {
            return Err(format!(
                "Error, unrecognized '--edits' argument '{edit}', \
                 expected a value in {{{}}}", edits_all.join(", ")));
        }
    }
    let (mut verbose_compile, mut verbose_edit_actions) = (false, false);
    if !args.verbose.is_empty() {
        for id in args.verbose.split(',') {
            match id {
                "compile" => verbose_compile = true,
                "edit_actions" => verbose_edit_actions = true,
                other => return Err(format!(
                    "Error, unrecognized '--verbose' argument '{other}', \
                     expected a value in {{compile, edit_actions}}")),
            }
        }
    }
    Ok((edits, verbose_compile, verbose_edit_actions))
}

/// Plan for `run_edits_on_directory` up to per-file washing.
pub fn run_plan(build_dir: &str, has_ninja: bool, has_make: bool,
                jobs: i64, cpu_count: usize,
                edits_to_apply: &[String]) -> Vec<Action> {
    let mut actions = Vec::new();
    if has_ninja {
        actions.push(Action::Print("Using Ninja".into()));
        actions.push(find_build_args_ninja_command(build_dir));
    } else if has_make {
        actions.push(Action::Print("Using Make".into()));
        actions.push(find_build_args_make_command(build_dir));
    } else {
        actions.push(Action::Stderr(format!(
            "Can't find Ninja or Makefile ('{build_dir}/build.ninja' or \
             '{build_dir}/Makefile'), aborting")));
        return actions;
    }
    let jobs = if jobs <= 0 { cpu_count } else { jobs as usize };
    let grouped = if jobs > 1 {
        edit_group_compatible(edits_to_apply)
    } else {
        edits_to_apply.iter().map(|e| vec![e.clone()]).collect()
    };
    for (i, group) in grouped.iter().enumerate() {
        actions.push(Action::Print(format!(
            "Applying edit: {group:?} ({} of {})", i + 1, grouped.len())));
    }
    actions.push(Action::Print("\nExit without errors".into()));
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn generators() {
        let edits = edit_list_from_file("use_nullptr", "a.cc", "x = NULL; unsigned y;");
        assert_eq!(edits.len(), 2);
        assert!(edit_list_from_file("use_nullptr", "a.c", "NULL").is_empty());
        let edits = edit_list_from_file("sizeof_fixed_array", "a.c",
                                        "sizeof(float) * 4 * 4");
        assert!(edits.iter().any(|e| e.content == "sizeof(float[4][4])"));
        let edits = edit_list_from_file("use_elem_macro", "a.cc",
                                        "if (a == b || a == c) {}");
        assert_eq!(edits[0].content, "(ELEM(a, b, c))");
        let edits = edit_list_from_file("use_streq_macro", "a.c",
                                        "if (strcmp(a, b) == 0) {}");
        assert!(edits.iter().any(|e| e.content == "STREQ(a, b)"));
        let edits = edit_list_from_file("remove_struct_qualifier", "a.cc",
                                        "struct Foo *p;\nstruct Bar;\n");
        assert_eq!(edits.len(), 1);
    }
    #[test] fn wash_and_match() {
        let mut test = |_: &str, _: Option<&[String]>, expect_failure: bool| {
            if expect_failure {
                TestOutcome { return_code: 1, output_matches: false, output_exists: true }
            } else {
                TestOutcome { return_code: 0, output_matches: true, output_exists: true }
            }
        };
        let out = wash_source_with_edit("a.cc", "x = NULL;", "use_nullptr",
                                        false, &mut test);
        assert_eq!(out, "x = nullptr;");
        assert!(regex_match(r".*\.(c|cc|cpp)$", "source/foo.cc"));
        assert!(!regex_match(r".*\.(c|cc|cpp)$", "source/foo.h"));
        assert_eq!(edit_function_get_all(Some(true)).len(), 14);
    }
}
