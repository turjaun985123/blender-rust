// Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/namespace.cc`.
// Self-contained; not module-wired. Written, not run (write-only program).
// Namespace lowering: collect symbols, prefix uses with their namespace,
// erase namespace blocks, `::` -> `_` (global `::` erased).
// Token/scope parser is a text stand-in here.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/namespace.cc";
pub const ORIGINAL_LINES: u32 = 415;
pub const STATUS: &str = "written-partial: token-pattern parser (text stand-in)";

use std::collections::{BTreeSet, HashSet};

pub const NAMESPACE_SEPARATOR: &str = "_";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Symbol {
    pub identifier: String,
    pub name_space: String,
    pub definition_line: usize,
    pub is_method: bool,
    pub is_static: bool,
    pub is_struct: bool,
    pub members: Vec<(String, String)>,
}
impl PartialOrd for Symbol {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Symbol {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        use std::cmp::Ordering::*;
        if self.is_static != other.is_static {
            return if self.is_static { Less } else { Greater };
        }
        if self.is_method != other.is_method {
            return if self.is_method { Less } else { Greater };
        }
        match other.name_space.cmp(&self.name_space) {
            Equal => {}
            ord => return ord,
        }
        match self.definition_line.cmp(&other.definition_line) {
            Equal => {}
            ord => return ord,
        }
        match self.identifier.cmp(&other.identifier) {
            Equal => {}
            ord => return ord,
        }
        self.is_struct.cmp(&other.is_struct)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TemplateDefinition {
    pub identifier: String,
    pub name_space: String,
    pub definition: String,
    pub filepath: String,
    pub definition_line: usize,
    pub is_method: bool,
    pub is_static: bool,
    pub is_struct: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Metadata {
    pub symbol_table: Vec<Symbol>,
    pub template_definitions: Vec<TemplateDefinition>,
}

#[derive(Clone, Debug, Default)]
pub struct SourceProcessor {
    pub errors: Vec<String>,
    pub metadata: Metadata,
    pub filepath: String,
}
impl SourceProcessor {
    pub fn report_error(&mut self, message: &str) {
        self.errors.push(message.to_string());
    }
}

/// Namespace/struct prefix chain, innermost last: `A::B::`.
pub fn get_prefix(chain: &[String]) -> String {
    chain.iter().map(|n| format!("{n}::")).collect()
}

/// Mangle template arguments: `<float, 3>` -> `TfloatT3`-style suffix.
pub fn template_arguments_mangle(args: &str) -> String {
    let inner = args.trim().trim_start_matches('<').trim_end_matches('>');
    let mut out = String::new();
    for arg in inner.split(',') {
        let arg = arg.trim();
        if !arg.is_empty() {
            out += "T";
            out += &arg.replace('-', "_").replace("::", "_");
        }
    }
    out
}

/// Parse a template definition starting at `template` in `source`.
pub fn parse_template_definition(
    source: &str, is_method: bool, ns_chain: &[String], filepath: &str,
) -> Option<TemplateDefinition> {
    let args_open = source.find('<')?;
    let args_close = matching(source, args_open, b'<', b'>')?;
    let after = source[args_close + 1..].trim_start();
    let body_open = source.find('{')?;
    let body_close = matching(source, body_open, b'{', b'}')?;
    let is_static = after.starts_with("static");
    let is_struct = after.starts_with("struct") || after.starts_with("class")
        || after.contains(" struct ") || after.contains(" class ");
    let identifier = if is_struct {
        // Name is the word before the body (or before ':' base clause).
        let head = &source[args_close + 1..body_open];
        head.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .filter(|w| !w.is_empty() && *w != "struct" && *w != "class"
                    && *w != "static")
            .last().unwrap_or("").to_string()
    } else {
        // Function name before the argument list (skipping trailing const).
        let head = &source[args_close + 1..body_open];
        let head = head.trim_end().trim_end_matches("const").trim_end();
        let paren = head.rfind('(').unwrap_or(head.len());
        head[..paren].split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .filter(|w| !w.is_empty())
            .last().unwrap_or("").to_string()
    };
    let def_end = if is_struct {
        (body_close + 2).min(source.len()) // include ';'
    } else {
        body_close + 1
    };
    Some(TemplateDefinition {
        identifier,
        name_space: get_prefix(ns_chain),
        definition: source[..def_end].to_string(),
        filepath: filepath.to_string(),
        definition_line: source[..args_close].matches('\n').count() + 1,
        is_method,
        is_static,
        is_struct,
    })
}

#[derive(Clone, Debug)]
struct NamespaceBlock {
    name: String,
    start: usize,      // `namespace` keyword
    body_start: usize, // after '{'
    body_end: usize,   // at matching '}'
    end: usize,        // after '}'
}

fn find_namespaces(s: &str) -> Vec<NamespaceBlock> {
    let mut out = Vec::new();
    let mut search = 0;
    while let Some(rel) = find_word(&s[search..], "namespace") {
        let start = search + rel;
        let after = skip_ws(s, start + "namespace".len());
        // Optional name, possibly qualified (`namespace A::B {}`):
        // keep the whole chain so expand_compound_namespaces can split it.
        let (mut name, mut name_end) = match read_ident(s, after) {
            Some((n, e)) => (n.to_string(), e),
            None => (String::new(), after),
        };
        while !name.is_empty() {
            let colons = skip_ws(s, name_end);
            if !s[colons..].starts_with("::") { break; }
            let part_at = skip_ws(s, colons + 2);
            let Some((part, part_end)) = read_ident(s, part_at) else { break };
            name.push_str("::");
            name.push_str(part);
            name_end = part_end;
        }
        let brace = skip_ws(s, name_end);
        if s.as_bytes().get(brace) != Some(&b'{') {
            search = start + 9;
            continue;
        }
        let Some(body_end) = matching(s, brace, b'{', b'}') else { break };
        out.push(NamespaceBlock {
            name,
            start,
            body_start: brace + 1,
            body_end,
            end: body_end + 1,
        });
        search = brace + 1; // allow nested discovery
    }
    out
}

/// Expand `namespace A::B {}` into `namespace A { namespace B {} }`.
pub fn expand_compound_namespaces(source: &str) -> String {
    let mut current = source.to_string();
    loop {
        let mut changed = false;
        for block in find_namespaces(&current) {
            let head = &current[block.start..block.body_start];
            if let Some(colons) = head.find("::") {
                let abs = block.start + colons;
                let mut next = String::with_capacity(current.len() + 16);
                next.push_str(&current[..abs]);
                next.push_str(" { namespace ");
                next.push_str(&current[abs + 2..block.body_end]);
                next.push_str("}}");
                next.push_str(&current[block.end..]);
                current = next;
                changed = true;
                break;
            }
        }
        if !changed { return current; }
    }
}

impl SourceProcessor {
    /// Collect struct/function/template symbols per namespace.
    pub fn parse_namespace_symbols(&mut self, source: &str) {
        let blocks = find_namespaces(source);
        // Global symbols first (chain empty), then each namespace body.
        self.collect_symbols(source, &[], 0);
        for block in &blocks {
            // Chain = enclosing namespaces + this one.
            let mut chain: Vec<String> = blocks.iter()
                .filter(|b| b.body_start <= block.start && block.end <= b.body_end
                        && b.start != block.start)
                .map(|b| b.name.clone())
                .collect();
            chain.push(block.name.clone());
            let body = &source[block.body_start..block.body_end];
            let line_offset = source[..block.body_start].matches('\n').count();
            self.collect_symbols(body, &chain, line_offset);
        }
    }
    pub fn parse_local_symbols(&mut self, source: &str) {
        self.parse_namespace_symbols(source);
    }

    fn collect_symbols(&mut self, body: &str, chain: &[String],
                       line_offset: usize) {
        let prefix = get_prefix(chain);
        // Structs and their members/methods.
        let mut search = 0;
        while let Some(rel) = find_word(&body[search..], "struct") {
            let pos = search + rel;
            let after = skip_ws(body, pos + 6);
            if let Some((name, name_end)) = read_ident(body, after) {
                let brace = skip_ws(body, name_end);
                if body.as_bytes().get(brace) == Some(&b'{') {
                    if let Some(close) = matching(body, brace, b'{', b'}') {
                        let inner = &body[brace + 1..close];
                        let members = parse_members(inner);
                        let line = line_offset
                            + body[..pos].matches('\n').count() + 1;
                        self.metadata.symbol_table.push(Symbol {
                            identifier: name.to_string(),
                            name_space: prefix.clone(),
                            definition_line: line,
                            is_struct: true,
                            members,
                            ..Default::default()
                        });
                        for (is_static, method) in parse_methods(inner) {
                            self.metadata.symbol_table.push(Symbol {
                                identifier: method,
                                name_space: format!("{prefix}{name}::"),
                                definition_line: line,
                                is_method: true,
                                is_static,
                                ..Default::default()
                            });
                        }
                        search = close + 1;
                        continue;
                    }
                }
            }
            search = pos + 6;
        }
        // Free functions: `type name(args) {` at any nesting of this body
        // but outside structs (approximation of the scope walk).
        for (name, line) in parse_functions(body) {
            if self.metadata.symbol_table.iter().any(|s| {
                s.identifier == name && s.name_space == prefix && !s.is_struct
            }) {
                continue;
            }
            self.metadata.symbol_table.push(Symbol {
                identifier: name,
                name_space: prefix.clone(),
                definition_line: line_offset + line,
                ..Default::default()
            });
        }
        // Templates.
        let mut search = 0;
        while let Some(rel) = find_word(&body[search..], "template") {
            let pos = search + rel;
            let after = skip_ws(body, pos + 8);
            if body.as_bytes().get(after) == Some(&b'<') {
                if body[after..].starts_with("<>") {
                    search = after + 2; // Specialization: skip.
                    continue;
                }
                if let Some(def) = parse_template_definition(
                    &body[pos..], false, chain, &self.filepath.clone()) {
                    self.metadata.template_definitions.push(def);
                }
            }
            search = pos + 8;
        }
    }

    /// Lower namespaces: prefix visible symbol uses, erase the blocks.
    /// Iterates deepest-first until no namespace remains.
    pub fn lower_namespaces(&mut self, source: &str) -> String {
        let expanded = expand_compound_namespaces(source);
        // Ordered, deduplicated symbol set (closest namespace resolves).
        let mut unique = HashSet::new();
        let mut symbols_set: BTreeSet<Symbol> = BTreeSet::new();
        for symbol in &self.metadata.symbol_table {
            if unique.insert(format!("{}{}", symbol.name_space, symbol.identifier)) {
                symbols_set.insert(symbol.clone());
            }
        }
        let mut current = expanded;
        loop {
            let blocks = find_namespaces(&current);
            // Deepest (innermost, no nested namespace) first.
            let Some(block) = blocks.iter().find(|b| {
                !blocks.iter().any(|other| {
                    other.start > b.body_start && other.end <= b.body_end
                })
            }) else { break };
            current = self.lower_namespace(&current, block, &symbols_set);
        }
        current
    }

    fn lower_namespace(&mut self, source: &str, block: &NamespaceBlock,
                       symbols: &BTreeSet<Symbol>) -> String {
        let body = &source[block.body_start..block.body_end];
        let ns_prefix = format!("{}::", block.name);
        let mut new_body = String::with_capacity(body.len());
        let mut rest = body;
        let mut line = source[..block.body_start].matches('\n').count() + 1;
        while !rest.is_empty() {
            let Some((word, wstart, wend)) = next_ident(rest) else {
                new_body.push_str(rest);
                break;
            };
            line += rest[..wstart].matches('\n').count();
            new_body.push_str(&rest[..wstart]);
            let after = &rest[wend..];
            let next_char = after.trim_start().chars().next().unwrap_or(' ');
            let prev_char = new_body.trim_end().chars().last().unwrap_or(' ');
            let is_use = prev_char != '.'
                && matches!(next_char, '<' | '{' | '&' | '(')
                    || (next_char.is_ascii_alphabetic() || next_char == '_');
            let mut prefixed = false;
            if is_use {
                for symbol in symbols {
                    if symbol.identifier != word { continue; }
                    // Visible inside this namespace?
                    let visible = symbol.name_space == ns_prefix
                        || symbol.name_space.starts_with(&ns_prefix);
                    if !visible && !symbol.name_space.is_empty() { continue; }
                    if (line as usize) < symbol.definition_line
                        && symbol.definition_line != 0
                        && symbol.name_space == ns_prefix {
                        continue;
                    }
                    // Ambiguity: same identifier in another visible
                    // namespace, unqualified use.
                    let ambiguous = symbols.iter().any(|other| {
                        other.identifier == word
                            && other.name_space != symbol.name_space
                            && !other.name_space.is_empty()
                            && other.name_space != ns_prefix
                    });
                    if ambiguous && prev_char != ':' {
                        self.report_error(
                            "Call to function is ambiguous. Specify namespace \
                             to remove ambiguity.");
                    }
                    new_body.push_str(&block.name);
                    new_body.push_str("::");
                    prefixed = true;
                    break;
                }
            }
            let _ = prefixed;
            new_body.push_str(word);
            rest = after;
        }
        // Pipeline declarations: `PipelineX name(...)` gets the prefix.
        let new_body = prefix_pipeline_decls(&new_body, &block.name);
        let mut out = String::with_capacity(source.len());
        out.push_str(&source[..block.start]);
        out.push_str(&new_body);
        out.push_str(&source[block.end..]);
        out
    }

    /// `A::B` -> `A_B`; leading `::B` (global) -> `B`. Attribute scopes
    /// are left alone in the original; text stand-in skips `[[...]]`.
    pub fn lower_scope_resolution_operators(&mut self, source: &str) -> String {
        let mut out = String::with_capacity(source.len());
        let bytes = source.as_bytes();
        let mut i = 0;
        while i < source.len() {
            if source[i..].starts_with("[[") {
                if let Some(end) = source[i..].find("]]") {
                    out.push_str(&source[i..i + end + 2]);
                    i += end + 2;
                    continue;
                }
            }
            if source[i..].starts_with("::") {
                let prev = out.trim_end().chars().last().unwrap_or(' ');
                let prev_is_word = prev.is_ascii_alphanumeric() || prev == '_';
                let prev_is_template = prev == '>'
                    && !out.ends_with("> ");
                if prev_is_word || prev_is_template {
                    out.push_str(NAMESPACE_SEPARATOR);
                }
                // else: global namespace reference, erased.
                i += 2;
                continue;
            }
            out.push(bytes[i] as char);
            i += 1;
        }
        out
    }
}

fn prefix_pipeline_decls(body: &str, ns_name: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    while let Some(pos) = find_word(rest, "Pipeline") {
        // `PipelineX name(` pattern.
        let after = &rest[pos..];
        let mut words = after.splitn(3, |c: char| c.is_whitespace());
        let _ty = words.next();
        if let Some(name) = words.next() {
            if after.contains('(') {
                out.push_str(&rest[..pos]);
                let ty_end = after.find(char::is_whitespace).unwrap_or(after.len());
                out.push_str(&after[..ty_end]);
                out.push(' ');
                out.push_str(ns_name);
                out.push_str(NAMESPACE_SEPARATOR);
                out.push_str(name);
                let consumed = ty_end + 1 + name.len();
                rest = &after[consumed..];
                continue;
            }
        }
        break;
    }
    out.push_str(rest);
    out
}

fn parse_members(inner: &str) -> Vec<(String, String)> {
    let mut members = Vec::new();
    for stmt in inner.split(';') {
        let words: Vec<&str> = stmt.split_whitespace()
            .filter(|w| !matches!(*w, "static" | "const"))
            .collect();
        if words.len() == 2 && !stmt.contains('(') {
            members.push((words[0].to_string(), words[1].to_string()));
        }
    }
    members
}
fn parse_methods(inner: &str) -> Vec<(bool, String)> {
    parse_functions(inner).into_iter()
        .map(|(name, _)| (inner.contains(&format!("static")) && {
            inner.find(&name).map_or(false, |p| {
                inner[..p].trim_end().ends_with("static")
                    || inner[..p].contains("static")
            })
        }, name))
        .collect()
}
fn parse_functions(body: &str) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    let bytes = body.as_bytes();
    let mut i = 0;
    while i < body.len() {
        let Some((word, wstart, wend)) = next_ident(&body[i..]) else { break };
        let abs_start = i + wstart;
        let abs_end = i + wend;
        let after = skip_ws(body, abs_end);
        if bytes.get(after) == Some(&b'(')
            && !matches!(word, "if" | "for" | "while" | "switch" | "return"
                        | "sizeof") {
            if let Some(close) = matching(body, after, b'(', b')') {
                let brace = skip_ws(body, close + 1);
                let brace = if body[brace..].starts_with("const") {
                    skip_ws(body, brace + 5)
                } else { brace };
                if bytes.get(brace) == Some(&b'{') {
                    // Definition: previous word is the return type.
                    let line = body[..abs_start].matches('\n').count() + 1;
                    out.push((word.to_string(), line));
                }
            }
        }
        i = abs_end;
    }
    out
}

fn next_ident(s: &str) -> Option<(&str, usize, usize)> {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && !(bytes[i].is_ascii_alphabetic() || bytes[i] == b'_') {
        i += 1;
    }
    if i >= bytes.len() { return None; }
    let start = i;
    while i < bytes.len() && is_ident(bytes[i]) { i += 1; }
    Some((&s[start..i], start, i))
}
fn read_ident(s: &str, i: usize) -> Option<(&str, usize)> {
    let bytes = s.as_bytes();
    if i >= s.len() || !(bytes[i].is_ascii_alphabetic() || bytes[i] == b'_') {
        return None;
    }
    let mut j = i + 1;
    while j < s.len() && is_ident(bytes[j]) { j += 1; }
    Some((&s[i..j], j))
}
fn matching(s: &str, open: usize, open_c: u8, close_c: u8) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut depth = 0i32;
    for i in open..bytes.len() {
        if bytes[i] == open_c { depth += 1; }
        if bytes[i] == close_c {
            depth -= 1;
            if depth == 0 { return Some(i); }
        }
    }
    None
}
fn skip_ws(s: &str, mut i: usize) -> usize {
    while i < s.len() && s.as_bytes()[i].is_ascii_whitespace() { i += 1; }
    i
}
fn is_ident(c: u8) -> bool { c.is_ascii_alphanumeric() || c == b'_' }
pub fn find_word(s: &str, word: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i + word.len() <= bytes.len() {
        if &s[i..i + word.len()] == word
            && (i == 0 || !is_ident(bytes[i - 1]))
            && (i + word.len() == bytes.len() || !is_ident(bytes[i + word.len()])) {
            return Some(i);
        }
        i += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lowers_namespaces() {
        let src = "namespace A::B {\nstruct S { float x; };\n\
                   float f() { return 1.0; }\nfloat g() { return f(); }\n}\n";
        let expanded = expand_compound_namespaces(src);
        assert!(expanded.contains("namespace A { namespace B"));
        let mut proc = SourceProcessor::default();
        proc.parse_local_symbols(&expanded);
        assert!(proc.metadata.symbol_table.iter()
            .any(|s| s.identifier == "S" && s.is_struct));
        let lowered = proc.lower_namespaces(src);
        assert!(!lowered.contains("namespace"), "{lowered}");
        let resolved = proc.lower_scope_resolution_operators(
            "A::B::f(); ::g();");
        assert_eq!(resolved, "A_B_f(); g();");
        assert_eq!(template_arguments_mangle("<float, 3>"), "TfloatT3");
    }
}
