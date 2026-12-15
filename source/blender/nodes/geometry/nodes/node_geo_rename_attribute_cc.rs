//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_rename_attribute.cc` (upstream 7d892b4e).
//! Rename Attribute: rename one attribute or all with a prefix.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_rename_attribute.cc";
pub const ORIGINAL_LINES: u32 = 150;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Rename Attribute"];
pub const UI_DESCRIPTION: &str = "Change the name of an attribute";
pub const IDNAMES: &[&str] = &["GeometryNodeRenameAttribute", "GeometryNodeRenameAttribute"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];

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
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Mode", identifier: "Mode", socket_type: "Menu", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Old", identifier: "Old", socket_type: "String", structure_type: "Single", default_value: "", min: "", max: "", flags: "is_attribute_name", description: "" },
    SocketDef { name: "New", identifier: "New", socket_type: "String", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Overwrite", identifier: "Overwrite", socket_type: "Bool", structure_type: "Single", default_value: "false", min: "", max: "", flags: "", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "align_with_previous,propagate_all_geometry", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Mode { Single, Prefix }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Component { pub name: String, pub attributes: Vec<String> }
/// SINGLE renames Old -> New; PREFIX renames every attribute starting
/// with Old by replacing that prefix with New. Existing target names are
/// kept unless Overwrite is on (then the target is removed first).
/// Returns warnings for missing/failed renames.
pub fn execute(components: &mut [Component], mode: Mode, old: &str, new: &str,
               overwrite: bool) -> Vec<String> {
    let mut warnings = Vec::new();
    if old.is_empty() { return warnings; }
    let mut any = false;
    for comp in components.iter_mut() {
        let renames: Vec<(String, String)> = comp.attributes.iter().filter_map(|a| match mode {
            Mode::Single => if a == old { Some((a.clone(), new.to_string())) } else { None },
            Mode::Prefix => a.strip_prefix(old)
                .map(|rest| (a.clone(), format!("{new}{rest}"))),
        }).collect();
        for (from, to) in renames {
            any = true;
            if from == to { continue; }
            if comp.attributes.contains(&to) {
                if overwrite { comp.attributes.retain(|a| a != &to); }
                else { warnings.push(format!(
                    "Failed to rename attribute: '{from}' to '{to}'")); continue; }
            }
            if let Some(slot) = comp.attributes.iter_mut().find(|a| **a == from) { *slot = to; }
        }
    }
    if !any { warnings.push("Attribute not found".to_string()); }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn single_and_prefix() {
        let mut cs=vec![Component{name:"Mesh".into(),
            attributes:vec!["color".into(),"uv_a".into(),"uv_b".into()]}];
        assert!(execute(&mut cs,Mode::Single,"color","col",false).is_empty());
        assert!(execute(&mut cs,Mode::Prefix,"uv_","map_",false).is_empty());
        assert_eq!(cs[0].attributes,vec!["col","map_a","map_b"]); }
    #[test] fn overwrite_rules() {
        let mut cs=vec![Component{name:"Mesh".into(),
            attributes:vec!["a".into(),"b".into()]}];
        assert_eq!(execute(&mut cs,Mode::Single,"a","b",false).len(),1);
        assert!(execute(&mut cs,Mode::Single,"a","b",true).is_empty());
        assert_eq!(cs[0].attributes,vec!["b".to_string()]);
        assert_eq!(execute(&mut cs,Mode::Single,"zzz","y",true).len(),1); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 5);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
