//! Rust mirror of `source/blender/gpu/shader_tool/ast.hh`.
//! Immutable AST arena: node data with parent/sibling/child links and
//! token ranges, typeless `Node` handle, and typed node wrappers with
//! their accessors. Traversal is source-order based, as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/ast.hh";
pub const ORIGINAL_LINES: u32 = 1501;
pub const STATUS: &str = "written";

pub type TokenId = i32;
pub type NodeId = i32;

/// `NodeType` in upstream declaration order (char-backed upstream).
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
impl NodeType {
    pub const COUNT: i8 = 70;
    pub fn from_i8(v: i8) -> Self {
        match v {
            0 => Self::Invalid, 1 => Self::TranslationUnit, 2 => Self::Preprocessor,
            3 => Self::Namespace, 4 => Self::NamespaceSeparator, 5 => Self::ClassDecl,
            6 => Self::AccessSpecifier, 7 => Self::PureSpecifier,
            8 => Self::VirtualSpecifier, 9 => Self::DefaultedBody,
            10 => Self::DeletedBody, 11 => Self::EnumValue, 12 => Self::Id,
            13 => Self::IdQualified, 14 => Self::IdType, 15 => Self::Const,
            16 => Self::Constexpr, 17 => Self::Pointer, 18 => Self::Reference,
            19 => Self::AssignStmt, 20 => Self::PipelineDecl, 21 => Self::VarDecl,
            22 => Self::Declarator, 23 => Self::StaticStmt, 24 => Self::VirtualStmt,
            25 => Self::BitField, 26 => Self::FuncDecl, 27 => Self::FuncForwardDecl,
            28 => Self::FuncArgList, 29 => Self::FuncArg, 30 => Self::FuncParamList,
            31 => Self::FuncCall, 32 => Self::TemplateDecl, 33 => Self::TemplateArgList,
            34 => Self::TemplateArg, 35 => Self::TemplateParamList,
            36 => Self::TemplateSpec, 37 => Self::TemplateInst,
            38 => Self::TemplateExplicit, 39 => Self::LocalScope,
            40 => Self::ArrayDecl, 41 => Self::Subscript, 42 => Self::AttrList,
            43 => Self::Attr, 44 => Self::Expr, 45 => Self::ContinueStmt,
            46 => Self::BreakStmt, 47 => Self::ReturnStmt, 48 => Self::UsingStmt,
            49 => Self::LocalStmt, 50 => Self::LocalVar, 51 => Self::SwitchStmt,
            52 => Self::SwitchCase, 53 => Self::ForLoop, 54 => Self::WhileLoop,
            55 => Self::DoWhileLoop, 56 => Self::Condition, 57 => Self::IfStmt,
            58 => Self::ElseIfStmt, 59 => Self::ElseStmt, 60 => Self::InitializerList,
            61 => Self::DesignatedInitializer, 62 => Self::Initializer,
            63 => Self::StringConst, 64 => Self::ExprSub, 65 => Self::NumConst,
            66 => Self::Op, 67 => Self::OpDeref, 68 => Self::Constructor,
            69 => Self::StructuredBinding,
            _ => Self::Invalid,
        }
    }
}

/// Token kinds the AST accessors compare against.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TokenKind { #[default] Other, Enum, Class, Union, Colon, Namespace }
#[derive(Clone, Debug, Default)]
pub struct TokenInfo {
    pub kind: TokenKind,
    pub text: String,
    pub filename: String,
    pub line_number: i32,
    pub char_number: i32,
}

/// Immutable AST node data. Nodes are stored in source order and cannot
/// overlap their neighbours.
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
    /// `location`: `file:line:char+1` of the front token.
    pub fn location(&self, ast: &Ast) -> String {
        match ast.tokens.get(self.front as usize) {
            Some(tok) => format!("{}:{}:{}", tok.filename, tok.line_number,
                                 tok.char_number + 1),
            None => String::new(),
        }
    }
}

/// Parser stand-in owning the arena + tokens.
#[derive(Clone, Debug, Default)]
pub struct Ast {
    pub nodes: Vec<NodeData>,
    pub tokens: Vec<TokenInfo>,
    pub source: String,
}
impl Ast {
    /// Append a node, linking it as the last child of `parent_id`
    /// (upstream `NodeData` constructor).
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
    pub fn token_text(&self, front: TokenId, back: TokenId) -> String {
        if front < 0 || back < front { return String::new(); }
        self.tokens[front as usize..=back as usize].iter()
            .map(|t| t.text.as_str()).collect::<Vec<_>>().join(" ")
    }
}

/// Typeless read-only node handle; `id == -1` is invalid.
#[derive(Clone, Copy)]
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
    pub fn child_first_of(&self, ty: NodeType) -> Self {
        let node = self.child_first();
        if node.node_type() == ty { node } else { node.next_of(ty) }
    }
    pub fn child_last_of(&self, ty: NodeType) -> Self {
        let node = self.child_last();
        if node.node_type() == ty { node } else { node.prev_of(ty) }
    }
    pub fn children(&self) -> Vec<Self> {
        let mut out = Vec::new();
        let mut node = self.child_first();
        while node.is_valid() { out.push(node); node = node.next(); }
        out
    }
    pub fn children_of_type(&self, ty: NodeType) -> Vec<Self> {
        self.children().into_iter().filter(|n| n.node_type() == ty).collect()
    }
    pub fn child_count(&self) -> usize { self.children().len() }
    pub fn is_empty(&self) -> bool {
        self.data().is_some_and(|d| d.child_first == -1)
    }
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
    pub fn text(&self) -> String {
        self.data().map_or(String::new(),
            |d| self.ast.token_text(d.front, d.back))
    }
    fn find_recursion_end(&self) -> Self {
        if self.next().is_valid() { return self.next(); }
        let mut node = *self;
        while node.is_valid() {
            node = node.parent();
            if node.next().is_valid() { return node.next(); }
        }
        let mut node = *self;
        while node.is_valid() {
            node = node.child_last();
            if node.is_valid() && !node.child_last().is_valid() {
                return self.wrap(node.id + 1);
            }
        }
        *self
    }
    /// Descendants of a type, in source order (contiguous id range
    /// between the first child and the recursion end).
    pub fn descendants_of_type(&self, ty: NodeType) -> Vec<Self> {
        let first = self.child_first();
        if !first.is_valid() { return Vec::new(); }
        let end = self.find_recursion_end();
        let end_id = if end.is_valid() { end.id }
                     else { self.ast.nodes.len() as NodeId };
        (first.id..end_id.min(self.ast.nodes.len() as NodeId))
            .map(|id| self.wrap(id))
            .filter(|n| n.node_type() == ty)
            .collect()
    }
}
impl std::fmt::Debug for Node<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Node({:?} #{})", self.node_type(), self.id)
    }
}
impl PartialEq<NodeType> for Node<'_> {
    fn eq(&self, other: &NodeType) -> bool { self.node_type() == *other }
}

/// Typed node wrapper: construction from a wrong-typed node yields an
/// invalid node (upstream `NODE_COMMON`).
macro_rules! typed_node {
    ($name:ident) => {
        #[derive(Clone, Copy, Debug)]
        pub struct $name<'a>(pub Node<'a>);
        impl<'a> $name<'a> {
            pub const NODE_TYPE: NodeType = NodeType::$name;
            pub fn from_node(node: Node<'a>) -> Self {
                if node.node_type() == Self::NODE_TYPE { Self(node) }
                else { Self(Node::invalid(node.ast)) }
            }
            pub fn node(&self) -> Node<'a> { self.0 }
            pub fn is_valid(&self) -> bool { self.0.is_valid() }
        }
        impl<'a> From<Node<'a>> for $name<'a> {
            fn from(node: Node<'a>) -> Self { Self::from_node(node) }
        }
    };
}
typed_node!(Preprocessor);
typed_node!(NumConst);
typed_node!(Id);
typed_node!(IdQualified);
typed_node!(TemplateParamList);
typed_node!(OpDeref);
typed_node!(StaticStmt);
typed_node!(VirtualStmt);
typed_node!(AccessSpecifier);
typed_node!(PureSpecifier);
typed_node!(VirtualSpecifier);
typed_node!(DefaultedBody);
typed_node!(DeletedBody);
typed_node!(TemplateExplicit);
typed_node!(TemplateSpec);
typed_node!(TemplateInst);
typed_node!(TemplateArg);
typed_node!(TemplateArgList);
typed_node!(TemplateDecl);
typed_node!(Const);
typed_node!(Constexpr);
typed_node!(Reference);
typed_node!(Pointer);
typed_node!(Expr);
typed_node!(ExprSub);
typed_node!(LocalVar);
typed_node!(ReturnStmt);
typed_node!(IdType);
typed_node!(UsingStmt);
typed_node!(Subscript);
typed_node!(ArrayDecl);
typed_node!(Initializer);
typed_node!(InitializerList);
typed_node!(Constructor);
typed_node!(Attr);
typed_node!(AttrList);
typed_node!(LocalStmt);
typed_node!(AssignStmt);
typed_node!(DesignatedInitializer);
typed_node!(StructuredBinding);
typed_node!(BitField);
typed_node!(Declarator);
typed_node!(VarDecl);
typed_node!(FuncArg);
typed_node!(FuncArgList);
typed_node!(FuncParamList);
typed_node!(FuncForwardDecl);
typed_node!(FuncDecl);
typed_node!(FuncCall);
typed_node!(PipelineDecl);
typed_node!(EnumValue);
typed_node!(LocalScope);
typed_node!(Condition);
typed_node!(IfStmt);
typed_node!(ElseIfStmt);
typed_node!(ElseStmt);
typed_node!(ForLoop);
typed_node!(WhileLoop);
typed_node!(DoWhileLoop);
typed_node!(SwitchStmt);
typed_node!(SwitchCase);
typed_node!(ClassDecl);
typed_node!(Namespace);

impl<'a> Id<'a> {
    pub fn next_id(&self) -> Id<'a> {
        let mut next = self.0.next();
        if next.node_type() == NodeType::TemplateParamList { next = next.next(); }
        if next.node_type() == NodeType::NamespaceSeparator {
            Id::from_node(next.next())
        } else { Id(Node::invalid(self.0.ast)) }
    }
    pub fn is_namespace(&self) -> bool { self.next_id().is_valid() }
    pub fn template_params(&self) -> TemplateParamList<'a> {
        TemplateParamList::from_node(self.0.next())
    }
}
impl<'a> IdQualified<'a> {
    pub fn has_namespace(&self) -> bool {
        self.0.child_first_of(NodeType::NamespaceSeparator).is_valid()
    }
    pub fn is_global(&self) -> bool {
        self.0.child_first().node_type() == NodeType::NamespaceSeparator
    }
    pub fn name(&self) -> Id<'a> { Id::from_node(self.0.child_last_of(NodeType::Id)) }
    pub fn namespace_start(&self) -> Id<'a> {
        Id::from_node(self.0.child_first_of(NodeType::Id))
    }
    pub fn template_params(&self) -> TemplateParamList<'a> {
        TemplateParamList::from_node(self.0.child_last_of(NodeType::TemplateParamList))
    }
}
impl<'a> TemplateSpec<'a> {
    pub fn is_function(&self) -> bool {
        self.0.child_last().node_type() == NodeType::FuncDecl
    }
    pub fn is_class(&self) -> bool {
        self.0.child_last().node_type() == NodeType::ClassDecl
    }
    pub fn decl(&self) -> Node<'a> { self.0.child_last() }
    pub fn parameters(&self) -> TemplateParamList<'a> {
        let node = self.0.child_last();
        match node.node_type() {
            NodeType::ClassDecl => ClassDecl::from_node(node).identifier().template_params(),
            NodeType::FuncDecl => FuncDecl::from_node(node).identifier().template_params(),
            _ => TemplateParamList(Node::invalid(self.0.ast)),
        }
    }
}
impl<'a> TemplateInst<'a> {
    pub fn is_function(&self) -> bool {
        self.0.child_last().node_type() == NodeType::FuncForwardDecl
    }
    pub fn is_class(&self) -> bool {
        self.0.child_last().node_type() == NodeType::ClassDecl
    }
    pub fn decl(&self) -> Node<'a> { self.0.child_last() }
    pub fn parameters(&self) -> TemplateParamList<'a> {
        let node = self.0.child_last();
        match node.node_type() {
            NodeType::ClassDecl => ClassDecl::from_node(node).identifier().template_params(),
            NodeType::FuncForwardDecl =>
                FuncForwardDecl::from_node(node).identifier().template_params(),
            _ => TemplateParamList(Node::invalid(self.0.ast)),
        }
    }
}
impl<'a> TemplateArg<'a> {
    pub fn ty(&self) -> IdQualified<'a> { IdQualified::from_node(self.0.child_first()) }
    pub fn identifier(&self) -> IdQualified<'a> {
        IdQualified::from_node(self.0.child_last())
    }
}
impl<'a> TemplateDecl<'a> {
    pub fn arguments(&self) -> TemplateArgList<'a> {
        TemplateArgList::from_node(self.0.child_first())
    }
    pub fn is_function(&self) -> bool {
        self.0.child_last().node_type() == NodeType::FuncDecl
    }
    pub fn is_class(&self) -> bool {
        self.0.child_last().node_type() == NodeType::ClassDecl
    }
    pub fn decl(&self) -> Node<'a> { self.0.child_last() }
}
impl<'a> ExprSub<'a> {
    pub fn expr(&self) -> Expr<'a> { Expr::from_node(self.0.child_first()) }
}
impl<'a> LocalVar<'a> {
    pub fn identifier(&self) -> IdQualified<'a> {
        IdQualified::from_node(self.0.child_first())
    }
}
impl<'a> ReturnStmt<'a> {
    pub fn expression(&self) -> Expr<'a> { Expr::from_node(self.0.child_last()) }
}
impl<'a> IdType<'a> {
    pub fn constant(&self) -> Const<'a> {
        Const::from_node(self.0.child_first_of(NodeType::Const))
    }
    pub fn constant_expr(&self) -> Constexpr<'a> {
        Constexpr::from_node(self.0.child_first_of(NodeType::Constexpr))
    }
    pub fn is_const(&self) -> bool { self.constant().is_valid() }
    pub fn is_constexpr(&self) -> bool { self.constant_expr().is_valid() }
    pub fn is_static(&self) -> bool {
        self.0.child_first_of(NodeType::StaticStmt).is_valid()
    }
    pub fn identifier(&self) -> IdQualified<'a> {
        IdQualified::from_node(self.0.child_first_of(NodeType::IdQualified))
    }
    pub fn reference(&self) -> Reference<'a> {
        Reference::from_node(self.0.child_first_of(NodeType::Reference))
    }
    pub fn decltype_expr(&self) -> Expr<'a> {
        Expr::from_node(self.0.child_first_of(NodeType::Expr))
    }
    pub fn is_decltype(&self) -> bool { self.decltype_expr().is_valid() }
}
impl<'a> UsingStmt<'a> {
    pub fn is_namespace(&self) -> bool {
        self.0.front_index() >= 0 && self.0.ast.tokens
            .get(self.0.front_index() as usize + 1)
            .is_some_and(|t| t.kind == TokenKind::Namespace)
    }
    pub fn identifier(&self) -> IdQualified<'a> {
        IdQualified::from_node(self.0.child_first())
    }
    pub fn aliased(&self) -> IdType<'a> { IdType::from_node(self.0.child_last()) }
}
impl<'a> Subscript<'a> {
    pub fn expr(&self) -> Expr<'a> { Expr::from_node(self.0.child_first()) }
}
impl<'a> ArrayDecl<'a> {
    pub fn dimensions(&self) -> usize {
        if self.is_valid() { self.0.child_count() } else { 0 }
    }
    pub fn sub(&self) -> Subscript<'a> { Subscript::from_node(self.0.child_first()) }
}
impl<'a> Constructor<'a> {
    pub fn identifier(&self) -> IdQualified<'a> {
        IdQualified::from_node(self.0.child_first())
    }
    pub fn initializer_list(&self) -> InitializerList<'a> {
        InitializerList::from_node(self.0.child_last())
    }
}
impl<'a> Attr<'a> {
    pub fn identifier(&self) -> Id<'a> { Id::from_node(self.0.child_first()) }
    pub fn parameters(&self) -> FuncParamList<'a> {
        FuncParamList::from_node(self.0.child_first().next())
    }
}
impl<'a> AttrList<'a> {
    pub fn contains_attr(&self, attr_name: &str) -> bool {
        if !self.is_valid() { return false; }
        self.0.children_of_type(NodeType::Attr).iter()
            .any(|n| Attr::from_node(*n).identifier().0.text() == attr_name)
    }
}
impl<'a> LocalStmt<'a> {
    pub fn attributes(&self) -> AttrList<'a> {
        AttrList::from_node(self.0.child_first())
    }
    pub fn expr(&self) -> Expr<'a> { Expr::from_node(self.0.child_last()) }
}
impl<'a> AssignStmt<'a> {
    pub fn initializer_list(&self) -> InitializerList<'a> {
        InitializerList::from_node(self.0.child_first())
    }
    pub fn expr(&self) -> Expr<'a> { Expr::from_node(self.0.child_first()) }
}
impl<'a> DesignatedInitializer<'a> {
    pub fn identifier(&self) -> Id<'a> { Id::from_node(self.0.child_first()) }
    pub fn assign(&self) -> AssignStmt<'a> { AssignStmt::from_node(self.0.child_last()) }
}
impl<'a> StructuredBinding<'a> {
    /// Unique temporary-variable id from token offset within the parent.
    pub fn tmp_id(&self) -> String {
        format!("_{}", self.0.front_index() - self.0.parent().front_index())
    }
    pub fn assign(&self) -> AssignStmt<'a> { AssignStmt::from_node(self.0.child_last()) }
}
impl<'a> BitField<'a> {
    pub fn expr(&self) -> Expr<'a> { Expr::from_node(self.0.child_first()) }
}
impl<'a> Declarator<'a> {
    pub fn pointer(&self) -> Pointer<'a> {
        Pointer::from_node(self.0.child_first_of(NodeType::Pointer))
    }
    pub fn reference(&self) -> Reference<'a> {
        Reference::from_node(self.0.child_first_of(NodeType::Reference))
    }
    pub fn is_pointer(&self) -> bool { self.pointer().is_valid() }
    pub fn is_reference(&self) -> bool { self.reference().is_valid() }
    pub fn array(&self) -> ArrayDecl<'a> {
        ArrayDecl::from_node(self.0.child_last_of(NodeType::ArrayDecl))
    }
    pub fn is_array(&self) -> bool { self.array().is_valid() }
    pub fn ty(&self) -> IdType<'a> {
        IdType::from_node(self.0.prev_of(NodeType::IdType))
    }
    pub fn identifier(&self) -> IdQualified<'a> {
        IdQualified::from_node(self.0.child_first_of(NodeType::IdQualified))
    }
    pub fn bitfield(&self) -> BitField<'a> {
        BitField::from_node(self.0.child_last_of(NodeType::BitField))
    }
    pub fn initializer_list(&self) -> InitializerList<'a> {
        InitializerList::from_node(self.0.child_last())
    }
    pub fn initial_value(&self) -> AssignStmt<'a> {
        AssignStmt::from_node(self.0.child_last())
    }
}
impl<'a> VarDecl<'a> {
    pub fn attributes(&self) -> AttrList<'a> {
        AttrList::from_node(self.0.child_first())
    }
    pub fn ty(&self) -> IdType<'a> {
        IdType::from_node(self.0.child_first_of(NodeType::IdType))
    }
    pub fn is_const(&self) -> bool { self.ty().is_const() }
    fn first_declarator(&self) -> Declarator<'a> {
        Declarator::from_node(self.0.child_first_of(NodeType::Declarator))
    }
    pub fn is_reference(&self) -> bool { self.first_declarator().is_reference() }
    pub fn is_pointer(&self) -> bool { self.first_declarator().is_pointer() }
    pub fn has_single_declarator(&self) -> bool {
        let first = self.0.child_first_of(NodeType::Declarator);
        let last = self.0.child_last_of(NodeType::Declarator);
        first.is_valid() && first.id == last.id
    }
}
impl<'a> FuncArg<'a> {
    pub fn attributes(&self) -> AttrList<'a> {
        AttrList::from_node(self.0.child_first())
    }
    pub fn ty(&self) -> IdType<'a> {
        IdType::from_node(self.0.child_first_of(NodeType::IdType))
    }
    pub fn declarator(&self) -> Declarator<'a> {
        Declarator::from_node(self.0.child_first_of(NodeType::Declarator))
    }
    pub fn is_reference(&self) -> bool { self.declarator().is_reference() }
    pub fn is_const(&self) -> bool { self.ty().is_const() }
    pub fn identifier(&self) -> IdQualified<'a> { self.declarator().identifier() }
    pub fn array(&self) -> ArrayDecl<'a> { self.declarator().array() }
    pub fn initializer_list(&self) -> InitializerList<'a> {
        self.declarator().initializer_list()
    }
    pub fn initial_value(&self) -> AssignStmt<'a> { self.declarator().initial_value() }
}
impl<'a> FuncParamList<'a> {
    pub fn is_empty(&self) -> bool { self.0.back_index() - self.0.front_index() == 1 }
    pub fn splat_1(&self) -> [Expr<'a>; 1] { [Expr::from_node(self.0.child_first())] }
    pub fn splat_2(&self) -> [Expr<'a>; 2] {
        let n = self.0.child_first();
        [Expr::from_node(n), Expr::from_node(n.next())]
    }
    pub fn splat_3(&self) -> [Expr<'a>; 3] {
        let n1 = self.0.child_first();
        let n2 = n1.next();
        [Expr::from_node(n1), Expr::from_node(n2), Expr::from_node(n2.next())]
    }
    pub fn splat_4(&self) -> [Expr<'a>; 4] {
        let n1 = self.0.child_first();
        let n2 = n1.next();
        let n3 = n2.next();
        [Expr::from_node(n1), Expr::from_node(n2),
         Expr::from_node(n3), Expr::from_node(n3.next())]
    }
}

macro_rules! func_accessors {
    ($name:ident) => {
        impl<'a> $name<'a> {
            pub fn is_method(&self) -> bool {
                self.0.parent_of(NodeType::ClassDecl).is_valid()
            }
            pub fn is_static(&self) -> bool {
                self.0.child_first_of(NodeType::StaticStmt).is_valid()
            }
            pub fn is_const(&self) -> bool {
                self.0.child_last_of(NodeType::Const).is_valid()
            }
            pub fn attributes(&self) -> AttrList<'a> {
                AttrList::from_node(self.0.child_first())
            }
            pub fn virtual_qualifier(&self) -> VirtualStmt<'a> {
                VirtualStmt::from_node(self.0.child_first_of(NodeType::VirtualStmt))
            }
            pub fn return_type(&self) -> IdType<'a> {
                IdType::from_node(self.0.child_first_of(NodeType::IdType))
            }
            pub fn identifier(&self) -> IdQualified<'a> {
                IdQualified::from_node(self.return_type().0.next())
            }
            pub fn arguments(&self) -> FuncArgList<'a> {
                FuncArgList::from_node(self.0.child_first_of(NodeType::FuncArgList))
            }
            pub fn virtual_specifier(&self) -> VirtualSpecifier<'a> {
                VirtualSpecifier::from_node(
                    self.0.child_last_of(NodeType::VirtualSpecifier))
            }
            pub fn pure_specifier(&self) -> PureSpecifier<'a> {
                PureSpecifier::from_node(self.0.child_last_of(NodeType::PureSpecifier))
            }
            pub fn defaulted_body(&self) -> DefaultedBody<'a> {
                DefaultedBody::from_node(self.0.child_last_of(NodeType::DefaultedBody))
            }
            pub fn deleted_body(&self) -> DeletedBody<'a> {
                DeletedBody::from_node(self.0.child_last_of(NodeType::DeletedBody))
            }
        }
    };
}
func_accessors!(FuncForwardDecl);
func_accessors!(FuncDecl);
impl<'a> FuncDecl<'a> {
    pub fn is_template(&self) -> bool {
        TemplateDecl::from_node(self.0.parent()).is_valid()
    }
    pub fn parent_class(&self) -> ClassDecl<'a> {
        if self.is_template() {
            ClassDecl::from_node(self.0.parent().parent().parent())
        } else {
            ClassDecl::from_node(self.0.parent().parent())
        }
    }
    pub fn body(&self) -> LocalScope<'a> {
        LocalScope::from_node(self.0.child_last_of(NodeType::LocalScope))
    }
}
impl<'a> FuncCall<'a> {
    pub fn identifier(&self) -> IdQualified<'a> {
        IdQualified::from_node(self.0.child_first())
    }
    pub fn parameters(&self) -> FuncParamList<'a> {
        FuncParamList::from_node(self.0.child_last())
    }
}
impl<'a> PipelineDecl<'a> {
    pub fn ty(&self) -> IdQualified<'a> { IdQualified::from_node(self.0.child_first()) }
    pub fn identifier(&self) -> IdQualified<'a> {
        IdQualified::from_node(self.ty().0.next())
    }
    pub fn parameters(&self) -> FuncParamList<'a> {
        FuncParamList::from_node(self.0.child_last())
    }
}
impl<'a> EnumValue<'a> {
    pub fn identifier(&self) -> IdQualified<'a> {
        IdQualified::from_node(self.0.child_first())
    }
    pub fn value(&self) -> AssignStmt<'a> { AssignStmt::from_node(self.0.child_last()) }
}
impl<'a> Condition<'a> {
    pub fn attributes(&self) -> AttrList<'a> { AttrList::from_node(self.0.next()) }
}
macro_rules! if_accessors {
    ($name:ident) => {
        impl<'a> $name<'a> {
            pub fn condition(&self) -> Condition<'a> {
                Condition::from_node(self.0.child_first())
            }
            pub fn attributes(&self) -> AttrList<'a> {
                AttrList::from_node(self.0.child_last_of(NodeType::AttrList))
            }
            pub fn body(&self) -> LocalScope<'a> {
                LocalScope::from_node(self.0.child_last())
            }
        }
    };
}
if_accessors!(IfStmt);
if_accessors!(ElseIfStmt);
impl<'a> ElseStmt<'a> {
    pub fn body(&self) -> LocalScope<'a> { LocalScope::from_node(self.0.child_last()) }
}
macro_rules! loop_accessors {
    ($name:ident, $cond:ident, $body:ident) => {
        impl<'a> $name<'a> {
            pub fn condition(&self) -> Condition<'a> {
                Condition::from_node(self.0.$cond())
            }
            pub fn body(&self) -> LocalScope<'a> {
                LocalScope::from_node(self.0.$body())
            }
        }
    };
}
loop_accessors!(ForLoop, child_first, child_last);
loop_accessors!(WhileLoop, child_first, child_last);
loop_accessors!(DoWhileLoop, child_last, child_first);
impl<'a> SwitchStmt<'a> {
    pub fn condition(&self) -> Condition<'a> {
        Condition::from_node(self.0.child_first())
    }
}
impl<'a> SwitchCase<'a> {
    pub fn is_default_case(&self) -> bool {
        self.0.child_first().node_type() == NodeType::LocalScope
    }
    pub fn value(&self) -> Node<'a> { self.0.child_first() }
    pub fn body(&self) -> LocalScope<'a> { LocalScope::from_node(self.0.child_last()) }
}
impl<'a> ClassDecl<'a> {
    pub fn is_enum(&self) -> bool {
        self.0.front_token().is_some_and(|t| t.kind == TokenKind::Enum)
    }
    pub fn is_enum_class(&self) -> bool {
        self.0.ast.tokens.get(self.0.front_index() as usize + 1)
            .is_some_and(|t| t.kind == TokenKind::Class)
    }
    pub fn is_union(&self) -> bool {
        self.0.front_token().is_some_and(|t| t.kind == TokenKind::Union)
    }
    pub fn is_anonymous(&self) -> bool { !self.identifier().is_valid() }
    fn first_idq_prev_is_colon(&self) -> bool {
        let node = self.0.child_first_of(NodeType::IdQualified);
        node.front_index() > 0 && self.0.ast.tokens
            .get(node.front_index() as usize - 1)
            .is_some_and(|t| t.kind == TokenKind::Colon)
    }
    pub fn identifier(&self) -> IdQualified<'a> {
        if self.first_idq_prev_is_colon() {
            IdQualified(Node::invalid(self.0.ast))
        } else {
            IdQualified::from_node(self.0.child_first_of(NodeType::IdQualified))
        }
    }
    pub fn attributes(&self) -> AttrList<'a> {
        AttrList::from_node(self.0.child_first())
    }
    pub fn parent_class(&self) -> IdQualified<'a> {
        let node = self.0.child_first_of(NodeType::IdQualified);
        if self.first_idq_prev_is_colon() {
            IdQualified::from_node(node)
        } else {
            IdQualified::from_node(node.next())
        }
    }
    pub fn body(&self) -> LocalScope<'a> { LocalScope::from_node(self.0.child_last()) }
}
impl<'a> Namespace<'a> {
    pub fn body(&self) -> LocalScope<'a> { LocalScope::from_node(self.0.child_last()) }
    pub fn identifier(&self) -> IdQualified<'a> {
        IdQualified::from_node(self.0.child_first())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Ast {
        let mut ast = Ast::default();
        ast.tokens = ["struct", "Foo", "{", "int", "x", ";", "}"].iter()
            .map(|t| TokenInfo { text: t.to_string(), ..Default::default() })
            .collect();
        let root = ast.add_node(-1, 0, NodeType::TranslationUnit);
        let class = ast.add_node(root, 0, NodeType::ClassDecl);
        let idq = ast.add_node(class, 1, NodeType::IdQualified);
        ast.add_node(idq, 1, NodeType::Id);
        let body = ast.add_node(class, 2, NodeType::LocalScope);
        let var = ast.add_node(body, 3, NodeType::VarDecl);
        ast.add_node(var, 3, NodeType::IdType);
        let decl = ast.add_node(var, 4, NodeType::Declarator);
        let didq = ast.add_node(decl, 4, NodeType::IdQualified);
        ast.add_node(didq, 4, NodeType::Id);
        ast
    }
    #[test]
    fn arena_links_and_typed_accessors() {
        let ast = fixture();
        let class = ClassDecl::from_node(
            ast.root().child_first_of(NodeType::ClassDecl));
        assert!(class.is_valid());
        assert_eq!(class.identifier().name().0.text(), "Foo");
        assert!(!class.is_enum());
        let vars = ast.root().descendants_of_type(NodeType::VarDecl);
        assert_eq!(vars.len(), 1);
        let var = VarDecl::from_node(vars[0]);
        assert!(var.has_single_declarator());
        assert!(!var.is_pointer());
        assert!(!FuncDecl::from_node(vars[0]).is_valid());
    }
    #[test]
    fn node_type_roundtrip() {
        for v in 0..NodeType::COUNT {
            assert_eq!(NodeType::from_i8(v) as i8, v);
        }
        assert_eq!(NodeType::StructuredBinding as i8, 69);
    }
}
