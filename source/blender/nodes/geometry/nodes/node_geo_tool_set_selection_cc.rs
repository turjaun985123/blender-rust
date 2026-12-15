//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_tool_set_selection.cc` (upstream 7d892b4e).
//! Set Selection (tool): write boolean/float selection on a domain for tool execution.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_tool_set_selection.cc";
pub const ORIGINAL_LINES: u32 = 251;
pub const STATUS: &str = "written-partial: per-mode/domain selection attribute handling on real geometry omitted";

pub const UI_NAMES: &[&str] = &["Set Selection"];
pub const UI_DESCRIPTION: &str = "Set selection of the edited geometry, for tool execution";
pub const IDNAMES: &[&str] = &["GeometryNodeToolSetSelection"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];
pub const DEFAULT_WIDTH: u32 = 0;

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
    PropertyDef { name: "domain", kind: "enum", default_value: "POINT", items: "POINT,EDGE,FACE,CURVE,INSTANCE" },
    PropertyDef { name: "selection_type", kind: "enum", default_value: "BOOLEAN", items: "BOOLEAN,FLOAT" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Geometry to update the selection of" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "evaluated_geometry_field", description: "" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Float", structure_type: "Field", default_value: "1.0f", min: "", max: "", flags: "evaluated_geometry_field", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "align_with_previous", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Domain { Point, Edge, Face, Curve, Instance }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionType { Boolean, Float }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometryStandIn {
    /// (attribute name, domain) pairs present on the geometry.
    pub selection_attributes: Vec<(String, Domain)>,
    pub values: Vec<f32>,
}
pub struct ExecResult { pub geometry: GeometryStandIn, pub error: Option<&'static str> }

/// Selection socket type follows selection_type (Bool default true /
/// Float default 1.0). Attributes on the wrong domain are removed
/// (remove_with_wrong_domain); unsupported mode/domain combos error.
pub fn selection_attribute(domain: Domain) -> &'static str {
    match domain {
        Domain::Point => ".select_vert",
        Domain::Edge => ".select_edge",
        Domain::Face => ".select_poly",
        Domain::Curve => ".select_curve",
        Domain::Instance => ".select_instance",
    }
}
pub fn execute(mut geometry: GeometryStandIn, domain: Domain,
               selection: &[f32], mode_supported: bool) -> ExecResult {
    if !mode_supported {
        return ExecResult { geometry,
            error: Some("Selection cannot be set in this mode") };
    }
    let name = selection_attribute(domain);
    geometry.selection_attributes.retain(|(n, d)| n != name || *d == domain);
    if !geometry.selection_attributes.iter().any(|(n, _)| n == name) {
        geometry.selection_attributes.push((name.to_string(), domain));
    }
    geometry.values = selection.iter().map(|v| v.clamp(0.0, 1.0)).collect();
    ExecResult { geometry, error: None }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn writes_and_cleans_domain() {
        let g = GeometryStandIn {
            selection_attributes: vec![(".select_vert".into(), Domain::Edge)],
            values: vec![] };
        let r = execute(g, Domain::Point, &[1.0, 2.0], true);
        assert!(r.error.is_none());
        assert_eq!(r.geometry.selection_attributes,
                   vec![(".select_vert".to_string(), Domain::Point)]);
        assert_eq!(r.geometry.values, vec![1.0, 1.0]);
    }
    #[test] fn unsupported_mode() {
        assert!(execute(GeometryStandIn::default(), Domain::Face, &[], false).error.is_some());
    }
}
