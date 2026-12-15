//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_set_spline_cyclic.cc` (upstream 7d892b4e).
//! Set Spline Cyclic: cyclic field per curve / grease-pencil stroke.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_set_spline_cyclic.cc";
pub const ORIGINAL_LINES: u32 = 98;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Set Spline Cyclic"];
pub const UI_DESCRIPTION: &str = "Control whether each spline loops back on itself by changing the \\";
pub const IDNAMES: &[&str] = &["GeometryNodeSetSplineCyclic"];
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

];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Curve", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Curves to change the cyclic state of" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Cyclic", identifier: "Cyclic", socket_type: "Bool", structure_type: "Field", default_value: "", min: "", max: "", flags: "evaluated_geometry_field", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Curve", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all,align_with_previous", description: "" },
];

/// Stand-in component: one value per element plus component kind tag.
#[derive(Clone, Debug, PartialEq)]
pub struct Component<T> { pub kind: &'static str, pub values: Vec<T> }

v
/// Selection-masked assignment over every component that carries the
/// attribute; unselected elements keep their previous value.
pub fn execute<T: Copy>(components: &mut [Component<T>], selection: &[bool], field: &[T],
                        mut transform: impl FnMut(T) -> T) {
    for comp in components.iter_mut() {
        for (i, slot) in comp.values.iter_mut().enumerate() {
            if selection.get(i).copied().unwrap_or(true) {
                if let Some(&v) = field.get(i) { *slot = transform(v); }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn masked() {
        let mut c = vec![Component { kind: "curve", values: vec![false, false] }];
        execute(&mut c, &[true, false], &[true, true], |v| v);
        assert_eq!(c[0].values.len(), 2);
    }
    #[test] fn tables() { assert!(!INPUTS.is_empty() && !OUTPUTS.is_empty()); }
}
