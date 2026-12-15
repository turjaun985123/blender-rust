//! BSL scope lookup: qualified-name resolution walking enclosing scopes,
//! anonymous namespaces, member-function `this_` class scope and
//! declaration-visibility by source location; symbol insertion with
//! overload/builtin-hiding rules; declaration-order member walks and the
//! debug tree printer. Scopes/symbols live in index arenas.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/symbol_scope.cc";
pub const ORIGINAL_LINES: u32 = 654;
pub const STATUS: &str =
    "written-partial: template instantiation resolution, POI substitution and error-symbol table";

/// Source location: (include id, token index), ordered include-first.
pub type SourceLocation = (i32, i64);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScopeType {
    Function,
    Class,
    Namespace,
    Local,
    #[default]
    Root,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolKind {
    Variable,
    Function,
    Class,
}

pub fn symbol_type_name(kind: SymbolKind) -> &'static str {
    match kind {
        SymbolKind::Function => "Function",
        SymbolKind::Class => "Class",
        SymbolKind::Variable => "Variable",
    }
}

/// Symbol record stand-in (variable/function/class share the lookup fields).
#[derive(Clone, Debug, Default)]
pub struct Symbol {
    pub identifier: String,
    pub original: String,
    pub loc: SourceLocation,
    pub loc_text: String,
    pub parent_scope: Option<usize>,
    pub is_error: bool,
    pub is_builtin: bool,
    pub is_method: bool,
    pub is_static: bool,
    pub is_constexpr: bool,
    pub is_anonymous_class: bool,
    pub is_union_class: bool,
    /// Declared type identifier (variables).
    pub type_id: String,
    /// Overload chain head/next (functions), arena indices.
    pub overload_next: Option<usize>,
    pub has_template_data: bool,
    /// Scope arena index when this symbol is also a scope (class/function).
    pub scope_index: Option<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct SymbolScope {
    pub identifier: String,
    pub loc: SourceLocation,
    pub loc_text: String,
    pub parent: Option<usize>,
    pub scope_type: ScopeType,
    pub is_union: bool,
    pub is_anonymous: bool,
    /// Child scopes by identifier (namespaces, nested blocks, functions).
    pub scopes: HashMap<String, usize>,
    /// name -> (declaration location, symbol arena index)
    pub variables: HashMap<String, (SourceLocation, usize)>,
    pub functions: HashMap<String, (SourceLocation, usize)>,
    pub classes: HashMap<String, (SourceLocation, usize)>,
    /// (name, return type, [(type, is_ref, is_array)], function index)
    pub function_prototypes: Vec<ForwardDecl>,
    pub poi: Option<SourceLocation>,
    next_anon_id: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ForwardDecl {
    pub identifier: String,
    pub return_type: String,
    pub arguments: Vec<(String, bool, bool)>,
    pub function_index: usize,
}

impl SymbolScope {
    pub fn unique_id(&mut self) -> String {
        let id = self.next_anon_id;
        self.next_anon_id += 1;
        id.to_string()
    }
    pub fn as_class(&self, self_index: usize) -> Option<usize> {
        (self.scope_type == ScopeType::Class).then_some(self_index)
    }
    pub fn as_function(&self, self_index: usize) -> Option<usize> {
        (self.scope_type == ScopeType::Function).then_some(self_index)
    }
}

/// Arena of scopes and symbols plus the error symbols returned on failure.
#[derive(Default)]
pub struct ScopeArena {
    pub scopes: Vec<SymbolScope>,
    pub symbols: Vec<Symbol>,
    pub err_var: Option<usize>,
    pub err_func: Option<usize>,
    pub err_cls: Option<usize>,
}

impl ScopeArena {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn add_scope(&mut self, scope: SymbolScope) -> usize {
        self.scopes.push(scope);
        self.scopes.len() - 1
    }
    pub fn add_symbol(&mut self, symbol: Symbol) -> usize {
        self.symbols.push(symbol);
        self.symbols.len() - 1
    }
    fn error_symbol(&self, kind: SymbolKind) -> Option<usize> {
        match kind {
            SymbolKind::Function => self.err_func,
            SymbolKind::Class => self.err_cls,
            SymbolKind::Variable => self.err_var,
        }
    }
    fn map_for<'a>(
        scope: &'a SymbolScope,
        kind: SymbolKind,
    ) -> &'a HashMap<String, (SourceLocation, usize)> {
        match kind {
            SymbolKind::Variable => &scope.variables,
            SymbolKind::Function => &scope.functions,
            SymbolKind::Class => &scope.classes,
        }
    }

    /// Qualified lookup: `segments` is the `::`-split name; `global` bubbles
    /// straight to the root. Symbols declared after `loc` are invisible.
    pub fn lookup_generic(
        &self,
        scope_index: usize,
        kind: SymbolKind,
        segments: &[&str],
        global: bool,
        loc: SourceLocation,
    ) -> Option<usize> {
        if segments.is_empty() {
            return self.error_symbol(kind);
        }
        let scope = &self.scopes[scope_index];
        if global {
            if let Some(parent) = scope.parent {
                return self.lookup_generic(parent, kind, segments, true, scope.poi.unwrap_or(loc));
            }
        }
        if let Some(found) = self.lookup_generic_nested(scope_index, kind, segments, loc) {
            return Some(found);
        }
        // Member function scope: retry inside the class scope of `this_`.
        if let Some((_, this_var)) = scope.variables.get("this_") {
            if let Some(class_scope) = self.symbols[*this_var].scope_index {
                if let Some(found) = self.lookup_generic(class_scope, kind, segments, false, loc)
                {
                    if !self.symbols[found].is_error {
                        return Some(found);
                    }
                }
            }
        }
        if let Some(parent) = scope.parent {
            return self.lookup_generic(parent, kind, segments, false, scope.poi.unwrap_or(loc));
        }
        self.error_symbol(kind)
    }

    fn lookup_generic_nested(
        &self,
        scope_index: usize,
        kind: SymbolKind,
        segments: &[&str],
        loc: SourceLocation,
    ) -> Option<usize> {
        let scope = &self.scopes[scope_index];
        // Anonymous namespace first.
        if let Some(anon) = scope.scopes.get("") {
            let next = if segments.len() > 1 { &segments[1..] } else { segments };
            if let Some(found) = self.lookup_generic_nested(*anon, kind, next, loc) {
                return Some(found);
            }
        }
        if segments.len() > 1 {
            // Mid-segment must resolve as a sub-scope/namespace. (Template
            // segment instantiation is the named omission.)
            if let Some(child) = scope.scopes.get(segments[0]) {
                return self.lookup_generic_nested(*child, kind, &segments[1..], loc);
            }
            // A class segment descends into the class scope.
            if let Some((_, cls)) = scope.classes.get(segments[0]) {
                if let Some(class_scope) = self.symbols[*cls].scope_index {
                    return self.lookup_generic_nested(class_scope, kind, &segments[1..], loc);
                }
            }
            return None;
        }
        let name = segments[0];
        if let Some((decl_loc, sym)) = Self::map_for(scope, kind).get(name) {
            if *decl_loc <= loc {
                return Some(*sym);
            }
            // Declared after the use site: invisible here.
        }
        None
    }

    pub fn lookup_variable(&self, scope: usize, segments: &[&str], loc: SourceLocation) -> Option<usize> {
        self.lookup_generic(scope, SymbolKind::Variable, segments, false, loc)
    }
    pub fn lookup_function(&self, scope: usize, segments: &[&str], loc: SourceLocation) -> Option<usize> {
        self.lookup_generic(scope, SymbolKind::Function, segments, false, loc)
    }
    pub fn lookup_class(&self, scope: usize, segments: &[&str], loc: SourceLocation) -> Option<usize> {
        self.lookup_generic(scope, SymbolKind::Class, segments, false, loc)
    }
    /// Base lookups: like the above without template matching on the tail.
    pub fn lookup_function_base(&self, scope: usize, segments: &[&str], loc: SourceLocation) -> Option<usize> {
        self.lookup_function(scope, segments, loc)
    }
    pub fn lookup_class_base(&self, scope: usize, segments: &[&str], loc: SourceLocation) -> Option<usize> {
        self.lookup_class(scope, segments, loc)
    }

    /// Direct local lookups by plain identifier.
    pub fn lookup_class_local(&self, scope: usize, id: &str) -> Option<usize> {
        self.scopes[scope].classes.get(id).map(|(_, s)| *s)
    }
    pub fn lookup_function_local(&self, scope: usize, id: &str) -> Option<usize> {
        self.scopes[scope].functions.get(id).map(|(_, s)| *s)
    }
    pub fn lookup_variable_local(&self, scope: usize, id: &str) -> Option<usize> {
        self.scopes[scope].variables.get(id).map(|(_, s)| *s)
    }

    /// The function scope containing `scope`, or itself; `None` outside one.
    pub fn parent_function(&self, mut scope: usize) -> Option<usize> {
        loop {
            let current = &self.scopes[scope];
            if current.scope_type == ScopeType::Function {
                return Some(scope);
            }
            scope = current.parent?;
        }
    }

    /// Match a definition against recorded forward declarations by name,
    /// return type and argument type/reference/array shape.
    pub fn lookup_function_forward_decl(
        &self,
        scope: usize,
        decl: &ForwardDecl,
    ) -> Option<ForwardDecl> {
        self.scopes[scope]
            .function_prototypes
            .iter()
            .find(|fwd| {
                fwd.identifier == decl.identifier
                    && fwd.return_type == decl.return_type
                    && fwd.arguments == decl.arguments
            })
            .cloned()
    }

    /// Insert a function; returns true when it became an overload (or
    /// redefinition). A user function discards builtin overloads of the
    /// same name (GLSL/MSL behaviour); a base-class method is hidden.
    pub fn function_emplace(&mut self, scope: usize, fn_index: usize, builtin: bool) -> bool {
        let mut result = false;
        let identifier = self.symbols[fn_index].identifier.clone();
        let loc = self.symbols[fn_index].loc;
        let existing = self.scopes[scope].functions.get(&identifier).map(|(_, s)| *s);
        match existing {
            None => {
                self.scopes[scope].functions.insert(identifier, (loc, fn_index));
            }
            Some(first) => {
                if self.symbols[first].is_builtin && !builtin {
                    self.scopes[scope].functions.remove(&identifier);
                    self.scopes[scope].functions.insert(identifier, (loc, fn_index));
                } else if self.symbols[first].is_method
                    && self.scopes[scope].scope_type == ScopeType::Class
                    && self.symbols[first].parent_scope != Some(scope)
                {
                    // Hiding a base class method: replace the entry.
                    self.scopes[scope].functions.insert(identifier, (loc, fn_index));
                } else {
                    self.symbols[fn_index].overload_next = self.symbols[first].overload_next;
                    self.symbols[first].overload_next = Some(fn_index);
                    result = true;
                }
            }
        }
        // Builtins need no scope access; avoid bloating the global namespace.
        if !builtin {
            if let Some(fn_scope) = self.symbols[fn_index].scope_index {
                let key = self.scopes[scope].unique_id();
                self.scopes[scope].scopes.insert(key, fn_scope);
            }
        }
        result
    }

    /// Returns true when the variable redefines an existing one.
    pub fn variable_emplace(&mut self, scope: usize, id: &str, var: usize) -> bool {
        let loc = self.symbols[var].loc;
        let map = &mut self.scopes[scope].variables;
        if map.contains_key(id) {
            return true;
        }
        map.insert(id.to_string(), (loc, var));
        false
    }
    /// Replace any existing variable; returns true when one was redefined.
    pub fn variable_override(&mut self, scope: usize, id: &str, var: usize) -> bool {
        let loc = self.symbols[var].loc;
        self.scopes[scope].variables.insert(id.to_string(), (loc, var)).is_some()
    }

    /// Non-static, non-constexpr members sorted by declaration location.
    /// Anonymous-struct/union members aliased into the enclosing class are
    /// skipped (unions still list them for accessor emission).
    pub fn non_static_variables_in_declaration_order(&self, scope: usize) -> Vec<usize> {
        debug_assert_eq!(self.scopes[scope].scope_type, ScopeType::Class);
        let mut members: Vec<usize> = self.scopes[scope]
            .variables
            .values()
            .map(|(_, v)| *v)
            .filter(|v| {
                let var = &self.symbols[*v];
                if var.is_static || var.is_constexpr {
                    return false;
                }
                if let Some(owner) = var.parent_scope {
                    if owner != scope
                        && self.scopes[owner].is_anonymous
                        && !self.scopes[scope].is_union
                    {
                        return false;
                    }
                }
                true
            })
            .collect();
        members.sort_by_key(|v| self.symbols[*v].loc);
        members
    }

    pub fn functions_in_declaration_order(&self, scope: usize) -> Vec<usize> {
        debug_assert_eq!(self.scopes[scope].scope_type, ScopeType::Class);
        let mut members: Vec<usize> =
            self.scopes[scope].functions.values().map(|(_, f)| *f).collect();
        members.sort_by_key(|f| self.symbols[*f].loc);
        members
    }

    pub fn child_scope(&self, scope: usize, n: i32) -> Option<usize> {
        self.scopes[scope].scopes.get(&n.to_string()).copied()
    }

    /// Debug tree of the scope hierarchy. Builtin locations are skipped
    /// (except the root), children sorted by location.
    pub fn print(&self, scope: usize) -> String {
        #[derive(Clone, Copy, PartialEq)]
        enum ChildKind {
            Variable,
            FunctionTemplate,
            ClassTemplate,
            Function,
            Class,
            Scope,
        }
        struct Child {
            kind: ChildKind,
            name: String,
            symbol: Option<usize>,
            decl_type: Option<String>,
            scope: Option<usize>,
        }
        fn line(
            out: &mut String,
            loc_text: &str,
            kind: ChildKind,
            identifier: &str,
            decl_type: Option<&str>,
            mangled: &str,
            depth: usize,
            is_last: &[bool],
        ) {
            if loc_text.starts_with("builtin:") && identifier != "<root>" {
                return;
            }
            let padding = 55usize.saturating_sub(loc_text.len());
            out.push_str(loc_text);
            out.push_str(&" ".repeat(padding));
            for last in is_last.iter().take(depth.saturating_sub(1)) {
                out.push_str(if *last { "  " } else { "│ " });
            }
            if depth > 0 {
                out.push_str(if *is_last.last().unwrap_or(&true) { "└─" } else { "├─" });
            }
            out.push_str("o ");
            out.push_str(match kind {
                ChildKind::Variable => "Decl",
                ChildKind::FunctionTemplate => "TmpF",
                ChildKind::ClassTemplate => "TmpC",
                ChildKind::Function => "Func",
                ChildKind::Class => "Type",
                ChildKind::Scope => "Scop",
            });
            if !identifier.is_empty() {
                out.push(' ');
                out.push_str(identifier);
            }
            if let Some(ty) = decl_type {
                out.push_str(" : ");
                out.push_str(ty);
            }
            if !mangled.is_empty() {
                out.push_str(" -> ");
                out.push_str(mangled);
            }
            out.push('\n');
        }

        fn walk(
            arena: &ScopeArena,
            scope: usize,
            depth: usize,
            is_last: &mut Vec<bool>,
            out: &mut String,
        ) {
            let node = &arena.scopes[scope];
            let mut children: Vec<Child> = Vec::new();
            for (_, var) in node.variables.values() {
                let sym = &arena.symbols[*var];
                children.push(Child {
                    kind: ChildKind::Variable,
                    name: sym.identifier.clone(),
                    symbol: Some(*var),
                    decl_type: Some(sym.type_id.clone()),
                    scope: None,
                });
            }
            for (_, func) in node.functions.values() {
                let sym = &arena.symbols[*func];
                children.push(Child {
                    kind: if sym.has_template_data {
                        ChildKind::FunctionTemplate
                    } else {
                        ChildKind::Function
                    },
                    name: sym.identifier.clone(),
                    symbol: Some(*func),
                    decl_type: None,
                    scope: None,
                });
            }
            for (name, (_, cls)) in &node.classes {
                let sym = &arena.symbols[*cls];
                children.push(Child {
                    kind: if sym.has_template_data {
                        ChildKind::ClassTemplate
                    } else {
                        ChildKind::Class
                    },
                    name: name.clone(),
                    symbol: Some(*cls),
                    decl_type: None,
                    scope: None,
                });
            }
            for child_scope in node.scopes.values() {
                children.push(Child {
                    kind: ChildKind::Scope,
                    name: arena.scopes[*child_scope].identifier.clone(),
                    symbol: None,
                    decl_type: None,
                    scope: Some(*child_scope),
                });
            }
            children.sort_by_key(|c| {
                c.symbol
                    .map(|s| arena.symbols[s].loc)
                    .unwrap_or_else(|| arena.scopes[c.scope.unwrap()].loc)
            });
            let count = children.len();
            for (i, child) in children.into_iter().enumerate() {
                let last = i + 1 == count;
                is_last.push(last);
                let (loc_text, mangled) = match child.symbol {
                    Some(sym) => (
                        arena.symbols[sym].loc_text.clone(),
                        arena.symbols[sym].identifier.clone(),
                    ),
                    None => (arena.scopes[child.scope.unwrap()].loc_text.clone(), String::new()),
                };
                line(
                    out,
                    &loc_text,
                    child.kind,
                    &child.name,
                    child.decl_type.as_deref(),
                    &mangled,
                    depth + 1,
                    is_last,
                );
                if let Some(child_scope) = child.scope {
                    walk(arena, child_scope, depth + 1, is_last, out);
                }
                is_last.pop();
            }
        }

        let root = &self.scopes[scope];
        let mut out = String::new();
        line(
            &mut out,
            &root.loc_text,
            ChildKind::Scope,
            if root.identifier.is_empty() { "<root>" } else { &root.identifier },
            None,
            "",
            0,
            &[],
        );
        walk(self, scope, 0, &mut Vec::new(), &mut out);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scope(id: &str, parent: Option<usize>, ty: ScopeType) -> SymbolScope {
        SymbolScope {
            identifier: id.into(),
            parent,
            scope_type: ty,
            loc_text: format!("f.hh:{}:1", id.len()),
            ..Default::default()
        }
    }
    fn symbol(id: &str, loc: i64) -> Symbol {
        Symbol { identifier: id.into(), original: id.into(), loc: (0, loc), ..Default::default() }
    }

    #[test]
    fn lookup_walks_parents_and_visibility() {
        let mut arena = ScopeArena::new();
        let root = arena.add_scope(scope("", None, ScopeType::Root));
        let ns = arena.add_scope(scope("ns", Some(root), ScopeType::Namespace));
        arena.scopes[root].scopes.insert("ns".into(), ns);
        let var = arena.add_symbol(symbol("x", 10));
        arena.scopes[ns].variables.insert("x".into(), ((0, 10), var));
        assert_eq!(arena.lookup_variable(ns, &["x"], (0, 20)), Some(var));
        // Declared after the use site: invisible, falls to error symbol.
        assert_eq!(arena.lookup_variable(ns, &["x"], (0, 5)), None);
        // Qualified from root.
        assert_eq!(arena.lookup_variable(root, &["ns", "x"], (0, 20)), Some(var));
        assert_eq!(arena.lookup_variable(root, &["nope", "x"], (0, 20)), None);
    }

    #[test]
    fn function_emplace_overload_and_builtin_hiding() {
        let mut arena = ScopeArena::new();
        let root = arena.add_scope(scope("", None, ScopeType::Root));
        let mut builtin_fn = symbol("sin", 1);
        builtin_fn.is_builtin = true;
        let b = arena.add_symbol(builtin_fn);
        assert!(!arena.function_emplace(root, b, true));
        let user = arena.add_symbol(symbol("sin", 2));
        // User function discards the builtin overload set.
        assert!(!arena.function_emplace(root, user, false));
        assert_eq!(arena.lookup_function_local(root, "sin"), Some(user));
        let user2 = arena.add_symbol(symbol("sin", 3));
        assert!(arena.function_emplace(root, user2, false));
        assert_eq!(arena.symbols[user].overload_next, Some(user2));
    }

    #[test]
    fn variable_emplace_override_and_member_order() {
        let mut arena = ScopeArena::new();
        let cls = arena.add_scope(scope("Foo", None, ScopeType::Class));
        let b = arena.add_symbol(symbol("b", 20));
        let a = arena.add_symbol(symbol("a", 10));
        assert!(!arena.variable_emplace(cls, "b", b));
        assert!(!arena.variable_emplace(cls, "a", a));
        assert!(arena.variable_emplace(cls, "a", b));
        assert!(arena.variable_override(cls, "a", a));
        assert_eq!(arena.non_static_variables_in_declaration_order(cls), vec![a, b]);
    }

    #[test]
    fn parent_function_and_print() {
        let mut arena = ScopeArena::new();
        let root = arena.add_scope(scope("", None, ScopeType::Root));
        let func = arena.add_scope(scope("main", Some(root), ScopeType::Function));
        let local = arena.add_scope(scope("0", Some(func), ScopeType::Local));
        assert_eq!(arena.parent_function(local), Some(func));
        assert_eq!(arena.parent_function(root), None);
        arena.scopes[root].scopes.insert("0".into(), func);
        assert_eq!(arena.child_scope(root, 0), Some(func));
        let text = arena.print(root);
        assert!(text.contains("<root>"));
        assert!(text.contains("Scop main"));
    }
}
