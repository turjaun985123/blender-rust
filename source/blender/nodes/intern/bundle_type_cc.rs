//! Rust port of `source/blender/nodes/intern/bundle_type.cc` (upstream
//! 7d892b4e). Flat/nested bundle types and their global registry. Socket
//! declarations are stand-ins (name + socket-type id); registry semantics
//! mirror upstream: a name may map to several types, single-flat lookup
//! only succeeds for exactly one flat type.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

pub const ORIGINAL_PATH: &str = "source/blender/nodes/intern/bundle_type.cc";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str = "written";

/// `SOCK_STRING` from DNA_node_types.h, used for the bundle "Type" item.
pub const SOCK_STRING: i32 = 7;
pub const TYPE_ITEM_NAME: &str = "Type";

#[derive(Clone, Debug, PartialEq)]
pub struct SocketDeclaration {
    pub name: String,
    pub socket_type: i32,
}

impl SocketDeclaration {
    pub fn new(name: impl Into<String>, socket_type: i32) -> Self {
        Self { name: name.into(), socket_type }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BundleSignatureItem {
    pub key: String,
    pub socket_type: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BundleSignature {
    pub items: Vec<BundleSignatureItem>,
}

impl BundleSignature {
    pub fn add(&mut self, key: impl Into<String>, socket_type: i32) {
        self.items.push(BundleSignatureItem { key: key.into(), socket_type });
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FlatBundleType {
    name: String,
    items: Vec<SocketDeclaration>,
}

pub type FlatBundleTypePtr = Arc<FlatBundleType>;

impl FlatBundleType {
    pub fn new(name: impl Into<String>, decls: Vec<SocketDeclaration>) -> Self {
        Self { name: name.into(), items: decls }
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn items(&self) -> &[SocketDeclaration] {
        &self.items
    }
    pub fn find_decl(&self, name: &str) -> Option<&SocketDeclaration> {
        self.items.iter().find(|item| item.name == name)
    }
    /// Signature starts with the string "Type" item, then one item per decl.
    pub fn to_bundle_signature(&self) -> BundleSignature {
        let mut signature = BundleSignature::default();
        signature.add(TYPE_ITEM_NAME, SOCK_STRING);
        for item in &self.items {
            signature.add(item.name.clone(), item.socket_type);
        }
        signature
    }
}

pub struct FlatBundleTypeBuilder {
    name: String,
    decls: Vec<SocketDeclaration>,
}

impl FlatBundleTypeBuilder {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), decls: Vec::new() }
    }
    pub fn add(&mut self, decl: SocketDeclaration) -> &mut Self {
        self.decls.push(decl);
        self
    }
    pub fn build(self) -> FlatBundleTypePtr {
        Arc::new(FlatBundleType::new(self.name, self.decls))
    }
}

#[derive(Clone, Debug)]
pub struct NestedBundleType {
    name: String,
    items: Vec<FlatBundleTypePtr>,
}

pub type NestedBundleTypePtr = Arc<NestedBundleType>;

impl NestedBundleType {
    pub fn new(name: impl Into<String>, bundle_types: Vec<FlatBundleTypePtr>) -> Self {
        Self { name: name.into(), items: bundle_types }
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn items(&self) -> &[FlatBundleTypePtr] {
        &self.items
    }
}

#[derive(Clone, Debug)]
pub enum BundleType {
    Flat(FlatBundleTypePtr),
    Nested(NestedBundleTypePtr),
}

impl BundleType {
    pub fn name(&self) -> &str {
        match self {
            BundleType::Flat(t) => t.name(),
            BundleType::Nested(t) => t.name(),
        }
    }
    pub fn is_flat(&self) -> bool {
        matches!(self, BundleType::Flat(_))
    }
}

impl From<FlatBundleTypePtr> for BundleType {
    fn from(value: FlatBundleTypePtr) -> Self {
        BundleType::Flat(value)
    }
}

impl From<NestedBundleTypePtr> for BundleType {
    fn from(value: NestedBundleTypePtr) -> Self {
        BundleType::Nested(value)
    }
}

/// Registry keyed by type name; several distinct types may share a name
/// (upstream stores a set per name, deduplicated by identity).
#[derive(Default)]
pub struct BundleTypeRegistry {
    types: HashMap<String, Vec<BundleType>>,
}

impl BundleTypeRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_type(&mut self, bundle_type: BundleType) {
        let entry = self.types.entry(bundle_type.name().to_string()).or_default();
        let already = entry.iter().any(|existing| match (existing, &bundle_type) {
            (BundleType::Flat(a), BundleType::Flat(b)) => Arc::ptr_eq(a, b),
            (BundleType::Nested(a), BundleType::Nested(b)) => Arc::ptr_eq(a, b),
            _ => false,
        });
        if !already {
            entry.push(bundle_type);
        }
    }

    pub fn try_find_single_flat(&self, name: &str) -> Option<FlatBundleTypePtr> {
        let types = self.types.get(name)?;
        if types.len() != 1 {
            return None;
        }
        match &types[0] {
            BundleType::Flat(flat) => Some(Arc::clone(flat)),
            BundleType::Nested(_) => None,
        }
    }

    pub fn get_all_flat_type_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .types
            .iter()
            .filter(|(_, types)| types.iter().any(|t| t.is_flat()))
            .map(|(name, _)| name.clone())
            .collect();
        names.sort();
        names
    }
}

fn global_registry() -> &'static Mutex<BundleTypeRegistry> {
    static REGISTRY: OnceLock<Mutex<BundleTypeRegistry>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(BundleTypeRegistry::new()))
}

pub fn register_bundle_type(bundle_type: BundleType) {
    if let Ok(mut registry) = global_registry().lock() {
        registry.register_type(bundle_type);
    }
}

pub fn try_find_single_flat_bundle_type(name: &str) -> Option<FlatBundleTypePtr> {
    global_registry().lock().ok()?.try_find_single_flat(name)
}

pub fn get_all_flat_bundle_type_names() -> Vec<String> {
    global_registry()
        .lock()
        .map(|registry| registry.get_all_flat_type_names())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(name: &str) -> FlatBundleTypePtr {
        let mut builder = FlatBundleTypeBuilder::new(name);
        builder.add(SocketDeclaration::new("value", 0));
        builder.build()
    }

    #[test]
    fn signature_starts_with_type_item() {
        let signature = flat("Blender.Test").to_bundle_signature();
        assert_eq!(signature.items.len(), 2);
        assert_eq!(signature.items[0].key, "Type");
        assert_eq!(signature.items[0].socket_type, SOCK_STRING);
        assert_eq!(signature.items[1].key, "value");
    }

    #[test]
    fn registry_single_flat_rules() {
        let mut registry = BundleTypeRegistry::new();
        let one = flat("A");
        registry.register_type(one.clone().into());
        registry.register_type(one.into());
        assert!(registry.try_find_single_flat("A").is_some());
        registry.register_type(flat("A").into());
        assert!(registry.try_find_single_flat("A").is_none());
        let nested = Arc::new(NestedBundleType::new("B", vec![flat("C")]));
        registry.register_type(nested.into());
        assert!(registry.try_find_single_flat("B").is_none());
        assert_eq!(registry.get_all_flat_type_names(), vec!["A".to_string()]);
    }
}
