//! BSL symbol scopes: identifier maps for variables/functions/classes plus
//! child scopes. Symbols are referenced by identifier stand-ins; each map
//! entry keeps the declaration location used for visibility checks.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/symbol_scope.hh";
pub const ORIGINAL_LINES: u32 = 216;
pub const STATUS: &str = "written";

/// Source location stand-in: (include id, token index), ordered as upstream.
pub type SourceLocation = (i32, i64);

/// Identifier-to-symbol map. Insertion never replaces an existing entry
/// (`emplace`); `insert_override` replaces and reports whether it did.
#[derive(Clone, Debug, Default)]
pub struct SymbolMap {
    entries: HashMap<String, (SourceLocation, String)>,
    /// Insertion order of keys, for declaration-order walks.
    order: Vec<String>,
}

impl SymbolMap {
    pub fn new() -> Self {
        Self::default()
    }
    fn record(&mut self, id: &str) {
        if !self.order.iter().any(|k| k == id) {
            self.order.push(id.to_string());
        }
    }
    /// Returns (stored symbol, true if newly inserted).
    pub fn emplace(&mut self, id: &str, symbol: &str, loc: SourceLocation) -> (String, bool) {
        if let Some((_, existing)) = self.entries.get(id) {
            return (existing.clone(), false);
        }
        self.record(id);
        self.entries.insert(id.to_string(), (loc, symbol.to_string()));
        (symbol.to_string(), true)
    }
    /// Returns (stored symbol, true if an entry was replaced).
    pub fn insert_override(
        &mut self,
        id: &str,
        symbol: &str,
        loc: SourceLocation,
    ) -> (String, bool) {
        let replaced = self.entries.contains_key(id);
        self.record(id);
        self.entries.insert(id.to_string(), (loc, symbol.to_string()));
        (symbol.to_string(), replaced)
    }
    pub fn get(&self, id: &str) -> Option<&(SourceLocation, String)> {
        self.entries.get(id)
    }
    pub fn contains(&self, id: &str) -> bool {
        self.entries.contains_key(id)
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    /// Keys in first-insertion order.
    pub fn keys_in_order(&self) -> &[String] {
        &self.order
    }
    pub fn iter(&self) -> impl Iterator<Item = (&String, &(SourceLocation, String))> {
        self.order.iter().filter_map(move |k| self.entries.get(k).map(|v| (k, v)))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScopeType {
    Function,
    Class,
    Namespace,
    Local,
    #[default]
    Root,
}

/// Forward-declaration stand-in for prototype matching.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FuncForwardDecl {
    pub identifier: String,
    pub return_type: String,
    /// (type text, is_reference, is_array) per argument.
    pub arguments: Vec<(String, bool, bool)>,
}

/// Container for symbols visible inside a namespace scope. Scopes can be
/// anonymous (automatic identifier); symbols may be referenced by several
/// scopes (e.g. `enum`, `using`).
#[derive(Clone, Debug, Default)]
pub struct SymbolScope {
    pub identifier: String,
    pub original: String,
    pub parent: Option<String>,
    pub loc: SourceLocation,
    /// Namespaces or nested blocks, by identifier.
    pub scopes: HashMap<String, String>,
    pub variables: SymbolMap,
    pub functions: SymbolMap,
    pub classes: SymbolMap,
    pub function_prototypes: Vec<(FuncForwardDecl, String)>,
    /// Point of instantiation for template instantiations: name lookup
    /// outside the scope substitutes this location for the symbol's own.
    pub poi: Option<SourceLocation>,
    pub scope_type: ScopeType,
    /// Counter for unique anonymous child identifiers.
    next_anon_id: i32,
}

impl SymbolScope {
    /// Root constructor.
    pub fn root() -> Self {
        Self { scope_type: ScopeType::Root, ..Self::default() }
    }

    pub fn new(parent: &str, loc: SourceLocation, id: &str, scope_type: ScopeType) -> Self {
        Self {
            identifier: id.to_string(),
            original: id.to_string(),
            parent: Some(parent.to_string()),
            loc,
            scope_type,
            ..Self::default()
        }
    }

    /// Local (anonymous) child scope: identifier is the parent's unique id.
    pub fn local(parent: &mut SymbolScope, loc: SourceLocation) -> Self {
        let id = parent.unique_id();
        Self::new(&parent.identifier.clone(), loc, &id, ScopeType::Local)
    }

    /// Unique, non-reachable key: identifiers cannot start with digits, so
    /// the scope is impenetrable during traversal (can only be left).
    pub fn unique_id(&mut self) -> String {
        let id = self.next_anon_id;
        self.next_anon_id += 1;
        id.to_string()
    }

    pub fn is_class(&self) -> bool {
        self.scope_type == ScopeType::Class
    }
    pub fn is_function(&self) -> bool {
        self.scope_type == ScopeType::Function
    }
    /// Class identifier when this scope is a class, else `None`.
    pub fn as_class(&self) -> Option<&str> {
        self.is_class().then_some(self.identifier.as_str())
    }
    pub fn as_function(&self) -> Option<&str> {
        self.is_function().then_some(self.identifier.as_str())
    }

    /// Direct (non-qualified) lookups; `None` when not found locally.
    pub fn lookup_variable(&self, id: &str) -> Option<&str> {
        self.variables.get(id).map(|(_, sym)| sym.as_str())
    }
    pub fn lookup_function(&self, id: &str) -> Option<&str> {
        self.functions.get(id).map(|(_, sym)| sym.as_str())
    }
    pub fn lookup_class(&self, id: &str) -> Option<&str> {
        self.classes.get(id).map(|(_, sym)| sym.as_str())
    }

    /// The Nth anonymous child scope identifier, when it exists.
    pub fn child_scope(&self, n: i32) -> Option<&str> {
        self.scopes.get(&n.to_string()).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symbol_map_emplace_never_replaces() {
        let mut map = SymbolMap::new();
        assert_eq!(map.emplace("x", "var_x", (0, 1)), ("var_x".to_string(), true));
        assert_eq!(map.emplace("x", "other", (0, 2)), ("var_x".to_string(), false));
        assert_eq!(map.get("x").unwrap().0, (0, 1));
        assert_eq!(map.insert_override("x", "other", (0, 2)), ("other".to_string(), true));
        assert_eq!(map.insert_override("y", "var_y", (0, 3)), ("var_y".to_string(), false));
        assert_eq!(map.keys_in_order(), ["x", "y"]);
        assert_eq!(map.len(), 2);
    }

    #[test]
    fn scope_constructors_and_lookups() {
        let mut root = SymbolScope::root();
        assert_eq!(root.scope_type, ScopeType::Root);
        root.classes.emplace("Foo", "cls_foo", (0, 5));
        assert_eq!(root.lookup_class("Foo"), Some("cls_foo"));
        assert_eq!(root.lookup_class("Bar"), None);

        let local = SymbolScope::local(&mut root, (0, 9));
        assert_eq!(local.identifier, "0");
        assert_eq!(local.scope_type, ScopeType::Local);
        assert_eq!(root.unique_id(), "1");
        root.scopes.insert("0".into(), local.identifier.clone());
        assert_eq!(root.child_scope(0), Some("0"));
        assert_eq!(root.child_scope(7), None);
    }

    #[test]
    fn as_class_and_function() {
        let cls = SymbolScope::new("root", (0, 0), "Foo", ScopeType::Class);
        assert_eq!(cls.as_class(), Some("Foo"));
        assert_eq!(cls.as_function(), None);
        let fun = SymbolScope::new("root", (0, 0), "main", ScopeType::Function);
        assert_eq!(fun.as_function(), Some("main"));
    }
}
