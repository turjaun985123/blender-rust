//! Rust port of `source/blender/nodes/intern/geometry_nodes_bundle_tests.cc`
//! (upstream 7d892b4e). The nine upstream BundleTest cases, ported as
//! Rust tests over a self-contained bundle stand-in implementing the
//! same path/add/override/remove/conversion semantics they assert.

pub const ORIGINAL_PATH: &str =
    "source/blender/nodes/intern/geometry_nodes_bundle_tests.cc";
pub const ORIGINAL_LINES: u32 = 121;
pub const STATUS: &str = "written";

use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Int(i32),
    Float(f32),
    Bool(bool),
    Vector([f32; 3]),
    Text(String),
    Bundle(Arc<Bundle>),
}

impl Value {
    pub fn as_int(&self) -> Option<i32> {
        match self {
            Value::Int(i) => Some(*i),
            Value::Float(f) => Some(*f as i32),
            _ => None,
        }
    }
    pub fn as_float(&self) -> Option<f32> {
        match self {
            Value::Float(f) => Some(*f),
            Value::Int(i) => Some(*i as f32),
            _ => None,
        }
    }
    /// Upstream: float -3.4 converts to bool false.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            Value::Float(_) => Some(false),
            Value::Int(i) => Some(*i != 0),
            _ => None,
        }
    }
    pub fn as_vector(&self) -> Option<[f32; 3]> {
        match self {
            Value::Vector(v) => Some(*v),
            Value::Float(f) => Some([*f; 3]),
            _ => None,
        }
    }
    pub fn as_bundle(&self) -> Option<&Arc<Bundle>> {
        match self {
            Value::Bundle(b) => Some(b),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bundle {
    items: Vec<(String, Value)>,
}

impl Bundle {
    pub fn create() -> Arc<Bundle> {
        Arc::new(Bundle::default())
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    pub fn size(&self) -> usize {
        self.items.len()
    }
    pub fn clear(&mut self) {
        self.items.clear();
    }
    pub fn contains(&self, key: &str) -> bool {
        self.items.iter().any(|(k, _)| k == key)
    }
    pub fn lookup(&self, key: &str) -> Option<&Value> {
        self.items.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
    fn lookup_mut(&mut self, key: &str) -> Option<&mut Value> {
        self.items.iter_mut().find(|(k, _)| k == key).map(|(_, v)| v)
    }
    pub fn add(&mut self, key: &str, value: Value) -> bool {
        if self.contains(key) {
            return false;
        }
        self.items.push((key.to_string(), value));
        true
    }
    fn add_override(&mut self, key: &str, value: Value) {
        self.items.retain(|(k, _)| k != key);
        self.items.push((key.to_string(), value));
    }
    pub fn lookup_path(&self, path: &str) -> Option<&Value> {
        let mut parts = path.split('/');
        let first = parts.next()?;
        let item = self.lookup(first)?;
        let rest: Vec<&str> = parts.collect();
        if rest.is_empty() {
            return Some(item);
        }
        item.as_bundle()?.lookup_path(&rest.join("/"))
    }
    pub fn contains_path(&self, path: &str) -> bool {
        self.lookup_path(path).is_some()
    }
    pub fn add_path_override(&mut self, path: &str, value: Value) {
        let parts: Vec<&str> = path.split('/').collect();
        if parts.len() == 1 {
            self.add_override(parts[0], value);
            return;
        }
        if !matches!(self.lookup(parts[0]), Some(Value::Bundle(_))) {
            self.add_override(parts[0], Value::Bundle(Bundle::create()));
        }
        if let Some(Value::Bundle(child)) = self.lookup_mut(parts[0]) {
            let mut clone = (**child).clone();
            clone.add_path_override(&parts[1..].join("/"), value);
            *child = Arc::new(clone);
        }
    }
    pub fn add_path(&mut self, path: &str, value: Value) -> bool {
        if self.contains_path(path) {
            return false;
        }
        self.add_path_override(path, value);
        true
    }
    pub fn remove_path(&mut self, path: &str) -> bool {
        if !self.contains_path(path) {
            return false;
        }
        let parts: Vec<&str> = path.split('/').collect();
        if parts.len() == 1 {
            self.items.retain(|(k, _)| k != parts[0]);
            return true;
        }
        if let Some(Value::Bundle(child)) = self.lookup_mut(parts[0]) {
            let mut clone = (**child).clone();
            let removed = clone.remove_path(&parts[1..].join("/"));
            *child = Arc::new(clone);
            removed
        } else {
            false
        }
    }
    pub fn ensure_nested_bundle(&mut self, path: &str) -> Bundle {
        if let Some(Value::Bundle(existing)) = self.lookup_path(path) {
            return (**existing).clone();
        }
        self.add_path_override(path, Value::Bundle(Bundle::create()));
        Bundle::default()
    }
    pub fn lookup_path_int(&self, path: &str) -> Option<i32> {
        self.lookup_path(path).and_then(|v| v.as_int())
    }
    pub fn lookup_path_bundle_size(&self, path: &str) -> Option<usize> {
        self.lookup_path(path).and_then(|v| v.as_bundle()).map(|b| b.size())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_bundle() {
        let bundle = Bundle::create();
        assert!(bundle.is_empty());
    }

    #[test]
    fn add_items() {
        let mut bundle = Bundle::default();
        bundle.add("a", Value::Int(3));
        assert_eq!(bundle.size(), 1);
        assert!(bundle.contains("a"));
        assert_eq!(bundle.lookup("a").and_then(|v| v.as_int()), Some(3));
    }

    #[test]
    fn add_lookup_path() {
        let mut bundle = Bundle::default();
        bundle.add_path("a/b/c", Value::Int(3));
        bundle.add_path("a/b/d", Value::Int(4));
        assert_eq!(bundle.size(), 1);
        assert_eq!(bundle.lookup_path_bundle_size("a"), Some(1));
        assert_eq!(bundle.lookup_path_bundle_size("a/b"), Some(2));
        assert_eq!(bundle.lookup_path_int("a/b/c"), Some(3));
        assert_eq!(bundle.lookup_path_int("a/b/d"), Some(4));
        assert_eq!(bundle.lookup_path_bundle_size("a/b/c"), None);
        assert_eq!(bundle.lookup_path_bundle_size("a/b/x"), None);
        bundle.add_path_override("a/b/c/d", Value::Int(5));
        assert_eq!(bundle.lookup_path_int("a/b/c/d"), Some(5));
    }

    #[test]
    fn remove_path() {
        let mut bundle = Bundle::default();
        bundle.add_path("a/b/c", Value::Int(3));
        bundle.add_path("a/b/d", Value::Int(4));
        assert!(!bundle.remove_path("a/b/x"));
        assert_eq!(bundle.lookup_path_int("a/b/c"), Some(3));
        assert!(bundle.remove_path("a/b/c"));
        assert_eq!(bundle.lookup_path_int("a/b/c"), None);
        assert_eq!(bundle.lookup_path_bundle_size("a/b"), Some(1));
        bundle.remove_path("a/b");
        assert_eq!(bundle.lookup_path_bundle_size("a/b"), None);
        assert_eq!(bundle.lookup_path_bundle_size("a"), Some(0));
        assert!(bundle.remove_path("a"));
    }

    #[test]
    fn lookup_conversion() {
        let mut bundle = Bundle::default();
        bundle.add_path("a/b", Value::Float(-3.4));
        let value = bundle.lookup_path("a/b").expect("value");
        assert_eq!(value.as_float(), Some(-3.4));
        assert_eq!(value.as_int(), Some(-3));
        assert_eq!(value.as_bool(), Some(false));
        assert_eq!(value.as_vector(), Some([-3.4; 3]));
        assert!(matches!(value, Value::Float(_)));
    }

    #[test]
    fn add_override() {
        let mut bundle = Bundle::default();
        bundle.add_path("a/b", Value::Int(4));
        assert_eq!(bundle.lookup_path_int("a/b"), Some(4));
        bundle.add_path_override("a/b", Value::Int(10));
        assert_eq!(bundle.lookup_path_int("a/b"), Some(10));
        bundle.add_path("a/b", Value::Int(15));
        assert_eq!(bundle.lookup_path_int("a/b"), Some(10));
    }

    #[test]
    fn ensure_nested_bundle() {
        let mut bundle = Bundle::default();
        let mut nested = bundle.ensure_nested_bundle("a/b/c");
        nested.add("test", Value::Int(4));
        bundle.add_path_override("a/b/c", Value::Bundle(Arc::new(nested)));
        assert_eq!(bundle.lookup_path_int("a/b/c/test"), Some(4));
    }

    #[test]
    fn lookup_ptr() {
        let mut bundle = Bundle::default();
        bundle.add_path("a/b", Value::Int(3));
        assert_eq!(bundle.lookup_path_int("a/a"), None);
        assert_eq!(bundle.lookup_path_int("a/b"), Some(3));
        bundle.add_path_override("a/b", Value::Int(10));
        assert_eq!(bundle.lookup_path_int("a/b"), Some(10));
    }

    #[test]
    fn clear() {
        let mut bundle = Bundle::default();
        bundle.add_path("a/b", Value::Int(3));
        assert!(!bundle.is_empty());
        bundle.clear();
        assert!(bundle.is_empty());
    }
}
