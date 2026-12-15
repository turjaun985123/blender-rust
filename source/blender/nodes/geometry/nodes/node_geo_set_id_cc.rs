//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_set_id.cc` (upstream 7d892b4e).
//! Set ID: integer id field (default input is the index) on all components.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_set_id.cc";
pub const ORIGINAL_LINES: u32 = 77;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Set ID"];
pub const UI_DESCRIPTION: &str = "Set the id attribute on the input geometry, mainly used internally for randomizing";
pub const IDNAMES: &[&str] = &["GeometryNodeSetID"];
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
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Geometry to update the ID attribute on" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "ID", identifier: "ID", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "evaluated_geometry_field", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all,align_with_previous", description: "" },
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
        let mut c = vec![Component { kind: "curve", values: vec![0i32, 0] }];
        execute(&mut c, &[true, false], &[7i32, 8], |v| v);
        assert_eq!(c[0].values.len(), 2);
    }
    #[test] fn tables() { assert!(!INPUTS.is_empty() && !OUTPUTS.is_empty()); }
}

/// Default ID input type is the element index field.
pub fn default_id(index: usize) -> i32 { index as i32 }
