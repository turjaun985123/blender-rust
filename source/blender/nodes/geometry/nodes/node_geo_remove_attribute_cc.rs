//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_remove_attribute.cc` (upstream 7d892b4e).
//! Remove Named Attribute: delete attributes by name/pattern, protecting built-ins.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_remove_attribute.cc";
pub const ORIGINAL_LINES: u32 = 198;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Remove Named Attribute"];
pub const UI_DESCRIPTION: &str = "Delete an attribute with a specified name from a geometry. Typically used to optimize ";
pub const IDNAMES: &[&str] = &["GeometryNodeRemoveAttribute", "GeometryNodeRemoveAttribute"];
pub const ENUM_NAME_LEGACY: &[&str] = &["REMOVE_ATTRIBUTE"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_ATTRIBUTE"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef {
    pub name: &'static str,
    pub identifier: &'static str,
    pub socket_type: &'static str,
    pub structure_type: &'static str,
    pub default_value: &'static str,
    pub min: &'static str,
    pub max: &'static str,
    pub flags: &'static str,
    pub description: &'static str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub default_value: &'static str,
    pub items: &'static str,
}

pub const PROPERTIES: &[PropertyDef] = &[
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Geometry to remove attributes from" },
    SocketDef { name: "Pattern Mode", identifier: "Pattern Mode", socket_type: "Menu", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "How the attributes to remove are chosen" },
    SocketDef { name: "Name", identifier: "Name", socket_type: "String", structure_type: "Single", default_value: "", min: "", max: "", flags: "is_attribute_name", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "align_with_previous,propagate_all_geometry", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum PatternMode { Exact, Wildcard }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Component { pub name: String, pub attributes: Vec<String> }
pub const BUILTIN: &[&str] = &["position", "id", "radius", ".select_vert",
    ".select_edge", ".select_poly", ".selection"];
/// Wildcard pattern: '*' matches any run, '?' one char (fnmatch stand-in).
pub fn wildcard_match(pattern: &str, name: &str) -> bool {
    let (p, n): (Vec<char>, Vec<char>) = (pattern.chars().collect(), name.chars().collect());
    fn go(p: &[char], n: &[char]) -> bool {
        if p.is_empty() { return n.is_empty(); }
        match p[0] {
            '*' => (0..=n.len()).any(|i| go(&p[1..], &n[i..])),
            '?' => !n.is_empty() && go(&p[1..], &n[1..]),
            c => !n.is_empty() && n[0] == c && go(&p[1..], &n[1..]),
        }
    }
    go(&p, &n)
}
/// Removes matching attributes from every component (recursively into
/// instances upstream). Built-in attributes are never removed and
/// produce a warning; a missing exact name also warns.
pub fn execute(components: &mut [Component], mode: PatternMode, name: &str) -> Vec<String> {
    let mut warnings = Vec::new();
    let matches = |attr: &str| match mode {
        PatternMode::Exact => attr == name,
        PatternMode::Wildcard => wildcard_match(name, attr) };
    if mode == PatternMode::Exact && BUILTIN.contains(&name) {
        warnings.push(format!("Cannot remove built-in attributes: {name}"));
        return warnings;
    }
    let mut found = false;
    for comp in components.iter_mut() {
        comp.attributes.retain(|a| {
            if matches(a) && !BUILTIN.contains(&a.as_str()) { found = true; false } else { true }
        });
    }
    if !found && mode == PatternMode::Exact {
        warnings.push(format!("Attribute does not exist: \"{name}\""));
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn exact_and_wildcard() {
        let mut cs=vec![Component{name:"Mesh".into(),
            attributes:vec!["position".into(),"color".into(),"col_mask".into()]}];
        assert!(execute(&mut cs,PatternMode::Wildcard,"col*").is_empty());
        assert_eq!(cs[0].attributes,vec!["position".to_string()]);
        let w=execute(&mut cs,PatternMode::Exact,"position");
        assert_eq!(w.len(),1); assert_eq!(cs[0].attributes.len(),1);
        assert_eq!(execute(&mut cs,PatternMode::Exact,"nope").len(),1); }
    #[test] fn wildcard_units() { assert!(wildcard_match("a?c","abc"));
        assert!(!wildcard_match("a?c","ac")); assert!(wildcard_match("*","anything")); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 3);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
