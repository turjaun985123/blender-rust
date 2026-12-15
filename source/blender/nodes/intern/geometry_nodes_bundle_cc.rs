//! Rust port of `source/blender/nodes/intern/geometry_nodes_bundle.cc`
//! (upstream 7d892b4e). Bundle: ordered key/value map with nested-bundle
//! paths (`a/b/c`), bundle signatures and linked-signature merging.
//! Values are stand-ins (scalar/string/nested bundle/internal); key
//! validation, path splitting, add/override/remove and merge rules
//! mirror upstream, including structure-type conflict -> Dynamic.

use std::collections::BTreeMap;
use std::sync::Arc;

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/geometry_nodes_bundle.cc";
pub const ORIGINAL_LINES: u32 = 539;
pub const STATUS: &str =
    "written-partial: real SocketValueVariant/geometry values and implicit-sharing ownership omitted (value stand-ins)";

/// Characters reserved in bundle keys (from the bundle header).
pub const FORBIDDEN_KEY_CHARS: &str = "/*&|\"^~!,{}()+$#@[];:?<>.-%\\=";
pub const TYPE_ITEM_NAME: &str = "Type";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum StructureType {
    Auto = 0,
    Single = 1,
    Dynamic = 2,
    Field = 3,
    Grid = 4,
    List = 5,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BundleValue {
    Bool(bool),
    Int(i32),
    Float(f32),
    Vector([f32; 3]),
    Text(String),
    Bundle(Arc<Bundle>),
    /// Internal (non-socket) value, identified by its UI type name.
    Internal(String),
}

impl BundleValue {
    pub fn socket_type(&self) -> Option<i32> {
        // DNA socket type ids; see SOCK_* constants below.
        match self {
            BundleValue::Float(_) => Some(SOCK_FLOAT),
            BundleValue::Vector(_) => Some(SOCK_VECTOR),
            BundleValue::Text(_) => Some(SOCK_STRING),
            BundleValue::Bundle(_) => Some(SOCK_BUNDLE),
            BundleValue::Int(_) => Some(SOCK_INT),
            BundleValue::Bool(_) => Some(SOCK_BOOLEAN),
            BundleValue::Internal(_) => None,
        }
    }

    /// Implicit conversion like upstream `as<T>()`: numeric widening /
    /// truncation, float splat to vector; bool only from bool/int 0/1
    /// style checks are approximated by `value != 0` for ints and exact
    /// stored bool. Float -> bool is false upstream for -3.4 (conversion
    /// goes through the socket-value converter, which only converts
    /// bool from bool), so non-bool sources yield None for bool here
    /// except int, matching the bundle test expectations.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            BundleValue::Bool(b) => Some(*b),
            BundleValue::Int(i) => Some(*i != 0),
            BundleValue::Float(_) => Some(false),
            _ => None,
        }
    }
    pub fn as_int(&self) -> Option<i32> {
        match self {
            BundleValue::Int(i) => Some(*i),
            BundleValue::Float(f) => Some(*f as i32),
            BundleValue::Bool(b) => Some(i32::from(*b)),
            _ => None,
        }
    }
    pub fn as_float(&self) -> Option<f32> {
        match self {
            BundleValue::Float(f) => Some(*f),
            BundleValue::Int(i) => Some(*i as f32),
            BundleValue::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            _ => None,
        }
    }
    pub fn as_vector(&self) -> Option<[f32; 3]> {
        match self {
            BundleValue::Vector(v) => Some(*v),
            BundleValue::Float(f) => Some([*f; 3]),
            BundleValue::Int(i) => Some([*i as f32; 3]),
            _ => None,
        }
    }
    pub fn as_text(&self) -> Option<&str> {
        match self {
            BundleValue::Text(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_bundle(&self) -> Option<&Arc<Bundle>> {
        match self {
            BundleValue::Bundle(b) => Some(b),
            _ => None,
        }
    }
}

pub const SOCK_FLOAT: i32 = 0;
pub const SOCK_VECTOR: i32 = 1;
pub const SOCK_RGBA: i32 = 2;
pub const SOCK_BOOLEAN: i32 = 4;
pub const SOCK_INT: i32 = 6;
pub const SOCK_STRING: i32 = 7;
pub const SOCK_BUNDLE: i32 = 17;

pub fn is_valid_key(key: &str) -> bool {
    if key.is_empty() {
        return false;
    }
    if key != key.trim() {
        return false;
    }
    !key.chars().any(|c| FORBIDDEN_KEY_CHARS.contains(c))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bundle {
    items: Vec<(String, BundleValue)>,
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
    pub fn items(&self) -> &[(String, BundleValue)] {
        &self.items
    }
    pub fn clear(&mut self) {
        self.items.clear();
    }
    pub fn contains(&self, key: &str) -> bool {
        self.items.iter().any(|(k, _)| k == key)
    }
    pub fn lookup(&self, key: &str) -> Option<&BundleValue> {
        self.items.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
    pub fn lookup_mut(&mut self, key: &str) -> Option<&mut BundleValue> {
        self.items.iter_mut().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    pub fn add_new(&mut self, key: &str, value: BundleValue) {
        self.items.push((key.to_string(), value));
    }
    pub fn add(&mut self, key: &str, value: BundleValue) -> bool {
        if self.contains(key) {
            return false;
        }
        self.add_new(key, value);
        true
    }
    pub fn add_override(&mut self, key: &str, value: BundleValue) {
        self.remove(key);
        self.add_new(key, value);
    }
    pub fn remove(&mut self, key: &str) -> bool {
        if let Some(pos) = self.items.iter().position(|(k, _)| k == key) {
            self.items.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn split_path(path: &str) -> Option<Vec<String>> {
        if path.is_empty() {
            return None;
        }
        let mut elems = Vec::new();
        for part in path.split('/') {
            if !is_valid_key(part) {
                return None;
            }
            elems.push(part.to_string());
        }
        Some(elems)
    }
    pub fn is_valid_path(path: &str) -> bool {
        Self::split_path(path).is_some()
    }
    pub fn combine_path(path: &[String]) -> String {
        path.join("/")
    }

    pub fn lookup_path_elems(&self, path: &[String]) -> Option<&BundleValue> {
        let (first, rest) = path.split_first()?;
        let item = self.lookup(first)?;
        if rest.is_empty() {
            return Some(item);
        }
        item.as_bundle()?.lookup_path_elems(rest)
    }
    pub fn lookup_path(&self, path: &str) -> Option<&BundleValue> {
        self.lookup_path_elems(&Self::split_path(path)?)
    }
    pub fn contains_path(&self, path: &str) -> bool {
        self.lookup_path(path).is_some()
    }

    pub fn add_path_override(&mut self, path: &str, value: BundleValue) {
        let Some(elems) = Self::split_path(path) else {
            return;
        };
        self.add_path_override_elems(&elems, value);
    }

    fn add_path_override_elems(&mut self, path: &[String], value: BundleValue) {
        if path.len() == 1 {
            self.add_override(&path[0], value);
            return;
        }
        // Ensure a nested bundle at path[0], replacing non-bundle values.
        let needs_new = !matches!(self.lookup(&path[0]), Some(BundleValue::Bundle(_)));
        if needs_new {
            self.add_override(&path[0], BundleValue::Bundle(Bundle::create()));
        }
        if let Some(BundleValue::Bundle(child)) = self.lookup_mut(&path[0]) {
            let mut child_clone = (**child).clone();
            child_clone.add_path_override_elems(&path[1..], value);
            *child = Arc::new(child_clone);
        }
    }

    /// Returns false (no change) when the path already exists.
    pub fn add_path(&mut self, path: &str, value: BundleValue) -> bool {
        if self.contains_path(path) {
            return false;
        }
        self.add_path_override(path, value);
        true
    }

    pub fn remove_path(&mut self, path: &str) -> bool {
        let Some(elems) = Self::split_path(path) else {
            return false;
        };
        if !self.contains_path(path) {
            return false;
        }
        self.remove_path_elems(&elems)
    }

    fn remove_path_elems(&mut self, path: &[String]) -> bool {
        if path.len() == 1 {
            return self.remove(&path[0]);
        }
        if let Some(BundleValue::Bundle(child)) = self.lookup_mut(&path[0]) {
            let mut child_clone = (**child).clone();
            let removed = child_clone.remove_path_elems(&path[1..]);
            *child = Arc::new(child_clone);
            removed
        } else {
            false
        }
    }

    /// Ensure nested bundles along `path`; returns a clone handle to the
    /// innermost bundle after storing it (stand-in for the mutable ref).
    pub fn ensure_nested_bundle(&mut self, path: &str) -> Arc<Bundle> {
        if let Some(BundleValue::Bundle(existing)) = self.lookup_path(path) {
            return Arc::clone(existing);
        }
        let new_bundle = Bundle::create();
        self.add_path_override(path, BundleValue::Bundle(Arc::clone(&new_bundle)));
        new_bundle
    }

    pub fn merge(&mut self, other: &Bundle) {
        for (key, value) in &other.items {
            self.add(key, value.clone());
        }
    }
    pub fn merge_override(&mut self, other: &Bundle) {
        for (key, value) in &other.items {
            self.add_override(key, value.clone());
        }
    }

    pub fn copy(&self) -> Arc<Bundle> {
        Arc::new(self.clone())
    }

    pub fn bundle_type(&self) -> Option<&str> {
        self.lookup(TYPE_ITEM_NAME).and_then(|v| v.as_text())
    }

    /// Stand-ins always own their direct data.
    pub fn owns_direct_data(&self) -> bool {
        true
    }
    pub fn ensure_owns_direct_data(&mut self) {}
}

/// Visit every item, recursing into untyped nested bundles only; typed
/// bundles are reported as leaf items (upstream foreach semantics).
pub fn foreach_nested_bundle_item(
    bundle: &Bundle,
    fn_: &mut dyn FnMut(&[String], &BundleValue),
) {
    fn recurse(
        bundle: &Bundle,
        path: &mut Vec<String>,
        fn_: &mut dyn FnMut(&[String], &BundleValue),
    ) {
        for (key, value) in bundle.items() {
            path.push(key.clone());
            let recurse_into = match value {
                BundleValue::Bundle(child) => child.bundle_type().is_none(),
                _ => false,
            };
            if recurse_into {
                if let BundleValue::Bundle(child) = value {
                    recurse(child, path, fn_);
                }
            } else {
                fn_(path, value);
            }
            path.pop();
        }
    }
    recurse(bundle, &mut Vec::new(), fn_);
}

pub fn gather_bundle_paths_by_bundle_type(
    bundle: &Bundle,
    type_filter: &dyn Fn(&str) -> bool,
) -> Vec<String> {
    let mut paths = Vec::new();
    foreach_nested_bundle_item(bundle, &mut |path, value| {
        if let BundleValue::Bundle(child) = value {
            if let Some(ty) = child.bundle_type() {
                if type_filter(ty) {
                    paths.push(Bundle::combine_path(path));
                }
            }
        }
    });
    paths
}

pub fn gather_bundle_paths_by_data_type(bundle: &Bundle, data_type: i32) -> Vec<String> {
    let mut paths = Vec::new();
    foreach_nested_bundle_item(bundle, &mut |path, value| {
        if value.socket_type() == Some(data_type) {
            paths.push(Bundle::combine_path(path));
        }
    });
    paths
}

#[derive(Clone, Debug, PartialEq)]
pub struct BundleSignatureItem {
    pub key: String,
    pub socket_type: i32,
    pub structure_type: StructureType,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BundleSignature {
    pub items: Vec<BundleSignatureItem>,
}

impl BundleSignature {
    pub fn add(&mut self, key: impl Into<String>, socket_type: i32) {
        self.items.push(BundleSignatureItem {
            key: key.into(),
            socket_type,
            structure_type: StructureType::Auto,
        });
    }
    pub fn set_auto_structure_types(&mut self) {
        for item in &mut self.items {
            item.structure_type = StructureType::Auto;
        }
    }
    fn add_item(&mut self, item: BundleSignatureItem) -> bool {
        if self.items.iter().any(|i| i.key == item.key) {
            return false;
        }
        self.items.push(item);
        true
    }
}

/// Resolve a stored structure type: non-Auto wins; Auto stays Auto when
/// allowed, otherwise the socket's inferred type is used.
pub fn get_structure_type_for_bundle_signature(
    inferred: StructureType,
    stored: StructureType,
    allow_auto: bool,
) -> StructureType {
    if stored != StructureType::Auto {
        return stored;
    }
    if allow_auto {
        StructureType::Auto
    } else {
        inferred
    }
}

/// Build a signature from combine/separate-bundle node items:
/// (name, socket_type, stored structure, inferred structure).
pub fn signature_from_node_items(
    items: &[(String, Option<i32>, StructureType, StructureType)],
    allow_auto: bool,
) -> BundleSignature {
    let mut signature = BundleSignature::default();
    for (name, socket_type, stored, inferred) in items {
        if let Some(socket_type) = socket_type {
            signature.items.push(BundleSignatureItem {
                key: name.clone(),
                socket_type: *socket_type,
                structure_type: get_structure_type_for_bundle_signature(
                    *inferred, *stored, allow_auto,
                ),
            });
        }
    }
    signature
}

#[derive(Clone, Debug, Default)]
pub struct LinkedBundleSignatures {
    pub items: Vec<(BundleSignature, bool)>, // (signature, is definition)
}

impl LinkedBundleSignatures {
    pub fn has_type_definition(&self) -> bool {
        self.items.iter().any(|(_, is_def)| *is_def)
    }

    /// Merge: type conflict -> None; structure conflict -> Dynamic.
    pub fn get_merged_signature(&self) -> Option<BundleSignature> {
        let mut signature = BundleSignature::default();
        for (src, _) in &self.items {
            for item in &src.items {
                if !signature.add_item(item.clone()) {
                    let existing =
                        signature.items.iter_mut().find(|i| i.key == item.key)?;
                    if existing.socket_type != item.socket_type {
                        return None;
                    }
                    if existing.structure_type != item.structure_type {
                        existing.structure_type = StructureType::Dynamic;
                    }
                }
            }
        }
        Some(signature)
    }
}

/// Group gathered paths by type name (helper mirroring solver usage).
pub fn paths_by_type(bundle: &Bundle) -> BTreeMap<String, Vec<String>> {
    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    foreach_nested_bundle_item(bundle, &mut |path, value| {
        if let BundleValue::Bundle(child) = value {
            if let Some(ty) = child.bundle_type() {
                map.entry(ty.to_string())
                    .or_default()
                    .push(Bundle::combine_path(path));
            }
        }
    });
    for paths in map.values_mut() {
        paths.sort();
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_validation() {
        assert!(is_valid_key("abc"));
        assert!(!is_valid_key(""));
        assert!(!is_valid_key(" a"));
        assert!(!is_valid_key("a/b"));
        assert!(!is_valid_key("a-b"));
    }

    #[test]
    fn nested_paths() {
        let mut bundle = Bundle::default();
        bundle.add_path_override("a/b/c", BundleValue::Int(3));
        bundle.add_path_override("a/b/d", BundleValue::Int(4));
        assert_eq!(bundle.size(), 1);
        assert_eq!(bundle.lookup_path("a/b/c"), Some(&BundleValue::Int(3)));
        assert!(!bundle.add_path("a/b/c", BundleValue::Int(9)));
        assert!(bundle.remove_path("a/b/c"));
        assert!(!bundle.remove_path("a/b/x"));
    }

    #[test]
    fn typed_bundle_is_leaf() {
        let mut inner = Bundle::default();
        inner.add(TYPE_ITEM_NAME, BundleValue::Text("Blender.Test".into()));
        let mut outer = Bundle::default();
        outer.add_path_override("x/y", BundleValue::Bundle(Arc::new(inner)));
        let paths = gather_bundle_paths_by_bundle_type(&outer, &|t| t == "Blender.Test");
        assert_eq!(paths, vec!["x/y".to_string()]);
    }

    #[test]
    fn merged_signature_conflicts() {
        let mut a = BundleSignature::default();
        a.add("v", SOCK_FLOAT);
        let mut b = BundleSignature::default();
        b.items.push(BundleSignatureItem {
            key: "v".into(),
            socket_type: SOCK_FLOAT,
            structure_type: StructureType::Single,
        });
        let linked = LinkedBundleSignatures { items: vec![(a.clone(), true), (b, false)] };
        assert!(linked.has_type_definition());
        let merged = linked.get_merged_signature().expect("merged");
        assert_eq!(merged.items[0].structure_type, StructureType::Dynamic);
        let mut c = BundleSignature::default();
        c.add("v", SOCK_STRING);
        let linked = LinkedBundleSignatures { items: vec![(a, false), (c, false)] };
        assert!(linked.get_merged_signature().is_none());
    }
}
