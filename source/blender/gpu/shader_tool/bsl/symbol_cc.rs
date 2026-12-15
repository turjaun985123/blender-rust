//! BSL symbol construction: walks the AST building scopes, classes,
//! functions and variables, resolving inheritance, entry-point resources,
//! enums, templates and structured bindings. AST nodes are stand-in
//! declaration records; the symbol table is an index arena.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/symbol.cc";
pub const ORIGINAL_LINES: u32 = 1833;
pub const STATUS: &str =
    "written-partial: template instantiation/specification bodies, constexpr evaluation, using-declaration resolution";

pub const NAMESPACE_SEPARATOR: &str = "_";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScopeType {
    Function,
    Class,
    Namespace,
    Local,
    #[default]
    Root,
}

#[derive(Clone, Debug, Default)]
pub struct Scope {
    pub identifier: String,
    pub original: String,
    pub parent: Option<usize>,
    pub scope_type: ScopeType,
    pub is_union: bool,
    pub is_anonymous: bool,
    pub is_enum: bool,
    pub variables: HashMap<String, usize>,
    pub functions: HashMap<String, usize>,
    pub classes: HashMap<String, usize>,
    pub scopes: HashMap<String, usize>,
    pub base_classes: Vec<String>,
    next_anon_id: i32,
}

impl Scope {
    pub fn unique_id(&mut self) -> String {
        let id = self.next_anon_id;
        self.next_anon_id += 1;
        id.to_string()
    }
}

#[derive(Clone, Debug, Default)]
pub struct Variable {
    pub identifier: String,
    pub original: String,
    pub type_id: String,
    pub parent_scope: usize,
    pub offset: i32,
    pub bit_offset: i32,
    pub bit_width: i32,
    pub array_dimensions: i32,
    pub array_elements: i32,
    pub is_static: bool,
    pub is_const: bool,
    pub is_constexpr: bool,
    pub constexpr_value: Option<i64>,
    pub is_this: bool,
    pub resource_type: String,
    pub final_identifier: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Function {
    pub identifier: String,
    pub original: String,
    pub parent_scope: usize,
    pub return_type: String,
    pub arg_types: Vec<String>,
    pub arg_const: Vec<bool>,
    pub is_entry_point: bool,
    pub entry_point_type: String,
    pub is_virtual: bool,
    pub is_pure_virtual: bool,
    pub override_next: Option<usize>,
    pub is_defined: bool,
    pub is_template: bool,
}

#[derive(Default)]
pub struct SymbolTable {
    pub scopes: Vec<Scope>,
    pub variables: Vec<Variable>,
    pub functions: Vec<Function>,
    pub root: usize,
}

impl SymbolTable {
    pub fn new() -> Self {
        let mut table = Self::default();
        table.root = table.add_scope(Scope::default());
        table
    }
    pub fn add_scope(&mut self, scope: Scope) -> usize {
        self.scopes.push(scope);
        self.scopes.len() - 1
    }
    pub fn add_variable(&mut self, var: Variable) -> usize {
        self.variables.push(var);
        self.variables.len() - 1
    }
    pub fn add_function(&mut self, func: Function) -> usize {
        self.functions.push(func);
        self.functions.len() - 1
    }
    /// Resolve a class name walking enclosing scopes.
    pub fn lookup_class(&self, mut scope: usize, name: &str) -> Option<usize> {
        loop {
            if let Some(cls) = self.scopes[scope].classes.get(name) {
                return Some(*cls);
            }
            scope = self.scopes[scope].parent?;
        }
    }
}

/// Prefix of symbols inside a namespace or class scope, e.g. `a_b_` for
/// `namespace a::b`. Namespace identifiers are not prefixed by their
/// parents; class identifiers are already fully prefixed.
pub fn scope_prefix(table: &SymbolTable, scope: usize) -> String {
    let mut prefix = String::new();
    let mut current = Some(scope);
    while let Some(index) = current {
        let node = &table.scopes[index];
        if node.scope_type != ScopeType::Namespace {
            break;
        }
        prefix = format!("{}{}{}", node.identifier, NAMESPACE_SEPARATOR, prefix);
        current = node.parent;
    }
    if let Some(index) = current {
        let node = &table.scopes[index];
        if node.scope_type == ScopeType::Class {
            prefix = format!("{}{}{}", node.identifier, NAMESPACE_SEPARATOR, prefix);
        }
    }
    prefix
}

/// Final target-language identifier for built-in entry-point resources.
pub fn resource_final_identifier(res_type: &str) -> Option<&'static str> {
    Some(match res_type {
        "BASE_INSTANCE" => "gpu_BaseInstance",
        "FRONT_FACING" => "gl_FrontFacing",
        "INSTANCE_ID" => "gl_InstanceID",
        "POINT_SIZE" => "gl_PointSize",
        "CLIP_DISTANCES" => "gl_ClipDistance",
        "LAYER" => "gl_Layer",
        "INSTANCE_INDEX" => "gpu_InstanceIndex",
        "VIEWPORT_INDEX" => "gpu_ViewportIndex",
        "VERTEX_ID" => "gl_VertexID",
        "POSITION" => "gl_Position",
        "FRAG_DEPTH" => "gl_FragDepth",
        "FRAG_COORD" => "gl_FragCoord",
        "BARY_COORD" => "gpu_BaryCoord",
        "STENCIL_REF" => "gl_FragStencilRefARB",
        "POINT_COORD" => "gl_PointCoord",
        "LOCAL_INVOCATION_ID" => "gl_LocalInvocationID",
        "LOCAL_INVOCATION_INDEX" => "gl_LocalInvocationIndex",
        "GLOBAL_INVOCATION_ID" => "gl_GlobalInvocationID",
        "WORK_GROUP_ID" => "gl_WorkGroupID",
        "NUM_WORK_GROUP" => "gl_NumWorkGroups",
        _ => return None,
    })
}

/// AST declaration stand-in.
#[derive(Clone, Debug, Default)]
pub struct Decl {
    pub kind: &'static str,
    pub name: String,
    pub type_name: String,
    pub attributes: Vec<String>,
    pub children: Vec<Decl>,
    pub is_static: bool,
    pub is_const: bool,
    pub is_constexpr: bool,
    pub is_virtual: bool,
    pub is_pure_virtual: bool,
    pub is_union: bool,
    pub is_enum: bool,
    pub array_elements: Option<i32>,
    pub bit_width: Option<i32>,
    pub constexpr_value: Option<i64>,
    pub resource_type: String,
    pub bases: Vec<String>,
    pub return_type: String,
    pub arguments: Vec<(String, String, bool)>, // (name, type, is_const)
    pub template_params: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct ErrorHandler {
    pub errors: Vec<String>,
}

impl ErrorHandler {
    pub fn error(&mut self, message: String) {
        self.errors.push(message);
    }
    pub fn has_error(&self) -> bool {
        !self.errors.is_empty()
    }
}

pub struct SymbolParser<'a> {
    pub table: &'a mut SymbolTable,
    pub errors: ErrorHandler,
}

impl<'a> SymbolParser<'a> {
    pub fn new(table: &'a mut SymbolTable) -> Self {
        Self { table, errors: ErrorHandler::default() }
    }

    fn child_scope(
        &mut self,
        parent: usize,
        identifier: String,
        scope_type: ScopeType,
    ) -> usize {
        let index = self.table.add_scope(Scope {
            original: identifier.clone(),
            identifier: identifier.clone(),
            parent: Some(parent),
            scope_type,
            ..Default::default()
        });
        self.table.scopes[parent].scopes.insert(identifier, index);
        index
    }

    /// Walk one scope's declarations. `prefix` is the mangled name prefix
    /// accumulated from enclosing namespaces/classes/local scopes.
    pub fn parse_scope(&mut self, scope: usize, decls: &[Decl], prefix: &str) {
        let mut offset = 0i32;
        let mut bitfield_offset = 0i32;
        let mut enum_last_val: i64 = -1;
        for decl in decls {
            match decl.kind {
                "Preprocessor" => self.parse_preprocessor(decl),
                "Namespace" => self.parse_namespace(scope, decl, prefix),
                "UsingStmt" => self.parse_using_stmt(scope, decl),
                "LocalScope" => self.parse_local_scope(scope, decl, prefix),
                "ClassDecl" => {
                    self.parse_class_decl(scope, decl, &mut offset, prefix);
                }
                "EnumValue" => {
                    self.parse_enum_value(scope, decl, &mut enum_last_val, prefix);
                }
                "FuncForwardDecl" => self.parse_func_forward_decl(scope, decl),
                "FuncDecl" => self.parse_func_decl(scope, decl, prefix),
                "VarDecl" => self.parse_var_decl(
                    scope,
                    decl,
                    &mut offset,
                    &mut bitfield_offset,
                    prefix,
                ),
                "StructuredBinding" => self.parse_structured_binding(scope, decl),
                "TemplateDecl" => self.parse_template_decl(scope, decl),
                "TemplateInst" => self.parse_template_inst(scope, decl, prefix),
                "TemplateSpec" => self.parse_template_spec(scope, decl, prefix),
                "SwitchStmt" | "ForLoop" | "DoWhileLoop" | "WhileLoop" | "IfStmt"
                | "ElseIfStmt" | "ElseStmt" | "ReturnStmt" => {
                    for child in &decl.children {
                        if child.kind == "LocalScope" {
                            self.parse_local_scope(scope, child, prefix);
                        }
                    }
                    if decl.kind == "ForLoop" {
                        self.parse_loop_arguments(scope, decl);
                    }
                }
                "PipelineDecl" => self.parse_pipeline_decl(scope, decl, prefix),
                _ => {}
            }
        }
    }

    pub fn parse_local_scope(&mut self, scope: usize, decl: &Decl, prefix: &str) {
        let identifier = self.table.scopes[scope].unique_id();
        let child = self.child_scope(scope, identifier.clone(), ScopeType::Local);
        let child_prefix = format!("{prefix}{identifier}{NAMESPACE_SEPARATOR}");
        self.parse_scope(child, &decl.children, &child_prefix);
    }

    /// Create a declaration for each template argument so name lookup works:
    /// type parameters alias the resolved class, value parameters become
    /// constexpr variables.
    pub fn parse_template_arguments(
        &mut self,
        scope: usize,
        params: &[String],
        arguments: &[Decl],
    ) {
        let Some(inst_scope) = self.table.scopes[scope].parent else {
            return;
        };
        for (param, arg) in params.iter().zip(arguments) {
            if arg.type_name == "typename" {
                match self.table.lookup_class(inst_scope, &arg.name) {
                    Some(resolved) => {
                        self.table.scopes[scope].classes.insert(param.clone(), resolved);
                        self.table.scopes[scope].scopes.insert(param.clone(), resolved);
                    }
                    None => self
                        .errors
                        .error(format!("TemplateInvalidArg: {}", arg.name)),
                }
            } else {
                let var = self.table.add_variable(Variable {
                    identifier: param.clone(),
                    original: param.clone(),
                    type_id: arg.type_name.clone(),
                    parent_scope: scope,
                    is_constexpr: true,
                    constexpr_value: arg.constexpr_value,
                    ..Default::default()
                });
                if arg.constexpr_value.is_none() {
                    self.errors.error("TemplateParameterNotConstexpr".to_string());
                    return;
                }
                if self.table.scopes[scope]
                    .variables
                    .insert(param.clone(), var)
                    .is_some()
                {
                    self.errors.error(format!("Redefinition: {param}"));
                }
            }
        }
    }

    pub fn parse_function_return_type(&mut self, func: usize, return_type: &str) {
        self.table.functions[func].return_type = return_type.to_string();
        if self.table.functions[func].is_entry_point && return_type != "void" {
            self.errors.error("EntryPointVoidReturn".to_string());
        }
    }

    /// Resolve a written type name; `auto`/`decltype` are diagnosed when
    /// they cannot be deduced from the initializer stand-in.
    pub fn parse_id_type(&mut self, scope: usize, type_name: &str) -> String {
        if type_name == "auto" {
            self.errors.error("AutoTypeCannotBeDeduced".to_string());
            return "err".to_string();
        }
        if self.table.lookup_class(scope, type_name).is_none()
            && !is_builtin_type_name(type_name)
        {
            self.errors.error(format!("UnknownTypeNameWithArg: {type_name}"));
            return "err".to_string();
        }
        type_name.to_string()
    }

    pub fn parse_function_arguments(
        &mut self,
        scope: usize,
        func: usize,
        arguments: &[(String, String, bool)],
    ) {
        for (name, type_name, is_const) in arguments {
            let resolved = self.parse_id_type(scope, type_name);
            self.table.functions[func].arg_types.push(resolved.clone());
            self.table.functions[func].arg_const.push(*is_const);
            if !name.is_empty() {
                let var = self.table.add_variable(Variable {
                    identifier: name.clone(),
                    original: name.clone(),
                    type_id: resolved,
                    parent_scope: scope,
                    is_const: *is_const,
                    ..Default::default()
                });
                self.table.scopes[scope].variables.insert(name.clone(), var);
            }
        }
    }

    pub fn parse_loop_arguments(&mut self, scope: usize, decl: &Decl) {
        // Loop init declarations live in the loop's local scope.
        for child in &decl.children {
            if child.kind == "VarDecl" {
                let mut offset = 0;
                let mut bitfield = 0;
                self.parse_var_decl(scope, child, &mut offset, &mut bitfield, "");
            }
        }
    }

    pub fn parse_preprocessor(&mut self, _decl: &Decl) {
        // Directives carry no symbols; compilation constants are registered
        // by the processor before symbol parsing.
    }

    pub fn parse_namespace(&mut self, scope: usize, decl: &Decl, prefix: &str) {
        // `namespace a::b` nests one scope per segment.
        let mut current = scope;
        let mut current_prefix = prefix.to_string();
        for segment in decl.name.split("::").filter(|s| !s.is_empty()) {
            let existing = self.table.scopes[current].scopes.get(segment).copied();
            current = match existing {
                Some(index) => index,
                None => self.child_scope(current, segment.to_string(), ScopeType::Namespace),
            };
            current_prefix = format!("{current_prefix}{segment}{NAMESPACE_SEPARATOR}");
        }
        self.parse_scope(current, &decl.children, &current_prefix);
    }

    pub fn parse_using_stmt(&mut self, scope: usize, decl: &Decl) {
        if decl.attributes.iter().any(|a| a == "namespace") {
            self.errors.error("UsingNamespaceNotSupported".to_string());
            return;
        }
        if !decl.type_name.is_empty() {
            // Type alias: `using Alias = Target;`
            if let Some(target) = self.table.lookup_class(scope, &decl.type_name) {
                self.table.scopes[scope].classes.insert(decl.name.clone(), target);
                self.table.scopes[scope].scopes.insert(decl.name.clone(), target);
            } else {
                self.errors
                    .error(format!("UnknownTypeNameWithArg: {}", decl.type_name));
            }
            return;
        }
        // `using Base::member;` — alias the member into this scope when the
        // base resolves (full resolution is a named omission).
        let segments: Vec<&str> = decl.name.split("::").collect();
        if segments.len() == 2 {
            if let Some(base) = self.table.lookup_class(scope, segments[0]) {
                if let Some(var) = self.table.scopes[base].variables.get(segments[1]).copied() {
                    self.table.scopes[scope]
                        .variables
                        .insert(segments[1].to_string(), var);
                }
                if let Some(func) = self.table.scopes[base].functions.get(segments[1]).copied() {
                    self.table.scopes[scope]
                        .functions
                        .insert(segments[1].to_string(), func);
                }
            }
        }
    }

    pub fn parse_class_decl(
        &mut self,
        scope: usize,
        decl: &Decl,
        _offset: &mut i32,
        prefix: &str,
    ) -> usize {
        let anonymous = decl.name.is_empty();
        let identifier = if anonymous {
            format!("a{}", self.table.scopes[scope].classes.len())
        } else {
            format!("{prefix}{}", decl.name)
        };
        let class_scope = self.child_scope(scope, identifier.clone(), ScopeType::Class);
        self.table.scopes[class_scope].is_union = decl.is_union;
        self.table.scopes[class_scope].is_anonymous = anonymous;
        self.table.scopes[class_scope].is_enum = decl.is_enum;
        self.table.scopes[scope]
            .classes
            .insert(decl.name.clone(), class_scope);
        for base in &decl.bases {
            self.parse_inheritance(scope, class_scope, base);
        }
        let class_prefix = format!("{identifier}{NAMESPACE_SEPARATOR}");
        self.parse_scope(class_scope, &decl.children, &class_prefix);
        class_scope
    }

    pub fn parse_inheritance(&mut self, scope: usize, class_scope: usize, base: &str) {
        match self.table.lookup_class(scope, base) {
            Some(base_scope) => {
                self.table.scopes[class_scope].base_classes.push(base.to_string());
                self.inherit_members(class_scope, base_scope);
            }
            None => self.errors.error(format!("UnknownTypeNameWithArg: {base}")),
        }
    }

    /// Alias base members into the derived class scope (hiding is resolved
    /// by later declarations overwriting the alias).
    pub fn inherit_members(&mut self, class_scope: usize, base_scope: usize) {
        let vars: Vec<(String, usize)> = self.table.scopes[base_scope]
            .variables
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        for (name, var) in vars {
            self.table.scopes[class_scope].variables.entry(name).or_insert(var);
        }
        let funcs: Vec<(String, usize)> = self.table.scopes[base_scope]
            .functions
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        for (name, func) in funcs {
            self.table.scopes[class_scope].functions.entry(name).or_insert(func);
        }
    }

    pub fn parse_enum_value(
        &mut self,
        scope: usize,
        decl: &Decl,
        enum_last_val: &mut i64,
        _prefix: &str,
    ) {
        *enum_last_val = decl.constexpr_value.unwrap_or(*enum_last_val + 1);
        let var = self.table.add_variable(Variable {
            identifier: decl.name.clone(),
            original: decl.name.clone(),
            type_id: "int".to_string(),
            parent_scope: scope,
            is_constexpr: true,
            constexpr_value: Some(*enum_last_val),
            ..Default::default()
        });
        self.table.scopes[scope].variables.insert(decl.name.clone(), var);
    }

    pub fn parse_func_forward_decl(&mut self, scope: usize, decl: &Decl) -> usize {
        let func = self.register_function(scope, decl, false);
        self.table.functions[func].is_defined = false;
        func
    }

    pub fn parse_func_decl(&mut self, scope: usize, decl: &Decl, prefix: &str) -> usize {
        let func = self.register_function(scope, decl, true);
        let _ = prefix;
        // Body declarations live in the function's own scope.
        let fn_scope = self.child_scope(
            scope,
            self.table.scopes[scope].unique_id(),
            ScopeType::Function,
        );
        self.parse_function_arguments(fn_scope, func, &decl.arguments);
        self.parse_scope(fn_scope, &decl.children, prefix);
        self.link_virtual_overrides(func, scope);
        func
    }

    fn register_function(&mut self, scope: usize, decl: &Decl, defined: bool) -> usize {
        let entry = decl
            .attributes
            .iter()
            .find(|a| matches!(a.as_str(), "vertex" | "fragment" | "compute"))
            .cloned();
        let func = self.table.add_function(Function {
            identifier: decl.name.clone(),
            original: decl.name.clone(),
            parent_scope: scope,
            is_entry_point: entry.is_some(),
            entry_point_type: entry.unwrap_or_default(),
            is_virtual: decl.is_virtual,
            is_pure_virtual: decl.is_pure_virtual,
            is_defined: defined,
            ..Default::default()
        });
        self.parse_function_return_type(func, &decl.return_type);
        // Overloads chain off the first declaration of the name.
        match self.table.scopes[scope].functions.get(&decl.name) {
            Some(_) => {}
            None => {
                self.table.scopes[scope].functions.insert(decl.name.clone(), func);
            }
        }
        func
    }

    /// Link a method to the base-class virtual it overrides.
    pub fn link_virtual_overrides(&mut self, func: usize, class_scope: usize) {
        if self.table.scopes[class_scope].scope_type != ScopeType::Class {
            return;
        }
        let name = self.table.functions[func].identifier.clone();
        let bases = self.table.scopes[class_scope].base_classes.clone();
        for base in bases {
            if let Some(base_scope) = self.table.lookup_class(class_scope, &base) {
                if let Some(base_func) =
                    self.table.scopes[base_scope].functions.get(&name).copied()
                {
                    if self.table.functions[base_func].is_virtual
                        || self.table.functions[base_func].is_pure_virtual
                    {
                        self.table.functions[base_func].override_next = Some(func);
                    }
                }
            }
        }
    }

    pub fn is_invalid_template_decl(&self, decl: &Decl) -> bool {
        decl.template_params.is_empty() && decl.kind == "TemplateDecl"
    }

    pub fn parse_template_decl(&mut self, scope: usize, decl: &Decl) {
        if self.is_invalid_template_decl(decl) {
            self.errors.error("TemplateMissingParameters".to_string());
            return;
        }
        for child in &decl.children {
            match child.kind {
                "ClassDecl" => {
                    let mut offset = 0;
                    let class_scope = self.parse_class_decl(scope, child, &mut offset, "");
                    let _ = class_scope;
                }
                "FuncDecl" | "FuncForwardDecl" => {
                    let func = self.register_function(scope, child, child.kind == "FuncDecl");
                    self.table.functions[func].is_template = true;
                }
                _ => {}
            }
        }
    }

    pub fn parse_template_inst(&mut self, _scope: usize, _decl: &Decl, _prefix: &str) {
        // Instantiation body resolution is a named omission.
    }
    pub fn parse_template_spec(&mut self, _scope: usize, _decl: &Decl, _prefix: &str) {
        // Specialization body resolution is a named omission.
    }

    pub fn parse_pipeline_decl(&mut self, scope: usize, decl: &Decl, prefix: &str) {
        let mut offset = 0;
        self.parse_class_decl(scope, decl, &mut offset, prefix);
    }

    pub fn parse_structured_binding(&mut self, scope: usize, decl: &Decl) {
        for child in &decl.children {
            let var = self.table.add_variable(Variable {
                identifier: child.name.clone(),
                original: child.name.clone(),
                type_id: decl.type_name.clone(),
                parent_scope: scope,
                ..Default::default()
            });
            if self.table.scopes[scope]
                .variables
                .insert(child.name.clone(), var)
                .is_some()
            {
                self.errors.error(format!("Redefinition: {}", child.name));
            }
        }
    }

    pub fn parse_var_decl(
        &mut self,
        scope: usize,
        decl: &Decl,
        offset: &mut i32,
        bitfield_offset: &mut i32,
        _prefix: &str,
    ) {
        let type_id = self.parse_id_type(scope, &decl.type_name);
        if decl.is_constexpr {
            if decl.array_elements.is_some() {
                self.errors.error("ConstexprVarMustNotBeArray".to_string());
            }
            if decl.constexpr_value.is_none() {
                self.errors
                    .error(format!("ConstexprVarMustBeInitializedByConstantExpr: {}", decl.name));
            }
            if self.table.scopes[scope].scope_type == ScopeType::Root && !decl.is_static {
                self.errors.error("ConstexprGlobalNonStatic".to_string());
            }
        }
        let mut var = Variable {
            identifier: decl.name.clone(),
            original: decl.name.clone(),
            type_id,
            parent_scope: scope,
            offset: *offset,
            is_static: decl.is_static,
            is_const: decl.is_const,
            is_constexpr: decl.is_constexpr,
            constexpr_value: decl.constexpr_value,
            resource_type: decl.resource_type.clone(),
            final_identifier: resource_final_identifier(&decl.resource_type)
                .map(|s| s.to_string()),
            ..Default::default()
        };
        if let Some(elements) = decl.array_elements {
            var.array_dimensions = 1;
            var.array_elements = elements;
            if elements <= 0 {
                self.errors.error("ArraySizeMustBeGreaterThanZero".to_string());
            }
        }
        if let Some(width) = decl.bit_width {
            if width < 0 {
                self.errors.error("BitFieldSizeNegative".to_string());
            }
            var.bit_width = width;
            var.bit_offset = *bitfield_offset;
            *bitfield_offset += width;
            if *bitfield_offset >= 32 {
                *bitfield_offset = 0;
                *offset += 4;
            }
        } else {
            *bitfield_offset = 0;
            *offset += 4;
        }
        let index = self.table.add_variable(var);
        if self.table.scopes[scope]
            .variables
            .insert(decl.name.clone(), index)
            .is_some()
        {
            self.errors.error(format!("Redefinition: {}", decl.name));
        }
    }
}

/// Anonymous scope access prefix: union members go through getter
/// functions, e.g. `_anon_().member`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnonScopePrefix {
    pub prefix: String,
    pub non_anonymous_parent: Option<usize>,
}

pub fn anonymous_scope_prefix(table: &SymbolTable, mut class_scope: usize) -> AnonScopePrefix {
    let mut prefix = String::new();
    loop {
        let parent = table.scopes[class_scope].parent;
        let access = parent
            .map(|p| {
                table.scopes[p].scope_type == ScopeType::Class
                    && table.scopes[p].is_union
                    && table.scopes[p].is_anonymous
            })
            .unwrap_or(false);
        prefix = format!(
            "{}{}_{}{}.{}",
            if access { "_" } else { "" },
            table.scopes[class_scope].original,
            "",
            if access { "()" } else { "" },
            prefix
        );
        match parent {
            Some(p) if table.scopes[p].is_anonymous => class_scope = p,
            other => {
                return AnonScopePrefix { prefix, non_anonymous_parent: other };
            }
        }
    }
}

fn is_builtin_type_name(name: &str) -> bool {
    let bases = [
        "bool", "char", "uchar", "short", "ushort", "int", "uint", "half", "float", "void",
        "string_t",
    ];
    if bases.contains(&name) {
        return true;
    }
    // Vector/matrix forms: float3, int2, float3x4, ...
    bases.iter().any(|base| {
        name.strip_prefix(base).map(|rest| {
            rest.chars().all(|c| c.is_ascii_digit() || c == 'x') && !rest.is_empty()
        }) == Some(true)
    })
}

/// Entry point mirroring `SymbolTable::parse`.
pub fn parse(table: &mut SymbolTable, decls: &[Decl]) -> Result<(), Vec<String>> {
    let root = table.root;
    let mut parser = SymbolParser::new(table);
    parser.parse_scope(root, decls, "");
    if parser.errors.has_error() {
        Err(parser.errors.errors)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decl(kind: &'static str, name: &str) -> Decl {
        Decl { kind, name: name.to_string(), ..Default::default() }
    }

    #[test]
    fn scope_prefix_namespaces_and_class() {
        let mut table = SymbolTable::new();
        let a = table.add_scope(Scope {
            identifier: "a".into(),
            parent: Some(table.root),
            scope_type: ScopeType::Namespace,
            ..Default::default()
        });
        let b = table.add_scope(Scope {
            identifier: "b".into(),
            parent: Some(a),
            scope_type: ScopeType::Namespace,
            ..Default::default()
        });
        assert_eq!(scope_prefix(&table, b), "a_b_");
        assert_eq!(scope_prefix(&table, table.root), "");
    }

    #[test]
    fn resource_final_identifiers() {
        assert_eq!(resource_final_identifier("POSITION"), Some("gl_Position"));
        assert_eq!(resource_final_identifier("BASE_INSTANCE"), Some("gpu_BaseInstance"));
        assert_eq!(resource_final_identifier("STENCIL_REF"), Some("gl_FragStencilRefARB"));
        assert_eq!(resource_final_identifier("SAMPLER"), None);
    }

    #[test]
    fn parses_namespace_class_function_enum() {
        let mut table = SymbolTable::new();
        let mut class = decl("ClassDecl", "Foo");
        let mut member = decl("VarDecl", "x");
        member.type_name = "float".into();
        class.children = vec![member];
        let mut func = decl("FuncDecl", "main");
        func.return_type = "void".into();
        func.attributes = vec!["fragment".into()];
        let mut ns = decl("Namespace", "a::b");
        ns.children = vec![class, func];
        let mut mode = decl("ClassDecl", "Mode");
        mode.is_enum = true;
        let mut a = decl("EnumValue", "A");
        a.constexpr_value = None;
        let mut b = decl("EnumValue", "B");
        b.constexpr_value = Some(5);
        let c = decl("EnumValue", "C");
        mode.children = vec![a, b, c];
        parse(&mut table, &[ns, mode]).unwrap();
        let a_scope = table.scopes[table.root].scopes["a"];
        let b_scope = table.scopes[a_scope].scopes["b"];
        assert!(table.scopes[b_scope].classes.contains_key("Foo"));
        let main = table.scopes[b_scope].functions["main"];
        assert!(table.functions[main].is_entry_point);
        let mode_scope = table.scopes[table.root].classes["Mode"];
        let values: Vec<i64> = ["A", "B", "C"]
            .iter()
            .map(|n| {
                table.variables[table.scopes[mode_scope].variables[*n]]
                    .constexpr_value
                    .unwrap()
            })
            .collect();
        assert_eq!(values, [0, 5, 6]);
    }

    #[test]
    fn entry_point_must_return_void_and_redefinition() {
        let mut table = SymbolTable::new();
        let mut func = decl("FuncDecl", "main");
        func.return_type = "float".into();
        func.attributes = vec!["vertex".into()];
        let mut var = decl("VarDecl", "x");
        var.type_name = "float".into();
        let errors = parse(&mut table, &[func, var.clone(), var]).unwrap_err();
        assert!(errors.iter().any(|e| e.contains("EntryPointVoidReturn")));
        assert!(errors.iter().any(|e| e.contains("Redefinition")));
    }
}
