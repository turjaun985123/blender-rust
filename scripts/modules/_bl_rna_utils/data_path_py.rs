//! Split an RNA data-path into components and resolve property definitions.
//! The eval-based tokenizer is ported as a real parser; the RNA object
//! graph (bpy) is a stand-in trait.
pub const ORIGINAL_PATH: &str = "scripts/modules/_bl_rna_utils/data_path.py";
pub const ORIGINAL_LINES: u32 = 76;
pub const STATUS: &str = "written-partial: bpy RNA object graph (bl_rna/properties are stand-ins)";
pub const ALL: &[&str] = &["property_definition_from_data_path", "decompose_data_path"];
/// Token builder mirroring `_TokenizeDataPath`: each access appends a token.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TokenizeDataPath { pub data_path: Vec<String> }
impl TokenizeDataPath {
    pub fn new(attrs: Vec<String>) -> Self { Self { data_path: attrs } }
    pub fn attr(&self, attr: &str) -> Self {
        let mut p = self.data_path.clone(); p.push(format!(".{attr}")); Self::new(p)
    }
    pub fn item_str(&self, key: &str) -> Self {
        let mut p = self.data_path.clone(); p.push(format!("[{key:?}]")); Self::new(p)
    }
    pub fn item_int(&self, key: i64) -> Self {
        let mut p = self.data_path.clone(); p.push(format!("[{key}]")); Self::new(p)
    }
    pub fn call(&self, args_repr: &[String], kwargs_repr: &[(String, String)]) -> Self {
        let mut parts: Vec<String> = Vec::new();
        if !args_repr.is_empty() { parts.push(args_repr.join(", ")); }
        if !kwargs_repr.is_empty() {
            parts.push(kwargs_repr.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(", "));
        }
        let mut p = self.data_path.clone();
        p.push(format!("({})", parts.join(", ")));
        Self::new(p)
    }
    pub fn iter(&self) -> std::slice::Iter<'_, String> { self.data_path.iter() }
}
/// `decompose_data_path`: ".a[0].b('x')" -> [".a", "[0]", ".b", "('x')"].
/// Parses the same grammar the eval trick accepted: attribute accesses,
/// subscripts (int/str/tuple reprs kept verbatim), and calls.
pub fn decompose_data_path(data_path: &str) -> Result<Vec<String>, String> {
    let bytes: Vec<char> = data_path.chars().collect();
    let mut i = 0usize;
    let mut out: Vec<String> = Vec::new();
    while i < bytes.len() {
        match bytes[i] {
            '.' => {
                let start = i; i += 1;
                while i < bytes.len() && (bytes[i].is_alphanumeric() || bytes[i] == '_') { i += 1; }
                if i == start + 1 { return Err("empty attribute".into()); }
                out.push(bytes[start..i].iter().collect());
            }
            '[' | '(' => {
                let open = bytes[i];
                let close = if open == '[' { ']' } else { ')' };
                let start = i;
                let mut depth = 0i32;
                let mut quote: Option<char> = None;
                while i < bytes.len() {
                    let c = bytes[i];
                    match quote {
                        Some(q) => { if c == q { quote = None; } }
                        None => {
                            if c == '\'' || c == '"' { quote = Some(c); }
                            else if c == open { depth += 1; }
                            else if c == close { depth -= 1; if depth == 0 { i += 1; break; } }
                        }
                    }
                    i += 1;
                }
                if depth != 0 { return Err("unbalanced brackets".into()); }
                out.push(bytes[start..i].iter().collect());
            }
            c => return Err(format!("unexpected character {c:?}")),
        }
    }
    Ok(out)
}
/// Stand-in for an RNA-bearing object.
pub trait RnaObject {
    /// Property identifiers defined by this object's bl_rna, if any.
    fn rna_properties(&self) -> Option<Vec<String>>;
    /// Resolve a head data-path (e.g. ".space_data") to a child object index.
    fn resolve_head(&self, head_path: &str) -> Option<usize>;
}
/// Port of `property_definition_from_data_path` over a stand-in object
/// arena: trailing non-attribute tokens are dropped; needs >= 2 tokens
/// ending in an attribute whose name is an RNA property of the head.
pub fn property_definition_from_data_path<T: RnaObject>(
    arena: &[T], base: usize, data_path: &str,
) -> Option<String> {
    let mut data = decompose_data_path(data_path).ok()?;
    while data.last().is_some_and(|t| !t.starts_with('.')) { data.pop(); }
    if data.len() < 2 || !data.last().is_some_and(|t| t.starts_with('.')) { return None; }
    let head: String = data[..data.len() - 1].concat();
    let tail = data.last().unwrap()[1..].to_string();
    let head_idx = arena.get(base)?.resolve_head(&head)?;
    let props = arena.get(head_idx)?.rna_properties()?;
    if props.contains(&tail) { Some(tail) } else { None }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn decompose() {
        assert_eq!(decompose_data_path(".space_data.lock_camera").unwrap(),
            vec![".space_data", ".lock_camera"]);
        assert_eq!(decompose_data_path(".a[0].b('x')").unwrap(),
            vec![".a", "[0]", ".b", "('x')"]);
        assert!(decompose_data_path("a").is_err());
    } }
