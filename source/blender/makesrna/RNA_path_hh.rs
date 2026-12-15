//! RNA paths: parsed representation (`a.b[0]["key"]`), string conversion,
//! sub-path checks, and resolution against a local value tree that stands
//! in for PointerRNA/PropertyRNA data.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/RNA_path.hh";
pub const ORIGINAL_LINES: usize = 510;
pub const STATUS: &str = "written-partial: resolution against real PointerRNA/IDProperty data, ancestor-derived paths from owner IDs, and Python repr of live IDs need the RNA runtime; parsing, formatting and tree resolution are implemented locally";

use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};

/// Path plus optional key/index. A key means a key-based element (index is
/// then only a fallback); index alone means an index-based element;
/// neither means the property as a whole. No negative magic indices.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RnaPath {
    pub path: String,
    pub key: Option<String>,
    pub index: Option<i32>,
}
impl RnaPath {
    pub fn new(path: &str) -> Self { Self { path: path.to_string(), key: None, index: None } }
    pub fn with_index(path: &str, index: i32) -> Self {
        Self { path: path.to_string(), key: None, index: Some(index) }
    }
    pub fn with_key(path: &str, key: &str) -> Self {
        Self { path: path.to_string(), key: Some(key.to_string()), index: None }
    }
    pub fn with_key_and_index(path: &str, key: &str, index: i32) -> Self {
        Self { path: path.to_string(), key: Some(key.to_string()), index: Some(index) }
    }
    pub fn hash_value(&self) -> i64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.path.hash(&mut h);
        self.key.hash(&mut h);
        // Index only participates when no key is present, mirroring equality.
        if self.key.is_none() { self.index.hash(&mut h); }
        h.finish() as i64
    }
    /// Semantic equality: when either side has a key, index is ignored.
    pub fn semantic_eq(&self, other: &RnaPath) -> bool {
        if self.path != other.path || self.key != other.key { return false; }
        if self.key.is_some() || other.key.is_some() { return true; }
        self.index == other.index
    }
}

pub mod rna_path {
    #[derive(Clone, Debug, PartialEq, Eq, Hash)]
    pub struct Member { pub identifier: String }
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct LookupIndex { pub index: i64 }
    #[derive(Clone, Debug, PartialEq, Eq, Hash)]
    pub struct LookupKey { pub key: String }
    #[derive(Clone, Debug, PartialEq, Eq, Hash)]
    pub enum Item {
        Member(Member),
        LookupIndex(LookupIndex),
        LookupKey(LookupKey),
    }
    impl Item {
        pub fn variant_index(&self) -> usize {
            match self { Item::Member(_) => 0, Item::LookupIndex(_) => 1, Item::LookupKey(_) => 2 }
        }
        pub fn hash_value(&self) -> u64 {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            (self.variant_index() as u64).hash(&mut h);
            match self {
                Item::Member(m) => m.identifier.hash(&mut h),
                Item::LookupIndex(i) => i.index.hash(&mut h),
                Item::LookupKey(k) => k.key.hash(&mut h),
            }
            h.finish()
        }
    }
    pub fn item_to_string(item: &Item) -> String {
        match item {
            Item::Member(m) => m.identifier.clone(),
            Item::LookupIndex(i) => format!("[{}]", i.index),
            Item::LookupKey(k) => super::rna_path_name_to_infix(&k.key),
        }
    }
    pub fn items_to_string(items: &[Item]) -> String {
        let mut out = String::new();
        for item in items {
            match item {
                Item::Member(_) => {
                    if !out.is_empty() { out.push('.'); }
                    out.push_str(&item_to_string(item));
                }
                _ => out.push_str(&item_to_string(item)),
            }
        }
        out
    }
}

pub type ParsedRnaPathRef<'a> = &'a [rna_path::Item];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedRnaPath { pub items: Vec<rna_path::Item> }
impl ParsedRnaPath {
    pub fn from_items(items: &[rna_path::Item]) -> Self { Self { items: items.to_vec() } }

    /// Parse `member.member[3]["key"]`; quoted keys support `\"` and `\\`.
    /// A leading lookup (`["custom"]`) is accepted. Empty path parses empty.
    pub fn from_string(path: &str) -> Option<ParsedRnaPath> {
        let bytes: Vec<char> = path.chars().collect();
        let mut items = Vec::new();
        let mut i = 0usize;
        let mut expect_member = true;
        while i < bytes.len() {
            match bytes[i] {
                '.' => {
                    if expect_member && !items.is_empty() { return None; }
                    if items.is_empty() { return None; }
                    expect_member = true;
                    i += 1;
                    if i >= bytes.len() { return None; }
                }
                '[' => {
                    i += 1;
                    if i < bytes.len() && bytes[i] == '"' {
                        i += 1;
                        let mut key = String::new();
                        let mut closed = false;
                        while i < bytes.len() {
                            match bytes[i] {
                                '\\' if i + 1 < bytes.len() => { key.push(bytes[i + 1]); i += 2; }
                                '"' => { closed = true; i += 1; break; }
                                c => { key.push(c); i += 1; }
                            }
                        }
                        if !closed || i >= bytes.len() || bytes[i] != ']' { return None; }
                        i += 1;
                        items.push(rna_path::Item::LookupKey(rna_path::LookupKey { key }));
                    } else {
                        let start = i;
                        if i < bytes.len() && (bytes[i] == '-' || bytes[i] == '+') { i += 1; }
                        while i < bytes.len() && bytes[i].is_ascii_digit() { i += 1; }
                        if start == i || i >= bytes.len() || bytes[i] != ']' { return None; }
                        let text: String = bytes[start..i].iter().collect();
                        let index: i64 = text.parse().ok()?;
                        i += 1;
                        items.push(rna_path::Item::LookupIndex(rna_path::LookupIndex { index }));
                    }
                    expect_member = false;
                }
                c if c.is_ascii_alphabetic() || c == '_' => {
                    if !expect_member && !items.is_empty() { return None; }
                    let start = i;
                    while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == '_') {
                        i += 1;
                    }
                    let identifier: String = bytes[start..i].iter().collect();
                    items.push(rna_path::Item::Member(rna_path::Member { identifier }));
                    expect_member = false;
                }
                _ => return None,
            }
        }
        if expect_member && !items.is_empty() { return None; }
        Some(ParsedRnaPath { items })
    }

    pub fn to_string(&self) -> String { rna_path::items_to_string(&self.items) }
    /// True when this path starts with `root_path` (identical counts).
    pub fn is_subpath(&self, root_path: ParsedRnaPathRef<'_>) -> bool {
        self.items.len() >= root_path.len()
            && self.items.iter().zip(root_path.iter()).all(|(a, b)| a == b)
    }
    pub fn as_ref_items(&self) -> ParsedRnaPathRef<'_> { &self.items }
    pub fn append_member(&mut self, member: &str) {
        self.items.push(rna_path::Item::Member(rna_path::Member { identifier: member.to_string() }));
    }
    pub fn append_lookup_key(&mut self, key: &str) {
        self.items.push(rna_path::Item::LookupKey(rna_path::LookupKey { key: key.to_string() }));
    }
    pub fn append_lookup_index(&mut self, index: i64) {
        self.items.push(rna_path::Item::LookupIndex(rna_path::LookupIndex { index }));
    }
    pub fn remove_last(&mut self, count: usize) {
        for _ in 0..count { self.items.pop(); }
    }
    /// Lexicographic ordering over items (member < index < key by variant).
    pub fn lex_cmp(&self, other: &ParsedRnaPath) -> std::cmp::Ordering {
        for (a, b) in self.items.iter().zip(other.items.iter()) {
            let ord = match (a, b) {
                (rna_path::Item::Member(x), rna_path::Item::Member(y)) => x.identifier.cmp(&y.identifier),
                (rna_path::Item::LookupIndex(x), rna_path::Item::LookupIndex(y)) => x.index.cmp(&y.index),
                (rna_path::Item::LookupKey(x), rna_path::Item::LookupKey(y)) => x.key.cmp(&y.key),
                _ => a.variant_index().cmp(&b.variant_index()),
            };
            if ord != std::cmp::Ordering::Equal { return ord; }
        }
        self.items.len().cmp(&other.items.len())
    }
}

/// Local value tree standing in for RNA data during resolution.
#[derive(Clone, Debug, PartialEq)]
pub enum RnaValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    Array(Vec<RnaValue>),
    Struct(BTreeMap<String, RnaValue>),
    Collection(Vec<(String, RnaValue)>),
    Pointer(Option<Box<RnaValue>>),
    Null,
}
impl RnaValue {
    pub fn member(&self, name: &str) -> Option<&RnaValue> {
        match self {
            RnaValue::Struct(map) => map.get(name),
            RnaValue::Pointer(Some(inner)) => inner.member(name),
            _ => None,
        }
    }
    pub fn lookup_index(&self, index: i64) -> Option<&RnaValue> {
        let idx = usize::try_from(index).ok()?;
        match self {
            RnaValue::Array(items) => items.get(idx),
            RnaValue::Collection(items) => items.get(idx).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn lookup_key(&self, key: &str) -> Option<&RnaValue> {
        match self {
            RnaValue::Collection(items) => items.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            RnaValue::Struct(map) => map.get(key),
            _ => None,
        }
    }
    pub fn is_null_pointer(&self) -> bool {
        matches!(self, RnaValue::Null | RnaValue::Pointer(None))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PropertyElemRna {
    pub parent_path: String,
    pub prop: String,
    pub index: i32,
}

/// Resolve a parsed path; returns the value plus trailing array index.
/// With `maybe_null`, a null pointer along the way still resolves.
pub fn rna_path_resolve_full<'a>(
    root: &'a RnaValue,
    path: ParsedRnaPathRef<'_>,
    maybe_null: bool,
) -> Option<(&'a RnaValue, i32)> {
    let mut current = root;
    let mut index = -1i32;
    for item in path {
        if current.is_null_pointer() {
            return if maybe_null { Some((current, index)) } else { None };
        }
        index = -1;
        current = match item {
            rna_path::Item::Member(m) => current.member(&m.identifier)?,
            rna_path::Item::LookupIndex(i) => {
                index = i.index as i32;
                current.lookup_index(i.index)?
            }
            rna_path::Item::LookupKey(k) => current.lookup_key(&k.key)?,
        };
    }
    Some((current, index))
}
pub fn rna_path_resolve<'a>(root: &'a RnaValue, path: &str) -> Option<&'a RnaValue> {
    let parsed = ParsedRnaPath::from_string(path)?;
    rna_path_resolve_full(root, &parsed.items, false).map(|(v, _)| v)
}
/// Property resolution requires the final step to be a member.
pub fn rna_path_resolve_property<'a>(root: &'a RnaValue, path: &str) -> Option<(&'a RnaValue, String)> {
    let parsed = ParsedRnaPath::from_string(path)?;
    let (last, head) = parsed.items.split_last()?;
    let prop = match last {
        rna_path::Item::Member(m) => m.identifier.clone(),
        _ => return None,
    };
    let (parent, _) = rna_path_resolve_full(root, head, false)?;
    parent.member(&prop)?;
    Some((parent, prop))
}
/// Element-by-element resolution for relative-path computations.
pub fn rna_path_resolve_elements(root: &RnaValue, path: &str) -> Option<Vec<PropertyElemRna>> {
    let parsed = ParsedRnaPath::from_string(path)?;
    let mut elements = Vec::new();
    let mut current = root;
    let mut parent_path = String::new();
    for item in &parsed.items {
        match item {
            rna_path::Item::Member(m) => {
                elements.push(PropertyElemRna { parent_path: parent_path.clone(), prop: m.identifier.clone(), index: -1 });
                current = current.member(&m.identifier)?;
                if !parent_path.is_empty() { parent_path.push('.'); }
                parent_path.push_str(&m.identifier);
            }
            rna_path::Item::LookupIndex(i) => {
                if let Some(last) = elements.last_mut() { last.index = i.index as i32; }
                current = current.lookup_index(i.index)?;
                parent_path.push_str(&format!("[{}]", i.index));
            }
            rna_path::Item::LookupKey(k) => {
                current = current.lookup_key(&k.key)?;
                parent_path.push_str(&rna_path_name_to_infix(&k.key));
            }
        }
    }
    Some(elements)
}

/// Append a property (and optional key) to an existing path string.
pub fn rna_path_append(path: Option<&str>, prop: &str, intkey: i32, strkey: Option<&str>) -> String {
    let mut out = match path {
        Some(p) if !p.is_empty() => format!("{p}.{prop}"),
        _ => prop.to_string(),
    };
    if let Some(key) = strkey {
        out.push_str(&rna_path_name_to_infix(key));
    } else if intkey >= 0 {
        out.push_str(&rna_path_number_to_infix(intkey));
    }
    out
}

/// Find where the trailing array-index token starts, for array properties.
pub fn rna_path_array_index_token_find<'a>(path: &'a str, is_array_prop: bool) -> Option<&'a str> {
    if !is_array_prop { return None; }
    let parsed = ParsedRnaPath::from_string(path)?;
    match parsed.items.last() {
        Some(rna_path::Item::LookupIndex(_)) => {
            let pos = path.rfind('[')?;
            Some(&path[pos..])
        }
        _ => None,
    }
}

/// Escaped bracketed name infix: `Bone "x"` becomes `["Bone \"x\""]`.
pub fn rna_path_name_to_infix(name: &str) -> String {
    let mut out = String::from("[\"");
    for c in name.chars() {
        if c == '"' || c == '\\' { out.push('\\'); }
        out.push(c);
    }
    out.push_str("\"]");
    out
}
pub fn rna_path_number_to_infix(number: i32) -> String { format!("[{number}]") }

/// Old/new keys for updating paths after a rename or reorder.
pub fn rna_generate_keys_for_path_rename(
    old_infix: &str,
    new_infix: &str,
    old_subscript: i32,
    new_subscript: i32,
    infix_is_name: bool,
) -> (String, String) {
    if !old_infix.is_empty() || !new_infix.is_empty() {
        if infix_is_name {
            (rna_path_name_to_infix(old_infix), rna_path_name_to_infix(new_infix))
        } else {
            (format!("[{old_infix}]"), format!("[{new_infix}]"))
        }
    } else {
        (rna_path_number_to_infix(old_subscript), rna_path_number_to_infix(new_subscript))
    }
}

/// Python-style full path for an ID in a named collection.
pub fn rna_path_full_id_py(collection: &str, id_name: &str) -> String {
    format!("bpy.data.{collection}{}", rna_path_name_to_infix(id_name))
}
pub fn rna_path_property_py(prop: &str, index: i32) -> String {
    if index >= 0 { format!("{prop}[{index}]") } else { prop.to_string() }
}
pub fn rna_path_struct_property_py(struct_path: Option<&str>, prop: &str, index: i32) -> Option<String> {
    let base = struct_path?;
    Some(format!("{base}.{}", rna_path_property_py(prop, index)))
}
/// Expand a flattened index into per-dimension infixes.
pub fn rna_path_from_ptr_to_property_index(prop: &str, lengths: &[i32], index_dim: i32, index: i32) -> String {
    let mut out = prop.to_string();
    if index_dim <= 0 { return out; }
    let mut remaining = index;
    let mut parts = Vec::new();
    for &len in lengths.iter().rev() {
        if len > 0 { parts.push(remaining % len); remaining /= len; }
    }
    parts.reverse();
    for part in parts.iter().take(index_dim as usize) {
        out.push_str(&rna_path_number_to_infix(*part));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> RnaValue {
        let mut object = BTreeMap::new();
        object.insert("location".to_string(), RnaValue::Array(vec![
            RnaValue::Float(1.0), RnaValue::Float(2.0), RnaValue::Float(3.0),
        ]));
        let mut scene = BTreeMap::new();
        scene.insert("objects".to_string(), RnaValue::Collection(vec![
            ("Cube".to_string(), RnaValue::Struct(object)),
        ]));
        RnaValue::Struct(scene)
    }
    #[test]
    fn parse_and_format_round_trip() {
        let path = ParsedRnaPath::from_string("objects[\"Cube\"].location[1]").unwrap();
        assert_eq!(path.to_string(), "objects[\"Cube\"].location[1]");
        assert!(ParsedRnaPath::from_string("a..b").is_none());
        assert!(ParsedRnaPath::from_string("a[\"x]").is_none());
        let root = ParsedRnaPath::from_string("objects").unwrap();
        assert!(path.is_subpath(&root.items));
    }
    #[test]
    fn resolve_tree() {
        let root = sample();
        assert_eq!(rna_path_resolve(&root, "objects[\"Cube\"].location[2]"), Some(&RnaValue::Float(3.0)));
        let (parent, prop) = rna_path_resolve_property(&root, "objects[0].location").unwrap();
        assert_eq!(prop, "location");
        assert!(parent.member("location").is_some());
        let elements = rna_path_resolve_elements(&root, "objects[0].location[1]").unwrap();
        assert_eq!(elements.len(), 2);
        assert_eq!(elements[1].index, 1);
    }
    #[test]
    fn rna_path_semantics_and_infixes() {
        let a = RnaPath::with_key_and_index("modifiers", "SimpleDeform", 5);
        let b = RnaPath::with_key_and_index("modifiers", "SimpleDeform", 9);
        assert!(a.semantic_eq(&b));
        assert_eq!(a.hash_value(), b.hash_value());
        assert_eq!(rna_path_name_to_infix("Bone \"test\""), "[\"Bone \\\"test\\\"\"]");
        assert_eq!(rna_path_number_to_infix(1), "[1]");
        assert_eq!(
            rna_generate_keys_for_path_rename("Old", "New", 0, 1, true),
            ("[\"Old\"]".to_string(), "[\"New\"]".to_string())
        );
        assert_eq!(rna_path_array_index_token_find("location[2]", true), Some("[2]"));
        assert_eq!(rna_path_array_index_token_find("location[2]", false), None);
    }
}
