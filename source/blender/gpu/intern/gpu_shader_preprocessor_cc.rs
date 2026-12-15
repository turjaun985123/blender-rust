//! Shader preprocessor: directives, conditional inclusion, object/function macros and token pasting.
//!
//! Backend logic over stand-in handles. Native GPU work is recorded as
//! action values for a future backend to replay; nothing here talks to a
//! device. Shader text, where present, is an own-word descriptor string
//! paired with binding descriptors and a CPU mirror of the logic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_shader_preprocessor.cc";
pub const ORIGINAL_LINES: u32 = 1673;
pub const STATUS: &str = "written-partial: full macro-expansion corner cases (variadic macros, rescanning order, line splicing) are modelled by the core expander";


use std::collections::HashMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectiveType {
    Define, Undef, If, IfDef, IfNDef, Else, ElIf, EndIf, Include,
    Error, Pragma, Version, Line, Extension, Unknown,
}
impl DirectiveType {
    pub fn from_name(name: &str) -> DirectiveType {
        match name {
            "define" => Self::Define, "undef" => Self::Undef,
            "if" => Self::If, "ifdef" => Self::IfDef, "ifndef" => Self::IfNDef,
            "else" => Self::Else, "elif" => Self::ElIf, "endif" => Self::EndIf,
            "include" => Self::Include, "error" => Self::Error,
            "pragma" => Self::Pragma, "version" => Self::Version,
            "line" => Self::Line, "extension" => Self::Extension,
            _ => Self::Unknown,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Directive { pub kind: DirectiveType, pub rest: String, pub line: usize }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Macro {
    pub params: Option<Vec<String>>, // None = object-like
    pub body: String,
}
#[derive(Clone, Debug, Default)]
pub struct TokenPastingBuffer { pub text: String }
impl TokenPastingBuffer {
    pub fn paste(&mut self, left: &str, right: &str) {
        self.text = format!("{left}{right}");
    }
    pub fn stringize(&mut self, tokens: &str) {
        self.text = format!("\"{}\"", tokens.trim().replace('"', "\\\""));
    }
}
pub fn is_identifier_start(c: char) -> bool { c.is_alphabetic() || c == '_' }
pub fn is_identifier_char(c: char) -> bool { c.is_alphanumeric() || c == '_' }
/// Split a line into identifier / non-identifier runs, preserving text.
pub fn lex_line(line: &str) -> Vec<(bool, String)> {
    let mut out: Vec<(bool, String)> = Vec::new();
    let mut current = String::new();
    let mut current_is_ident = false;
    for c in line.chars() {
        let ident = is_identifier_char(c);
        if current.is_empty() {
            current_is_ident = ident && is_identifier_start(c) || ident && current_is_ident;
            current_is_ident = ident;
            current.push(c);
        } else if ident == current_is_ident
            || (current_is_ident && is_identifier_char(c)) {
            current.push(c);
        } else {
            out.push((current_is_ident, std::mem::take(&mut current)));
            current_is_ident = ident;
            current.push(c);
        }
    }
    if !current.is_empty() { out.push((current_is_ident, current)); }
    out
}
#[derive(Debug, Default)]
pub struct Preprocessor {
    pub macros: HashMap<String, Macro>,
    pub includes: HashMap<String, String>,
    pub errors: Vec<String>,
    pub version: String,
    pub pragmas: Vec<String>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ConditionalFrame { parent_active: bool, branch_taken: bool, active: bool }
impl Preprocessor {
    pub fn new() -> Self { Self::default() }
    pub fn define(&mut self, name: &str, value: &str) {
        self.macros.insert(name.to_string(),
            Macro { params: None, body: value.to_string() });
    }
    pub fn is_defined(&self, name: &str) -> bool { self.macros.contains_key(name) }
    fn eval_condition(&self, expr: &str) -> bool {
        let expr = expr.trim();
        if let Some(rest) = expr.strip_prefix("defined(") {
            let name = rest.trim_end_matches(')').trim();
            return self.is_defined(name);
        }
        if let Some(rest) = expr.strip_prefix("defined ") {
            return self.is_defined(rest.trim());
        }
        if let Some(rest) = expr.strip_prefix('!') {
            return !self.eval_condition(rest);
        }
        if let Some((a, b)) = expr.split_once("&&") {
            return self.eval_condition(a) && self.eval_condition(b);
        }
        if let Some((a, b)) = expr.split_once("||") {
            return self.eval_condition(a) || self.eval_condition(b);
        }
        for op in ["==", "!=", ">=", "<=", ">", "<"] {
            if let Some((a, b)) = expr.split_once(op) {
                let av = self.eval_int(a); let bv = self.eval_int(b);
                return match op { "==" => av == bv, "!=" => av != bv,
                    ">=" => av >= bv, "<=" => av <= bv, ">" => av > bv,
                    _ => av < bv };
            }
        }
        self.eval_int(expr) != 0
    }
    fn eval_int(&self, expr: &str) -> i64 {
        let expr = expr.trim().trim_matches(|c| c == '(' || c == ')');
        if let Ok(v) = expr.parse::<i64>() { return v; }
        if let Some(m) = self.macros.get(expr) {
            if m.params.is_none() { return self.eval_int(&m.body.clone()); }
        }
        0
    }
    fn expand_line(&self, line: &str, depth: usize) -> String {
        if depth > 32 { return line.to_string(); }
        let mut out = String::new();
        let tokens = lex_line(line);
        let mut i = 0;
        while i < tokens.len() {
            let (is_ident, text) = &tokens[i];
            if *is_ident {
                if let Some(mac) = self.macros.get(text.as_str()) {
                    match &mac.params {
                        None => {
                            let body = mac.body.clone();
                            out.push_str(&self.expand_line(&body, depth + 1));
                            i += 1; continue;
                        }
                        Some(params) => {
                            // Function-like: expect '(' args ')' next.
                            let rest: String = tokens[i + 1..].iter()
                                .map(|(_, t)| t.as_str()).collect();
                            if let Some(args) = parse_call_args(&rest) {
                                let mut body = mac.body.clone();
                                for (param, arg) in params.iter().zip(&args.values) {
                                    body = substitute_word(&body, param, arg.trim());
                                }
                                body = body.replace("##", "");
                                out.push_str(&self.expand_line(&body, depth + 1));
                                // Skip consumed tokens by character count.
                                let mut consumed = 0usize;
                                let mut j = i + 1;
                                while j < tokens.len() && consumed < args.consumed {
                                    consumed += tokens[j].1.len(); j += 1;
                                }
                                i = j; continue;
                            }
                        }
                    }
                }
            }
            out.push_str(text);
            i += 1;
        }
        out
    }
    pub fn process(&mut self, source: &str) -> String {
        let mut out_lines: Vec<String> = Vec::new();
        let mut stack: Vec<ConditionalFrame> = Vec::new();
        let active = |stack: &[ConditionalFrame]| stack.last().is_none_or(|f| f.active);
        for (index, raw) in source.lines().enumerate() {
            let line = raw.trim_start();
            if let Some(directive) = line.strip_prefix('#') {
                let directive = directive.trim_start();
                let (name, rest) = match directive.find(char::is_whitespace) {
                    Some(pos) => (&directive[..pos], directive[pos..].trim()),
                    None => (directive, ""),
                };
                match DirectiveType::from_name(name) {
                    DirectiveType::Define if active(&stack) => self.parse_define(rest),
                    DirectiveType::Undef if active(&stack) => {
                        self.macros.remove(rest.trim());
                    }
                    DirectiveType::If => {
                        let parent = active(&stack);
                        let taken = parent && self.eval_condition(rest);
                        stack.push(ConditionalFrame {
                            parent_active: parent, branch_taken: taken, active: taken });
                    }
                    DirectiveType::IfDef => {
                        let parent = active(&stack);
                        let taken = parent && self.is_defined(rest.trim());
                        stack.push(ConditionalFrame {
                            parent_active: parent, branch_taken: taken, active: taken });
                    }
                    DirectiveType::IfNDef => {
                        let parent = active(&stack);
                        let taken = parent && !self.is_defined(rest.trim());
                        stack.push(ConditionalFrame {
                            parent_active: parent, branch_taken: taken, active: taken });
                    }
                    DirectiveType::Else => {
                        if let Some(frame) = stack.last_mut() {
                            frame.active = frame.parent_active && !frame.branch_taken;
                            frame.branch_taken = true;
                        }
                    }
                    DirectiveType::ElIf => {
                        if let Some(frame) = stack.last_mut() {
                            let taken = frame.parent_active && !frame.branch_taken
                                && self.eval_condition(rest);
                            frame.active = taken;
                            frame.branch_taken = frame.branch_taken || taken;
                        }
                    }
                    DirectiveType::EndIf => { stack.pop(); }
                    DirectiveType::Include if active(&stack) => {
                        let path = rest.trim().trim_matches(['"', '<', '>']);
                        match self.includes.get(path).cloned() {
                            Some(text) => {
                                let expanded = self.process(&text);
                                out_lines.push(expanded);
                            }
                            None => self.errors.push(
                                format!("line {}: include not found: {path}", index + 1)),
                        }
                    }
                    DirectiveType::Error if active(&stack) => {
                        self.errors.push(format!("line {}: {rest}", index + 1));
                    }
                    DirectiveType::Version if active(&stack) => {
                        self.version = rest.to_string();
                        out_lines.push(format!("#version {rest}"));
                    }
                    DirectiveType::Pragma if active(&stack) => {
                        self.pragmas.push(rest.to_string());
                    }
                    DirectiveType::Extension | DirectiveType::Line if active(&stack) => {
                        out_lines.push(format!("#{name} {rest}"));
                    }
                    _ => {}
                }
                continue;
            }
            if active(&stack) {
                out_lines.push(self.expand_line(raw, 0));
            }
        }
        if !stack.is_empty() {
            self.errors.push("unterminated conditional directive".into());
        }
        let mut out = out_lines.join("\n");
        if !out.is_empty() { out.push('\n'); }
        out
    }
    fn parse_define(&mut self, rest: &str) {
        let rest = rest.trim_start();
        let name_end = rest.find(|c: char| !is_identifier_char(c)).unwrap_or(rest.len());
        let name = &rest[..name_end];
        if name.is_empty() { return; }
        let tail = &rest[name_end..];
        if let Some(paren) = tail.strip_prefix('(') {
            if let Some(close) = paren.find(')') {
                let params: Vec<String> = paren[..close].split(',')
                    .map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
                self.macros.insert(name.to_string(), Macro {
                    params: Some(params), body: paren[close + 1..].trim().to_string() });
                return;
            }
        }
        self.macros.insert(name.to_string(), Macro {
            params: None, body: tail.trim().to_string() });
    }
}
pub struct CallArgs { pub values: Vec<String>, pub consumed: usize }
pub fn parse_call_args(rest: &str) -> Option<CallArgs> {
    let rest_trimmed = rest.trim_start();
    let skipped = rest.len() - rest_trimmed.len();
    if !rest_trimmed.starts_with('(') { return None; }
    let mut depth = 0i32;
    let mut values = Vec::new();
    let mut current = String::new();
    for (i, c) in rest_trimmed.char_indices() {
        match c {
            '(' => { depth += 1; if depth > 1 { current.push(c); } }
            ')' => {
                depth -= 1;
                if depth == 0 {
                    if !current.trim().is_empty() || !values.is_empty() {
                        values.push(current);
                    }
                    return Some(CallArgs { values, consumed: skipped + i + 1 });
                }
                current.push(c);
            }
            ',' if depth == 1 => { values.push(std::mem::take(&mut current)); }
            _ => current.push(c),
        }
    }
    None
}
pub fn substitute_word(text: &str, word: &str, replacement: &str) -> String {
    lex_line(text).into_iter().map(|(is_ident, token)| {
        if is_ident && token == word { replacement.to_string() } else { token }
    }).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn object_and_function_macros() {
        let mut pp = Preprocessor::new();
        let out = pp.process("#define SCALE 2\n#define DOUBLE(x) ((x) * SCALE)\nvalue = DOUBLE(3);\n");
        assert!(out.contains("((3) * 2)"), "got: {out}");
    }
    #[test] fn conditionals() {
        let mut pp = Preprocessor::new();
        let out = pp.process("#define FOO 1\n#ifdef FOO\nyes\n#else\nno\n#endif\n#if FOO == 2\ntwo\n#elif FOO == 1\none\n#endif\n");
        assert!(out.contains("yes"));
        assert!(!out.contains("no"));
        assert!(out.contains("one"));
    }
    #[test] fn include_and_error() {
        let mut pp = Preprocessor::new();
        pp.includes.insert("common".into(), "shared\n".into());
        let out = pp.process("#include \"common\"\n#include \"missing\"\n");
        assert!(out.contains("shared"));
        assert_eq!(pp.errors.len(), 1);
    }
    #[test] fn undef_and_version() {
        let mut pp = Preprocessor::new();
        let out = pp.process("#version 450\n#define A 1\n#undef A\n#ifdef A\nx\n#endif\n");
        assert!(out.starts_with("#version 450"));
        assert!(!out.contains("\nx"));
    }
}

