//! Validate .pyi stubs: static undefined-name check plus semantic import check.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/sphinx_stub_validate.py";
pub const ORIGINAL_LINES: u32 = 323;
pub const STATUS: &str = "written-partial: Python ast/compile and .pyi import execution (scope/name analysis, finder paths and reporting written)";
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
pub const ALL: &[&str] = &["main", "validate_stubs"];
/// Dotted module name for each __init__.pyi (top-level __init__.pyi excluded).
pub fn stub_module_names(stubs_dir: &Path, stub_paths: &[PathBuf]) -> Vec<String> {
    stub_paths.iter().filter(|p| p.file_name().map(|n| n == "__init__.pyi").unwrap_or(false)
            && p.parent() != Some(stubs_dir))
        .filter_map(|p| p.parent()?.strip_prefix(stubs_dir).ok()
            .map(|rel| rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>().join("."))).collect() }
pub const KEYWORDS: &[&str] = &["and", "as", "assert", "async", "await", "break", "class",
    "continue", "def", "del", "elif", "else", "except", "finally", "for", "from", "global",
    "if", "import", "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return",
    "try", "while", "with", "yield", "True", "False", "None"];
pub fn builtin_names() -> BTreeSet<&'static str> { ["ArithmeticError", "AssertionError",
    "AttributeError", "BaseException", "BlockingIOError", "BrokenPipeError", "BufferError",
    "BytesWarning", "ChildProcessError", "ConnectionAbortedError", "ConnectionError",
    "ConnectionRefusedError", "ConnectionResetError", "DeprecationWarning", "EOFError",
    "EncodingWarning", "EnvironmentError", "Exception", "FileExistsError", "FileNotFoundError",
    "FloatingPointError", "FutureWarning", "GeneratorExit", "IOError", "ImportError",
    "ImportWarning", "IndentationError", "IndexError", "InterruptedError", "IsADirectoryError",
    "KeyError", "KeyboardInterrupt", "LookupError", "MemoryError", "ModuleNotFoundError",
    "NameError", "NotADirectoryError", "NotImplemented", "NotImplementedError", "OSError",
    "OverflowError", "PendingDeprecationWarning", "PermissionError", "ProcessLookupError",
    "RecursionError", "ReferenceError", "ResourceWarning", "RuntimeError", "RuntimeWarning",
    "StopAsyncIteration", "StopIteration", "SyntaxError", "SyntaxWarning", "SystemError",
    "SystemExit", "TabError", "TimeoutError", "TypeError", "UnboundLocalError",
    "UnicodeDecodeError", "UnicodeEncodeError", "UnicodeError", "UnicodeTranslateError",
    "UnicodeWarning", "UserWarning", "ValueError", "Warning", "ZeroDivisionError", "abs",
    "aiter", "all", "anext", "any", "ascii", "bin", "bool", "breakpoint", "bytearray", "bytes",
    "callable", "chr", "classmethod", "compile", "complex", "copyright", "credits", "delattr",
    "dict", "dir", "divmod", "enumerate", "eval", "exec", "exit", "filter", "float", "format",
    "frozenset", "getattr", "globals", "hasattr", "hash", "help", "hex", "id", "input", "int",
    "isinstance", "issubclass", "iter", "len", "license", "list", "locals", "map", "max",
    "memoryview", "min", "next", "object", "oct", "open", "ord", "pow", "print", "property",
    "quit", "range", "repr", "reversed", "round", "set", "setattr", "slice", "sorted",
    "staticmethod", "str", "sum", "super", "tuple", "type", "vars", "zip", "__import__"]
    .into_iter().collect() }
#[derive(Clone, Debug, PartialEq)] pub struct Token { pub text: String, pub line: usize,
    pub is_name: bool, pub after_dot: bool }
/// Tokenize Python-ish source: names/numbers/strings (strings and comments
/// dropped), tracking line numbers and attribute access.
pub fn tokenize(source: &str) -> Vec<Token> { let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new(); let (mut i, mut line) = (0usize, 1usize);
    let mut prev_dot = false;
    while i < chars.len() { let ch = chars[i];
        if ch == '\n' { line += 1; i += 1; continue; }
        if ch == '#' { while i < chars.len() && chars[i] != '\n' { i += 1; } continue; }
        if ch == '"' || ch == '\'' { let quote = ch;
            let triple = i + 2 < chars.len() && chars[i + 1] == quote && chars[i + 2] == quote;
            i += if triple { 3 } else { 1 };
            while i < chars.len() { if chars[i] == '\n' { line += 1; }
                if chars[i] == '\\' { i += 2; continue; }
                if triple && chars[i] == quote && i + 2 < chars.len()
                    && chars[i + 1] == quote && chars[i + 2] == quote { i += 3; break; }
                if !triple && chars[i] == quote { i += 1; break; } i += 1; }
            prev_dot = false; continue; }
        if ch.is_alphabetic() || ch == '_' { let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') { i += 1; }
            tokens.push(Token { text: chars[start..i].iter().collect(), line,
                is_name: true, after_dot: prev_dot }); prev_dot = false; continue; }
        if ch.is_ascii_digit() { while i < chars.len()
                && (chars[i].is_alphanumeric() || chars[i] == '.' || chars[i] == '_') { i += 1; }
            prev_dot = false; continue; }
        if !ch.is_whitespace() { tokens.push(Token { text: ch.to_string(), line,
            is_name: false, after_dot: false }); prev_dot = ch == '.'; }
        i += 1; }
    tokens }
#[derive(Clone, Debug, PartialEq)] pub enum ScopeKind { Module, Class, Function }
#[derive(Clone, Debug)] pub struct Scope { pub kind: ScopeKind, pub name: String,
    pub indent: usize, pub start_line: usize, pub end_line: usize, pub args: Vec<String> }
fn indent_of(line: &str) -> usize { line.len() - line.trim_start().len() }
/// Locate class/def scopes by indentation (lambda is not a scope, matching
/// the original: generated stubs do not use it).
pub fn find_scopes(source: &str) -> Vec<Scope> { let lines: Vec<&str> = source.lines().collect();
    let mut scopes = vec![Scope { kind: ScopeKind::Module, name: String::new(), indent: 0,
        start_line: 1, end_line: lines.len().max(1), args: Vec::new() }];
    for (idx, line) in lines.iter().enumerate() { let trimmed = line.trim_start();
        let (kind, rest) = if let Some(r) = trimmed.strip_prefix("class ") { (ScopeKind::Class, r) }
            else if let Some(r) = trimmed.strip_prefix("def ") { (ScopeKind::Function, r) }
            else if let Some(r) = trimmed.strip_prefix("async def ") { (ScopeKind::Function, r) }
            else { continue };
        let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
        let indent = indent_of(line);
        let mut end = lines.len();
        for (j, later) in lines.iter().enumerate().skip(idx + 1) {
            if !later.trim().is_empty() && indent_of(later) <= indent { end = j; break; } }
        let args = if kind == ScopeKind::Function {
            rest.split('(').nth(1).unwrap_or("").split(')').next().unwrap_or("")
                .split(',').filter_map(|a| { let a = a.trim().trim_start_matches('*');
                    let name: String = a.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                    if name.is_empty() { None } else { Some(name) } }).collect() }
            else { Vec::new() };
        scopes.push(Scope { kind, name, indent, start_line: idx + 1, end_line: end, args }); }
    scopes }
fn defined_in_scope(tokens: &[Token], scope: &Scope, scopes: &[Scope]) -> BTreeSet<String> {
    let mut defined: BTreeSet<String> = scope.args.iter().cloned().collect();
    let nested: Vec<&Scope> = scopes.iter().filter(|s| s.start_line > scope.start_line
        && s.end_line <= scope.end_line && s.indent > scope.indent).collect();
    let in_nested_body = |line: usize| nested.iter().any(|s| line > s.start_line && line <= s.end_line);
    let mut i = 0;
    while i < tokens.len() { let tok = &tokens[i];
        if tok.line < scope.start_line || tok.line > scope.end_line || in_nested_body(tok.line) {
            i += 1; continue; }
        match tok.text.as_str() {
            "import" => { // import a.b as c, d
                let mut j = i + 1; let mut first: Option<String> = None;
                while j < tokens.len() && tokens[j].line == tok.line {
                    if tokens[j].text == "as" { if let Some(alias) = tokens.get(j + 1) {
                        defined.insert(alias.text.clone()); } first = None; j += 2; continue; }
                    if tokens[j].is_name && !tokens[j].after_dot {
                        if first.is_none() { first = Some(tokens[j].text.clone());
                            defined.insert(tokens[j].text.clone()); } }
                    if tokens[j].text == "," { first = None; } j += 1; }
                i = j; continue; }
            "from" => { // from x import a as b, c
                let mut j = i + 1; let mut seen_import = false;
                while j < tokens.len() && (tokens[j].line == tok.line || seen_import) {
                    if tokens[j].text == "import" { seen_import = true; j += 1; continue; }
                    if seen_import && tokens[j].text == "as" {
                        if let Some(alias) = tokens.get(j + 1) {
                            defined.insert(alias.text.clone()); } j += 2; continue; }
                    if seen_import && tokens[j].is_name && !tokens[j].after_dot
                        && tokens.get(j + 1).map(|t| t.text.as_str()) != Some("as") {
                        defined.insert(tokens[j].text.clone()); }
                    if seen_import && tokens[j].text == ")" { break; }
                    if !seen_import && tokens[j].line != tok.line { break; } j += 1; }
                i = j; continue; }
            "class" | "def" => { if let Some(name) = tokens.get(i + 1) {
                defined.insert(name.text.clone()); } }
            "for" => { let mut j = i + 1;
                while j < tokens.len() && tokens[j].text != "in" {
                    if tokens[j].is_name { defined.insert(tokens[j].text.clone()); } j += 1; } }
            "as" => { if let Some(name) = tokens.get(i + 1) {
                if name.is_name { defined.insert(name.text.clone()); } } }
            _ => { // assignment target: name = / name: type = / name +=
                if tok.is_name && !tok.after_dot {
                    let next = tokens.get(i + 1).map(|t| t.text.as_str());
                    if next == Some("=") || (next == Some(":")
                        && tokens.iter().skip(i + 2).take_while(|t| t.line == tok.line)
                            .any(|t| t.text == "=")) {
                        defined.insert(tok.text.clone()); } } } }
        i += 1; }
    defined }
/// Names loaded but not defined in their scope or any enclosing scope,
/// reported once per (line, name), sorted — the static check's core.
pub fn find_undefined_names(source: &str) -> Vec<(usize, String)> {
    let tokens = tokenize(source); let scopes = find_scopes(source);
    let builtins: BTreeSet<String> = builtin_names().into_iter().map(|s| s.to_string()).collect();
    let mut undefined = BTreeSet::new();
    for tok in &tokens { if !tok.is_name || tok.after_dot || KEYWORDS.contains(&tok.text.as_str()) {
            continue; }
        // Skip definition sites and import lists (handled as definitions).
        let prev = tokens.iter().take_while(|t| !(t.line == tok.line && t.text == tok.text
            && std::ptr::eq(*t, tok))).last();
        let _ = prev;
        let mut visible = builtins.clone();
        for scope in &scopes { if tok.line >= scope.start_line && tok.line <= scope.end_line {
            visible.extend(defined_in_scope(&tokens, scope, &scopes)); } }
        if !visible.contains(&tok.text) { undefined.insert((tok.line, tok.text.clone())); } }
    // Names on import/from/class/def header lines are definitions, not loads,
    // except bases/annotations which the scope walk already covers via
    // enclosing definitions; drop pure header definition names.
    undefined.into_iter().filter(|(line, name)| {
        let text = source.lines().nth(line - 1).unwrap_or("").trim_start();
        !(text.starts_with("import ") || text.starts_with("from ")
            || text.starts_with(&format!("class {}", name))
            || text.starts_with(&format!("def {}", name))
            || text.starts_with(&format!("async def {}", name))) }).collect() }
/// Static validation of (path, contents) pairs; read/parse errors are
/// recorded, not propagated (null bytes count as a syntax error).
pub fn validate_statically(files: &[(PathBuf, Result<String, String>)]) -> Vec<String> {
    let mut errors = Vec::new();
    for (path, contents) in files { match contents {
        Err(message) => errors.push(format!("{}: {}", path.display(), message)),
        Ok(text) if text.contains('\0') =>
            errors.push(format!("{}:0: source code string cannot contain null bytes", path.display())),
        Ok(text) => for (line, name) in find_undefined_names(text) {
            errors.push(format!("{}:{}: name not defined: {}", path.display(), line, name)); } } }
    errors }
/// PyiFinder.find_spec: resolve a dotted name to <base>/a/b/__init__.pyi.
pub fn pyi_spec_path(base: &Path, fullname: &str) -> PathBuf {
    let mut path = base.to_path_buf();
    for part in fullname.split('.') { path.push(part); }
    path.push("__init__.pyi"); path }
/// Semantic errors are de-duplicated (stubs importing a failing stub report
/// the same error), preserving first-seen order.
pub fn dedupe_errors(errors: Vec<String>) -> Vec<String> { let mut seen = BTreeSet::new();
    errors.into_iter().filter(|e| seen.insert(e.clone())).collect() }
pub fn report_errors(title: &str, errors: &[String]) -> Option<String> {
    if errors.is_empty() { return None; }
    Some(format!("\n{}:\n{}", title,
        errors.iter().map(|e| format!("  {}", e)).collect::<Vec<_>>().join("\n"))) }
/// validate_stubs flow: static first (semantic skipped on static errors),
/// then semantic import of each package module. The import itself is the
/// named omission; `semantic` supplies its errors.
pub fn validate_stubs(stubs_dir: &Path, stub_paths: &[PathBuf],
        files: &[(PathBuf, Result<String, String>)], verbose: bool,
        semantic: impl Fn(&[String]) -> Vec<String>) -> (i64, Vec<String>) {
    let mut log = Vec::new();
    if verbose { log.push(format!("Checking {} stub(s) under {}",
        stub_paths.len(), stubs_dir.display())); }
    let static_errors = validate_statically(files);
    if let Some(report) = report_errors("Stub static errors", &static_errors) {
        log.push(report); return (1, log); }
    let module_names = stub_module_names(stubs_dir, stub_paths);
    let semantic_errors = dedupe_errors(semantic(&module_names));
    if let Some(report) = report_errors("Stub semantic errors", &semantic_errors) {
        log.push(report); return (1, log); }
    if verbose { log.push(format!("\nAll {} stub(s) passed validation.", stub_paths.len())); }
    (0, log) }
#[derive(Clone, Debug, PartialEq)] pub struct Args { pub stubs_dir: Option<String>, pub verbose: bool }
pub fn parse_args(argv: &[&str]) -> Args { let mut args = Args { stubs_dir: None, verbose: false };
    for arg in argv { match *arg { "-v" | "--verbose" => args.verbose = true,
        other => args.stubs_dir = Some(other.to_string()) } } args }
pub const DEFAULT_STUBS_SUBDIR: &str = "stubs";
#[cfg(test)] mod tests { use super::*;
    #[test] fn module_names() { let dir = Path::new("/stubs");
        let paths = vec![PathBuf::from("/stubs/bpy/__init__.pyi"),
            PathBuf::from("/stubs/__init__.pyi"), PathBuf::from("/stubs/bpy/types.pyi")];
        assert_eq!(stub_module_names(dir, &paths), vec!["bpy".to_string()]);
        assert_eq!(pyi_spec_path(dir, "bpy.types"),
            PathBuf::from("/stubs/bpy/types/__init__.pyi")); }
    #[test] fn undefined() { let src = "import os\nclass A:\n    x: int = 1\n    def f(self, y: Missing) -> int:\n        return y + len(os.sep)\n";
        assert_eq!(find_undefined_names(src), vec![(4usize, "Missing".to_string())]); }
    #[test] fn flow() { let files = vec![(PathBuf::from("/s/a.pyi"), Ok("x: int\n".to_string()))];
        let (code, _) = validate_stubs(Path::new("/s"), &[PathBuf::from("/s/a.pyi")],
            &files, true, |_| Vec::new());
        assert_eq!(code, 0); } }
