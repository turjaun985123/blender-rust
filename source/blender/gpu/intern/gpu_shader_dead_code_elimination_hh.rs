//! Pruning stream that drops shader functions unreachable from the entry point while streaming source through.
//!
//! Backend logic over stand-in handles. Native GPU work is recorded as
//! action values for a future backend to replay; nothing here talks to a
//! device. Shader text, where present, is an own-word descriptor string
//! paired with binding descriptors and a CPU mirror of the logic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_shader_dead_code_elimination.hh";
pub const ORIGINAL_LINES: u32 = 430;
pub const STATUS: &str = "written-partial: the full tokeniser and its builtin-atom table are modelled by a word tokeniser and named builtin set";


use std::collections::{HashMap, HashSet};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenType { Word, Number, Punctuation, NewLine, Comment, Invalid }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token { pub text: String, pub ty: TokenType }
impl Token {
    pub fn invalid() -> Self { Self { text: String::new(), ty: TokenType::Invalid } }
    pub fn is_word(&self, word: &str) -> bool { self.ty == TokenType::Word && self.text == word }
}
/// Small history ring: index 0 is the most recently pushed token.
#[derive(Debug)]
pub struct TokenHistoryBuffer { buffer: [Token; 2], head: usize }
impl TokenHistoryBuffer {
    pub fn new(invalid: Token) -> Self {
        Self { buffer: [invalid.clone(), invalid], head: 0 }
    }
    pub fn push(&mut self, tok: Token) {
        self.buffer[self.head] = tok;
        self.head = (self.head + 1) % self.buffer.len();
    }
    pub fn get(&self, index: usize) -> &Token {
        let n = self.buffer.len();
        &self.buffer[(self.head + n - index - 1) % n]
    }
}
#[derive(Clone, Debug, Default)]
pub struct FunctionDeclaration {
    pub name: String, pub start: usize, pub end: usize, pub calls: Vec<String>,
}
#[derive(Debug, Default)]
pub struct FunctionGraph {
    pub functions: HashMap<String, FunctionDeclaration>,
    pub order: Vec<String>,
}
impl FunctionGraph {
    pub fn register(&mut self, decl: FunctionDeclaration) {
        if !self.functions.contains_key(&decl.name) {
            self.order.push(decl.name.clone());
        }
        self.functions.insert(decl.name.clone(), decl);
    }
    /// Functions reachable from the roots, following call edges.
    pub fn reachable(&self, roots: &[&str]) -> HashSet<String> {
        let mut seen: HashSet<String> = HashSet::new();
        let mut stack: Vec<String> = roots.iter().map(|s| s.to_string()).collect();
        while let Some(name) = stack.pop() {
            if !seen.insert(name.clone()) { continue; }
            if let Some(f) = self.functions.get(&name) {
                stack.extend(f.calls.iter().cloned());
            }
        }
        seen
    }
    pub fn dead_functions(&self, roots: &[&str]) -> Vec<String> {
        let live = self.reachable(roots);
        self.order.iter().filter(|n| !live.contains(*n)).cloned().collect()
    }
}
pub fn tokenize(source: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let chars: Vec<char> = source.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\n' { out.push(Token { text: "\n".into(), ty: TokenType::NewLine }); i += 1; }
        else if c.is_whitespace() { i += 1; }
        else if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') { i += 1; }
            out.push(Token { text: chars[start..i].iter().collect(), ty: TokenType::Word });
        } else if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '.') { i += 1; }
            out.push(Token { text: chars[start..i].iter().collect(), ty: TokenType::Number });
        } else {
            out.push(Token { text: c.to_string(), ty: TokenType::Punctuation }); i += 1;
        }
    }
    out
}
const KEYWORDS: &[&str] = &["if", "else", "for", "while", "return", "struct",
    "void", "float", "int", "uint", "bool", "vec2", "vec3", "vec4", "mat3", "mat4"];
/// Scan tokens for top-level function definitions and the calls inside them.
/// A definition looks like: type name '(' ... ')' '{' body '}'.
pub fn build_function_graph(tokens: &[Token]) -> FunctionGraph {
    let mut graph = FunctionGraph::default();
    let mut i = 0;
    while i + 2 < tokens.len() {
        let is_def = tokens[i].ty == TokenType::Word
            && tokens[i + 1].ty == TokenType::Word
            && !KEYWORDS.contains(&tokens[i + 1].text.as_str())
            && tokens[i + 2].text == "(";
        if !is_def { i += 1; continue; }
        let name = tokens[i + 1].text.clone();
        // Find opening brace of the body; a ';' first means a declaration.
        let mut j = i + 2;
        let mut depth = 0i32;
        let mut body_start = None;
        while j < tokens.len() {
            match tokens[j].text.as_str() {
                "(" => depth += 1,
                ")" => depth -= 1,
                "{" if depth == 0 => { body_start = Some(j); break; }
                ";" if depth == 0 => break,
                _ => {}
            }
            j += 1;
        }
        let Some(start) = body_start else { i += 1; continue; };
        let mut depth = 0i32;
        let mut k = start;
        let mut calls = Vec::new();
        while k < tokens.len() {
            match tokens[k].text.as_str() {
                "{" => depth += 1,
                "}" => { depth -= 1; if depth == 0 { break; } }
                _ => {}
            }
            if tokens[k].ty == TokenType::Word
                && !KEYWORDS.contains(&tokens[k].text.as_str())
                && tokens.get(k + 1).is_some_and(|t| t.text == "(")
                && tokens[k].text != name {
                calls.push(tokens[k].text.clone());
            }
            k += 1;
        }
        graph.register(FunctionDeclaration { name, start: i, end: k, calls });
        i = k + 1;
    }
    graph
}
/// Streaming sink: chunks append, merging with the previous chunk, and
/// parsing can be disabled so source passes through untouched.
#[derive(Debug)]
pub struct PruningStream {
    pub chunks: Vec<String>, pub total_length: usize,
    enabled: bool, pub history: TokenHistoryBuffer,
    pub builtins: HashSet<String>,
}
impl PruningStream {
    pub fn new(builtin_names: &[&str]) -> Self {
        Self { chunks: Vec::new(), total_length: 0, enabled: true,
            history: TokenHistoryBuffer::new(Token::invalid()),
            builtins: builtin_names.iter().map(|s| s.to_string()).collect() }
    }
    pub fn set_enabled_parsing(&mut self, value: bool) { self.enabled = value; }
    pub fn is_enabled(&self) -> bool { self.enabled }
    pub fn push_str(&mut self, text: &str) {
        if text.is_empty() { return; }
        self.total_length += text.len();
        self.chunks.push(text.to_string());
    }
    pub fn output(&self) -> String { self.chunks.concat() }
    /// Prune functions unreachable from `roots` (entry points are always
    /// kept, as are builtins). Returns the pruned source descriptor text.
    pub fn prune(&mut self, source: &str, roots: &[&str]) -> String {
        if !self.enabled { self.push_str(source); return self.output(); }
        let tokens = tokenize(source);
        for tok in &tokens { self.history.push(tok.clone()); }
        let graph = build_function_graph(&tokens);
        let mut keep = graph.reachable(roots);
        keep.extend(self.builtins.iter().cloned());
        let dead: Vec<&FunctionDeclaration> = graph.order.iter()
            .filter(|n| !keep.contains(*n))
            .filter_map(|n| graph.functions.get(n)).collect();
        if dead.is_empty() { self.push_str(source); return self.output(); }
        let mut kept = String::new();
        let mut cursor = 0;
        let mut ranges: Vec<(usize, usize)> = dead.iter().map(|f| (f.start, f.end)).collect();
        ranges.sort();
        for (start, end) in ranges {
            for tok in &tokens[cursor..start] { kept.push_str(&tok.text); kept.push(' '); }
            cursor = end + 1;
        }
        for tok in &tokens[cursor.min(tokens.len())..] {
            kept.push_str(&tok.text); kept.push(' ');
        }
        self.push_str(&kept);
        self.output()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const SRC: &str = "float helper(float x) { return x; } \
        float unused(float x) { return x * 2.0; } \
        void main() { float y = helper(1.0); }";
    #[test] fn graph_and_dead() {
        let graph = build_function_graph(&tokenize(SRC));
        assert_eq!(graph.dead_functions(&["main"]), vec!["unused".to_string()]);
    }
    #[test] fn prune_removes_dead() {
        let mut stream = PruningStream::new(&[]);
        let out = stream.prune(SRC, &["main"]);
        assert!(out.contains("helper"));
        assert!(!out.contains("unused"));
    }
    #[test] fn disabled_passes_through() {
        let mut stream = PruningStream::new(&[]);
        stream.set_enabled_parsing(false);
        assert_eq!(stream.prune(SRC, &["main"]), SRC);
    }
    #[test] fn history_ring() {
        let mut h = TokenHistoryBuffer::new(Token::invalid());
        h.push(Token { text: "a".into(), ty: TokenType::Word });
        h.push(Token { text: "b".into(), ty: TokenType::Word });
        assert_eq!(h.get(0).text, "b");
        assert_eq!(h.get(1).text, "a");
    }
}

