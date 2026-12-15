//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_set_shade_smooth.cc` (upstream 7d892b4e).
//! Set Shade Smooth: face/edge sharp attribute from Shade Smooth field, removing redundant sharp data.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_set_shade_smooth.cc";
pub const ORIGINAL_LINES: u32 = 143;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Set Shade Smooth"];
pub const UI_DESCRIPTION: &str = "Control the smoothness of mesh normals around each face by changing the \\";
pub const IDNAMES: &[&str] = &["GeometryNodeSetShadeSmooth"];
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
    PropertyDef { name: "domain", kind: "enum", default_value: "FACE", items: "FACE,EDGE" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Geometry to set the smoothness of" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Shade Smooth", identifier: "Shade Smooth", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "evaluated_geometry_field", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all,align_with_previous", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Domain { Face, Edge }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshStandIn {
    pub sharp_face: Option<Vec<bool>>,
    pub sharp_edge: Option<Vec<bool>>,
}
/// Smooth=true means sharp=false. If every value ends up non-sharp the
/// attribute is removed entirely (try_removing_sharp_attribute), since
/// absence already means smooth.
pub fn execute(mut mesh: MeshStandIn, domain: Domain, selection: &[bool],
               smooth: &[bool]) -> MeshStandIn {
    let slot = match domain { Domain::Face => &mut mesh.sharp_face, Domain::Edge => &mut mesh.sharp_edge };
    let values = slot.get_or_insert_with(|| vec![false; smooth.len()]);
    if values.len() < smooth.len() { values.resize(smooth.len(), false); }
    for (i, v) in values.iter_mut().enumerate() {
        if selection.get(i).copied().unwrap_or(true) {
            if let Some(&s) = smooth.get(i) { *v = !s; }
        }
    }
    if values.iter().all(|&v| !v) { *slot = None; }
    mesh
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn all_smooth_removes_attribute() {
        let m = MeshStandIn { sharp_face: Some(vec![true, true]), sharp_edge: None };
        let out = execute(m, Domain::Face, &[true, true], &[true, true]);
        assert!(out.sharp_face.is_none());
    }
    #[test] fn mixed_keeps() {
        let out = execute(MeshStandIn::default(), Domain::Edge, &[true, true], &[true, false]);
        assert_eq!(out.sharp_edge, Some(vec![false, true]));
    }
}
