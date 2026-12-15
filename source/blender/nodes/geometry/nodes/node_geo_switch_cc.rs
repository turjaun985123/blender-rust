//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_switch.cc` (upstream 7d892b4e).
//! Switch: typed False/True inputs selected by a boolean, field-capable lazy evaluation.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_switch.cc";
pub const ORIGINAL_LINES: u32 = 350;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Switch"];
pub const UI_DESCRIPTION: &str = "Switch between two inputs";
pub const IDNAMES: &[&str] = &["GeometryNodeSwitch"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_CONVERTER"];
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
    PropertyDef { name: "input_type", kind: "enum", default_value: "FLOAT", items: "tree-supported socket types" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Switch", identifier: "Switch", socket_type: "Bool", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "False", identifier: "False", socket_type: "Dynamic", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "True", identifier: "True", socket_type: "Dynamic", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Output", identifier: "Output", socket_type: "Dynamic", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all", description: "" },
];

/// Storage input_type defaults to Float in geometry trees, Color (RGBA)
/// elsewhere. Field-capable types infer structure from both value inputs;
/// others are Single and the condition is Single too.
pub fn default_input_type(is_geometry_tree: bool) -> &'static str {
    if is_geometry_tree { "Float" } else { "Color" }
}
pub fn socket_type_supports_fields(socket_type: &str) -> bool {
    matches!(socket_type, "Float" | "Int" | "Bool" | "Vector" | "Color" | "Rotation" | "Matrix")
}
pub fn structure_types(socket_type: &str) -> (&'static str, &'static str) {
    // (condition, value)
    if socket_type_supports_fields(socket_type) { ("Dynamic", "Dynamic") }
    else { ("Single", "Single") }
}
/// Lazy: only the chosen branch is requested; the other input is marked
/// unused upstream. Generic over the value stand-in.
pub fn execute<T>(switch: bool, false_value: impl FnOnce() -> T,
                  true_value: impl FnOnce() -> T) -> T {
    if switch { true_value() } else { false_value() }
}
/// Field condition: per-element choice between two fields.
pub fn execute_field<T: Copy>(condition: &[bool], false_field: &[T], true_field: &[T]) -> Vec<T> {
    condition.iter().enumerate().map(|(i, &c)| {
        if c { true_field.get(i).or_else(|| true_field.first()) }
        else { false_field.get(i).or_else(|| false_field.first()) }
        .copied().expect("field must have at least a single value")
    }).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lazy_branch() {
        assert_eq!(execute(true, || panic!("unused"), || 7), 7);
        assert_eq!(execute(false, || 3, || panic!("unused")), 3);
    }
    #[test] fn field_and_types() {
        assert_eq!(execute_field(&[true, false], &[1, 2], &[9, 8]), vec![9, 2]);
        assert_eq!(default_input_type(true), "Float");
        assert_eq!(structure_types("Geometry"), ("Single", "Single"));
    }
}
