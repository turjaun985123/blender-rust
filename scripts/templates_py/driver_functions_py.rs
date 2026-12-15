//! Rust data-model equivalent of upstream Blender script `scripts/templates_py/driver_functions.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/templates_py/driver_functions.py";
pub const ORIGINAL_LINES: u32 = 35;
pub const STATUS: &str = "written";
pub const IMPORTS: &[&str] = &["bpy"];

/// One node of a draw/layout tree, in source order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutNode {
    pub kind: &'static str,
    pub receiver: &'static str,
    pub target: &'static str,
    pub text: &'static str,
    pub icon: &'static str,
}

/// A declared RNA-style property with its literal keyword arguments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub args: &'static [(&'static str, &'static str)],
}

/// A method/function: signature, call sequence, layout tree, poll-style
/// comparisons, assignments and the control-flow constructs it uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodDef {
    pub name: &'static str,
    pub args: &'static [&'static str],
    pub decorators: &'static [&'static str],
    pub calls: &'static [&'static str],
    pub layout: &'static [LayoutNode],
    pub checks: &'static [(&'static str, &'static str)],
    pub assignments: &'static [(&'static str, &'static str)],
    pub returns: &'static [&'static str],
    pub control_flow: &'static [&'static str],
}

/// Registration record for one declared class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassDef {
    pub name: &'static str,
    pub bases: &'static [&'static str],
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
    pub bl_space_type: &'static str,
    pub bl_region_type: &'static str,
    pub bl_context: &'static str,
    pub bl_category: &'static str,
    pub bl_parent_id: &'static str,
    pub bl_options: &'static [&'static str],
    pub attrs: &'static [(&'static str, &'static str)],
    pub properties: &'static [PropertyDef],
    pub methods: &'static [MethodDef],
}

pub fn class_by_name(name: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| c.name == name)
}

pub fn class_by_idname(idname: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| !c.bl_idname.is_empty() && c.bl_idname == idname)
}

pub fn classes_in_space(space_type: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_space_type == space_type).collect()
}

/// Every operator idname referenced from any layout tree, in order.
pub fn layout_operator_targets() -> Vec<&'static str> {
    let mut out = Vec::new();
    for class in CLASSES {
        for method in class.methods {
            for node in method.layout {
                if node.kind == "operator" && !node.target.is_empty() {
                    out.push(node.target);
                }
            }
        }
    }
    out
}

pub fn layout_node_count() -> usize {
    CLASSES.iter().flat_map(|c| c.methods.iter()).map(|m| m.layout.len()).sum()
}

pub const CLASSES: &[ClassDef] = &[
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "invert", args: &["f"], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &["(1.0 Sub f)"], control_flow: &[] },
    MethodDef { name: "slow_value", args: &["value", "fac", "uuid"], decorators: &[],
        calls: &["uuid_store.get"],
        layout: &[],
        checks: &[], assignments: &[("value_prev", "uuid_store.get()"), ("uuid_store[]", "((value_prev Mult fac) Add (value Mult (1.0 Sub fac)))"), ("value_new", "((value_prev Mult fac) Add (value Mult (1.0 Sub fac)))")],
        returns: &["value_new"], control_flow: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &[];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("uuid_store", "{}")];
pub const SCRIPT_CALLS: &[&str] = &[];

/// Pure logic: reciprocal-style inversion used by drivers.
pub fn invert(f: f64) -> f64 { 1.0 - f }

/// Stateful smoothing store keyed by a caller-chosen identifier.
#[derive(Debug, Default)]
pub struct SlowValueStore {
    entries: std::collections::HashMap<String, f64>,
}

impl SlowValueStore {
    pub fn new() -> Self { Self::default() }

    /// Blend `value` toward the previously stored value by `fac`.
    pub fn slow_value(&mut self, value: f64, fac: f64, uuid: &str) -> f64 {
        let prev = *self.entries.get(uuid).unwrap_or(&value);
        let new = prev * fac + value * (1.0 - fac);
        self.entries.insert(uuid.to_string(), new);
        new
    }
}

/// Names exported into the driver namespace on registration.
pub const DRIVER_NAMESPACE_EXPORTS: &[&str] = &["invert", "slow_value"];


#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 0); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 2); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
}
