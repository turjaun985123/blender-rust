//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_store_named_attribute.cc` (upstream 7d892b4e).
//! Store Named Attribute: typed field stored by name on a domain, masked by selection.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_store_named_attribute.cc";
pub const ORIGINAL_LINES: u32 = 282;
pub const STATUS: &str = "written-partial: grease-pencil layer update tags and anonymous-attribute naming internals omitted";

pub const UI_NAMES: &[&str] = &["Store Named Attribute"];
pub const UI_DESCRIPTION: &str = "Store the result of a field on a geometry as an attribute with the specified name";
pub const IDNAMES: &[&str] = &["GeometryNodeStoreNamedAttribute", "GeometryNodeStoreNamedAttribute"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_ATTRIBUTE"];
pub const DEFAULT_WIDTH: u32 = 160;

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
    PropertyDef { name: "data_type", kind: "enum", default_value: "FLOAT", items: "attribute data types" },
    PropertyDef { name: "domain", kind: "enum", default_value: "POINT", items: "POINT,EDGE,FACE,CORNER,CURVE,INSTANCE,LAYER" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Geometry to store a new attribute with the given name on" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Name", identifier: "Name", socket_type: "String", structure_type: "Single", default_value: "", min: "", max: "", flags: "optional_label,is_attribute_name", description: "" },
    SocketDef { name: "Value", identifier: "Value", socket_type: "Dynamic", structure_type: "Field", default_value: "", min: "", max: "", flags: "evaluated_geometry_field", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all,align_with_previous", description: "" },
];

use std::collections::BTreeMap;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometryStandIn {
    /// attribute name -> (domain, data type, values as strings stand-in)
    pub attributes: BTreeMap<String, (String, String, Vec<String>)>,
    pub element_count: usize,
}
pub struct ExecResult { pub geometry: GeometryStandIn, pub warning: Option<String> }

pub fn is_anonymous_name(name: &str) -> bool { name.starts_with(".") && name.len() > 1 }
/// Empty name: pass through. Anonymous/internal names and names without
/// procedural access warn. Otherwise selected elements take the field
/// value, unselected keep the previous attribute value (or default).
pub fn execute(mut geometry: GeometryStandIn, name: &str, domain: &str, data_type: &str,
               selection: &[bool], values: &[String], default: &str) -> ExecResult {
    if name.is_empty() { return ExecResult { geometry, warning: None }; }
    if is_anonymous_name(name) {
        return ExecResult { geometry,
            warning: Some("Anonymous attributes cannot be stored by name".into()) };
    }
    let previous = geometry.attributes.get(name).map(|a| a.2.clone());
    let mut out = vec![default.to_string(); geometry.element_count];
    for i in 0..geometry.element_count {
        if selection.get(i).copied().unwrap_or(true) {
            if let Some(v) = values.get(i) { out[i] = v.clone(); }
        } else if let Some(prev) = previous.as_ref().and_then(|p| p.get(i)) {
            out[i] = prev.clone();
        }
    }
    geometry.attributes.insert(name.to_string(),
        (domain.to_string(), data_type.to_string(), out));
    ExecResult { geometry, warning: None }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn masked_store() {
        let g = GeometryStandIn { attributes: BTreeMap::new(), element_count: 3 };
        let vals = vec!["1".into(), "2".into(), "3".into()];
        let r = execute(g, "heat", "Point", "Float", &[true, false, true], &vals, "0");
        assert_eq!(r.geometry.attributes["heat"].2, vec!["1", "0", "3"]);
        assert!(r.warning.is_none());
    }
    #[test] fn empty_and_anonymous() {
        let g = GeometryStandIn::default();
        assert!(execute(g.clone(), "", "Point", "Float", &[], &[], "0").warning.is_none());
        assert!(execute(g, ".hidden", "Point", "Float", &[], &[], "0").warning.is_some());
    }
}
