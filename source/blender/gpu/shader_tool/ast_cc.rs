//! Rust mirror of `source/blender/gpu/shader_tool/ast.cc`.
//! Node handle implementation: sibling/parent/child navigation, token
//! ranges and text, AST pretty-printing, and node-type names.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/ast.cc";
pub const ORIGINAL_LINES: u32 = 534;
pub const STATUS: &str = "written-partial: token/parser machinery and stdout printing are stand-ins (print_ast returns a String); traversal, location, type names and display rules are exact";

pub type TokenId = i32;
pub type NodeId = i32;

/// `NodeType` in upstream declaration order (subset used by the .cc
/// tables is the full set; order matches ast.hh).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum NodeType {
    #[default]
    Invalid = 0,
    TranslationUnit, Preprocessor, Namespace, NamespaceSeparator, ClassDecl,
    AccessSpecifier, PureSpecifier, VirtualSpecifier, DefaultedBody,
    DeletedBody, EnumValue, Id, IdQualified, IdType, Const, Constexpr,
    Pointer, Reference, AssignStmt, PipelineDecl, VarDecl, Declarator,
    StaticStmt, VirtualStmt, BitField, FuncDecl, FuncForwardDecl, FuncArgList,
    FuncArg, FuncParamList, FuncCall, TemplateDecl, TemplateArgList,
    TemplateArg, TemplateParamList, TemplateSpec, TemplateInst,
    TemplateExplicit, LocalScope, ArrayDecl, Subscript, AttrList, Attr, Expr,
    ContinueStmt, BreakStmt, ReturnStmt, UsingStmt, LocalStmt, LocalVar,
    SwitchStmt, SwitchCase, ForLoop, WhileLoop, DoWhileLoop, Condition,
    IfStmt, ElseIfStmt, ElseStmt, InitializerList, DesignatedInitializer,
    Initializer, StringConst, ExprSub, NumConst, Op, OpDeref, Constructor,
    StructuredBinding,
}

/// Enumerator name (`to_string(NodeType)`), `"Error"` out of range.
pub fn node_type_name(ty: NodeType) -> &'static str {
    match ty {
        NodeType::Invalid => "Invalid",
        NodeType::TranslationUnit => "TranslationUnit",
        NodeType::Preprocessor => "Preprocessor",
        NodeType::Namespace => "Namespace",
        NodeType::NamespaceSeparator => "NamespaceSeparator",
        NodeType::ClassDecl => "ClassDecl",
        NodeType::AccessSpecifier => "AccessSpecifier",
        NodeType::PureSpecifier => "PureSpecifier",
        NodeType::VirtualSpecifier => "VirtualSpecifier",
        NodeType::DefaultedBody => "DefaultedBody",
        NodeType::DeletedBody => "DeletedBody",
        NodeType::EnumValue => "EnumValue",
        NodeType::Id => "Id",
        NodeType::IdQualified => "IdQualified",
        NodeType::IdType => "IdType",
        NodeType::Const => "Const",
        NodeType::Constexpr => "Constexpr",
        NodeType::Pointer => "Pointer",
        NodeType::Reference => "Reference",
        NodeType::AssignStmt => "AssignStmt",
        NodeType::PipelineDecl => "PipelineDecl",
        NodeType::VarDecl => "VarDecl",
        NodeType::Declarator => "Declarator",
        NodeType::StaticStmt => "StaticStmt",
        NodeType::VirtualStmt => "VirtualStmt",
        NodeType::BitField => "BitField",
        NodeType::FuncDecl => "FuncDecl",
        NodeType::FuncForwardDecl => "FuncForwardDecl",
        NodeType::FuncArgList => "FuncArgList",
        NodeType::FuncArg => "FuncArg",
        NodeType::FuncParamList => "FuncParamList",
        NodeType::FuncCall => "FuncCall",
        NodeType::TemplateDecl => "TemplateDecl",
        NodeType::TemplateArgList => "TemplateArgList",
        NodeType::TemplateArg => "TemplateArg",
        NodeType::TemplateParamList => "TemplateParamList",
        NodeType::TemplateSpec => "TemplateSpec",
        NodeType::TemplateInst => "TemplateInst",
        NodeType::TemplateExplicit => "TemplateExplicit",
        NodeType::LocalScope => "LocalScope",
        NodeType::ArrayDecl => "ArrayDecl",
        NodeType::Subscript => "Subscript",
        NodeType::AttrList => "AttrList",
        NodeType::Attr => "Attr",
        NodeType::Expr => "Expr",
        NodeType::ContinueStmt => "ContinueStmt",
        NodeType::BreakStmt => "BreakStmt",
        NodeType::ReturnStmt => "ReturnStmt",
        NodeType::UsingStmt => "UsingStmt",
        NodeType::LocalStmt => "LocalStmt",
        NodeType::LocalVar => "LocalVar",
        NodeType::SwitchStmt => "SwitchStmt",
        NodeType::SwitchCase => "SwitchCase",
        NodeType::ForLoop => "ForLoop",
        NodeType::WhileLoop => "WhileLoop",
        NodeType::DoWhileLoop => "DoWhileLoop",
        NodeType::Condition => "Condition",
        NodeType::IfStmt => "IfStmt",
        NodeType::ElseIfStmt => "ElseIfStmt",
        NodeType::ElseStmt => "ElseStmt",
        NodeType::InitializerList => "InitializerList",
        NodeType::DesignatedInitializer => "DesignatedInitializer",
        NodeType::Initializer => "Initializer",
        NodeType::StringConst => "StringConst",
        NodeType::ExprSub => "ExprSub",
        NodeType::NumConst => "NumConst",
        NodeType::Op => "Op",
        NodeType::OpDeref => "OpDeref",
        NodeType::Constructor => "Constructor",
        NodeType::StructuredBinding => "StructuredBinding",
    }
}

/// Node types whose front token text is shown in `print_ast`.
pub fn display_type(ty: NodeType) -> bool {
    matches!(ty, NodeType::OpDeref | NodeType::AccessSpecifier
        | NodeType::ClassDecl | NodeType::Reference | NodeType::Id
        | NodeType::IdQualified | NodeType::Attr | NodeType::StringConst
        | NodeType::NumConst | NodeType::Op)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TokenKind { #[default] Other, Enum, Class, Union, Colon, Namespace }
#[derive(Clone, Debug, Default)]
pub struct TokenInfo {
    pub kind: TokenKind,
    pub text: String,
    pub filename: String,
    pub line_number: i32,
    pub char_number: i32,
    /// Source slice including trailing whitespace (`str_full`).
    pub full_text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeData {
    pub node_type: NodeType,
    pub front: TokenId,
    pub back: TokenId,
    pub parent: NodeId,
    pub prev: NodeId,
    pub next: NodeId,
    pub child_first: NodeId,
    pub child_last: NodeId,
}
impl Default for NodeData {
    fn default() -> Self {
        Self { node_type: NodeType::Invalid, front: -1, back: -1, parent: -1,
               prev: -1, next: -1, child_first: -1, child_last: -1 }
    }
}
impl NodeData {
    /// `filename:line:char+1` of the front token.
    pub fn location(&self, ast: &Ast) -> String {
        match ast.tokens.get(self.front as usize) {
            Some(tok) => format!("{}:{}:{}", tok.filename, tok.line_number,
                                 tok.char_number + 1),
            None => String::new(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Ast {
    pub nodes: Vec<NodeData>,
    pub tokens: Vec<TokenInfo>,
}
impl Ast {
    pub fn add_node(&mut self, parent_id: NodeId, token_index: TokenId,
                    node_type: NodeType) -> NodeId {
        let id = self.nodes.len() as NodeId;
        let mut data = NodeData { node_type, front: token_index, back: token_index,
                                  parent: parent_id, ..NodeData::default() };
        if parent_id != -1 {
            let last = self.nodes[parent_id as usize].child_last;
            if last != -1 {
                self.nodes[last as usize].next = id;
                data.prev = last;
            }
            let parent = &mut self.nodes[parent_id as usize];
            if parent.child_first == -1 { parent.child_first = id; }
            parent.child_last = id;
        }
        self.nodes.push(data);
        id
    }
    pub fn root(&self) -> Node<'_> { Node { ast: self, id: 0 } }
    pub fn node(&self, id: NodeId) -> Node<'_> { Node { ast: self, id } }
}

/// Typeless node handle; invalid nodes report `NodeType::Invalid`.
#[derive(Clone, Copy, Debug)]
pub struct Node<'a> { pub ast: &'a Ast, pub id: NodeId }
impl<'a> Node<'a> {
    pub fn invalid(ast: &'a Ast) -> Self { Self { ast, id: -1 } }
    pub fn is_valid(&self) -> bool { self.id != -1 }
    pub fn data(&self) -> Option<&'a NodeData> {
        if self.is_valid() { self.ast.nodes.get(self.id as usize) } else { None }
    }
    pub fn node_type(&self) -> NodeType {
        self.data().map_or(NodeType::Invalid, |d| d.node_type)
    }
    fn wrap(&self, id: NodeId) -> Self { Self { ast: self.ast, id } }
    pub fn prev(&self) -> Self {
        self.data().map_or(Self::invalid(self.ast), |d| self.wrap(d.prev))
    }
    pub fn next(&self) -> Self {
        self.data().map_or(Self::invalid(self.ast), |d| self.wrap(d.next))
    }
    pub fn parent(&self) -> Self {
        self.data().map_or(Self::invalid(self.ast), |d| self.wrap(d.parent))
    }
    pub fn child_first(&self) -> Self {
        self.data().map_or(Self::invalid(self.ast), |d| self.wrap(d.child_first))
    }
    pub fn child_last(&self) -> Self {
        self.data().map_or(Self::invalid(self.ast), |d| self.wrap(d.child_last))
    }
    pub fn prev_of(&self, ty: NodeType) -> Self {
        let mut node = self.prev();
        while node.is_valid() && node.node_type() != ty { node = node.prev(); }
        node
    }
    pub fn next_of(&self, ty: NodeType) -> Self {
        let mut node = self.next();
        while node.is_valid() && node.node_type() != ty { node = node.next(); }
        node
    }
    pub fn parent_of(&self, ty: NodeType) -> Self {
        let mut node = self.parent();
        while node.is_valid() && node.node_type() != ty { node = node.parent(); }
        node
    }
    pub fn children(&self) -> Vec<Self> {
        let mut out = Vec::new();
        let mut node = self.child_first();
        while node.is_valid() { out.push(node); node = node.next(); }
        out
    }
    pub fn child_count(&self) -> usize { self.children().len() }
    /// No children. (Upstream dereferences data unconditionally; an
    /// invalid node reports empty here instead of crashing.)
    pub fn is_empty(&self) -> bool {
        self.data().map_or(true, |d| d.child_first == -1)
    }
    /// `child_first == child_last` — true for a single child, and
    /// (upstream quirk) also when there are no children at all.
    pub fn has_single_child(&self) -> bool {
        self.data().is_some_and(|d| d.child_first == d.child_last)
    }
    pub fn front_token(&self) -> Option<&'a TokenInfo> {
        self.data().and_then(|d| self.ast.tokens.get(d.front as usize))
    }
    pub fn back_token(&self) -> Option<&'a TokenInfo> {
        self.data().and_then(|d| self.ast.tokens.get(d.back as usize))
    }
    pub fn front_index(&self) -> TokenId { self.data().map_or(-1, |d| d.front) }
    pub fn back_index(&self) -> TokenId { self.data().map_or(-1, |d| d.back) }
    /// Source text spanning front..=back tokens.
    pub fn text(&self) -> String {
        match self.data() {
            Some(d) if d.front >= 0 && d.back >= d.front => self.ast.tokens
                [d.front as usize..=d.back as usize].iter()
                .map(|t| t.text.as_str()).collect::<Vec<_>>().join(" "),
            _ => String::new(),
        }
    }
    /// Like `text`, including trailing whitespace of the back token.
    pub fn text_full(&self) -> String {
        match self.data() {
            Some(d) if d.front >= 0 && d.back >= d.front => {
                let mut out = self.ast.tokens[d.front as usize..d.back as usize]
                    .iter().map(|t| t.full_text.as_str()).collect::<String>();
                if let Some(tok) = self.ast.tokens.get(d.back as usize) {
                    out.push_str(&tok.full_text);
                }
                out
            }
            _ => String::new(),
        }
    }
    pub fn location(&self) -> String {
        self.data().map_or(String::new(), |d| d.location(self.ast))
    }

    /// Recursive tree dump. Upstream prints to stdout and only when
    /// called on the translation-unit root (`nodes[0].parent == -1`);
    /// here the dump is returned as a string.
    pub fn print_ast(&self) -> String {
        if self.ast.nodes.first().is_none_or(|n| n.parent != -1)
            || self.id < 0 || self.id as usize >= self.ast.nodes.len() {
            return String::new();
        }
        let mut out = String::new();
        self.print_ast_inner("", true, &mut out);
        out
    }
    fn print_ast_inner(&self, prefix: &str, is_last: bool, out: &mut String) {
        let location = self.location();
        let branch = if is_last { "└─" } else { "├─" };
        let mut line = format!("{location:<55}{prefix}{branch}o {}",
                               node_type_name(self.node_type()));
        if display_type(self.node_type()) {
            if let Some(tok) = self.front_token() {
                line.push(' ');
                line.push_str(&tok.text);
            }
        }
        out.push_str(&line);
        out.push('\n');
        let child_prefix = format!("{prefix}{}", if is_last { "  " } else { "│ " });
        let children = self.children();
        let count = children.len();
        for (index, child) in children.iter().enumerate() {
            child.print_ast_inner(&child_prefix, index + 1 == count, out);
        }
    }
}

/// `FuncParamList::is_empty`: adjacent front/back tokens `()`.
pub fn func_param_list_is_empty(node: Node<'_>) -> bool {
    node.back_index() - node.front_index() == 1
}

/// `StructuredBinding::tmp_id`: `"_" + (front - parent.front)`.
pub fn structured_binding_tmp_id(node: Node<'_>) -> String {
    format!("_{}", node.front_index() - node.parent().front_index())
}

/// `UsingStmt::is_namespace`: token after `using` is `namespace`.
pub fn using_is_namespace(node: Node<'_>) -> bool {
    node.front_index() >= 0 && node.ast.tokens
        .get(node.front_index() as usize + 1)
        .is_some_and(|t| t.kind == TokenKind::Namespace)
}

/// `ClassDecl` token checks + identifier/parent-class resolution.
pub struct ClassDeclInfo<'a> { pub node: Node<'a> }
impl<'a> ClassDeclInfo<'a> {
    pub fn is_enum(&self) -> bool {
        self.node.front_token().is_some_and(|t| t.kind == TokenKind::Enum)
    }
    pub fn is_enum_class(&self) -> bool {
        self.node.ast.tokens.get(self.node.front_index() as usize + 1)
            .is_some_and(|t| t.kind == TokenKind::Class)
    }
    pub fn is_union(&self) -> bool {
        self.node.front_token().is_some_and(|t| t.kind == TokenKind::Union)
    }
    fn first_id_qualified(&self) -> Node<'a> {
        let mut node = self.node.child_first();
        while node.is_valid() && node.node_type() != NodeType::IdQualified {
            node = node.next();
        }
        node
    }
    fn prev_is_colon(&self) -> bool {
        let node = self.first_id_qualified();
        node.front_index() > 0 && self.node.ast.tokens
            .get(node.front_index() as usize - 1)
            .is_some_and(|t| t.kind == TokenKind::Colon)
    }
    /// First qualified id, unless it follows a colon (then it is the
    /// parent class and this decl is anonymous).
    pub fn identifier(&self) -> Node<'a> {
        if self.prev_is_colon() { Node::invalid(self.node.ast) }
        else { self.first_id_qualified() }
    }
    pub fn parent_class(&self) -> Node<'a> {
        let node = self.first_id_qualified();
        if self.prev_is_colon() { node } else { node.next() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Ast {
        let mut ast = Ast::default();
        ast.tokens = ["struct", "Foo", "{", "int", "x", "}", ";"].iter()
            .enumerate().map(|(i, t)| TokenInfo {
                text: t.to_string(), full_text: format!("{t} "),
                filename: "test.hh".to_string(), line_number: 1,
                char_number: i as i32 * 2, ..Default::default()
            }).collect();
        let root = ast.add_node(-1, 0, NodeType::TranslationUnit);
        let class = ast.add_node(root, 0, NodeType::ClassDecl);
        let idq = ast.add_node(class, 1, NodeType::IdQualified);
        ast.add_node(idq, 1, NodeType::Id);
        let body = ast.add_node(class, 2, NodeType::LocalScope);
        let var = ast.add_node(body, 3, NodeType::VarDecl);
        ast.nodes[var as usize].back = 4;
        ast
    }
    #[test]
    fn navigation_and_text() {
        let ast = fixture();
        let class = ast.root().child_first();
        assert_eq!(class.node_type(), NodeType::ClassDecl);
        assert_eq!(class.child_count(), 2);
        assert!(!class.has_single_child());
        assert!(class.child_first().has_single_child());
        assert_eq!(class.location(), "test.hh:1:1");
        let var = ast.nodes.iter().position(
            |n| n.node_type() == NodeType::VarDecl).unwrap();
        assert_eq!(ast.node(var as NodeId).text(), "int x");
        assert_eq!(Node::invalid(&ast).node_type(), NodeType::Invalid);
    }
    #[test]
    fn print_ast_and_names() {
        let ast = fixture();
        let dump = ast.root().print_ast();
        assert!(dump.contains("TranslationUnit"));
        assert!(dump.contains("ClassDecl struct"));
        assert!(dump.contains("Id Foo"));
        assert_eq!(node_type_name(NodeType::StructuredBinding),
                   "StructuredBinding");
        assert!(display_type(NodeType::Id));
        assert!(!display_type(NodeType::VarDecl));
        assert!(!display_type(NodeType::Invalid));
    }
    #[test]
    fn class_decl_checks() {
        let mut ast = fixture();
        ast.tokens[0].kind = TokenKind::Enum;
        ast.tokens[1].kind = TokenKind::Class;
        let info = ClassDeclInfo { node: ast.root().child_first() };
        assert!(info.is_enum());
        assert!(info.is_enum_class());
        assert!(!info.is_union());
    }
}
