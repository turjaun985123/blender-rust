//! BSL code generation: lowers BSL to the intermediate language by walking
//! declarations with symbol knowledge — namespace prefixing, resource
//! guards, static-branch condition checking, inlining and metadata
//! emission. AST/symbol inputs are stand-in records; the string builder
//! preserves source trivia and `#line` markers like upstream.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/codegen.cc";
pub const ORIGINAL_LINES: u32 = 3968;
pub const STATUS: &str =
    "written-partial: full declaration lowering, inlining, SRT/metadata emission, expression type resolution";

pub fn to_uppercase(s: &str) -> String {
    s.to_ascii_uppercase()
}

/// Operator token kinds relevant to codegen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TokenType {
    #[default]
    Invalid,
    Increment,
    Decrement,
    Plus,
    Minus,
    Multiply,
    Divide,
    LShift,
    RShift,
    AssignAdd,
    AssignSub,
    AssignMul,
    AssignDiv,
    AssignLShift,
    AssignRShift,
}

/// Binary operator behind a compound assignment.
pub fn strip_assignment(tok: TokenType) -> TokenType {
    match tok {
        TokenType::AssignAdd => TokenType::Plus,
        TokenType::AssignSub => TokenType::Minus,
        TokenType::AssignMul => TokenType::Multiply,
        TokenType::AssignDiv => TokenType::Divide,
        TokenType::AssignLShift => TokenType::LShift,
        TokenType::AssignRShift => TokenType::RShift,
        _ => TokenType::Invalid,
    }
}

pub fn to_token_string(tok: TokenType) -> &'static str {
    match tok {
        TokenType::Increment => "+1",
        TokenType::Decrement => "-1",
        TokenType::Plus => "+",
        TokenType::Minus => "-",
        TokenType::Multiply => "*",
        TokenType::Divide => "/",
        // Spaces avoid parsing as a template argument list.
        TokenType::LShift => " << ",
        TokenType::RShift => " >> ",
        _ => "",
    }
}

/// Class stand-in for codegen decisions.
#[derive(Clone, Debug, Default)]
pub struct ClassInfo {
    pub identifier: String,
    pub original: String,
    pub size: i32,
    pub is_builtin: bool,
    pub is_union: bool,
    pub base_classes: Vec<String>,
    pub members: Vec<MemberInfo>,
}

#[derive(Clone, Debug, Default)]
pub struct MemberInfo {
    pub name: String,
    pub type_id: String,
    pub array_elements: i32,
    pub default_value: String,
}

/// Access path to a base class (`._B._A`), empty when not a base.
pub fn path_to_base_class(
    table: &HashMap<String, ClassInfo>,
    cls: &ClassInfo,
    base: &str,
) -> String {
    for base_id in &cls.base_classes {
        if base_id == base {
            return format!("._ {base_id}").replace(' ', "");
        }
        if let Some(base_cls) = table.get(base_id) {
            let path = path_to_base_class(table, base_cls, base);
            if !path.is_empty() {
                return format!("._ {base_id}{path}").replace(' ', "");
            }
        }
    }
    String::new()
}

/// `this` expression override when calling a base-class method; empty
/// classes call their constructor directly.
pub fn this_identifier_override(
    table: &HashMap<String, ClassInfo>,
    caller_class: &ClassInfo,
    callee_class: &ClassInfo,
    base: &str,
) -> String {
    if callee_class.size == 0 {
        return format!("{}_ctor_()", callee_class.identifier);
    }
    if caller_class.identifier != callee_class.identifier {
        return format!(
            "{base}{}",
            path_to_base_class(table, caller_class, &callee_class.identifier)
        );
    }
    base.to_string()
}

/// Result of generating one expression: text plus type/shape flags.
#[derive(Clone, Debug, Default)]
pub struct CodegenResult {
    pub text: String,
    pub type_id: String,
    pub array_dim: i8,
    pub is_bitfield: bool,
    pub is_ptr: bool,
    pub is_this: bool,
    pub needs_parentheses: bool,
}

impl CodegenResult {
    pub fn new(text: impl Into<String>, type_id: impl Into<String>) -> Self {
        Self { text: text.into(), type_id: type_id.into(), ..Default::default() }
    }

    /// Implicit conversion to `to`: base-class access path, or a direct
    /// constructor call for empty types. Pointer mismatch is diagnosed.
    pub fn cast(
        &mut self,
        table: &HashMap<String, ClassInfo>,
        to_ptr: bool,
        to: &ClassInfo,
        errors: &mut Vec<String>,
    ) -> &mut Self {
        if self.is_ptr != to_ptr {
            let from = table
                .get(&self.type_id)
                .map(|c| c.original.clone())
                .unwrap_or_else(|| self.type_id.clone());
            errors.push(format!(
                "InvalidPointerCast: {}{} -> {}{}",
                from,
                if self.is_ptr { " *" } else { "" },
                to.original,
                if to_ptr { " *" } else { "" }
            ));
        }
        let from_builtin =
            table.get(&self.type_id).map(|c| c.is_builtin).unwrap_or(true);
        if !to.is_builtin && !from_builtin && self.type_id != to.identifier {
            if to.size > 0 {
                if self.needs_parentheses {
                    self.text = format!("({})", self.text);
                }
                if let Some(from_cls) = table.get(&self.type_id).cloned() {
                    self.text.push_str(&path_to_base_class(table, &from_cls, &to.identifier));
                }
            } else {
                self.text = format!("{}_ctor_()", to.identifier);
            }
            self.type_id = to.identifier.clone();
        }
        self
    }
}

/// Token stand-in with trivia and position.
#[derive(Clone, Debug, Default)]
pub struct Token {
    pub text: String,
    pub trailing: String,
    pub line: u32,
    pub char_number: u32,
}

/// Output builder tracking the current source token so unchanged source
/// can be copied through with its trivia.
#[derive(Default)]
pub struct StringBuilder {
    pub out: String,
    pub curr: usize,
}

impl StringBuilder {
    pub fn push_str(&mut self, s: &str) {
        self.out.push_str(s);
    }
    pub fn push_token(&mut self, tok: &Token) {
        self.out.push_str(&tok.text);
        self.out.push_str(&tok.trailing);
        self.curr += 1;
    }
}

/// Whitespace-only rendering of a source span (keeps line structure).
pub fn as_whitespace(s: &str) -> String {
    let lines = s.matches('\n').count();
    let spaces = match s.rfind('\n') {
        Some(pos) => s.len() - (pos + 1),
        None => s.len(),
    };
    format!("{}{}", "\n".repeat(lines), " ".repeat(spaces))
}

/// One conjunct of a condition expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubCondition {
    pub text: String,
    pub scope: String,
}

/// Stack of enclosing static-branch conditions, used to check that
/// resource conditions are already guarded by the access site.
#[derive(Default)]
pub struct StaticConditionStack {
    pos_conditions: Vec<(String, String)>,
    neg_conditions: Vec<(String, String)>,
}

impl StaticConditionStack {
    pub fn push_positive_condition(&mut self, cond: &str, scope: &str) {
        self.pos_conditions.push((cond.to_string(), scope.to_string()));
    }
    pub fn pop_positive_condition(&mut self) {
        self.pos_conditions.pop();
    }
    pub fn push_negative_condition(&mut self, cond: &str, scope: &str) {
        self.neg_conditions.push((cond.to_string(), scope.to_string()));
    }
    pub fn pop_negative_condition(&mut self) {
        self.neg_conditions.pop();
    }

    /// Sub-conditions of `expr` not already covered by the stack. Exact
    /// checking is NP-complete; upstream splits on `&&` and matches token
    /// strings, covering the simple conditions used in practice.
    pub fn check_condition(&self, expr: &str, scope: &str) -> Vec<SubCondition> {
        let mut expr_split = split_expr(expr, scope, "&&");
        for (cond, cond_scope) in &self.pos_conditions {
            remove_included(&mut expr_split, &split_expr(cond, cond_scope, "&&"), false);
        }
        for (cond, cond_scope) in &self.neg_conditions {
            // De Morgan: `!(A || B) <=> !A && !B`.
            remove_included(&mut expr_split, &split_expr(cond, cond_scope, "||"), true);
        }
        expr_split
    }
}

fn split_expr(expr: &str, scope: &str, split_token: &str) -> Vec<SubCondition> {
    split_top_level(expr, split_token)
        .into_iter()
        .map(|text| SubCondition { text: text.trim().to_string(), scope: scope.to_string() })
        .filter(|c| !c.text.is_empty())
        .collect()
}

/// Split on a token occurring at parenthesis depth zero.
pub fn split_top_level(expr: &str, split_token: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    let bytes = expr.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            _ => {}
        }
        if depth == 0 && expr[i..].starts_with(split_token) {
            parts.push(expr[start..i].to_string());
            i += split_token.len();
            start = i;
            continue;
        }
        i += 1;
    }
    parts.push(expr[start..].to_string());
    parts
}

fn remove_included(
    expr_split: &mut Vec<SubCondition>,
    cond_split: &[SubCondition],
    negative_cond: bool,
) {
    expr_split.retain(|expr| {
        !cond_split.iter().any(|cond| expression_included(expr, cond, negative_cond))
    });
}

fn expression_included(expr: &SubCondition, cond: &SubCondition, negative_cond: bool) -> bool {
    let normalize = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let (e, c) = (normalize(&expr.text), normalize(&cond.text));
    if negative_cond {
        // Covered when expr is the negation of a disjunct, or vice versa.
        e == format!("!{c}")
            || e == format!("!({c})")
            || c == format!("!{e}")
            || (e.starts_with('!') && c.starts_with('!') && e == c)
    } else {
        e == c
    }
}

/// Declaration stand-in for lowering.
#[derive(Clone, Debug, Default)]
pub struct Decl {
    pub kind: &'static str,
    pub name: String,
    pub type_name: String,
    pub text: String,
    pub children: Vec<Decl>,
    pub attributes: Vec<String>,
    pub condition: String,
    pub line: u32,
}

#[derive(Default)]
pub struct CodegenContext {
    pub builder: StringBuilder,
    pub errors: Vec<String>,
    pub classes: HashMap<String, ClassInfo>,
    pub conditions: StaticConditionStack,
    pub namespace_prefix: String,
    temp_counter: usize,
}

impl CodegenContext {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn line(&mut self, line_number: u32) {
        self.builder.push_str(&format!("\n#line {line_number}\n"));
    }
    pub fn jump_to(&mut self, tok: &Token) {
        self.line(tok.line);
        self.builder.push_str(&" ".repeat(tok.char_number as usize));
    }
    pub fn skip_text(&mut self, text: &str) {
        let ws = as_whitespace(text);
        self.builder.push_str(&ws);
    }

    pub fn get_temp_name(&mut self) -> String {
        let name = format!("_tmp{}", self.temp_counter);
        self.temp_counter += 1;
        name
    }
    pub fn temp_name(index: usize) -> String {
        format!("_tmp{index}")
    }

    /// Zero value literal for a type.
    pub fn zero_value(&self, type_id: &str) -> String {
        match type_id {
            "bool" => "false".to_string(),
            "float" | "half" => "0.0".to_string(),
            "int" | "uint" | "char" | "uchar" | "short" | "ushort" => "0".to_string(),
            other => {
                if let Some(cls) = self.classes.get(other) {
                    if cls.size == 0 {
                        return format!("{}_ctor_()", cls.identifier);
                    }
                }
                format!("{other}()")
            }
        }
    }

    pub fn default_value(&self, member: &MemberInfo, parent: &ClassInfo) -> String {
        if !member.default_value.is_empty() {
            return member.default_value.clone();
        }
        let _ = parent;
        self.zero_value(&member.type_id)
    }

    /// Float-vector type able to hold `member_size` bytes (union storage).
    pub fn size_to_float_vec_type_str(member_size: usize) -> &'static str {
        match member_size {
            0..=4 => "float",
            5..=8 => "float2",
            9..=12 => "float3",
            _ => "float4",
        }
    }

    pub fn union_ctor(&self, cls: &ClassInfo) -> String {
        format!(
            "{} {}_ctor_() {{ {} _r; return _r; }}",
            cls.identifier, cls.identifier, cls.identifier
        )
    }

    pub fn member_to_float(&self, member_type: &ClassInfo, access: &str) -> String {
        if member_type.identifier == "float" {
            access.to_string()
        } else {
            format!("float({access})")
        }
    }
    pub fn member_from_float(&self, member_type: &ClassInfo, access: &str) -> String {
        if member_type.identifier == "float" {
            access.to_string()
        } else {
            format!("{}({access})", member_type.identifier)
        }
    }

    /// SRT placeholder macros for a resource-table class.
    pub fn generate_srt_placeholder_macros(&mut self, cls: &ClassInfo) {
        let upper = to_uppercase(&cls.identifier);
        self.builder.push_str(&format!(
            "#define {upper}_PLACEHOLDER\n#undef {upper}_PLACEHOLDER\n"
        ));
    }

    /// Condition guard text for a scope/function (`#if` payload), empty
    /// when unconditional.
    pub fn condition_text(condition: &str) -> String {
        condition.trim().to_string()
    }

    /// Condition as a metadata lambda over compilation constants.
    pub fn parse_condition_as_lambda(condition: &str) -> String {
        let cond = condition.trim();
        if cond.is_empty() {
            String::new()
        } else {
            format!(", [](blender::Span<CompilationConstant> constants) {{ {cond} }}")
        }
    }

    /// Escape a qualified name into the flat IL namespace.
    pub fn escape_namespace_accessor(s: &str) -> String {
        s.replace("::", "_")
    }

    /// Check a resource condition against the static-branch stack;
    /// uncovered conjuncts are diagnosed.
    pub fn check_condition(&mut self, id: &str, expr: &str, scope: &str) {
        let missing = self.conditions.check_condition(expr, scope);
        for sub in missing {
            self.errors.push(format!(
                "ConditionAttributeNotChecked: {id} requires {}",
                sub.text
            ));
        }
    }

    /// Lower one local scope: dispatch per declaration kind, wrapping
    /// resource scopes in condition guards.
    pub fn local_scope(&mut self, decls: &[Decl], condition: &str) {
        let cond = Self::condition_text(condition);
        if !cond.is_empty() {
            self.builder.push_str(&format!("\n#if {cond}\n"));
        }
        for decl in decls {
            self.local_statement(decl);
        }
        if !cond.is_empty() {
            self.builder.push_str("\n#endif\n");
        }
    }

    pub fn local_statement(&mut self, decl: &Decl) {
        match decl.kind {
            "Namespace" => self.namespace_decl(decl),
            "ClassDecl" => self.class_decl(decl),
            "FuncDecl" | "FuncForwardDecl" => self.func_decl(decl),
            "VarDecl" => self.var_decl(decl),
            "ReturnStmt" => {
                self.builder.push_str(&format!("return {};\n", decl.text));
            }
            "IfStmt" => self.if_statement(decl),
            "ForLoop" | "WhileLoop" | "DoWhileLoop" => self.loop_statement(decl),
            "SwitchStmt" => self.switch_statement(decl),
            "TemplateInst" | "TemplateSpec" => {
                // Instantiations emit their specialized declarations.
                self.local_scope(&decl.children, "");
            }
            "Preprocessor" => {
                self.builder.push_str(&decl.text);
                self.builder.push_str("\n");
            }
            "LocalScope" => {
                self.builder.push_str("{\n");
                self.local_scope(&decl.children, &decl.condition);
                self.builder.push_str("}\n");
            }
            _ => {
                if !decl.text.is_empty() {
                    self.builder.push_str(&decl.text);
                    self.builder.push_str("\n");
                }
            }
        }
    }

    pub fn namespace_decl(&mut self, decl: &Decl) {
        // Namespaces are lowered by prefixing contained names.
        let saved = self.namespace_prefix.clone();
        for segment in decl.name.split("::").filter(|s| !s.is_empty()) {
            self.namespace_prefix.push_str(segment);
            self.namespace_prefix.push('_');
        }
        self.local_scope(&decl.children, "");
        self.namespace_prefix = saved;
    }

    pub fn class_decl(&mut self, decl: &Decl) {
        let name = format!("{}{}", self.namespace_prefix, decl.name);
        self.builder.push_str(&format!("struct {name} {{\n"));
        for child in &decl.children {
            match child.kind {
                "VarDecl" => {
                    self.builder
                        .push_str(&format!("  {} {};\n", child.type_name, child.name));
                }
                "FuncDecl" | "FuncForwardDecl" => self.func_decl(child),
                "ClassDecl" => self.class_decl(child),
                _ => self.local_statement(child),
            }
        }
        self.builder.push_str("};\n");
        if let Some(cls) = self.classes.get(&decl.name).cloned() {
            if cls.is_union {
                let ctor = self.union_ctor(&cls);
                self.builder.push_str(&ctor);
                self.builder.push_str("\n");
            }
        }
    }

    pub fn func_decl(&mut self, decl: &Decl) {
        let name = format!("{}{}", self.namespace_prefix, decl.name);
        let return_type = if decl.type_name.is_empty() { "void" } else { &decl.type_name };
        if decl.kind == "FuncForwardDecl" || decl.children.is_empty() {
            self.builder.push_str(&format!("{return_type} {name}();\n"));
            return;
        }
        self.builder.push_str(&format!("{return_type} {name}() {{\n"));
        self.local_scope(&decl.children, "");
        self.builder.push_str("}\n");
    }

    pub fn var_decl(&mut self, decl: &Decl) -> bool {
        let name = format!("{}{}", self.namespace_prefix, decl.name);
        if decl.text.is_empty() {
            self.builder
                .push_str(&format!("{} {};\n", decl.type_name, name));
        } else {
            self.builder
                .push_str(&format!("{} {} = {};\n", decl.type_name, name, decl.text));
        }
        true
    }

    pub fn if_statement(&mut self, decl: &Decl) {
        let is_static = decl.attributes.iter().any(|a| a == "static_branch");
        if is_static {
            self.conditions.push_positive_condition(&decl.condition, "");
        }
        self.builder.push_str(&format!("if ({}) {{\n", decl.condition));
        self.local_scope(&decl.children, "");
        self.builder.push_str("}\n");
        if is_static {
            self.conditions.pop_positive_condition();
        }
    }

    pub fn loop_statement(&mut self, decl: &Decl) {
        let keyword = match decl.kind {
            "WhileLoop" => "while",
            "DoWhileLoop" => "do",
            _ => "for",
        };
        self.builder.push_str(&format!("{keyword} ({}) {{\n", decl.condition));
        self.local_scope(&decl.children, "");
        self.builder.push_str("}\n");
    }

    pub fn switch_statement(&mut self, decl: &Decl) {
        self.builder.push_str(&format!("switch ({}) {{\n", decl.condition));
        self.local_scope(&decl.children, "");
        self.builder.push_str("}\n");
    }

    /// Expression generation over a token slice: identifiers are
    /// namespace-escaped, member/subscript/call suffixes preserved,
    /// increment/decrement rewritten via `to_token_string` in compound
    /// contexts by callers.
    pub fn expr(&self, tokens: &[Token]) -> CodegenResult {
        let mut text = String::new();
        for tok in tokens {
            text.push_str(&Self::escape_namespace_accessor(&tok.text));
            text.push_str(&tok.trailing);
        }
        CodegenResult::new(text.trim().to_string(), "err")
    }

    pub fn process(&mut self, decls: &[Decl]) -> String {
        self.local_scope(decls, "");
        self.builder.out.clone()
    }
}

/// Entry point mirroring `SourceProcessor::lower_bsl_to_il`: lower the
/// parsed declarations; any recorded error aborts with the diagnostics.
pub fn lower_bsl_to_il(decls: &[Decl]) -> Result<String, Vec<String>> {
    let mut ctx = CodegenContext::new();
    let text = ctx.process(decls);
    if ctx.errors.is_empty() {
        Ok(text)
    } else {
        Err(ctx.errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decl(kind: &'static str, name: &str) -> Decl {
        Decl { kind, name: name.to_string(), ..Default::default() }
    }

    #[test]
    fn token_helpers() {
        assert_eq!(to_uppercase("foo_bar"), "FOO_BAR");
        assert_eq!(strip_assignment(TokenType::AssignMul), TokenType::Multiply);
        assert_eq!(strip_assignment(TokenType::Plus), TokenType::Invalid);
        assert_eq!(to_token_string(TokenType::Increment), "+1");
        assert_eq!(to_token_string(TokenType::LShift), " << ");
        assert_eq!(CodegenContext::escape_namespace_accessor("a::b::c"), "a_b_c");
        assert_eq!(as_whitespace("ab\ncd"), "\n  ");
    }

    #[test]
    fn this_override_and_cast() {
        let mut table = HashMap::new();
        let base = ClassInfo { identifier: "Base".into(), original: "Base".into(), size: 16, ..Default::default() };
        let derived = ClassInfo {
            identifier: "Derived".into(),
            original: "Derived".into(),
            size: 32,
            base_classes: vec!["Base".into()],
            ..Default::default()
        };
        let empty = ClassInfo { identifier: "Empty".into(), size: 0, ..Default::default() };
        table.insert("Base".into(), base.clone());
        table.insert("Derived".into(), derived.clone());
        table.insert("Empty".into(), empty.clone());
        assert_eq!(this_identifier_override(&table, &derived, &base, "this_"), "this_._Base");
        assert_eq!(this_identifier_override(&table, &derived, &empty, "this_"), "Empty_ctor_()");
        let mut result = CodegenResult::new("x", "Derived");
        let mut errors = Vec::new();
        result.cast(&table, false, &base, &mut errors);
        assert_eq!(result.text, "x._Base");
        assert!(errors.is_empty());
        let mut ptr = CodegenResult::new("p", "Derived");
        ptr.is_ptr = true;
        ptr.cast(&table, false, &base, &mut errors);
        assert!(errors[0].contains("InvalidPointerCast"));
    }

    #[test]
    fn static_condition_coverage() {
        let mut stack = StaticConditionStack::default();
        stack.push_positive_condition("USE_A && USE_B", "main");
        assert!(stack.check_condition("USE_A", "main").is_empty());
        let missing = stack.check_condition("USE_A && USE_C", "main");
        assert_eq!(missing.len(), 1);
        assert_eq!(missing[0].text, "USE_C");
        stack.pop_positive_condition();
        stack.push_negative_condition("USE_A || USE_B", "main");
        assert!(stack.check_condition("!USE_A", "main").is_empty());
    }

    #[test]
    fn lowering_prefixes_namespaces_and_guards() {
        let mut func = decl("FuncDecl", "main");
        func.type_name = "void".into();
        let mut ret = decl("ReturnStmt", "");
        ret.text = String::new();
        func.children = vec![ret];
        let mut ns = decl("Namespace", "a::b");
        ns.children = vec![func];
        let text = lower_bsl_to_il(&[ns]).unwrap();
        assert!(text.contains("void a_b_main()"), "{text}");

        let mut ctx = CodegenContext::new();
        let mut var = decl("VarDecl", "x");
        var.type_name = "float".into();
        ctx.local_scope(&[var], "USE_X");
        assert!(ctx.builder.out.contains("#if USE_X"));
        assert!(ctx.builder.out.contains("#endif"));
    }

    #[test]
    fn zero_and_temp_helpers() {
        let ctx = CodegenContext::new();
        assert_eq!(ctx.zero_value("float"), "0.0");
        assert_eq!(ctx.zero_value("bool"), "false");
        assert_eq!(CodegenContext::temp_name(3), "_tmp3");
        assert_eq!(CodegenContext::size_to_float_vec_type_str(12), "float3");
        assert_eq!(
            CodegenContext::parse_condition_as_lambda("USE_X"),
            ", [](blender::Span<CompilationConstant> constants) { USE_X }"
        );
        assert_eq!(CodegenContext::parse_condition_as_lambda(""), "");
    }
}
