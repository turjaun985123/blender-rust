//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/grammar.cc`.
//! Self-contained; not module-wired. Written, not run (write-only program).
//! Lenient recursive-descent scope parser for MSL/GLSL/BSL and the
//! macro-heavy intermediate language: scopes are token ranges with
//! semantic types, not a strict AST.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/grammar.cc";
pub const ORIGINAL_LINES: u32 = 1187;
pub const STATUS: &str = "written-partial: AST node wiring (scope tree only)";

pub mod tok {
    pub const INVALID: u8 = 0;
    pub const WORD: u8 = b'A'; pub const NUMBER: u8 = b'1';
    pub const STRING: u8 = b'"'; pub const HASH: u8 = b'#';
    pub const NAMESPACE: u8 = b'n'; pub const CLASS: u8 = b'S';
    pub const STRUCT: u8 = b's'; pub const UNION: u8 = b'o';
    pub const ENUM: u8 = b'M'; pub const TEMPLATE: u8 = b't';
    pub const TEMPLATE_OPEN: u8 = b'Y'; pub const TEMPLATE_CLOSE: u8 = b'z';
    pub const USING: u8 = b'u'; pub const ASSIGN: u8 = b'=';
    pub const CONST: u8 = b'c'; pub const CONSTEXPR: u8 = b'C';
    pub const INLINE: u8 = b'l'; pub const STATIC: u8 = b'm';
    pub const TYPENAME: u8 = b'B'; pub const THIS: u8 = b'T';
    pub const PRIVATE: u8 = b'v'; pub const PROTECTED: u8 = b'x';
    pub const PUBLIC: u8 = b'V'; pub const DELETE: u8 = b'X';
    pub const DEFAULT: u8 = b'y'; pub const FOR: u8 = b'f';
    pub const WHILE: u8 = b'F'; pub const DO: u8 = b'd';
    pub const SWITCH: u8 = b'h'; pub const CASE: u8 = b'H';
    pub const IF: u8 = b'i'; pub const ELSE: u8 = b'I';
    pub const BREAK: u8 = b'b'; pub const CONTINUE: u8 = b'O';
    pub const RETURN: u8 = b'r';
}
pub mod scope {
    pub const GLOBAL: u8 = b'G'; pub const NAMESPACE: u8 = b'N';
    pub const STRUCT: u8 = b'S'; pub const FUNCTION: u8 = b'F';
    pub const LOOP_ARGS: u8 = b'l'; pub const LOOP_BODY: u8 = b'p';
    pub const SWITCH_ARG: u8 = b'w'; pub const SWITCH_BODY: u8 = b'W';
    pub const FUNCTION_ARGS: u8 = b'f'; pub const FUNCTION_CALL: u8 = b'c';
    pub const TEMPLATE: u8 = b'T'; pub const TEMPLATE_ARG: u8 = b't';
    pub const SUBSCRIPT: u8 = b'A'; pub const PREPROCESSOR: u8 = b'P';
    pub const ASSIGNMENT: u8 = b'a'; pub const ATTRIBUTES: u8 = b'B';
    pub const ATTRIBUTE: u8 = b'b'; pub const LOCAL: u8 = b'L';
    pub const FUNCTION_ARG: u8 = b'g'; pub const FUNCTION_PARAM: u8 = b'm';
    pub const LOOP_ARG: u8 = b'r';
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Token {
    pub ty: u8,
    pub text: String,
    pub followed_by_ws: bool,
}
impl Token {
    pub fn new(ty: u8, text: impl Into<String>) -> Self {
        Self { ty, text: text.into(), followed_by_ws: false }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScopeLinks {
    pub parent: i32,
    pub child_first: i32,
    pub child_last: i32,
    pub prev: i32,
    pub next: i32,
}
impl ScopeLinks {
    fn new() -> Self {
        Self { parent: -1, child_first: -1, child_last: -1, prev: -1, next: -1 }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ParserBase {
    pub tokens: Vec<Token>,
    pub scope_types: Vec<u8>,
    /// (start token, size in tokens)
    pub scope_ranges: Vec<(usize, usize)>,
    pub scope_links: Vec<ScopeLinks>,
}
impl ParserBase {
    pub fn size(&self) -> usize { self.tokens.len() }
    pub fn scope_types_str(&self) -> String {
        self.scope_types.iter().map(|b| *b as char).collect()
    }
}

fn is_expression_token(ty: u8) -> bool {
    matches!(ty, b'&' | b'~' | b':' | b'D' | b'/' | b'.' | b'E' | b'G'
        | b'>' | b'P' | b'L' | b'a' | b'g' | b'<' | b'-' | b'%' | b'*'
        | b'!' | b'e' | b'|' | b'+' | b'?' | b'W' | b'w' | b'0' | b'2'
        | b'3' | b'4' | b'5' | b'6' | b'^')
}

pub struct ScopeParser<'a> {
    pub curr: usize,
    pub parser: &'a mut ParserBase,
    pub curr_node: i32,
    pub error: Option<String>,
}
impl<'a> ScopeParser<'a> {
    pub fn new(parser: &'a mut ParserBase) -> Self {
        Self { curr: 0, parser, curr_node: -1, error: None }
    }
    fn peek(&self) -> u8 {
        self.parser.tokens.get(self.curr).map_or(tok::INVALID, |t| t.ty)
    }
    fn peek_at(&self, offset: usize) -> u8 {
        self.parser.tokens.get(self.curr + offset)
            .map_or(tok::INVALID, |t| t.ty)
    }
    fn prev_ty(&self) -> u8 {
        if self.curr == 0 { tok::INVALID }
        else { self.parser.tokens[self.curr - 1].ty }
    }
    fn curr_text(&self) -> &str {
        self.parser.tokens.get(self.curr).map_or("", |t| t.text.as_str())
    }
    fn next(&mut self) -> usize {
        if self.curr < self.parser.tokens.len() { self.curr += 1; }
        self.curr
    }
    fn error(&mut self, msg: String) {
        if self.error.is_none() { self.error = Some(msg); }
        self.curr = self.parser.tokens.len();
    }
    fn unexpected(&mut self) {
        let ty = self.peek();
        self.error(format!("Unexpected token \"{}\"", ty as char));
    }
    fn match_tok(&mut self, expected: u8) {
        if self.peek() != expected {
            self.error(format!(
                "Syntax Error: Expected token \"{}\" but got \"{}\"",
                expected as char, self.peek() as char));
            return;
        }
        self.next();
    }
    fn match_any(&mut self, expected: &[u8]) {
        if !expected.contains(&self.peek()) {
            self.error(format!(
                "Syntax Error: Expected token \"{}\" but got \"{}\"",
                expected[0] as char, self.peek() as char));
            return;
        }
        self.next();
    }
    fn match_if(&mut self, expected: u8) -> bool {
        if self.peek() == expected {
            self.next();
            true
        } else { false }
    }

    fn open_scope(&mut self, tok_index: usize, ty: u8) {
        let index = self.parser.scope_types.len();
        self.parser.scope_types.push(ty);
        self.parser.scope_ranges.push((tok_index, 1));
        let mut links = ScopeLinks::new();
        links.parent = self.curr_node;
        if links.parent != -1 {
            let parent = &mut self.parser.scope_links[links.parent as usize];
            if parent.child_first == -1 {
                parent.child_first = index as i32;
            }
            links.prev = parent.child_last;
            parent.child_last = index as i32;
        }
        if links.prev != -1 {
            self.parser.scope_links[links.prev as usize].next = index as i32;
        }
        self.parser.scope_links.push(links);
        self.curr_node = index as i32;
    }
    fn close_scope(&mut self, tok_index: usize, ty: u8) {
        if self.curr_node >= 0
            && self.parser.scope_types[self.curr_node as usize] == ty {
            let idx = self.curr_node as usize;
            let end = if tok_index < self.parser.tokens.len() {
                tok_index
            } else { self.parser.tokens.len() };
            let start = self.parser.scope_ranges[idx].0;
            self.parser.scope_ranges[idx].1 = end + 1 - start;
            self.curr_node = self.parser.scope_links[idx].parent;
        }
    }

    pub fn translation_unit(&mut self) {
        self.open_scope(self.curr, scope::GLOBAL);
        if matches!(self.peek(), b'\n' | b' ') { self.next(); }
        self.external_declaration();
        let back = self.parser.tokens.len().saturating_sub(1);
        self.close_scope(back, scope::GLOBAL);
        self.match_tok(tok::INVALID);
    }

    fn external_declaration(&mut self) {
        loop {
            match self.peek() {
                tok::HASH => self.preprocessor(),
                b'[' => self.attribute_or_subscript(),
                tok::NAMESPACE => self.namespace_declaration(),
                tok::CLASS | tok::STRUCT | tok::UNION => self.struct_declaration(),
                tok::ENUM => self.enum_declaration(),
                b'(' => self.function_definition(),
                tok::TEMPLATE_OPEN => self.template_argument_list(),
                tok::TEMPLATE => self.template_definition(),
                tok::USING => {
                    self.next();
                    self.match_if(tok::NAMESPACE);
                    self.qualified_id();
                }
                tok::ASSIGN => self.assignment(),
                b'{' => self.local_scope(scope::LOCAL),
                tok::CONST | b':' | tok::CONSTEXPR | b';' | tok::INLINE
                | tok::STATIC | b'e' | b'-' | tok::TYPENAME | tok::WORD => {
                    self.next();
                }
                tok::INVALID | b'}' => return,
                _ => {
                    let ty = self.peek();
                    self.error(format!(
                        "Unexpected token \"{}\": Expecting declaration",
                        ty as char));
                    return;
                }
            }
            if self.error.is_some() { return; }
        }
    }

    fn struct_declaration(&mut self) {
        self.match_any(&[tok::STRUCT, tok::CLASS, tok::UNION]);
        if self.peek() == b'[' { self.attribute(); }
        if self.peek() != b'{' {
            self.qualified_id();
            if self.peek() == b':' {
                self.match_tok(b':');
                loop {
                    self.match_if(tok::PUBLIC);
                    self.match_if(tok::PRIVATE);
                    self.match_if(tok::PROTECTED);
                    self.qualified_id();
                    if !self.match_if(b',') { break; }
                }
            }
            if self.peek() == b';' { return; } // Forward declaration.
            if self.peek() == tok::WORD {
                self.next(); // Struct keyword in variable declaration.
                return;
            }
        }
        if self.peek() == tok::TEMPLATE_OPEN {
            self.template_argument_list();
            if self.peek() == b';' { return; }
        }
        self.open_scope(self.curr, scope::STRUCT);
        self.match_tok(b'{');
        self.members_decl();
        self.close_scope(self.curr, scope::STRUCT);
        self.match_tok(b'}');
        self.match_if(tok::WORD); // C-style anonymous struct name.
        self.match_tok(b';');
    }

    fn members_decl(&mut self) {
        loop {
            match self.peek() {
                tok::HASH => self.preprocessor(),
                b'[' => self.attribute_or_subscript(),
                tok::PRIVATE | tok::PROTECTED | tok::PUBLIC => {
                    self.next();
                    self.match_tok(b':');
                }
                tok::CLASS | tok::STRUCT => self.struct_declaration(),
                tok::ENUM => {
                    if self.peek_at(2) == tok::WORD {
                        self.next();
                    } else {
                        self.enum_declaration();
                    }
                }
                tok::UNION => self.union_declaration(),
                b'(' => self.function_definition(),
                tok::TEMPLATE_OPEN => self.template_argument_list(),
                tok::TEMPLATE => self.template_definition(),
                b'}' => return,
                tok::ASSIGN => self.assignment(),
                tok::USING => {
                    self.next();
                    self.match_if(tok::NAMESPACE);
                }
                tok::CONST | tok::CONSTEXPR | tok::STATIC | b';' | b':'
                | b'&' | tok::DELETE | tok::INLINE | tok::TYPENAME
                | tok::NUMBER | b'*' | tok::DEFAULT | b',' | b'E'
                | b'-' | b'+' | b'/' | tok::WORD => { self.next(); }
                b'{' => self.local_scope(scope::FUNCTION),
                _ => { self.unexpected(); return; }
            }
            if self.error.is_some() { return; }
        }
    }

    fn enum_declaration(&mut self) {
        self.match_tok(tok::ENUM);
        self.match_if(tok::CLASS);
        if self.peek() == b'[' { self.attribute(); }
        self.match_if(tok::WORD);
        if self.match_if(b':') {
            self.match_tok(tok::WORD); // Underlying type.
        }
        self.open_scope(self.curr, scope::LOCAL);
        self.match_tok(b'{');
        self.enum_values();
        self.close_scope(self.curr, scope::LOCAL);
        self.match_tok(b'}');
    }
    fn enum_values(&mut self) {
        loop {
            match self.peek() {
                tok::HASH => self.preprocessor(),
                b'(' => self.local_parenthesis(),
                b'}' => return,
                tok::ASSIGN => self.assignment(),
                b',' | tok::WORD | tok::NUMBER => { self.next(); }
                _ => { self.unexpected(); return; }
            }
        }
    }
    fn union_declaration(&mut self) {
        self.match_tok(tok::UNION);
        self.open_scope(self.curr, scope::LOCAL);
        self.match_tok(b'{');
        self.members_decl();
        self.close_scope(self.curr, scope::LOCAL);
        self.match_tok(b'}');
    }

    fn template_definition(&mut self) {
        self.match_tok(tok::TEMPLATE);
        if matches!(self.peek(), tok::WORD | tok::STRUCT) {
            return; // Template instantiation.
        }
        self.template_argument_list();
    }
    fn template_explicit_call(&mut self) {
        // Expected after '.' or '->'.
        let prev = self.prev_ty();
        let prev2 = if self.curr >= 2 {
            self.parser.tokens[self.curr - 2].ty
        } else { tok::INVALID };
        if prev != b'.' && !(prev == b'>' && prev2 == b'-') {
            self.error("Expected explicit template method call".to_string());
        } else {
            self.match_tok(tok::TEMPLATE);
        }
    }
    fn template_argument_list(&mut self) {
        self.open_scope(self.curr, scope::TEMPLATE);
        self.match_tok(tok::TEMPLATE_OPEN);
        let mut in_argument = false;
        loop {
            match self.peek() {
                tok::HASH => self.preprocessor(),
                tok::TEMPLATE_OPEN => self.template_argument_list(),
                tok::TEMPLATE_CLOSE => {
                    if in_argument {
                        self.close_scope(self.curr - 1, scope::TEMPLATE_ARG);
                    }
                    self.close_scope(self.curr, scope::TEMPLATE);
                    self.match_tok(tok::TEMPLATE_CLOSE);
                    return;
                }
                b',' => {
                    if in_argument {
                        in_argument = false;
                        self.close_scope(self.curr - 1, scope::TEMPLATE_ARG);
                    }
                    self.next();
                }
                tok::ASSIGN => {
                    if !in_argument { self.match_tok(tok::WORD); }
                    self.assignment();
                }
                b'*' | tok::CLASS | tok::STRUCT | b':' | b'<' | b'+'
                | b'-' | b'/' | b'%' | b'>' | b'L' | b'G' | b'E'
                | tok::CONST | tok::WORD | tok::NUMBER | tok::ENUM
                | tok::TYPENAME => {
                    if !in_argument {
                        self.open_scope(self.curr, scope::TEMPLATE_ARG);
                        in_argument = true;
                    }
                    self.next();
                }
                _ => { self.unexpected(); return; }
            }
            if self.error.is_some() { return; }
        }
    }

    fn function_definition(&mut self) {
        self.function_argument_list();
        self.match_if(tok::CONST);
        while matches!(self.curr_text(), "override" | "final") {
            self.match_tok(tok::WORD);
        }
        if self.match_if(b';') { return; }
        if self.peek() == b'{' {
            self.local_scope(scope::FUNCTION);
        }
        // Otherwise a function call (create-info macros).
    }

    fn assignment(&mut self) {
        self.open_scope(self.curr, scope::ASSIGNMENT);
        self.match_tok(b'=');
        loop {
            match self.peek() {
                tok::HASH => self.preprocessor(),
                tok::TEMPLATE => self.template_explicit_call(),
                tok::TEMPLATE_OPEN => self.template_argument_list(),
                b'(' => self.function_call_or_local_parenthesis(),
                b'[' => self.subscript(),
                b'{' => self.local_scope(scope::LOCAL),
                tok::ASSIGN => {
                    self.close_scope(self.curr - 1, scope::ASSIGNMENT);
                    self.assignment();
                    return;
                }
                b')' | b'}' | tok::TEMPLATE_CLOSE | b',' | b';' => {
                    self.close_scope(self.curr - 1, scope::ASSIGNMENT);
                    return;
                }
                ty if matches!(ty, tok::THIS | tok::DEFAULT | tok::TYPENAME
                               | tok::DELETE | tok::WORD | tok::STRING
                               | tok::NUMBER) || is_expression_token(ty) => {
                    self.next();
                }
                _ => { self.unexpected(); return; }
            }
            if self.error.is_some() { return; }
        }
    }

    fn local_scope(&mut self, ty: u8) {
        self.open_scope(self.curr, ty);
        self.match_tok(b'{');
        loop {
            match self.peek() {
                tok::HASH => self.preprocessor(),
                tok::TEMPLATE => self.template_explicit_call(),
                tok::TEMPLATE_OPEN => self.template_argument_list(),
                b'{' => self.local_scope(scope::LOCAL),
                b'}' => {
                    self.close_scope(self.curr, ty);
                    self.match_tok(b'}');
                    return;
                }
                b'(' => self.function_call_or_local_parenthesis(),
                b'[' => self.attribute_or_subscript(),
                tok::ASSIGN => self.assignment(),
                tok::FOR => self.for_loop(),
                tok::WHILE => self.while_loop(),
                tok::DO => self.do_while_loop(),
                tok::SWITCH => self.switch_statement(),
                tok::IF | tok::ELSE => { self.next(); }
                tok::USING => {
                    self.next();
                    self.match_if(tok::NAMESPACE);
                }
                ty2 if matches!(ty2, tok::STATIC | tok::THIS | tok::CASE
                                | tok::DEFAULT | b',' | tok::BREAK
                                | tok::CONST | tok::CONSTEXPR | tok::CONTINUE
                                | tok::RETURN | b';' | tok::WORD | tok::STRING
                                | tok::NUMBER | tok::TYPENAME)
                    || is_expression_token(ty2) => { self.next(); }
                _ => { self.unexpected(); return; }
            }
            if self.error.is_some() { return; }
        }
    }

    fn switch_statement(&mut self) {
        self.match_tok(tok::SWITCH);
        self.condition(1, scope::SWITCH_ARG);
        self.local_scope(scope::SWITCH_BODY);
    }
    fn for_loop(&mut self) {
        self.match_tok(tok::FOR);
        self.condition(3, scope::LOOP_ARGS);
        // Optional attributes before the body.
        if self.peek() == b'[' { self.attribute(); }
        self.local_scope(scope::LOOP_BODY);
    }
    fn while_loop(&mut self) {
        self.match_tok(tok::WHILE);
        self.condition(1, scope::LOOP_ARGS);
        self.local_scope(scope::LOOP_BODY);
    }
    fn do_while_loop(&mut self) {
        self.match_tok(tok::DO);
        self.local_scope(scope::LOOP_BODY);
        self.match_tok(tok::WHILE);
        self.condition(1, scope::LOOP_ARGS);
        self.match_if(b';');
    }

    /// Parenthesized condition; `arg_needed` semicolon-separated parts
    /// for loops, each a LoopArg scope.
    fn condition(&mut self, arg_needed: usize, ty: u8) {
        self.match_if(tok::CONSTEXPR);
        self.open_scope(self.curr, ty);
        self.match_tok(b'(');
        let mut arg_count = 0usize;
        let mut in_arg = false;
        loop {
            match self.peek() {
                tok::HASH => self.preprocessor(),
                b'(' => {
                    if ty == scope::LOOP_ARGS && !in_arg {
                        self.open_scope(self.curr, scope::LOOP_ARG);
                        in_arg = true;
                    }
                    self.function_call_or_local_parenthesis();
                }
                b')' => {
                    if in_arg {
                        self.close_scope(self.curr - 1, scope::LOOP_ARG);
                    }
                    self.close_scope(self.curr, ty);
                    if arg_needed > 1 && arg_count + 1 < arg_needed {
                        self.error("Missing loop or conditional statement".into());
                        return;
                    }
                    self.match_tok(b')');
                    return;
                }
                b';' => {
                    if arg_count + 1 >= arg_needed {
                        self.error("Extraneous loop or conditional statement".into());
                        return;
                    }
                    if in_arg {
                        in_arg = false;
                        self.close_scope(self.curr - 1, scope::LOOP_ARG);
                    }
                    arg_count += 1;
                    self.next();
                }
                tok::TEMPLATE => self.template_explicit_call(),
                tok::TEMPLATE_OPEN => self.template_argument_list(),
                b'[' => self.attribute_or_subscript(),
                ty2 if matches!(ty2, b',' | tok::THIS | tok::WORD
                                | tok::NUMBER | tok::ASSIGN)
                    || is_expression_token(ty2) => {
                    if ty == scope::LOOP_ARGS && !in_arg {
                        self.open_scope(self.curr, scope::LOOP_ARG);
                        in_arg = true;
                    }
                    self.next();
                }
                _ => { self.unexpected(); return; }
            }
            if self.error.is_some() { return; }
        }
    }

    fn function_argument_list(&mut self) {
        self.open_scope(self.curr, scope::FUNCTION_ARGS);
        self.match_tok(b'(');
        let mut in_arg = false;
        loop {
            match self.peek() {
                tok::HASH => self.preprocessor(),
                b'(' => {
                    if !in_arg {
                        self.open_scope(self.curr, scope::FUNCTION_ARG);
                        in_arg = true;
                    }
                    self.function_call_or_local_parenthesis();
                }
                b'{' => {
                    self.match_tok(tok::WORD);
                }
                tok::TEMPLATE_OPEN => self.template_argument_list(),
                b')' => {
                    if in_arg {
                        self.close_scope(self.curr - 1, scope::FUNCTION_ARG);
                    }
                    self.close_scope(self.curr, scope::FUNCTION_ARGS);
                    self.match_tok(b')');
                    return;
                }
                b',' => {
                    if in_arg {
                        in_arg = false;
                        self.close_scope(self.curr - 1, scope::FUNCTION_ARG);
                    }
                    self.next();
                }
                b'[' => {
                    if !in_arg {
                        self.open_scope(self.curr, scope::FUNCTION_ARG);
                        in_arg = true;
                    }
                    self.attribute_or_subscript();
                }
                tok::ASSIGN => {
                    self.assignment();
                }
                ty if matches!(ty, tok::STRING | tok::WORD | tok::NUMBER
                               | tok::CONST | tok::CONSTEXPR)
                    || is_expression_token(ty) => {
                    if !in_arg {
                        self.open_scope(self.curr, scope::FUNCTION_ARG);
                        in_arg = true;
                    }
                    self.next();
                }
                _ => { self.unexpected(); return; }
            }
            if self.error.is_some() { return; }
        }
    }

    fn function_call_or_local_parenthesis(&mut self) {
        // A call when preceded by a word/template-close/']'/')'.
        if matches!(self.prev_ty(), tok::WORD | tok::TEMPLATE_CLOSE
                    | b']' | b')') {
            self.function_call();
        } else {
            self.local_parenthesis();
        }
    }
    fn local_parenthesis(&mut self) {
        self.open_scope(self.curr, scope::LOCAL);
        self.match_tok(b'(');
        loop {
            match self.peek() {
                tok::HASH => self.preprocessor(),
                b'(' => self.function_call_or_local_parenthesis(),
                b')' => {
                    self.close_scope(self.curr, scope::LOCAL);
                    self.match_tok(b')');
                    return;
                }
                tok::TEMPLATE => self.template_explicit_call(),
                tok::TEMPLATE_OPEN => self.template_argument_list(),
                b'[' => self.attribute_or_subscript(),
                ty if matches!(ty, tok::THIS | b',' | tok::NUMBER | tok::WORD
                               | tok::STRING | tok::ASSIGN)
                    || is_expression_token(ty) => { self.next(); }
                _ => { self.unexpected(); return; }
            }
            if self.error.is_some() { return; }
        }
    }
    fn function_call(&mut self) {
        self.open_scope(self.curr, scope::FUNCTION_CALL);
        self.match_tok(b'(');
        let mut in_param = false;
        loop {
            match self.peek() {
                tok::HASH => self.preprocessor(),
                b'(' => {
                    if !in_param {
                        self.open_scope(self.curr, scope::FUNCTION_PARAM);
                        in_param = true;
                    }
                    self.function_call_or_local_parenthesis();
                }
                b')' => {
                    if in_param {
                        self.close_scope(self.curr - 1, scope::FUNCTION_PARAM);
                    }
                    self.close_scope(self.curr, scope::FUNCTION_CALL);
                    self.match_tok(b')');
                    return;
                }
                tok::TEMPLATE => self.template_explicit_call(),
                tok::TEMPLATE_OPEN => self.template_argument_list(),
                b'{' => self.local_scope(scope::LOCAL),
                b',' => {
                    if in_param {
                        in_param = false;
                        self.close_scope(self.curr - 1, scope::FUNCTION_PARAM);
                    }
                    self.next();
                }
                b'[' => self.attribute_or_subscript(),
                ty if matches!(ty, tok::NUMBER | tok::WORD | tok::STRING
                               | tok::THIS | tok::ASSIGN)
                    || is_expression_token(ty) => {
                    if !in_param {
                        self.open_scope(self.curr, scope::FUNCTION_PARAM);
                        in_param = true;
                    }
                    self.next();
                }
                _ => { self.unexpected(); return; }
            }
            if self.error.is_some() { return; }
        }
    }

    fn attribute_or_subscript(&mut self) {
        if self.peek_at(1) == b'[' {
            self.attribute();
        } else {
            self.subscript();
        }
    }
    fn subscript(&mut self) {
        self.open_scope(self.curr, scope::SUBSCRIPT);
        self.match_tok(b'[');
        loop {
            match self.peek() {
                tok::HASH => self.preprocessor(),
                b'(' => self.function_call_or_local_parenthesis(),
                b'[' => self.attribute_or_subscript(),
                b']' => {
                    self.close_scope(self.curr, scope::SUBSCRIPT);
                    self.match_tok(b']');
                    return;
                }
                tok::TEMPLATE => self.template_explicit_call(),
                tok::TEMPLATE_OPEN => self.template_argument_list(),
                ty if matches!(ty, b',' | tok::NUMBER | tok::WORD
                               | tok::THIS | tok::ASSIGN)
                    || is_expression_token(ty) => { self.next(); }
                _ => { self.unexpected(); return; }
            }
            if self.error.is_some() { return; }
        }
    }
    fn attribute(&mut self) {
        self.open_scope(self.curr, scope::SUBSCRIPT);
        self.match_tok(b'[');
        self.open_scope(self.curr, scope::ATTRIBUTES);
        self.match_tok(b'[');
        let mut in_attr = false;
        loop {
            match self.peek() {
                b']' => {
                    if in_attr {
                        self.close_scope(self.curr - 1, scope::ATTRIBUTE);
                    }
                    self.close_scope(self.curr, scope::ATTRIBUTES);
                    self.match_tok(b']');
                    self.close_scope(self.curr, scope::SUBSCRIPT);
                    self.match_tok(b']');
                    return;
                }
                b'(' => self.function_call_or_local_parenthesis(),
                b',' => {
                    if in_attr {
                        in_attr = false;
                        self.close_scope(self.curr - 1, scope::ATTRIBUTE);
                    }
                    self.next();
                }
                tok::WORD => {
                    if !in_attr {
                        self.open_scope(self.curr, scope::ATTRIBUTE);
                        in_attr = true;
                    }
                    self.next();
                }
                ty if matches!(ty, tok::NUMBER | tok::STRING)
                    || is_expression_token(ty) => { self.next(); }
                _ => { self.unexpected(); return; }
            }
            if self.error.is_some() { return; }
        }
    }

    fn namespace_declaration(&mut self) {
        self.match_tok(tok::NAMESPACE);
        // Optional (possibly qualified) name.
        if self.peek() == tok::WORD {
            self.qualified_id();
        }
        self.open_scope(self.curr, scope::NAMESPACE);
        self.match_tok(b'{');
        self.external_declaration();
        self.close_scope(self.curr, scope::NAMESPACE);
        self.match_tok(b'}');
    }
    fn qualified_id(&mut self) {
        self.match_tok(tok::WORD);
        while self.peek() == b':' && self.peek_at(1) == b':' {
            self.match_tok(b':');
            self.match_tok(b':');
            self.match_tok(tok::WORD);
        }
        if self.peek() == tok::TEMPLATE_OPEN {
            self.template_argument_list();
        }
    }
    fn preprocessor(&mut self) {
        self.open_scope(self.curr, scope::PREPROCESSOR);
        // Consume to end of line (newline token or EOF).
        while !matches!(self.peek(), b'\n' | tok::INVALID) {
            self.next();
        }
        self.close_scope(self.curr.saturating_sub(1), scope::PREPROCESSOR);
        self.match_if(b'\n');
    }
}

/// Build the scope tree: identify template tokens, parse, reset them.
pub fn build_scope_tree(parser: &mut ParserBase) -> Option<String> {
    identify_template_tokens(parser);
    parser.scope_types.clear();
    parser.scope_ranges.clear();
    parser.scope_links.clear();
    let predicted = parser.tokens.len() / 2;
    parser.scope_types.reserve(predicted);
    parser.scope_ranges.reserve(predicted);
    parser.scope_links.reserve(predicted);
    let error = {
        let mut p = ScopeParser::new(parser);
        p.translation_unit();
        p.error
    };
    reset_template_tokens(parser);
    error
}

pub fn identify_template_tokens(parser: &mut ParserBase) {
    for i in 1..parser.tokens.len() {
        let ty = parser.tokens[i].ty;
        if ty == b'<' || ty == b'>' {
            let prev = parser.tokens[i - 1].ty;
            let preceded_by_space = parser.tokens[i - 1].followed_by_ws;
            if ty == b'<' {
                if (!preceded_by_space && prev != b'<') || prev == tok::TEMPLATE {
                    parser.tokens[i].ty = tok::TEMPLATE_OPEN;
                }
            } else if !preceded_by_space && prev != b'>' && prev != b'-' {
                parser.tokens[i].ty = tok::TEMPLATE_CLOSE;
            }
        }
    }
}
pub fn reset_template_tokens(parser: &mut ParserBase) {
    for t in parser.tokens.iter_mut() {
        match t.ty {
            tok::TEMPLATE_OPEN => t.ty = b'<',
            tok::TEMPLATE_CLOSE => t.ty = b'>',
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn toks(spec: &[(u8, &str)]) -> Vec<Token> {
        spec.iter().map(|(ty, text)| Token::new(*ty, *text)).collect()
    }
    #[test]
    fn struct_and_function_scopes() {
        let mut parser = ParserBase {
            tokens: toks(&[
                (tok::STRUCT, "struct"), (tok::WORD, "A"), (b'{', "{"),
                (tok::WORD, "float"), (tok::WORD, "x"), (b';', ";"),
                (b'}', "}"), (b';', ";"),
                (tok::WORD, "void"), (tok::WORD, "main"), (b'(', "("),
                (b')', ")"), (b'{', "{"), (tok::RETURN, "return"),
                (b';', ";"), (b'}', "}"),
            ]),
            ..Default::default()
        };
        let err = build_scope_tree(&mut parser);
        assert_eq!(err, None);
        let types = parser.scope_types_str();
        assert!(types.starts_with('G'));
        assert!(types.contains('S'));
        assert!(types.contains('F'));
    }
}
