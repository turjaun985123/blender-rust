//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/constraint.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/constraint.py";
pub const ORIGINAL_LINES: u32 = 121;
pub const STATUS: &str = "written-partial: bpy runtime/host objects, RNA registration and operator execution not modelled; registration/property/layout/call/check/assignment tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["__future__: annotations", "bpy.types: Operator", "bpy.props: IntProperty"];

/// One node of a draw/layout tree, in source order. `args` is the full
/// argument list of the layout call, so nothing is truncated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutNode {
    pub kind: &'static str,
    pub receiver: &'static str,
    pub target: &'static str,
    pub text: &'static str,
    pub icon: &'static str,
    pub args: &'static str,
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
    pub doc: &'static str,
    pub return_annotation: &'static str,
    pub calls: &'static [&'static str],
    pub layout: &'static [LayoutNode],
    pub checks: &'static [(&'static str, &'static str)],
    pub assignments: &'static [(&'static str, &'static str)],
    pub returns: &'static [&'static str],
    pub raises: &'static [&'static str],
    pub control_flow: &'static [&'static str],
    pub other_statements: &'static [&'static str],
    pub nested_functions: &'static [&'static str],
    pub nested_methods: &'static [MethodDef],
}

/// Registration record for one declared class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassDef {
    pub name: &'static str,
    pub bases: &'static [&'static str],
    pub decorators: &'static [&'static str],
    pub keywords: &'static [(&'static str, &'static str)],
    pub doc: &'static str,
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
    pub bl_description: &'static str,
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

pub fn classes_with_option(option: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_options.contains(&option)).collect()
}

/// Every non-empty operator/panel/menu idname declared by a class.
pub fn operator_idnames() -> Vec<&'static str> {
    CLASSES.iter().map(|c| c.bl_idname).filter(|s| !s.is_empty()).collect()
}

pub fn property_by_name<'a>(class: &'a ClassDef, name: &str) -> Option<&'a PropertyDef> {
    class.properties.iter().find(|p| p.name == name)
}

/// All methods (class methods and free functions, incl. nested) with `name`.
pub fn methods_named(name: &str) -> Vec<&'static MethodDef> {
    fn walk<'a>(m: &'a MethodDef, name: &str, out: &mut Vec<&'a MethodDef>) {
        if m.name == name { out.push(m); }
        for n in m.nested_methods { walk(n, name, out); }
    }
    let mut out = Vec::new();
    for class in CLASSES { for m in class.methods { walk(m, name, &mut out); } }
    for m in FUNCTIONS { walk(m, name, &mut out); }
    out
}

/// Full call expressions containing `needle`, across every method/function.
pub fn calls_containing(needle: &str) -> Vec<&'static str> {
    fn walk(m: &MethodDef, needle: &str, out: &mut Vec<&'static str>) {
        for c in m.calls { if c.contains(needle) { out.push(c); } }
        for n in m.nested_methods { walk(n, needle, out); }
    }
    let mut out = Vec::new();
    for class in CLASSES { for m in class.methods { walk(m, needle, &mut out); } }
    for m in FUNCTIONS { walk(m, needle, &mut out); }
    out
}

fn method_layout_count(m: &MethodDef) -> usize {
    m.layout.len() + m.nested_methods.iter().map(method_layout_count).sum::<usize>()
}

fn collect_layout_operators(m: &MethodDef, out: &mut Vec<&'static str>) {
    for node in m.layout {
        if node.kind == "operator" && !node.target.is_empty() {
            out.push(node.target);
        }
    }
    for n in m.nested_methods {
        collect_layout_operators(n, out);
    }
}

/// Every operator idname referenced from any layout tree, in order.
pub fn layout_operator_targets() -> Vec<&'static str> {
    let mut out = Vec::new();
    for class in CLASSES {
        for method in class.methods {
            collect_layout_operators(method, &mut out);
        }
    }
    for method in FUNCTIONS {
        collect_layout_operators(method, &mut out);
    }
    out
}

pub fn layout_node_count() -> usize {
    CLASSES.iter().flat_map(|c| c.methods.iter()).map(method_layout_count).sum::<usize>()
        + FUNCTIONS.iter().map(method_layout_count).sum::<usize>()
}

pub fn property_count() -> usize {
    CLASSES.iter().map(|c| c.properties.len()).sum()
}

pub fn method_count() -> usize {
    CLASSES.iter().map(|c| c.methods.len()).sum::<usize>() + FUNCTIONS.len()
}


pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "CONSTRAINT_OT_add_target", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Add a target to the constraint",
        bl_idname: "constraint.add_target", bl_label: "Add Target", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["INTERNAL", "UNDO"],
        attrs: &[("__doc__", "Add a target to the constraint"), ("bl_idname", "'constraint.add_target'"), ("bl_label", "'Add Target'"), ("bl_options", "{'UNDO', 'INTERNAL'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &["getattr(context, 'constraint', None)"],
            layout: &[],
            checks: &[], assignments: &[("constraint", "getattr(context, 'constraint', None)")],
            returns: &["constraint"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["context.constraint.targets.new()"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "CONSTRAINT_OT_remove_target", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Remove the target from the constraint",
        bl_idname: "constraint.remove_target", bl_label: "Remove Target", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["INTERNAL", "UNDO"],
        attrs: &[("__doc__", "Remove the target from the constraint"), ("bl_idname", "'constraint.remove_target'"), ("bl_label", "'Remove Target'"), ("bl_options", "{'UNDO', 'INTERNAL'}"), ("index: IntProperty()", "")],
        properties: &[
            PropertyDef { name: "index", kind: "IntProperty", args: &[] },
        ],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &["getattr(context, 'constraint', None)"],
            layout: &[],
            checks: &[], assignments: &[("constraint", "getattr(context, 'constraint', None)")],
            returns: &["constraint"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["tgts.remove(tgts[self.index])"],
            layout: &[],
            checks: &[], assignments: &[("tgts", "context.constraint.targets")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "CONSTRAINT_OT_normalize_target_weights", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Normalize weights of all target bones",
        bl_idname: "constraint.normalize_target_weights", bl_label: "Normalize Weights", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["INTERNAL", "UNDO"],
        attrs: &[("__doc__", "Normalize weights of all target bones"), ("bl_idname", "'constraint.normalize_target_weights'"), ("bl_label", "'Normalize Weights'"), ("bl_options", "{'UNDO', 'INTERNAL'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &["getattr(context, 'constraint', None)"],
            layout: &[],
            checks: &[], assignments: &[("constraint", "getattr(context, 'constraint', None)")],
            returns: &["constraint"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["sum((t.weight for t in tgts))"],
            layout: &[],
            checks: &[("if", "total > 0")], assignments: &[("for t", "tgts"), ("tgts", "context.constraint.targets"), ("total", "sum((t.weight for t in tgts))"), ("for t", "tgts"), ("t.weight", "t.weight / total")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if total > 0", "for t in tgts"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "CONSTRAINT_OT_disable_keep_transform", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Set the influence of this constraint to zero while trying to maintain the object's transformation. Other active constraints can still influence the final transformation",
        bl_idname: "constraint.disable_keep_transform", bl_label: "Disable and Keep Transform", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["INTERNAL", "UNDO"],
        attrs: &[("__doc__", "Set the influence of this constraint to zero while trying to maintain the object's transformation. Other active constraints can still influence the final transformation"), ("bl_idname", "'constraint.disable_keep_transform'"), ("bl_label", "'Disable and Keep Transform'"), ("bl_options", "{'UNDO', 'INTERNAL'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &["getattr(context, 'constraint', None)"],
            layout: &[],
            checks: &[], assignments: &[("constraint", "getattr(context, 'constraint', None)")],
            returns: &["constraint and constraint.influence > 0.0"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "Disable constraint while maintaining the visual transform", return_annotation: "",
            calls: &["ob.matrix_world.inverted()"],
            layout: &[],
            checks: &[("if", "is_bone_constraint"), ("if", "is_bone_constraint")], assignments: &[("is_bone_constraint", "context.space_data.context == 'BONE_CONSTRAINT'"), ("ob", "context.object"), ("bone", "context.pose_bone"), ("mat", "ob.matrix_world @ bone.matrix"), ("mat", "ob.matrix_world"), ("context.constraint.influence", "0.0"), ("bone.matrix", "ob.matrix_world.inverted() @ mat"), ("ob.matrix_world", "mat")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if is_bone_constraint", "if is_bone_constraint"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[];
pub const REGISTERED_CLASSES: &[&str] = &["CONSTRAINT_OT_add_target", "CONSTRAINT_OT_remove_target", "CONSTRAINT_OT_normalize_target_weights", "CONSTRAINT_OT_disable_keep_transform"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(CONSTRAINT_OT_add_target, CONSTRAINT_OT_remove_target, CONSTRAINT_OT_normalize_target_weights, CONSTRAINT_OT_disable_keep_transform)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "from __future__ import annotations"), ("import", "from bpy.types import Operator"), ("import", "from bpy.props import IntProperty"), ("class", "CONSTRAINT_OT_add_target"), ("class", "CONSTRAINT_OT_remove_target"), ("class", "CONSTRAINT_OT_normalize_target_weights"), ("class", "CONSTRAINT_OT_disable_keep_transform"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 4); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "CONSTRAINT_OT_add_target"); assert!(class_by_name("CONSTRAINT_OT_add_target").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "CONSTRAINT_OT_disable_keep_transform"); }
    #[test] fn idname_lookup() { assert_eq!(class_by_idname("constraint.add_target").map(|c| c.name), Some("CONSTRAINT_OT_add_target")); assert_eq!(operator_idnames().len(), 4); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 1); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 8); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 4); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/constraint.py"); assert_eq!(ORIGINAL_LINES, 121); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
