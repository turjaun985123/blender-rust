// RNA data-path parsing, resolution and generation.
//
// Parsed-path representation, tokenizers, ordering, append/back helpers,
// resolution over a local struct/property tree, ID-property path search,
// embedded-ID prefix handling, Python-style path formatting and rename-key
// generation are implemented here.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_path.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 1535;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: resolution runs over a local struct/property and IDProperty tree; real PointerRNA/PropertyRNA/ID owner lookup, live IDProperty storage and Python object construction are host responsibilities";

// ---------------------------------------------------------------------------
// Local stand-in model for RNA path parsing and resolution. The parsed
// representation, tokenizers, ordering, append/back helpers and infix
// generation follow the upstream logic directly; resolution runs over a
// local struct/property tree standing in for PointerRNA/PropertyRNA, and
// ID-property path search runs over a local IDProperty tree.
// ---------------------------------------------------------------------------

use std::cmp::Ordering;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// `RNAPath`: a path string plus an optional key or index. When a key is
/// present the index is ignored for equality and hashing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RnaPath {
    pub path: String,
    pub key: Option<String>,
    pub index: Option<i32>,
}

impl RnaPath {
    pub fn new(path: &str) -> Self {
        Self { path: path.to_string(), key: None, index: None }
    }
    pub fn with_index(path: &str, index: i32) -> Self {
        Self { path: path.to_string(), key: None, index: Some(index) }
    }
    pub fn with_key(path: &str, key: &str) -> Self {
        Self { path: path.to_string(), key: Some(key.to_string()), index: None }
    }

    /// Semantic equality (`operator==`): key presence makes the index
    /// irrelevant on both sides.
    pub fn semantic_eq(&self, other: &RnaPath) -> bool {
        if self.path != other.path {
            return false;
        }
        if self.key.is_some() || other.key.is_some() {
            return self.key == other.key;
        }
        self.index == other.index
    }

    /// `RNAPath::hash`: key if present, else index (default 0).
    pub fn hash_value(&self) -> i64 {
        let mut hasher = DefaultHasher::new();
        self.path.hash(&mut hasher);
        match &self.key {
            Some(key) => key.hash(&mut hasher),
            None => self.index.unwrap_or(0).hash(&mut hasher),
        }
        hasher.finish() as i64
    }
}

/// Parsed path items (`blender::rna_path::Item`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PathItem {
    Member(String),
    LookupIndex(i64),
    LookupKey(String),
}

impl PathItem {
    fn variant_index(&self) -> usize {
        match self {
            PathItem::Member(_) => 0,
            PathItem::LookupIndex(_) => 1,
            PathItem::LookupKey(_) => 2,
        }
    }
}

/// Escape a string for use inside `["..."]` (`BLI_str_escape`).
pub fn str_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out
}

/// Reverse of [`str_escape`] for the escapes path tokens can contain
/// (`BLI_str_unescape`).
pub fn str_unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some(other) => out.push(other),
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// `rna_path_token`: read up to `.` or `[`, stepping past a `.`.
/// Returns the token and the remaining path.
pub fn path_token(path: &str) -> Option<(String, &str)> {
    let end = path.find(['.', '[']).unwrap_or(path.len());
    if end == 0 {
        return None;
    }
    let token = &path[..end];
    let rest = &path[end..];
    let rest = rest.strip_prefix('.').unwrap_or(rest);
    Some((token.to_string(), rest))
}

/// `rna_path_token_in_brackets`: `[0]` -> (`0`, unquoted),
/// `["a\"b"]` -> (`a"b`, quoted). Empty quoted keys are valid; empty
/// unquoted brackets are not.
pub fn path_token_in_brackets(path: &str) -> Option<(String, bool, &str)> {
    let rest = path.strip_prefix('[')?;
    if let Some(quoted) = rest.strip_prefix('"') {
        // Find the closing quote that is not escaped.
        let bytes = quoted.as_bytes();
        let mut i = 0;
        let mut end = None;
        while i < bytes.len() {
            match bytes[i] {
                b'\\' => i += 2,
                b'"' => {
                    end = Some(i);
                    break;
                }
                _ => i += 1,
            }
        }
        let end = end?;
        let token = str_unescape(&quoted[..end]);
        let after = quoted[end + 1..].strip_prefix(']')?;
        let after = after.strip_prefix('.').unwrap_or(after);
        Some((token, true, after))
    } else {
        let end = rest.find(']')?;
        if end == 0 {
            return None;
        }
        let token = &rest[..end];
        let after = &rest[end + 1..];
        let after = after.strip_prefix('.').unwrap_or(after);
        Some((token.to_string(), false, after))
    }
}

/// A parsed RNA path (`ParsedRNAPath`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedRnaPath {
    pub items: Vec<PathItem>,
}

impl ParsedRnaPath {
    /// `ParsedRNAPath::from_string`: empty or malformed paths fail.
    /// Unquoted bracket tokens must be plain integers (`0` only as
    /// exactly "0", matching the upstream atoi check).
    pub fn from_string(path: &str) -> Option<ParsedRnaPath> {
        if path.is_empty() {
            return None;
        }
        let mut items = Vec::new();
        let mut current = path;
        while !current.is_empty() {
            if current.starts_with('[') {
                let (token, quoted, rest) = path_token_in_brackets(current)?;
                if quoted {
                    items.push(PathItem::LookupKey(token));
                } else {
                    let index: i64 = token.parse().ok()?;
                    if index == 0 && token != "0" {
                        return None;
                    }
                    items.push(PathItem::LookupIndex(index));
                }
                current = rest;
            } else {
                let (token, rest) = path_token(current)?;
                items.push(PathItem::Member(token));
                current = rest;
            }
        }
        Some(ParsedRnaPath { items })
    }

    /// `ParsedRNAPath::is_subpath`: this path starts with `root`.
    pub fn is_subpath(&self, root: &[PathItem]) -> bool {
        root.len() <= self.items.len() && self.items[..root.len()] == *root
    }

    pub fn to_string(&self) -> String {
        path_items_to_string(&self.items)
    }
}

impl Ord for ParsedRnaPath {
    /// Lexicographic ordering: item by item, variant kind first
    /// (Member < LookupIndex < LookupKey), shorter prefix first.
    fn cmp(&self, other: &Self) -> Ordering {
        for (left, right) in self.items.iter().zip(other.items.iter()) {
            if left == right {
                continue;
            }
            if left.variant_index() != right.variant_index() {
                return left.variant_index().cmp(&right.variant_index());
            }
            return match (left, right) {
                (PathItem::Member(a), PathItem::Member(b)) => a.cmp(b),
                (PathItem::LookupIndex(a), PathItem::LookupIndex(b)) => a.cmp(b),
                (PathItem::LookupKey(a), PathItem::LookupKey(b)) => a.cmp(b),
                _ => Ordering::Equal,
            };
        }
        self.items.len().cmp(&other.items.len())
    }
}

impl PartialOrd for ParsedRnaPath {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// `rna_path::to_string` for one item.
pub fn path_item_to_string(item: &PathItem) -> String {
    match item {
        PathItem::Member(name) => name.clone(),
        PathItem::LookupIndex(index) => format!("[{index}]"),
        PathItem::LookupKey(key) => format!("[\"{}\"]", str_escape(key)),
    }
}

/// `rna_path::to_string` for a span of items: members are dot-joined,
/// lookups attach directly.
pub fn path_items_to_string(items: &[PathItem]) -> String {
    let mut result = String::new();
    for item in items {
        if let PathItem::Member(_) = item {
            if !result.is_empty() {
                result.push('.');
            }
        }
        result.push_str(&path_item_to_string(item));
    }
    result
}

// ---------------------------------------------------------------------------
// Resolution over a local struct/property tree.
// ---------------------------------------------------------------------------

/// Property kinds the resolver distinguishes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropKind {
    Pointer,
    Collection,
    /// Scalar or array value; `array_dims` gives dimension sizes.
    Value,
}

/// One property in the local model.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelProperty {
    pub identifier: String,
    pub kind: PropKind,
    /// Array dimension sizes for value properties (empty = scalar).
    pub array_dims: Vec<i32>,
    /// For pointer properties: the pointed-to struct, if non-null.
    pub pointer: Option<Box<ModelStruct>>,
    /// For collections: items by (optional key, struct).
    pub items: Vec<(Option<String>, ModelStruct)>,
    /// Collection type struct, used when a member follows a collection.
    pub collection_type: Option<Box<ModelStruct>>,
    /// True for IDProperty-backed properties (not real RNA).
    pub is_idprop: bool,
}

impl ModelProperty {
    pub fn value(identifier: &str) -> Self {
        Self {
            identifier: identifier.to_string(),
            kind: PropKind::Value,
            array_dims: Vec::new(),
            pointer: None,
            items: Vec::new(),
            collection_type: None,
            is_idprop: false,
        }
    }
    pub fn array(identifier: &str, dims: Vec<i32>) -> Self {
        Self { array_dims: dims, ..Self::value(identifier) }
    }
    pub fn pointer(identifier: &str, target: Option<ModelStruct>) -> Self {
        Self {
            kind: PropKind::Pointer,
            pointer: target.map(Box::new),
            ..Self::value(identifier)
        }
    }
    pub fn collection(identifier: &str, items: Vec<(Option<String>, ModelStruct)>) -> Self {
        Self { kind: PropKind::Collection, items, ..Self::value(identifier) }
    }
}

/// One struct instance in the local model.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelStruct {
    pub type_name: String,
    pub properties: Vec<ModelProperty>,
    /// Custom (ID) properties by name, for `["key"]` lookups.
    pub idprops: Vec<ModelProperty>,
    /// Path from the owner ID to this struct, when the type defines one.
    pub path_from_id: Option<String>,
    pub is_id: bool,
}

impl ModelStruct {
    pub fn new(type_name: &str) -> Self {
        Self { type_name: type_name.to_string(), ..Default::default() }
    }
    pub fn find_property(&self, identifier: &str) -> Option<&ModelProperty> {
        self.properties.iter().find(|p| p.identifier == identifier)
    }
}

/// One resolved path element (`PropertyElemRNA`): the struct holding the
/// property, the property identifier (empty for a bare pointer), and the
/// flattened array index (-1 when not indexed).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyElem {
    pub struct_type: String,
    pub property: String,
    pub index: i32,
}

/// Outcome of a successful resolution.
#[derive(Debug, Clone, PartialEq)]
pub struct Resolved<'a> {
    /// Final struct (the holder of `property`, or the pointed-to struct
    /// when the pointer was evaluated). `None` models a null pointer.
    pub ptr: Option<&'a ModelStruct>,
    /// Final property identifier, `None` after pointer evaluation.
    pub property: Option<String>,
    /// Flattened array index, -1 when not indexed.
    pub index: i32,
    /// The pointer/collection item itself, when requested.
    pub item_ptr: Option<&'a ModelStruct>,
    pub elements: Vec<PropertyElem>,
}

/// Array item letter to index (`RNA_property_array_item_index`): the
/// usual x/y/z/w and r/g/b/a component letters, -1 otherwise. Which
/// letters apply depends on subtype upstream; the union is used here.
pub fn array_item_index(letter: char) -> i32 {
    match letter {
        'x' | 'r' => 0,
        'y' | 'g' => 1,
        'z' | 'b' => 2,
        'w' | 'a' => 3,
        _ => -1,
    }
}

/// Core resolver (`rna_path_parse`). `eval_pointer` follows a trailing
/// pointer/collection to its value; `want_item_ptr` also reports the
/// item struct without evaluating. The two are mutually exclusive
/// upstream; item reporting wins here when both are set.
pub fn path_parse<'a>(
    root: &'a ModelStruct,
    path: &ParsedRnaPath,
    eval_pointer: bool,
    want_item_ptr: bool,
    want_elements: bool,
) -> Option<Resolved<'a>> {
    if path.items.is_empty() {
        return None;
    }
    let do_item_ptr = want_item_ptr && !eval_pointer;
    let mut cur: Option<&ModelStruct> = Some(root);
    let mut prop: Option<&ModelProperty> = None;
    let mut index: i32 = -1;
    let mut item_ptr: Option<&ModelStruct> = None;
    let mut elements: Vec<PropertyElem> = Vec::new();
    let mut i = 0usize;
    while i < path.items.len() {
        if do_item_ptr {
            item_ptr = None;
        }
        let cur_struct = cur?;
        prop = match &path.items[i] {
            PathItem::Member(name) => cur_struct.find_property(name),
            PathItem::LookupKey(key) => cur_struct.idprops.iter().find(|p| p.identifier == *key),
            PathItem::LookupIndex(_) => return None,
        };
        let property = prop?;
        if want_elements {
            elements.push(PropertyElem {
                struct_type: cur_struct.type_name.clone(),
                property: property.identifier.clone(),
                index: -1,
            });
        }
        i += 1;
        match property.kind {
            PropKind::Pointer => {
                let mut next: Option<&ModelStruct> = None;
                if do_item_ptr || eval_pointer || i < path.items.len() {
                    next = property.pointer.as_deref();
                }
                if do_item_ptr {
                    item_ptr = next;
                }
                if eval_pointer || i < path.items.len() {
                    cur = next;
                    prop = None;
                    index = -1;
                }
            }
            PropKind::Collection => {
                if i < path.items.len() {
                    let next: Option<&ModelStruct> = match &path.items[i] {
                        PathItem::LookupKey(key) => {
                            let found = property
                                .items
                                .iter()
                                .find(|(k, _)| k.as_deref() == Some(key.as_str()))
                                .map(|(_, s)| s);
                            i += 1;
                            Some(found?)
                        }
                        PathItem::LookupIndex(idx) => {
                            let found = if *idx >= 0 {
                                property.items.get(*idx as usize).map(|(_, s)| s)
                            } else {
                                None
                            };
                            i += 1;
                            Some(found?)
                        }
                        PathItem::Member(_) => {
                            // Member follows collection: resolve to the
                            // collection type, member stays for next round.
                            Some(property.collection_type.as_deref()?)
                        }
                    };
                    if eval_pointer || i < path.items.len() {
                        cur = next;
                        prop = None;
                        index = -1;
                    } else if do_item_ptr {
                        item_ptr = next;
                    }
                }
            }
            PropKind::Value => {
                if i < path.items.len() {
                    let dims = &property.array_dims;
                    let dim = dims.len();
                    let mut array_indices = vec![0i32; dim];
                    for d in 0..dim {
                        if i >= path.items.len() {
                            return None;
                        }
                        array_indices[d] = match &path.items[i] {
                            PathItem::LookupIndex(idx) => *idx as i32,
                            PathItem::LookupKey(key) => {
                                array_item_index(key.chars().next().unwrap_or('\0'))
                            }
                            PathItem::Member(name) => {
                                if dim != 1 {
                                    return None;
                                }
                                array_item_index(name.chars().next().unwrap_or('\0'))
                            }
                        };
                        if array_indices[d] < 0 || array_indices[d] >= dims[d] {
                            return None;
                        }
                        i += 1;
                    }
                    if i < path.items.len() {
                        return None;
                    }
                    // Flatten over all dimensions, last fastest.
                    let mut dim_total = 1i32;
                    let mut flat = 0i32;
                    for d in (0..dim).rev() {
                        flat += array_indices[d] * dim_total;
                        dim_total *= dims[d];
                    }
                    index = flat;
                    if want_elements {
                        if let Some(last) = elements.last_mut() {
                            last.index = index;
                        }
                    }
                }
            }
        }
    }
    if want_elements {
        let final_elem = PropertyElem {
            struct_type: cur.map(|s| s.type_name.clone()).unwrap_or_default(),
            property: prop.map(|p| p.identifier.clone()).unwrap_or_default(),
            index,
        };
        if elements.last() != Some(&final_elem) {
            elements.push(final_elem);
        }
    }
    Some(Resolved {
        ptr: cur,
        property: prop.map(|p| p.identifier.clone()),
        index,
        item_ptr,
        elements,
    })
}

fn parse_or_none(path: Option<&str>) -> Option<ParsedRnaPath> {
    ParsedRnaPath::from_string(path?)
}

/// `RNA_path_resolve`: evaluate trailing pointers; the result must be
/// non-null.
pub fn path_resolve<'a>(root: &'a ModelStruct, path: Option<&str>) -> Option<Resolved<'a>> {
    let parsed = parse_or_none(path)?;
    let resolved = path_parse(root, &parsed, true, false, false)?;
    if resolved.ptr.is_none() {
        return None;
    }
    Some(resolved)
}

/// `RNA_path_resolve_full`: like resolve, with the array index.
pub fn path_resolve_full<'a>(root: &'a ModelStruct, path: Option<&str>) -> Option<Resolved<'a>> {
    path_resolve(root, path)
}

/// `RNA_path_resolve_full_maybe_null`: a null final pointer is allowed.
pub fn path_resolve_full_maybe_null<'a>(
    root: &'a ModelStruct,
    path: Option<&str>,
) -> Option<Resolved<'a>> {
    let parsed = parse_or_none(path)?;
    path_parse(root, &parsed, true, false, false)
}

/// `RNA_path_resolve_property`: do not evaluate the final pointer; a
/// property must remain.
pub fn path_resolve_property<'a>(root: &'a ModelStruct, path: Option<&str>) -> Option<Resolved<'a>> {
    let parsed = parse_or_none(path)?;
    let resolved = path_parse(root, &parsed, false, false, false)?;
    if resolved.ptr.is_none() || resolved.property.is_none() {
        return None;
    }
    Some(resolved)
}

/// `RNA_path_resolve_property_full`.
pub fn path_resolve_property_full<'a>(
    root: &'a ModelStruct,
    path: Option<&str>,
) -> Option<Resolved<'a>> {
    path_resolve_property(root, path)
}

/// `RNA_path_resolve_property_and_item_pointer[_full]`.
pub fn path_resolve_property_and_item_pointer<'a>(
    root: &'a ModelStruct,
    path: Option<&str>,
) -> Option<Resolved<'a>> {
    let parsed = parse_or_none(path)?;
    let resolved = path_parse(root, &parsed, false, true, false)?;
    if resolved.ptr.is_none() || resolved.property.is_none() {
        return None;
    }
    Some(resolved)
}

/// `RNA_path_resolve_elements`: every (struct, property, index) step.
pub fn path_resolve_elements(root: &ModelStruct, path: Option<&str>) -> Option<Vec<PropertyElem>> {
    let parsed = parse_or_none(path)?;
    path_parse(root, &parsed, false, false, true).map(|r| r.elements)
}

/// `RNA_path_append`: extend a path with a property, adding a
/// `["key"]`/`[index]` suffix for collections when a key is given.
pub fn path_append(
    path: Option<&str>,
    property: &ModelProperty,
    intkey: i32,
    strkey: Option<&str>,
) -> String {
    let mut result = String::new();
    if let Some(path) = path {
        result.push_str(path);
        if !path.is_empty() {
            result.push('.');
        }
    }
    result.push_str(&property.identifier);
    let has_key = intkey > -1 || strkey.is_some();
    if has_key && property.kind == PropKind::Collection {
        result.push('[');
        match strkey {
            Some(key) => {
                result.push('"');
                result.push_str(&str_escape(key));
                result.push('"');
            }
            None => result.push_str(&intkey.to_string()),
        }
        result.push(']');
    }
    result
}

/// `RNA_path_back` (unused upstream, kept for parity): strip the last
/// token (and a trailing bracket lookup) from a path.
pub fn path_back(path: &str) -> Option<String> {
    let mut previous: Option<usize> = None;
    let mut current = path;
    let mut offset = 0usize;
    loop {
        let (token, rest) = if current.starts_with('[') {
            let (token, _, rest) = path_token_in_brackets(current)?;
            (token, rest)
        } else {
            path_token(current)?
        };
        let _ = token;
        offset = path.len() - rest.len();
        // A collection lookup may follow the member token.
        let mut rest = rest;
        if rest.starts_with('[') {
            if let Some((_, _, after)) = path_token_in_brackets(rest) {
                rest = after;
                offset = path.len() - rest.len();
            }
        }
        if rest.is_empty() {
            break;
        }
        previous = Some(offset);
        current = rest;
    }
    let mut end = previous?;
    if end > 0 && path.as_bytes()[end - 1] == b'.' {
        end -= 1;
    }
    Some(path[..end].to_string())
}

/// `RNA_path_array_index_token_find`: byte offset where the trailing
/// array-index part (`[1][2]`) of a path starts, if any. Non-array
/// properties never have one.
pub fn path_array_index_token_find(path: &str, is_array_property: bool) -> Option<usize> {
    if !is_array_property {
        return None;
    }
    let bytes = path.as_bytes();
    if bytes.is_empty() || *bytes.last().unwrap() != b']' {
        return None;
    }
    let mut last_valid: Option<usize> = None;
    let mut i = bytes.len() - 1;
    while i > 0 {
        i -= 1;
        match bytes[i] {
            b'[' => {
                if i == 0 || bytes[i - 1] != b']' {
                    return Some(i);
                }
                last_valid = Some(i);
                if i == 0 {
                    break;
                }
                i -= 1;
            }
            b'0'..=b'9' => {}
            _ => return last_valid,
        }
    }
    last_valid
}

// ---------------------------------------------------------------------------
// IDProperty path search.
// ---------------------------------------------------------------------------

/// Local IDProperty tree node kinds relevant to path search.
#[derive(Debug, Clone, PartialEq)]
pub enum IdPropKind {
    Group(Vec<IdProperty>),
    /// Array of group items (collection storage).
    IdpArray(Vec<IdProperty>),
    Leaf,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IdProperty {
    pub name: String,
    /// Identity used to find the needle, standing in for the pointer.
    pub id: usize,
    pub kind: IdPropKind,
    /// Whether a matching RNA property is flagged as IDProperty-backed;
    /// plain custom properties that collide with RNA names are skipped.
    pub rna_backed: bool,
    /// For group/array nodes: the RNA property kind wrapping them.
    pub rna_kind: Option<PropKind>,
}

/// Build a path from a chain of (name, index) links, root first
/// (`rna_idp_path_create`); empty chains yield `None`.
pub fn idp_path_create(chain: &[(String, i32)]) -> Option<String> {
    if chain.is_empty() {
        return None;
    }
    let mut path = String::new();
    for (i, (name, index)) in chain.iter().enumerate() {
        if i > 0 {
            path.push('.');
        }
        path.push_str(name);
        if *index >= 0 {
            path.push_str(&format!("[{index}]"));
        }
    }
    if path.is_empty() {
        None
    } else {
        Some(path)
    }
}

/// `rna_idp_path`: depth-first search for `needle_id` under a group,
/// descending only into RNA-backed pointer groups and collection
/// arrays. Returns the dotted path to the needle.
pub fn idp_path(haystack: &[IdProperty], needle_id: usize) -> Option<String> {
    fn search(
        group: &[IdProperty],
        needle_id: usize,
        chain: &mut Vec<(String, i32)>,
    ) -> Option<String> {
        for item in group {
            if item.id == needle_id {
                chain.push((item.name.clone(), -1));
                let path = idp_path_create(chain);
                chain.pop();
                return path;
            }
            if !item.rna_backed {
                continue;
            }
            match &item.kind {
                IdPropKind::Group(children) if item.rna_kind == Some(PropKind::Pointer) => {
                    chain.push((item.name.clone(), -1));
                    let found = search(children, needle_id, chain);
                    chain.pop();
                    if found.is_some() {
                        return found;
                    }
                }
                IdPropKind::IdpArray(items) if item.rna_kind == Some(PropKind::Collection) => {
                    for (index, element) in items.iter().enumerate() {
                        if element.id == needle_id {
                            chain.push((item.name.clone(), index as i32));
                            let path = idp_path_create(chain);
                            chain.pop();
                            return path;
                        }
                        if let IdPropKind::Group(children) = &element.kind {
                            chain.push((item.name.clone(), index as i32));
                            let found = search(children, needle_id, chain);
                            chain.pop();
                            if found.is_some() {
                                return found;
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        None
    }
    search(haystack, needle_id, &mut Vec::new())
}

// ---------------------------------------------------------------------------
// Paths from an ID, and Python representations.
// ---------------------------------------------------------------------------

/// An ID in the local model, possibly embedded in another ID.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelId {
    pub name: String,
    /// `bpy.data` plural collection name, e.g. "objects".
    pub plural: String,
    pub library_filepath: Option<String>,
    pub embedded: bool,
    /// (owner ID name, RNA identifier of the embedding property).
    pub owner: Option<(String, String)>,
}

/// `RNA_find_real_ID_and_path`: for embedded IDs, the owner and the
/// property holding the embedded ID; otherwise the ID itself and "".
pub fn find_real_id_and_path(id: &ModelId) -> (String, String) {
    if !id.embedded {
        return (id.name.clone(), String::new());
    }
    match &id.owner {
        Some((owner, identifier)) => (owner.clone(), identifier.clone()),
        None => (id.name.clone(), String::new()),
    }
}

/// `rna_prepend_real_ID_path`: prefix a path with the embedded-ID
/// property when needed.
pub fn prepend_real_id_path(id: &ModelId, path: &str) -> Option<String> {
    let (_, prefix) = find_real_id_and_path(id);
    if !path.is_empty() {
        if !prefix.is_empty() {
            let dot = if path.starts_with('[') { "" } else { "." };
            return Some(format!("{prefix}{dot}{path}"));
        }
        return Some(path.to_string());
    }
    if prefix.is_empty() {
        None
    } else {
        Some(prefix)
    }
}

/// `RNA_path_from_ID_to_struct` over the local model: ID structs have
/// no path; others use their type path function result.
pub fn path_from_id_to_struct(ptr: &ModelStruct) -> Option<String> {
    if ptr.is_id {
        return None;
    }
    ptr.path_from_id.clone()
}

/// Multi-dimensional index decomposition (`rna_path_array_multi_*`):
/// flat index to per-dimension indices for the first `index_dim` dims.
pub fn array_multi_from_flat_index(dimsize: &[i32], index_dim: usize, index: i32) -> Vec<i32> {
    let totdims = dimsize.len();
    let mut step = vec![1i32; totdims + 1];
    for i in (0..totdims).rev() {
        step[i] = dimsize[i] * step[i + 1];
    }
    let mut result = vec![0i32; index_dim];
    let mut remaining = index;
    for i in 0..index_dim.min(totdims) {
        result[i] = remaining / step[i + 1];
        remaining -= result[i] * step[i + 1];
    }
    result
}

/// `rna_path_from_ptr_to_property_index_ex`.
pub fn path_from_ptr_to_property_index(
    property: &ModelProperty,
    index_dim: usize,
    index: i32,
    path_prefix: &str,
) -> String {
    let index_str = if index_dim == 0 {
        String::new()
    } else {
        array_multi_from_flat_index(&property.array_dims, index_dim, index)
            .iter()
            .map(|i| format!("[{i}]"))
            .collect()
    };
    if !property.is_idprop {
        if path_prefix.is_empty() {
            format!("{}{}", property.identifier, index_str)
        } else {
            format!("{path_prefix}.{}{}", property.identifier, index_str)
        }
    } else {
        let escaped = str_escape(&property.identifier);
        if path_prefix.is_empty() {
            format!("[\"{escaped}\"]{index_str}")
        } else {
            format!("{path_prefix}[\"{escaped}\"]{index_str}")
        }
    }
}

/// `RNA_path_from_ID_to_property_index`.
pub fn path_from_id_to_property_index(
    ptr: &ModelStruct,
    property: &ModelProperty,
    index_dim: usize,
    index: i32,
) -> Option<String> {
    let ptrpath = path_from_id_to_struct(ptr);
    if ptrpath.is_none() && !ptr.is_id {
        return None;
    }
    Some(path_from_ptr_to_property_index(
        property,
        index_dim,
        index,
        ptrpath.as_deref().unwrap_or(""),
    ))
}

/// `RNA_path_full_ID_py`: `bpy.data.<plural>["<name>"]`, with the
/// library filepath and embedded-ID path when present. The caller
/// supplies the real (owner) ID for embedded data.
pub fn path_full_id_py(id: &ModelId, real_id: Option<&ModelId>) -> String {
    let (id, path) = match real_id {
        Some(real) => (real, find_real_id_and_path(id).1),
        None => (id, String::new()),
    };
    let lib = match &id.library_filepath {
        Some(filepath) => format!(", \"{}\"", str_escape(filepath)),
        None => String::new(),
    };
    let dot = if path.is_empty() { "" } else { "." };
    format!(
        "bpy.data.{}[\"{}\"{}]{}{}",
        id.plural,
        str_escape(&id.name),
        lib,
        dot,
        path
    )
}

/// `RNA_path_full_property_py_ex`.
pub fn path_full_property_py(
    id: &ModelId,
    ptr: &ModelStruct,
    property: &ModelProperty,
    index: i32,
    use_fallback: bool,
) -> String {
    let id_path = path_full_id_py(id, None);
    let (data_path, delim) = match path_from_id_to_property_index(ptr, property, 0, -1) {
        Some(path) => {
            let delim = if path.starts_with('[') { "" } else { "." };
            (path, delim)
        }
        None => {
            if use_fallback {
                (property.identifier.clone(), " ... ")
            } else {
                (String::new(), ".")
            }
        }
    };
    let is_array = !property.array_dims.is_empty();
    if index == -1 || !is_array {
        format!("{id_path}{delim}{data_path}")
    } else {
        format!("{id_path}{delim}{data_path}[{index}]")
    }
}

/// `RNA_path_property_py`.
pub fn path_property_py(property: &ModelProperty, index: i32) -> String {
    let index = if property.array_dims.is_empty() { -1 } else { index };
    let index_dim = if index == -1 { 0 } else { 1 };
    path_from_ptr_to_property_index(property, index_dim, index, "")
}

/// `RNA_path_name_to_infix`: `["<escaped name>"]`.
pub fn path_name_to_infix(name: &str) -> String {
    format!("[\"{}\"]", str_escape(name))
}

/// `RNA_path_number_to_infix`: `[<number>]`.
pub fn path_number_to_infix(number: i32) -> String {
    format!("[{number}]")
}

/// `RNA_generate_keys_for_path_rename`: name infixes when both names are
/// given, subscript infixes otherwise.
pub fn generate_keys_for_path_rename(
    old_infix: &str,
    new_infix: &str,
    old_subscript: i32,
    new_subscript: i32,
    infix_is_name: bool,
) -> (String, String) {
    if !old_infix.is_empty() && !new_infix.is_empty() {
        if infix_is_name {
            (path_name_to_infix(old_infix), path_name_to_infix(new_infix))
        } else {
            (old_infix.to_string(), new_infix.to_string())
        }
    } else {
        (path_number_to_infix(old_subscript), path_number_to_infix(new_subscript))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_root() -> ModelStruct {
        let mut bone = ModelStruct::new("PoseBone");
        bone.properties.push(ModelProperty::array("location", vec![3]));
        bone.properties.push(ModelProperty::value("influence"));
        let mut pose = ModelStruct::new("Pose");
        pose.properties.push(ModelProperty::collection(
            "bones",
            vec![(Some("root".to_string()), bone)],
        ));
        let mut object = ModelStruct::new("Object");
        object.is_id = true;
        object.properties.push(ModelProperty::pointer("pose", Some(pose)));
        object.properties.push(ModelProperty::array("matrix", vec![4, 4]));
        object.idprops.push(ModelProperty { is_idprop: true, ..ModelProperty::value("custom") });
        object
    }

    #[test]
    fn parse_and_format_round_trip() {
        assert!(ParsedRnaPath::from_string("").is_none());
        let path = ParsedRnaPath::from_string("foo[42].bar.bar2[\"b\\\"az\"]").unwrap();
        assert_eq!(path.items.len(), 5);
        assert_eq!(path.to_string(), "foo[42].bar.bar2[\"b\\\"az\"]");
        assert_eq!(ParsedRnaPath::from_string("[42]").unwrap().items, [PathItem::LookupIndex(42)]);
        assert_eq!(
            ParsedRnaPath::from_string("[\"foo\"]").unwrap().items,
            [PathItem::LookupKey("foo".to_string())]
        );
        assert!(ParsedRnaPath::from_string("foo[]").is_none());
        assert!(ParsedRnaPath::from_string("foo[\"bar]").is_none());
        assert!(ParsedRnaPath::from_string(".foo").is_none());
        // Upstream rejects only a zero-valued token that is not exactly
        // "0" (`index == 0 && (token[0] != '0' || token[1] != '\0')`
        // after `atoi`), so a leading-zero index parses as its value.
        assert_eq!(
            ParsedRnaPath::from_string("foo[01]").unwrap().items,
            [PathItem::Member("foo".to_string()), PathItem::LookupIndex(1)]
        );
        assert!(ParsedRnaPath::from_string("foo[00]").is_none());
        assert!(path.is_subpath(&path.items[..2]));
        assert!(!path.is_subpath(&[PathItem::Member("bar".to_string())]));
    }

    #[test]
    fn ordering_matches_upstream() {
        let parse = |s: &str| ParsedRnaPath::from_string(s).unwrap();
        assert!(ParsedRnaPath::default() < parse("location"));
        assert!(parse("location") < parse("rotation_euler"));
        assert!(parse("pose.bones[\"bone\"]") < parse("pose.bones[\"bone\"].location[0]"));
        assert!(parse("pose.bones[\"bone\"].location[0]") < parse("pose.bones[\"root\"].location[0]"));
        assert!(parse("pose.bones[\"root\"].location[0]") < parse("pose.bones[\"root\"].location[1]"));
    }

    #[test]
    fn rna_path_equality_and_hash() {
        let a = RnaPath::with_key("pose.bones", "root");
        let mut b = a.clone();
        b.index = Some(3);
        assert!(a.semantic_eq(&b));
        assert_eq!(a.hash_value(), b.hash_value());
        assert!(!RnaPath::with_index("location", 0).semantic_eq(&RnaPath::with_index("location", 1)));
    }

    #[test]
    fn resolve_pointer_collection_and_array() {
        let root = sample_root();
        let resolved = path_resolve_property(&root, Some("pose.bones[\"root\"].location[1]")).unwrap();
        assert_eq!(resolved.property.as_deref(), Some("location"));
        assert_eq!(resolved.index, 1);
        assert_eq!(resolved.ptr.unwrap().type_name, "PoseBone");
        // Letter index into a 1D array.
        let resolved = path_resolve_property(&root, Some("pose.bones[0].location.y")).unwrap();
        assert_eq!(resolved.index, 1);
        // Multi-dimensional flattening: [1][2] of 4x4 is 6.
        let resolved = path_resolve_property(&root, Some("matrix[1][2]")).unwrap();
        assert_eq!(resolved.index, 6);
        assert!(path_resolve_property(&root, Some("matrix[4][0]")).is_none());
        assert!(path_resolve_property(&root, Some("pose.bones[\"missing\"]")).is_none());
        assert!(path_resolve_property(&root, Some("nope")).is_none());
        assert!(path_resolve_property(&root, None).is_none());
        // Evaluated pointer: no property remains.
        let resolved = path_resolve(&root, Some("pose")).unwrap();
        assert_eq!(resolved.ptr.unwrap().type_name, "Pose");
        assert!(resolved.property.is_none());
        // Item pointer without evaluation.
        let resolved = path_resolve_property_and_item_pointer(&root, Some("pose")).unwrap();
        assert_eq!(resolved.property.as_deref(), Some("pose"));
        assert_eq!(resolved.item_ptr.unwrap().type_name, "Pose");
        // Custom property lookup.
        let resolved = path_resolve_property(&root, Some("[\"custom\"]")).unwrap();
        assert_eq!(resolved.property.as_deref(), Some("custom"));
    }

    #[test]
    fn resolve_elements_lists_steps() {
        let root = sample_root();
        let elements = path_resolve_elements(&root, Some("pose.bones[\"root\"].location[2]")).unwrap();
        let summary: Vec<(&str, &str, i32)> = elements
            .iter()
            .map(|e| (e.struct_type.as_str(), e.property.as_str(), e.index))
            .collect();
        assert_eq!(
            summary,
            [
                ("Object", "pose", -1),
                ("Pose", "bones", -1),
                ("PoseBone", "location", 2),
            ]
        );
    }

    #[test]
    fn append_back_and_array_token() {
        let root = sample_root();
        let pose = root.find_property("pose").unwrap();
        assert_eq!(path_append(Some(""), pose, -1, None), "pose");
        assert_eq!(path_append(None, pose, -1, None), "pose");
        let bones = ModelProperty::collection("bones", Vec::new());
        assert_eq!(path_append(Some("pose"), &bones, -1, Some("root")), "pose.bones[\"root\"]");
        assert_eq!(path_append(Some("pose"), &bones, 2, None), "pose.bones[2]");
        assert_eq!(path_back("pose.bones[\"root\"].location").unwrap(), "pose.bones[\"root\"]");
        assert_eq!(path_back("pose.bones[\"root\"]").unwrap(), "pose");
        assert!(path_back("pose").is_none());
        assert_eq!(path_array_index_token_find("location[1]", true), Some(8));
        assert_eq!(path_array_index_token_find("matrix[1][2]", true), Some(6));
        assert_eq!(path_array_index_token_find("location", true), None);
        assert_eq!(path_array_index_token_find("location[1]", false), None);
    }

    #[test]
    fn idprop_path_search() {
        let leaf = |name: &str, id: usize| IdProperty {
            name: name.to_string(),
            id,
            kind: IdPropKind::Leaf,
            rna_backed: true,
            rna_kind: None,
        };
        let haystack = vec![
            IdProperty {
                name: "settings".to_string(),
                id: 1,
                kind: IdPropKind::Group(vec![leaf("speed", 2)]),
                rna_backed: true,
                rna_kind: Some(PropKind::Pointer),
            },
            IdProperty {
                name: "items".to_string(),
                id: 3,
                kind: IdPropKind::IdpArray(vec![
                    IdProperty {
                        name: String::new(),
                        id: 4,
                        kind: IdPropKind::Group(vec![leaf("weight", 5)]),
                        rna_backed: true,
                        rna_kind: None,
                    },
                ]),
                rna_backed: true,
                rna_kind: Some(PropKind::Collection),
            },
            // Colliding custom property: not RNA-backed, never descended.
            IdProperty {
                name: "settings".to_string(),
                id: 6,
                kind: IdPropKind::Group(vec![leaf("hidden", 7)]),
                rna_backed: false,
                rna_kind: Some(PropKind::Pointer),
            },
        ];
        assert_eq!(idp_path(&haystack, 2).unwrap(), "settings.speed");
        assert_eq!(idp_path(&haystack, 5).unwrap(), "items[0].weight");
        assert!(idp_path(&haystack, 7).is_none());
        assert!(idp_path(&haystack, 99).is_none());
    }

    #[test]
    fn py_paths_and_infixes() {
        let id = ModelId {
            name: "Cube".to_string(),
            plural: "objects".to_string(),
            ..Default::default()
        };
        assert_eq!(path_full_id_py(&id, None), "bpy.data.objects[\"Cube\"]");
        let linked = ModelId { library_filepath: Some("//lib.blend".to_string()), ..id.clone() };
        assert_eq!(
            path_full_id_py(&linked, None),
            "bpy.data.objects[\"Cube\", \"//lib.blend\"]"
        );
        let root = sample_root();
        let location = ModelProperty::array("location", vec![3]);
        assert_eq!(path_property_py(&location, 1), "location[1]");
        assert_eq!(path_property_py(&location, -1), "location");
        assert_eq!(path_name_to_infix("bone \"jaw\""), "[\"bone \\\"jaw\\\"\"]");
        assert_eq!(path_number_to_infix(-1), "[-1]");
        assert_eq!(
            generate_keys_for_path_rename("old", "new", 1, 2, true),
            ("[\"old\"]".to_string(), "[\"new\"]".to_string())
        );
        assert_eq!(
            generate_keys_for_path_rename("", "", 327, 47, true),
            ("[327]".to_string(), "[47]".to_string())
        );
        let _ = root;
    }

    #[test]
    fn embedded_id_prefix() {
        let embedded = ModelId {
            name: "NodeTree".to_string(),
            plural: "node_groups".to_string(),
            embedded: true,
            owner: Some(("Material".to_string(), "node_tree".to_string())),
            ..Default::default()
        };
        assert_eq!(prepend_real_id_path(&embedded, "nodes[\"A\"]").unwrap(), "node_tree.nodes[\"A\"]");
        assert_eq!(prepend_real_id_path(&embedded, "[\"x\"]").unwrap(), "node_tree[\"x\"]");
        assert_eq!(prepend_real_id_path(&embedded, "").unwrap(), "node_tree");
        let plain = ModelId::default();
        assert!(prepend_real_id_path(&plain, "").is_none());
        assert_eq!(prepend_real_id_path(&plain, "location").unwrap(), "location");
    }
}
