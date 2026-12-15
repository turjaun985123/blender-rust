// BSL grammar: a recursive-descent parser building an AST over a token
// stream. It accepts MSL/GLSL/BSL and the intermediate macro-heavy
// language. Tokens are text stand-ins classified by keyword/punctuation;
// AST nodes live in an arena with token ranges, mirroring the upstream
// node-scope push/pop discipline.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/grammar.cc";
pub const ORIGINAL_LINES: u32 = 1526;
pub const STATUS: &str =
    "written-partial: full AST node typing, template-token identification, speculative backtracking fidelity";

/// One lexical token stand-in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Token {
    pub text: String,
    /// Whitespace/newlines following the token (trivia).
    pub trailing: String,
}

impl Token {
    pub fn new(text: &str) -> Self {
        Self { text: text.to_string(), trailing: String::new() }
    }
    pub fn is_word(&self) -> bool {
        self.text.chars().next().map(|c| c.is_alphabetic() || c == '_').unwrap_or(false)
    }
    pub fn is_number(&self) -> bool {
        self.text.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false)
    }
}

/// AST node: kind name, token range [front, back], children arena indices.
#[derive(Clone, Debug)]
pub struct Node {
    pub kind: &'static str,
    pub front: usize,
    pub back: usize,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct ErrorHandler {
    pub errors: Vec<(usize, String)>,
}

impl ErrorHandler {
    pub fn report(&mut self, token_index: usize, message: String) {
        self.errors.push((token_index, message));
    }
    pub fn reset(&mut self) {
        self.errors.clear();
    }
    pub fn has_error(&self) -> bool {
        !self.errors.is_empty()
    }
}

/// Saved parser state for speculative parsing; errors are suppressed while
/// a state is held (reporting is costly: filename/line lookup).
#[derive(Clone)]
pub struct ParserState {
    pub curr: usize,
    pub curr_node: Option<usize>,
    pub node_count: usize,
}

pub struct BslParser {
    pub tokens: Vec<Token>,
    pub curr: usize,
    pub nodes: Vec<Node>,
    pub curr_node: Option<usize>,
    pub error_handler: ErrorHandler,
    pub no_error: bool,
}

const KEYWORDS: &[&str] = &[
    "namespace", "using", "union", "class", "struct", "enum", "template", "const", "constexpr",
    "static", "inline", "virtual", "override", "final", "if", "else", "switch", "case",
    "default", "for", "while", "do", "return", "break", "continue", "typename", "auto",
    "public", "private", "protected", "friend", "explicit", "mutable", "volatile", "noexcept",
    "decltype", "sizeof", "new", "delete", "this", "true", "false", "nullptr",
];

impl BslParser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            curr: 0,
            nodes: Vec::new(),
            curr_node: None,
            error_handler: ErrorHandler::default(),
            no_error: false,
        }
    }

    // -- node scope discipline -------------------------------------------
    pub fn push_node(&mut self, kind: &'static str) -> usize {
        let id = self.nodes.len();
        self.nodes.push(Node {
            kind,
            front: self.curr,
            back: self.curr,
            parent: self.curr_node,
            children: Vec::new(),
        });
        if let Some(parent) = self.curr_node {
            self.nodes[parent].children.push(id);
        }
        self.curr_node = Some(id);
        id
    }
    pub fn pop_node(&mut self) {
        let id = self.curr_node.expect("pop_node without push_node");
        self.nodes[id].back = self.curr.saturating_sub(1);
        self.curr_node = self.nodes[id].parent;
    }
    /// Run `f` inside a node of `kind` (upstream `NODE(type)` scope guard).
    fn node<T>(&mut self, kind: &'static str, f: impl FnOnce(&mut Self) -> T) -> T {
        self.push_node(kind);
        let result = f(self);
        self.pop_node();
        result
    }

    // -- token stream ------------------------------------------------------
    pub fn peek(&self) -> &str {
        self.tokens.get(self.curr).map(|t| t.text.as_str()).unwrap_or("")
    }
    pub fn peek_next(&self, i: usize) -> &str {
        self.tokens.get(self.curr + i).map(|t| t.text.as_str()).unwrap_or("")
    }
    pub fn at_eof(&self) -> bool {
        self.curr >= self.tokens.len()
    }
    pub fn next(&mut self) -> Token {
        let tok = self.tokens.get(self.curr).cloned().unwrap_or_default();
        if self.curr < self.tokens.len() {
            self.curr += 1;
        }
        tok
    }
    pub fn error(&mut self, message: String) {
        if !self.no_error {
            self.error_handler.report(self.curr, message);
        }
        self.curr = self.tokens.len(); // Token becomes EndOfFile/Invalid.
    }
    /// Like `error`, but reported even during speculative parsing.
    pub fn panic_error(&mut self, message: String) {
        self.no_error = false;
        self.error(message);
    }
    pub fn match_token(&mut self, expected: &str) -> Token {
        self.match_any(&[expected], None)
    }
    pub fn match_any(&mut self, expected: &[&str], error_msg: Option<&str>) -> Token {
        if !expected.contains(&self.peek()) {
            let message = error_msg.map(|m| m.to_string()).unwrap_or_else(|| {
                let wanted: Vec<String> =
                    expected.iter().map(|e| format!("\"{e}\"")).collect();
                format!(
                    "Syntax Error: Expected token {} but got \"{}\"",
                    wanted.join(" or "),
                    self.peek()
                )
            });
            self.error(message);
        }
        self.next()
    }
    pub fn match_if(&mut self, expected: &[&str]) -> bool {
        if expected.contains(&self.peek()) {
            self.next();
            true
        } else {
            false
        }
    }
    pub fn save_state(&mut self) -> ParserState {
        self.no_error = true;
        ParserState { curr: self.curr, curr_node: self.curr_node, node_count: self.nodes.len() }
    }
    pub fn restore_state(&mut self, state: &ParserState) {
        self.curr = state.curr;
        self.curr_node = state.curr_node;
        self.nodes.truncate(state.node_count);
        self.error_handler.reset();
        self.no_error = false;
    }

    // -- translation unit --------------------------------------------------
    pub fn translation_unit(&mut self) {
        self.node("LocalScope", |p| {
            // Skip first whitespace token if it exists (empty text here).
            if p.peek().is_empty() && !p.at_eof() {
                p.next();
            }
            p.external_decl();
            if !p.at_eof() {
                let got = p.peek().to_string();
                p.error(format!("Syntax Error: Expected token \"\" but got \"{got}\""));
            }
        });
    }

    pub fn external_decl(&mut self) {
        loop {
            match self.peek() {
                "#" => self.preprocessor_directive(),
                "namespace" => self.namespace_decl(),
                "using" => self.using_statement(),
                "union" | "class" | "struct" => self.struct_decl_or_var_decl(false),
                "enum" => self.enum_decl(),
                "template" => self.template_decl_or_spec_or_inst(),
                "[" | "const" | "constexpr" | "static" | "inline" => {
                    self.pipeline_or_func_or_var_decl()
                }
                "" | "}" => return,
                other if is_word(other) && !KEYWORDS.contains(&other) => {
                    self.pipeline_or_func_or_var_decl()
                }
                other => {
                    let message = format!(
                        "Unexpected token \"{other}\", expected declaration"
                    );
                    self.error(message);
                    return;
                }
            }
            if self.at_eof() {
                return;
            }
        }
    }

    /// `#define A\n` — consume through the first unescaped newline.
    pub fn preprocessor_directive(&mut self) {
        self.node("Preprocessor", |p| {
            while !p.at_eof() {
                let tok = p.next();
                let mut search_from = 0;
                let mut ends = false;
                while let Some(pos) = tok.trailing[search_from..].find('\n') {
                    let at = search_from + pos;
                    if at == 0 || tok.trailing.as_bytes()[at - 1] != b'\\' {
                        ends = true;
                        break;
                    }
                    search_from = at + 1;
                }
                if ends || tok.text == "\n" {
                    break;
                }
            }
        });
    }

    /// `namespace A::B {}`
    pub fn namespace_decl(&mut self) {
        self.node("Namespace", |p| {
            p.match_token("namespace");
            p.qualified_id(false);
            p.node("LocalScope", |p| {
                p.match_token("{");
                p.external_decl();
                p.match_token("}");
            });
        });
    }

    /// `struct [[a]] A { ... };` — returns false when this is not a struct.
    pub fn struct_decl(&mut self, expect_template_params: bool, expect_body: bool) -> bool {
        self.node("ClassDecl", |p| {
            p.match_any(&["union", "struct", "class"], None);
            p.attribute_optional();
            if p.peek() == "{" && !expect_template_params && expect_body {
                // Anonymous struct/union.
                p.node("LocalScope", |p| {
                    p.match_token("{");
                    p.members_decl();
                    p.match_token("}");
                });
                return true;
            }
            p.unqualified_id_optional();
            if p.match_if(&[":"]) {
                // Base class list.
                loop {
                    p.match_if(&["public", "private", "protected", "virtual"]);
                    p.qualified_id(false);
                    if !p.match_if(&[","]) {
                        break;
                    }
                }
            }
            if expect_body && p.peek() == "{" {
                p.node("LocalScope", |p| {
                    p.match_token("{");
                    p.members_decl();
                    p.match_token("}");
                });
            }
            true
        })
    }

    pub fn members_decl(&mut self) {
        loop {
            match self.peek() {
                "" | "}" => return,
                "public" | "private" | "protected" => {
                    self.next();
                    self.match_token(":");
                }
                "union" | "class" | "struct" => self.struct_decl_or_var_decl(true),
                "enum" => self.enum_decl(),
                "template" => self.template_decl_or_spec_or_inst(),
                "using" => self.using_statement(),
                ";" => {
                    self.next();
                }
                _ => self.pipeline_or_func_or_var_decl_member(),
            }
            if self.at_eof() {
                return;
            }
        }
    }

    pub fn pipeline_or_func_or_var_decl(&mut self) {
        if self.pipeline_decl() {
            return;
        }
        self.func_or_var_decl(false);
    }
    fn pipeline_or_func_or_var_decl_member(&mut self) {
        self.func_or_var_decl(true);
    }

    /// Pipeline declarations carry resource attributes on a struct-like body.
    pub fn pipeline_decl(&mut self) -> bool {
        // `[[resource_table]] struct Name { ... };` is handled as a struct
        // with attributes; a bare attribute list before a type is not.
        false
    }

    pub fn struct_decl_or_var_decl(&mut self, is_member: bool) {
        let state = self.save_state();
        self.struct_decl(false, true);
        if self.peek() == ";" {
            self.no_error = false;
            self.next();
            return;
        }
        // `struct A x;` — a variable of anonymous/named struct type.
        if is_word(self.peek()) {
            self.no_error = false;
            self.node("VarDecl", |p| {
                p.declarator(true, false);
                p.assignment_optional();
                p.match_token(";");
            });
            return;
        }
        let _ = is_member;
        self.restore_state(&state);
        self.struct_decl(false, true);
        self.match_if(&[";"]);
    }

    pub fn func_or_var_decl(&mut self, is_member: bool) {
        self.attribute_optional();
        self.static_qualifier_optional();
        self.constexpr_qualifier_optional();
        self.const_qualifier_optional();
        self.virtual_qualifier_optional();
        self.id_type(is_member);
        // Constructor/destructor: name directly followed by `(`.
        if self.peek() == "(" {
            self.func_decl_rest(is_member);
            return;
        }
        self.declarator(true, is_member);
        if self.peek() == "(" {
            self.func_decl_rest(is_member);
            return;
        }
        self.node("VarDecl", |p| {
            p.array_optional();
            p.assignment_optional();
            while p.match_if(&[","]) {
                p.declarator(true, is_member);
                p.array_optional();
                p.assignment_optional();
            }
            p.match_token(";");
        });
    }

    fn func_decl_rest(&mut self, _is_member: bool) {
        self.node("FuncDecl", |p| {
            p.function_parameter_list();
            p.const_qualifier_optional();
            p.virtual_specifiers_optional();
            p.func_specifier_optional();
            if p.match_if(&[";"]) {
                return;
            }
            if p.match_if(&["="]) {
                // `= default;` / `= delete;` / pure virtual `= 0;`
                p.next();
                p.match_token(";");
                return;
            }
            if p.peek() == ":" {
                // Constructor initializer list.
                p.next();
                loop {
                    p.qualified_id(false);
                    if p.peek() == "(" {
                        p.function_argument_list();
                    } else if p.peek() == "{" {
                        p.initializer_list();
                    }
                    if !p.match_if(&[","]) {
                        break;
                    }
                }
            }
            p.local_scope(false);
        });
    }

    pub fn static_qualifier(&mut self) {
        self.match_token("static");
    }
    pub fn static_qualifier_optional(&mut self) -> bool {
        self.match_if(&["static"])
    }
    pub fn const_qualifier(&mut self) {
        self.match_token("const");
    }
    pub fn const_qualifier_optional(&mut self) -> bool {
        self.match_if(&["const"])
    }
    pub fn constexpr_qualifier(&mut self) {
        self.match_token("constexpr");
    }
    pub fn constexpr_qualifier_optional(&mut self) -> bool {
        self.match_if(&["constexpr"])
    }

    pub fn id_type(&mut self, _is_member: bool) {
        self.node("IdType", |p| {
            if p.match_if(&["typename"]) {
                p.qualified_id(false);
                return;
            }
            if p.peek() == "decltype" {
                p.next();
                p.match_token("(");
                p.expression(false, false);
                p.match_token(")");
                return;
            }
            p.id_type_qualified_id();
            p.pointer_optional();
            p.reference_optional();
        });
    }

    fn id_type_qualified_id(&mut self) {
        self.qualified_id(false);
    }

    pub fn pointer(&mut self) {
        self.match_token("*");
        self.const_qualifier_optional();
    }
    pub fn pointer_optional(&mut self) -> bool {
        if self.peek() == "*" {
            self.pointer();
            true
        } else {
            false
        }
    }
    pub fn reference(&mut self) {
        self.match_any(&["&", "&&"], None);
    }
    pub fn reference_optional(&mut self) -> bool {
        if matches!(self.peek(), "&" | "&&") {
            self.reference();
            true
        } else {
            false
        }
    }

    pub fn declarator(&mut self, optional_id_name: bool, optional_bitfield: bool) {
        self.node("Declarator", |p| {
            p.pointer_optional();
            p.reference_optional();
            if optional_id_name {
                p.unqualified_id_optional();
            } else {
                p.unqualified_id();
            }
            p.array_optional();
            if optional_bitfield {
                p.bitfield_optional();
            }
        });
    }

    pub fn bitfield_optional(&mut self) {
        if self.match_if(&[":"]) {
            self.expression(false, false);
        }
    }

    pub fn virtual_qualifier_optional(&mut self) {
        self.match_if(&["virtual"]);
    }
    pub fn virtual_specifiers_optional(&mut self) {
        self.match_if(&["override", "final"]);
    }
    pub fn func_specifier_optional(&mut self) {
        self.match_if(&["noexcept", "constexpr", "consteval"]);
        if self.peek() == "(" {
            self.function_argument_list();
        }
    }

    pub fn func_decl(&mut self, _expect_template_params: bool, _expect_body: bool) -> bool {
        self.func_or_var_decl(false);
        true
    }

    pub fn enum_decl(&mut self) {
        self.node("ClassDecl", |p| {
            p.match_token("enum");
            p.match_if(&["class", "struct"]);
            p.attribute_optional();
            p.unqualified_id_optional();
            if p.match_if(&[":"]) {
                p.id_type(false);
            }
            if p.peek() == "{" {
                p.node("LocalScope", |p| {
                    p.match_token("{");
                    p.enum_values();
                    p.match_token("}");
                });
            }
            p.match_if(&[";"]);
        });
    }

    pub fn enum_values(&mut self) {
        loop {
            if matches!(self.peek(), "" | "}") {
                return;
            }
            self.node("EnumValue", |p| {
                p.unqualified_id();
                if p.match_if(&["="]) {
                    p.expression(false, false);
                }
            });
            if !self.match_if(&[","]) {
                return;
            }
        }
    }

    pub fn assignment_optional(&mut self) {
        if self.peek() == "=" {
            self.assignment();
        } else if self.peek() == "{" {
            self.initializer_list();
        } else if self.peek() == "(" {
            self.function_argument_list();
        }
    }

    pub fn assignment(&mut self) {
        self.match_token("=");
        self.init_expression_or_initializer_list();
    }

    pub fn init_expression_or_initializer_list(&mut self) {
        if self.peek() == "{" {
            self.initializer_list();
        } else {
            self.expression(false, false);
        }
    }

    pub fn initializer_list(&mut self) {
        self.node("InitializerList", |p| {
            p.match_token("{");
            loop {
                if matches!(p.peek(), "" | "}") {
                    break;
                }
                if p.peek() == "." {
                    // Designated initializer `.field = value`.
                    p.next();
                    p.unqualified_id();
                    p.match_token("=");
                }
                p.init_expression_or_initializer_list();
                if !p.match_if(&[","]) {
                    break;
                }
            }
            p.match_token("}");
        });
    }

    pub fn function_argument_list(&mut self) {
        self.node("FuncParamList", |p| {
            p.match_token("(");
            loop {
                if matches!(p.peek(), "" | ")") {
                    break;
                }
                p.node("Expr", |p| p.expression(true, false));
                if !p.match_if(&[","]) {
                    break;
                }
            }
            p.match_token(")");
        });
    }

    pub fn function_parameter_list(&mut self) {
        self.node("FuncArgList", |p| {
            p.match_token("(");
            loop {
                if matches!(p.peek(), "" | ")") {
                    break;
                }
                if p.peek() == "void" && p.peek_next(1) == ")" {
                    p.next();
                    break;
                }
                p.node("FuncArg", |p| {
                    p.attribute_optional();
                    p.const_qualifier_optional();
                    p.id_type(false);
                    p.declarator(true, false);
                    if p.match_if(&["="]) {
                        p.expression(true, false);
                    }
                });
                if !p.match_if(&[","]) {
                    break;
                }
            }
            p.match_token(")");
        });
    }

    pub fn template_decl_or_spec_or_inst(&mut self) {
        self.node("TemplateDecl", |p| {
            p.match_token("template");
            if p.peek() == "<" {
                p.template_parameter_list();
                p.templated_declaration(true, true);
            } else {
                // Explicit instantiation/specialization follows the keyword.
                p.templated_declaration(false, true);
            }
        });
    }

    pub fn template_instantiation(&mut self) {
        self.qualified_id(true);
        self.match_token(";");
    }
    pub fn template_specialization(&mut self) {
        self.templated_declaration(false, true);
    }
    pub fn template_declaration(&mut self) {
        self.template_parameter_list();
        self.templated_declaration(true, true);
    }

    fn templated_declaration(&mut self, expect_template_params: bool, expect_body: bool) {
        match self.peek() {
            "union" | "class" | "struct" => {
                self.struct_decl(expect_template_params, expect_body);
                self.match_if(&[";"]);
            }
            "enum" => self.enum_decl(),
            _ => self.func_or_var_decl(false),
        }
    }

    pub fn template_argument_list(&mut self) {
        self.node("TemplateParamList", |p| {
            p.match_token("<");
            let mut depth = 1;
            while depth > 0 && !p.at_eof() {
                match p.peek() {
                    "<" => depth += 1,
                    ">" => depth -= 1,
                    ">>" => depth -= 2,
                    _ => {}
                }
                if depth > 0 {
                    p.next();
                }
            }
            p.match_if(&[">", ">>"]);
        });
    }

    pub fn template_parameter_list_optional(&mut self) -> bool {
        if self.peek() == "<" {
            self.template_parameter_list();
            true
        } else {
            false
        }
    }

    pub fn template_parameter_list(&mut self) {
        self.node("TemplateParamList", |p| {
            p.match_token("<");
            loop {
                if matches!(p.peek(), "" | ">") {
                    break;
                }
                p.node("TemplateArg", |p| {
                    if p.match_if(&["typename", "class"]) {
                        p.unqualified_id_optional();
                    } else {
                        p.id_type(false);
                        p.declarator(true, false);
                    }
                    if p.match_if(&["="]) {
                        p.expression(true, false);
                    }
                });
                if !p.match_if(&[","]) {
                    break;
                }
            }
            p.match_token(">");
        });
    }

    pub fn numerical_constant(&mut self) {
        self.node("NumberLiteral", |p| {
            p.next();
        });
    }

    /// Expression with binary-operator precedence climbing. Comma and
    /// assignment can be excluded by the caller (argument lists, conditions).
    pub fn expression(&mut self, break_on_comma: bool, break_on_equal: bool) {
        self.expression_bp(0, break_on_comma, break_on_equal);
    }

    fn expression_bp(&mut self, min_bp: u8, break_on_comma: bool, break_on_equal: bool) {
        self.unary_expression();
        loop {
            let op = self.peek();
            if break_on_comma && op == "," {
                return;
            }
            if break_on_equal && op == "=" {
                return;
            }
            if op == "?" {
                if 2 < min_bp {
                    return;
                }
                self.node("Expr", |p| {
                    p.next();
                    p.expression(false, false);
                    p.match_token(":");
                    p.expression_bp(2, break_on_comma, break_on_equal);
                });
                continue;
            }
            let Some(bp) = binary_binding_power(op) else { return };
            if bp < min_bp {
                return;
            }
            let is_assign = matches!(
                op,
                "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "&=" | "|=" | "^=" | "<<=" | ">>="
            );
            self.next();
            // Assignment is right-associative.
            self.expression_bp(if is_assign { bp } else { bp + 1 }, break_on_comma, break_on_equal);
        }
    }

    fn unary_expression(&mut self) {
        match self.peek() {
            "!" | "~" | "-" | "+" | "++" | "--" | "*" | "&" => {
                self.next();
                self.unary_expression();
            }
            "(" => {
                // Parenthesized expression or C-style cast: try expression.
                self.next();
                self.expression(false, false);
                self.match_token(")");
                self.postfix_expression();
            }
            "{" => self.initializer_list(),
            _ => self.primary_expression(),
        }
    }

    fn primary_expression(&mut self) {
        let tok = self.peek().to_string();
        if is_number(&tok) {
            self.numerical_constant();
        } else if tok.starts_with('"') || tok.starts_with('\'') {
            self.node("StringLiteral", |p| {
                p.next();
            });
        } else {
            self.function_call_or_id_or_initializer();
        }
        self.postfix_expression();
    }

    fn postfix_expression(&mut self) {
        loop {
            match self.peek() {
                "." | "->" => {
                    self.next();
                    self.unqualified_id();
                }
                "[" => self.subscript(),
                "(" => self.function_argument_list(),
                "++" | "--" => {
                    self.next();
                }
                _ => return,
            }
        }
    }

    pub fn function_call_or_id_or_initializer(&mut self) {
        self.node("Expr", |p| {
            p.qualified_id(false);
            if p.peek() == "(" {
                p.function_argument_list();
            } else if p.peek() == "{" {
                p.initializer_list();
            }
        });
    }

    pub fn local_scope(&mut self, optional_brackets: bool) {
        self.node("LocalScope", |p| {
            let bracketed = if optional_brackets {
                p.match_if(&["{"])
            } else {
                p.match_token("{");
                true
            };
            loop {
                if p.at_eof() || (bracketed && p.peek() == "}") {
                    break;
                }
                p.local_statement(true);
            }
            if bracketed {
                p.match_token("}");
            }
        });
    }

    pub fn local_statement(&mut self, expect_semicolon: bool) {
        self.node("LocalStmt", |p| {
            p.attribute_optional();
            match p.peek() {
                "{" => p.local_scope(false),
                "if" => p.if_statement(),
                "switch" => p.switch_statement(),
                "for" => p.for_loop(),
                "while" => p.while_loop(),
                "do" => p.do_while_loop(),
                "return" => {
                    p.node("ReturnStmt", |p| {
                        p.next();
                        if p.peek() != ";" {
                            p.expression(false, false);
                        }
                        if expect_semicolon {
                            p.match_token(";");
                        }
                    });
                }
                "break" | "continue" => {
                    p.next();
                    if expect_semicolon {
                        p.match_token(";");
                    }
                }
                "case" => {
                    p.next();
                    p.expression(false, false);
                    p.match_token(":");
                }
                "default" => {
                    p.next();
                    p.match_token(":");
                }
                "using" => p.using_statement(),
                "namespace" => p.namespace_decl(),
                "union" | "class" | "struct" => p.struct_decl_or_var_decl(false),
                "enum" => p.enum_decl(),
                "template" => p.template_decl_or_spec_or_inst(),
                ";" => {
                    p.next();
                }
                "static" | "const" | "constexpr" | "auto" => {
                    // Declaration inside a function body.
                    if p.peek() == "auto" && p.peek_next(1) == "[" {
                        p.structured_bindings();
                    } else {
                        p.func_or_var_decl(false);
                    }
                }
                _ => {
                    // Declaration or expression statement: a type name
                    // followed by a declarator name starts a declaration.
                    if is_word(p.peek())
                        && is_word(p.peek_next(1))
                        && !KEYWORDS.contains(&p.peek_next(1))
                    {
                        p.func_or_var_decl(false);
                    } else {
                        p.expression(false, false);
                        if expect_semicolon {
                            p.match_token(";");
                        }
                    }
                }
            }
        });
    }

    pub fn structured_bindings(&mut self) {
        self.node("StructuredBinding", |p| {
            p.match_if(&["auto", "const"]);
            p.reference_optional();
            p.match_token("[");
            loop {
                p.unqualified_id();
                if !p.match_if(&[","]) {
                    break;
                }
            }
            p.match_token("]");
            p.assignment_optional();
            p.match_token(";");
        });
    }

    pub fn using_statement(&mut self) {
        self.node("UsingStmt", |p| {
            p.match_token("using");
            if p.match_if(&["namespace"]) {
                p.qualified_id(false);
            } else {
                p.unqualified_id_optional();
                if p.match_if(&["="]) {
                    p.id_type(false);
                } else {
                    // `using Base::member;`
                    while p.match_if(&["::"]) {
                        p.unqualified_id_optional();
                    }
                }
            }
            p.match_token(";");
        });
    }

    pub fn array_optional(&mut self) {
        while self.peek() == "[" {
            self.node("ArrayDecl", |p| {
                p.match_token("[");
                if p.peek() != "]" {
                    p.expression(false, false);
                }
                p.match_token("]");
            });
        }
    }

    pub fn subscript(&mut self) {
        self.node("Subscript", |p| {
            p.match_token("[");
            p.expression(false, false);
            p.match_token("]");
        });
    }

    pub fn attribute_optional(&mut self) {
        while self.peek() == "[" && self.peek_next(1) == "[" {
            self.attribute();
        }
    }

    pub fn attribute(&mut self) {
        self.node("AttrList", |p| {
            p.match_token("[");
            p.match_token("[");
            loop {
                p.node("Attr", |p| {
                    p.qualified_id(false);
                    if p.peek() == "(" {
                        p.function_argument_list();
                    }
                });
                if !p.match_if(&[","]) {
                    break;
                }
            }
            p.match_token("]");
            p.match_token("]");
        });
    }

    pub fn union_decl(&mut self) {
        self.struct_decl(false, true);
    }

    pub fn if_statement(&mut self) {
        self.node("IfStmt", |p| {
            p.match_token("if");
            p.match_if(&["constexpr"]);
            p.condition(1);
            p.local_scope(true);
            if p.peek() == "else" {
                p.next();
                if p.peek() == "if" {
                    p.if_statement();
                } else {
                    p.node("ElseStmt", |p| p.local_scope(true));
                }
            }
        });
    }

    pub fn switch_statement(&mut self) {
        self.node("SwitchStmt", |p| {
            p.match_token("switch");
            p.condition(1);
            p.match_token("{");
            loop {
                if matches!(p.peek(), "" | "}") {
                    break;
                }
                p.node("SwitchCase", |p| {
                    if p.match_if(&["case"]) {
                        p.expression(false, false);
                        p.match_token(":");
                    } else if p.match_if(&["default"]) {
                        p.match_token(":");
                    }
                    p.node("LocalScope", |p| {
                        while !matches!(p.peek(), "" | "}" | "case" | "default") {
                            p.local_statement(true);
                        }
                    });
                });
            }
            p.match_token("}");
        });
    }

    pub fn for_loop(&mut self) {
        self.node("ForLoop", |p| {
            p.match_token("for");
            p.match_token("(");
            if p.peek() != ";" {
                // Range-for `for (auto x : xs)` or classic init.
                if is_word(p.peek()) && is_word(p.peek_next(1)) && p.peek_next(2) == ":" {
                    p.id_type(false);
                    p.declarator(true, false);
                    p.match_token(":");
                    p.expression(false, false);
                } else if is_word(p.peek()) && is_word(p.peek_next(1)) {
                    p.func_or_var_decl(false);
                    p.expression(false, false);
                    p.match_token(";");
                    if p.peek() != ")" {
                        p.expression(false, false);
                    }
                } else {
                    p.expression(false, false);
                    if p.match_if(&[";"]) {
                        if p.peek() != ";" {
                            p.expression(false, false);
                        }
                        p.match_token(";");
                        if p.peek() != ")" {
                            p.expression(false, false);
                        }
                    }
                }
            } else {
                p.next();
                if p.peek() != ";" {
                    p.expression(false, false);
                }
                p.match_token(";");
                if p.peek() != ")" {
                    p.expression(false, false);
                }
            }
            p.match_token(")");
            p.local_scope(true);
        });
    }

    pub fn while_loop(&mut self) {
        self.node("WhileLoop", |p| {
            p.match_token("while");
            p.condition(1);
            p.local_scope(true);
        });
    }

    pub fn do_while_loop(&mut self) {
        self.node("DoWhileLoop", |p| {
            p.match_token("do");
            p.local_scope(true);
            p.match_token("while");
            p.condition(1);
            p.match_token(";");
        });
    }

    /// Parenthesized condition; `arg_needed` expressions are expected.
    pub fn condition(&mut self, arg_needed: usize) {
        self.node("Condition", |p| {
            p.match_token("(");
            for i in 0..arg_needed {
                if i > 0 {
                    p.match_token(";");
                }
                p.node("Expr", |p| p.expression(true, false));
            }
            p.match_token(")");
        });
    }

    pub fn unqualified_id_optional(&mut self) -> bool {
        if is_word(self.peek()) {
            self.node("Id", |p| {
                p.next();
                // Upstream, the lexer emits distinct TemplateOpen tokens:
                // a `<` preceded by whitespace is a comparison/shift
                // operator, only an adjacent `<` opens template arguments
                // (lexit's lex_angle). This tokenizer emits "<" for both,
                // so use the id token's trailing trivia to tell them apart;
                // otherwise `i < 4; ... sum > 10` swallows everything up
                // to the `>` as template arguments.
                let adjacent = p.tokens[p.curr - 1].trailing.is_empty();
                if p.peek() == "<" && adjacent {
                    p.template_argument_list();
                }
            });
            true
        } else {
            false
        }
    }

    pub fn unqualified_id(&mut self) {
        if !self.unqualified_id_optional() {
            let got = self.peek().to_string();
            self.error(format!("Syntax Error: Expected identifier but got \"{got}\""));
        }
    }

    pub fn qualified_id_optional(&mut self) -> bool {
        if is_word(self.peek()) || self.peek() == "::" {
            self.qualified_id(false);
            true
        } else {
            false
        }
    }

    pub fn qualified_id(&mut self, must_end_with_template_arg: bool) -> bool {
        let mut ends_with_template = false;
        self.node("IdQualified", |p| {
            p.match_if(&["::"]);
            loop {
                p.match_if(&["~"]);
                if !p.unqualified_id_optional() {
                    break;
                }
                ends_with_template = p
                    .nodes
                    .last()
                    .map(|n| n.kind == "TemplateParamList")
                    .unwrap_or(false);
                if !p.match_if(&["::"]) {
                    break;
                }
            }
        });
        if must_end_with_template_arg && !ends_with_template {
            self.error("Expected template arguments".to_string());
            return false;
        }
        true
    }

    /// Indented AST dump (upstream `print_ast`).
    pub fn print_ast(&self) -> String {
        fn walk(parser: &BslParser, id: usize, depth: usize, out: &mut String) {
            let node = &parser.nodes[id];
            out.push_str(&"  ".repeat(depth));
            out.push_str(node.kind);
            out.push_str(&format!(" [{}..{}]\n", node.front, node.back));
            for child in &node.children {
                walk(parser, *child, depth + 1, out);
            }
        }
        let mut out = String::new();
        if !self.nodes.is_empty() {
            walk(self, 0, 0, &mut out);
        }
        out
    }

    /// Root local-scope node index.
    pub fn root(&self) -> Option<usize> {
        (!self.nodes.is_empty()).then_some(0)
    }
}

fn is_word(text: &str) -> bool {
    text.chars().next().map(|c| c.is_alphabetic() || c == '_').unwrap_or(false)
}
fn is_number(text: &str) -> bool {
    text.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false)
}

fn binary_binding_power(op: &str) -> Option<u8> {
    Some(match op {
        "," => 1,
        "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "&=" | "|=" | "^=" | "<<=" | ">>=" => 2,
        "||" => 3,
        "&&" => 4,
        "|" => 5,
        "^" => 6,
        "&" => 7,
        "==" | "!=" => 8,
        "<" | ">" | "<=" | ">=" => 9,
        "<<" | ">>" => 10,
        "+" | "-" => 11,
        "*" | "/" | "%" => 12,
        _ => return None,
    })
}

/// Entry point mirroring `ParserBase::parse_bsl`: parse the token stream
/// into an AST; a trailing empty node eases iterator implementations.
pub fn parse_bsl(tokens: Vec<Token>) -> BslParser {
    let mut parser = BslParser::new(tokens);
    parser.translation_unit();
    parser.nodes.push(Node {
        kind: "Invalid",
        front: parser.tokens.len(),
        back: parser.tokens.len(),
        parent: None,
        children: Vec::new(),
    });
    parser
}

/// Tiny tokenizer for tests/callers without a lexer: splits words, numbers,
/// strings and multi-character operators; whitespace becomes trailing trivia.
pub fn tokenize(source: &str) -> Vec<Token> {
    const MULTI: &[&str] = &[
        "<<=", ">>=", "->", "++", "--", "&&", "||", "==", "!=", "<=", ">=", "+=", "-=", "*=",
        "/=", "%=", "&=", "|=", "^=", "<<", ">>", "::",
    ];
    let bytes = source.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_whitespace() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            if let Some(last) = tokens.last_mut() {
                let last: &mut Token = last;
                last.trailing.push_str(&source[start..i]);
            }
            continue;
        }
        if source[i..].starts_with("//") {
            let start = i;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            if let Some(last) = tokens.last_mut() {
                let last: &mut Token = last;
                last.trailing.push_str(&source[start..i]);
            }
            continue;
        }
        let rest = &source[i..];
        let len = if rest.starts_with('"') || rest.starts_with('\'') {
            let quote = bytes[i];
            let mut j = i + 1;
            while j < bytes.len() && bytes[j] != quote {
                if bytes[j] == b'\\' {
                    j += 1;
                }
                j += 1;
            }
            (j + 1).min(bytes.len()) - i
        } else if let Some(op) = MULTI.iter().find(|op| rest.starts_with(**op)) {
            op.len()
        } else if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let mut j = i;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                j += 1;
            }
            j - i
        } else if bytes[i].is_ascii_digit() {
            let mut j = i;
            while j < bytes.len()
                && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'.' || bytes[j] == b'_')
            {
                j += 1;
            }
            j - i
        } else {
            1
        };
        tokens.push(Token::new(&source[i..i + len]));
        i += len;
    }
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(parser: &BslParser) -> Vec<&'static str> {
        parser.nodes.iter().map(|n| n.kind).collect()
    }

    #[test]
    fn parses_namespace_struct_function() {
        let parser = parse_bsl(tokenize(
            "namespace a::b { struct Foo { float x; int y; }; float bar(float v) { return v + 1.0; } }",
        ));
        assert!(!parser.error_handler.has_error(), "{:?}", parser.error_handler.errors);
        let kinds = kinds(&parser);
        assert!(kinds.contains(&"Namespace"));
        assert!(kinds.contains(&"ClassDecl"));
        assert!(kinds.contains(&"FuncDecl"));
        assert!(kinds.contains(&"ReturnStmt"));
        assert_eq!(parser.root(), Some(0));
    }

    #[test]
    fn parses_control_flow_and_attributes() {
        let parser = parse_bsl(tokenize(
            "[[fragment]] void main() { if (x > 0) { y = 1; } else { y = 2; } \
             for (int i = 0; i < 4; i++) { sum += i; } while (sum > 10) { sum--; } }",
        ));
        assert!(!parser.error_handler.has_error(), "{:?}", parser.error_handler.errors);
        let kinds = kinds(&parser);
        assert!(kinds.contains(&"AttrList"));
        assert!(kinds.contains(&"IfStmt"));
        assert!(kinds.contains(&"ForLoop"));
        assert!(kinds.contains(&"WhileLoop"));
    }

    #[test]
    fn parses_enum_template_and_using() {
        let parser = parse_bsl(tokenize(
            "enum class Mode { A, B = 2, C }; template<typename T> T id(T v) { return v; } \
             using Alias = float;",
        ));
        assert!(!parser.error_handler.has_error(), "{:?}", parser.error_handler.errors);
        let kinds = kinds(&parser);
        assert!(kinds.contains(&"EnumValue"));
        assert!(kinds.contains(&"TemplateDecl"));
        assert!(kinds.contains(&"UsingStmt"));
    }

    #[test]
    fn error_on_unexpected_token() {
        let parser = parse_bsl(tokenize("}"));
        // `}` ends external declarations; trailing input is an error.
        assert!(parser.error_handler.has_error());
    }

    #[test]
    fn tokenizer_keeps_trivia_and_operators() {
        let tokens = tokenize("a::b <<= 1; // note\n");
        let texts: Vec<&str> = tokens.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(texts, ["a", "::", "b", "<<=", "1", ";"]);
        assert!(tokens[5].trailing.contains("// note"));
    }
}
