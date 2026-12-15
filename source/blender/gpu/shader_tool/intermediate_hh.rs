//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/intermediate.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
//! Intermediate form: tokens + scopes over a mutable source string.
//! Mutations are recorded and applied in one pass, preserving style and
//! line numbers. Preprocessor directives parse as scopes, unexpanded.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/intermediate.hh";
pub const ORIGINAL_LINES: u32 = 473;
pub const STATUS: &str = "written-partial: full lexer/parser wiring (token/scope stand-ins)";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexRange { pub start: usize, pub size: usize }
impl IndexRange {
    pub fn new(start: usize, size: usize) -> Self { Self { start, size } }
    pub fn overlaps(&self, other: &Self) -> bool {
        self.start < other.start + other.size
            && other.start < self.start + self.size
    }
}

/// Token stand-in: byte range in the source plus kind code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Token {
    pub index: i32,
    pub start: usize,
    pub end: usize,        // exclusive, before trailing whitespace
    pub end_with_ws: usize,
    pub ty: u8,
}
impl Token {
    pub fn invalid() -> Self { Self { index: -1, ..Default::default() } }
    pub fn is_invalid(&self) -> bool { self.index < 0 || self.ty == 0 }
    pub fn str_index_start(&self) -> usize { self.start }
    pub fn str_index_last(&self) -> usize { self.end_with_ws - 1 }
    pub fn str_index_last_no_whitespace(&self) -> usize { self.end - 1 }
}

/// Scope stand-in: token range plus kind char.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scope {
    pub index: i32,
    pub ty: u8,
    pub front: Token,
    pub back: Token,
}
impl Scope {
    pub fn invalid() -> Self { Self { index: -1, ..Default::default() } }
    pub fn is_invalid(&self) -> bool { self.index < 0 }
}

#[derive(Clone, Debug)]
pub struct MutableString {
    pub str_: String,
    pub mutations: Vec<Mutation>,
    pub last_substitution_failure: String,
}

#[derive(Clone, Debug)]
pub struct Mutation {
    /// Range of the original string to replace.
    pub src_range: IndexRange,
    pub replacement: String,
}
impl Mutation {
    pub fn new(src_range: IndexRange, replacement: String) -> Self {
        Self { src_range, replacement }
    }
}
impl PartialEq for Mutation {
    fn eq(&self, other: &Self) -> bool {
        self.src_range.start == other.src_range.start
    }
}
impl Eq for Mutation {}
impl PartialOrd for Mutation {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Mutation {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.src_range.start.cmp(&other.src_range.start)
    }
}

impl MutableString {
    pub fn new(input: &str) -> Self {
        Self {
            str_: input.to_string(),
            mutations: Vec::new(),
            last_substitution_failure: String::new(),
        }
    }

    pub fn substr_range_inclusive(&self, start: usize, end: usize) -> String {
        self.str_[start..=end].to_string()
    }
    pub fn substr_range_inclusive_view(&self, start: usize, end: usize) -> &str {
        &self.str_[start..=end]
    }
    pub fn substr_tokens_inclusive(&self, start: Token, end: Token) -> String {
        self.substr_range_inclusive(start.str_index_start(), end.str_index_last())
    }

    pub fn report_failure(&self) -> bool {
        eprintln!("{}", self.last_substitution_failure);
        false
    }

    /// Replace `from..=to`; false (and recorded failure) on overlap.
    pub fn replace_try(&mut self, from: usize, to: usize, replacement: &str) -> bool {
        let range = IndexRange::new(from, to + 1 - from);
        for m in &self.mutations {
            if m.src_range.overlaps(&range) {
                self.last_substitution_failure = format!(
                    "Trying to substitute \n\"{}\"\nwith \n\"{replacement}\"\nbut it \
                     overlaps with substituting \n\"{}\"\nwith \n\"{}\"",
                    &self.str_[range.start..range.start + range.size],
                    &self.str_[m.src_range.start..m.src_range.start + m.src_range.size],
                    m.replacement);
                return false;
            }
        }
        self.mutations.push(Mutation::new(range, replacement.to_string()));
        true
    }
    pub fn replace_try_tokens(&mut self, from: Token, to: Token,
                              replacement: &str, keep_trailing_ws: bool) -> bool {
        let end = if keep_trailing_ws {
            to.str_index_last_no_whitespace()
        } else { to.str_index_last() };
        self.replace_try(from.str_index_start(), end, replacement)
    }
    pub fn replace(&mut self, from: usize, to: usize, replacement: &str) {
        let ok = self.replace_try(from, to, replacement);
        assert!(ok || self.report_failure());
    }
    pub fn replace_tokens(&mut self, from: Token, to: Token,
                          replacement: &str, keep_trailing_ws: bool) {
        let end = if keep_trailing_ws {
            to.str_index_last_no_whitespace()
        } else { to.str_index_last() };
        self.replace(from.str_index_start(), end, replacement);
    }
    pub fn replace_token(&mut self, tok: Token, replacement: &str,
                         keep_trailing_ws: bool) {
        self.replace_tokens(tok, tok, replacement, keep_trailing_ws);
    }
    pub fn replace_scope(&mut self, scope: Scope, replacement: &str,
                         keep_trailing_ws: bool) {
        self.replace_tokens(scope.front, scope.back, replacement, keep_trailing_ws);
    }

    /// Blank `from..=to` with whitespace, preserving line count and the
    /// indentation of the last line.
    pub fn erase_try(&mut self, from: usize, to: usize) -> bool {
        let content = &self.str_[from..=to];
        let lines = content.matches('\n').count();
        let spaces = match content.rfind('\n') {
            Some(pos) => content.len() - (pos + 1),
            None => content.len(),
        };
        let blank = "\n".repeat(lines) + &" ".repeat(spaces);
        self.replace_try(from, to, &blank)
    }
    pub fn erase(&mut self, from: usize, to: usize) {
        let ok = self.erase_try(from, to);
        assert!(ok || self.report_failure());
    }
    pub fn erase_try_tokens(&mut self, from: Token, to: Token) -> bool {
        if from.is_invalid() || to.is_invalid() { return true; }
        assert!(from.index <= to.index);
        self.erase_try(from.str_index_start(), to.str_index_last())
    }
    pub fn erase_tokens(&mut self, from: Token, to: Token) {
        let ok = self.erase_try_tokens(from, to);
        assert!(ok || self.report_failure());
    }
    pub fn erase_try_token(&mut self, tok: Token) -> bool {
        if tok.is_invalid() { return true; }
        self.erase_try_tokens(tok, tok)
    }
    pub fn erase_token(&mut self, tok: Token) {
        let ok = self.erase_try_token(tok);
        assert!(ok || self.report_failure());
    }
    pub fn erase_try_scope(&mut self, scope: Scope) -> bool {
        self.erase_try_tokens(scope.front, scope.back)
    }
    pub fn erase_scope(&mut self, scope: Scope) {
        let ok = self.erase_try_scope(scope);
        assert!(ok || self.report_failure());
    }

    /// Insert before byte `at`; `prepend` puts it first among mutations
    /// (so it wins ordering at the same position).
    pub fn insert_before(&mut self, at: usize, content: &str, prepend: bool) {
        let m = Mutation::new(IndexRange::new(at, 0), content.to_string());
        if prepend { self.mutations.insert(0, m); } else { self.mutations.push(m); }
    }
    pub fn insert_before_token(&mut self, at: Token, content: &str, prepend: bool) {
        self.insert_before(at.str_index_start(), content, prepend);
    }
    pub fn insert_after(&mut self, at: usize, content: &str) {
        self.mutations.push(Mutation::new(
            IndexRange::new(at + 1, 0), content.to_string()));
    }
    pub fn insert_after_token(&mut self, at: Token, content: &str) {
        self.insert_after(at.str_index_last(), content);
    }

    pub fn insert_line_number(&mut self, at: usize, line: i32, filename: &str) {
        let mut s = format!("\n#line {line}");
        if !filename.is_empty() {
            s += &format!(" \"{filename}\"");
        }
        self.insert_after(at, &(s + "\n"));
    }

    /// Insert a preprocessor directive after `at`, plus a `#line` to keep
    /// error reporting correct, restoring indentation.
    pub fn insert_directive(&mut self, at: Token, directive: &str, line: i32) {
        self.insert_after_token(at, &format!("\n{directive}\n"));
        self.insert_line_number(at.str_index_last(), line, "");
        let line_break = self.str_[..=at.str_index_last()].rfind('\n');
        let spaces = at.str_index_last() - line_break.unwrap_or(0);
        self.insert_after_token(at, &" ".repeat(spaces));
    }

    /// Apply pending mutations in one pass. Returns true if any applied.
    pub fn apply_mutations(&mut self, all_ordered: bool) -> bool {
        if self.mutations.is_empty() { return false; }
        if !all_ordered {
            self.mutations.sort(); // stable sort by start
        } else {
            debug_assert!(self.mutations.windows(2)
                .all(|w| w[0].src_range.start <= w[1].src_range.start));
        }
        let mut added_newline = false;
        if !self.str_.ends_with('\n') {
            self.str_.push('\n');
            added_newline = true;
        }
        let mut result = String::with_capacity(self.str_.len());
        let mut offset = 0usize;
        for m in &self.mutations {
            let start = m.src_range.start;
            let end = start + m.src_range.size;
            result.push_str(&self.str_[offset..start]);
            result.push_str(&m.replacement);
            offset = end;
        }
        result.push_str(&self.str_[offset..]);
        self.str_ = result;
        self.mutations.clear();
        if added_newline { self.str_.pop(); }
        true
    }

    pub fn str(&self) -> &str { &self.str_ }

    /// For testing.
    pub fn serialize_mutations(&self) -> String {
        let mut out = String::new();
        for m in &self.mutations {
            out += &format!(
                "Replace {} - {} \"{}\" by \"{}\"\n",
                m.src_range.start, m.src_range.size,
                &self.str_[m.src_range.start..m.src_range.start + m.src_range.size],
                m.replacement);
        }
        out
    }
}

/// Format a vector like the original's stream operator: `[1,2,3]`.
pub fn format_int_vector(v: &[i32]) -> String {
    if v.is_empty() { return String::new(); }
    let mut out = String::from("[");
    for val in v { out += &format!("{val},"); }
    out.pop();
    out += "]";
    out
}

#[derive(Clone, Debug, Default)]
pub struct ParserException;
impl std::fmt::Display for ParserException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "parser exception")
    }
}
impl std::error::Error for ParserException {}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    Unknown = 0, Cpp, Msl, Glsl, Bsl, Info,
    #[default]
    BlenderGlsl,
    Il,
}

/// Intermediate form: mutable string plus token/scope stand-ins and the
/// parse/apply cycle. Lexing/parsing proper live in lexit/grammar mirrors.
pub struct IntermediateForm {
    pub text: MutableString,
    pub language: Language,
    pub tokens: Vec<Token>,
    pub scope_types: Vec<u8>,
    pub error: Option<String>,
}
impl IntermediateForm {
    pub fn new(input: &str) -> Result<Self, ParserException> {
        let mut form = Self {
            text: MutableString::new(input),
            language: Language::BlenderGlsl,
            tokens: Vec::new(),
            scope_types: Vec::new(),
            error: None,
        };
        form.parse()?;
        Ok(form)
    }
    pub fn set_str(&mut self, input: &str) -> Result<(), ParserException> {
        self.text.str_ = input.to_string();
        self.parse()
    }
    pub fn parse(&mut self) -> Result<(), ParserException> {
        // Stand-in tokenization: whitespace-separated runs.
        self.tokens.clear();
        let bytes = self.text.str_.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            while i < bytes.len() && bytes[i].is_ascii_whitespace() { i += 1; }
            if i >= bytes.len() { break; }
            let start = i;
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() { i += 1; }
            let end = i;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() { i += 1; }
            self.tokens.push(Token {
                index: self.tokens.len() as i32,
                start, end, end_with_ws: i,
                ty: bytes[start],
            });
        }
        if self.scope_types.is_empty() {
            self.scope_types.push(b'G');
        }
        if self.error.is_some() {
            return Err(ParserException);
        }
        Ok(())
    }
    /// Root (global) scope.
    pub fn root(&self) -> Scope {
        if self.scope_types.is_empty() || self.tokens.is_empty() {
            return Scope::invalid();
        }
        Scope {
            index: 0,
            ty: self.scope_types[0],
            front: self.tokens[0],
            back: *self.tokens.last().unwrap(),
        }
    }
    pub fn only_apply_mutations(&mut self, all_ordered: bool) -> bool {
        self.text.apply_mutations(all_ordered)
    }
    pub fn apply_mutations(&mut self, all_ordered: bool) -> bool {
        let applied = self.only_apply_mutations(all_ordered);
        if applied {
            let _ = self.parse();
        }
        applied
    }
    pub fn result_get(&mut self, all_ordered: bool) -> &str {
        self.only_apply_mutations(all_ordered);
        self.text.str()
    }
    pub fn debug_print(&self) -> String {
        format!("Input: \n{} \nEnd of Input\nScope Types: \"{}\"\n",
                self.text.str_,
                self.scope_types.iter().map(|b| *b as char).collect::<String>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mutations_apply() {
        let mut ms = MutableString::new("int a = 0;\n");
        assert!(ms.replace_try(4, 4, "b"));
        assert!(!ms.replace_try(4, 5, "x")); // overlaps
        ms.insert_after(9, " // done");
        assert!(ms.apply_mutations(false));
        assert_eq!(ms.str(), "int b = 0; // done\n");
        let mut ms = MutableString::new("a\nbb\nccc");
        ms.erase(2, 3);
        assert!(ms.apply_mutations(false));
        assert_eq!(ms.str(), "a\n  \nccc");
        assert_eq!(format_int_vector(&[1, 2]), "[1,2]");
        let mut form = IntermediateForm::new("int a;").unwrap();
        assert_eq!(form.root().ty, b'G');
        assert_eq!(form.result_get(false), "int a;");
    }
}
