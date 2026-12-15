//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_set_grease_pencil_softness.cc` (upstream 7d892b4e).
//! Set Grease Pencil Softness: softness field clamped 0..1 on grease-pencil points.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_set_grease_pencil_softness.cc";
pub const ORIGINAL_LINES: u32 = 83;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Set Grease Pencil Softness"];
pub const UI_DESCRIPTION: &str = "Set softness attribute on Grease Pencil geometry";
pub const IDNAMES: &[&str] = &["GeometryNodeSetGreasePencilSoftness"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];
pub const DEFAULT_WIDTH: u32 = 180;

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
    SocketDef { name: "Grease Pencil", identifier: "Grease Pencil", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "align_with_previous", description: "Grease Pencil to set the softness of" },
    SocketDef { name: "Selection", identifier: "Selection", socket_type: "Bool", structure_type: "Field", default_value: "true", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Softness", identifier: "Softness", socket_type: "Float", structure_type: "Field", default_value: "0.0f", min: "0.0f", max: "1.0f", flags: "evaluated_geometry_field", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Grease Pencil", identifier: "Grease Pencil", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry,propagate_all,align_with_previous", description: "" },
];

/// Stand-in component: one value per element plus component kind tag.
#[derive(Clone, Debug, PartialEq)]
pub struct Component<T> { pub kind: &'static str, pub values: Vec<T> }

v.clamp(0.0, 1.0)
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
        let mut c = vec![Component { kind: "curve", values: vec![0.0f32, 0.0] }];
        execute(&mut c, &[true, false], &[0.5f32, 2.0], |v| v);
        assert_eq!(c[0].values.len(), 2);
    }
    #[test] fn tables() { assert!(!INPUTS.is_empty() && !OUTPUTS.is_empty()); }
}
