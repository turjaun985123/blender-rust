//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/anim.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/anim.py";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written-partial: draw/poll/execute bodies captured as layout/call/check/assignment data, not executable host behaviour; bpy host objects not modelled";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy.types: Menu", "bpy.utils: register_class"];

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
    pub calls: &'static [&'static str],
    pub layout: &'static [LayoutNode],
    pub checks: &'static [(&'static str, &'static str)],
    pub assignments: &'static [(&'static str, &'static str)],
    pub returns: &'static [&'static str],
    pub raises: &'static [&'static str],
    pub control_flow: &'static [&'static str],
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
        name: "ANIM_MT_keyframe_insert_pie", bases: &["Menu"], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "Keyframe Insert Pie", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Keyframe Insert Pie'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.menu_pie", "pie.operator", "pie.operator", "pie.operator", "pie.operator"],
            layout: &[
                LayoutNode { kind: "menu_pie", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "pie", target: "anim.keyframe_insert_by_name", text: "Location", icon: "", args: "('anim.keyframe_insert_by_name', text='Location')" },
                LayoutNode { kind: "set:type", receiver: "prop", target: "type", text: "", icon: "", args: "'Location'" },
                LayoutNode { kind: "operator", receiver: "pie", target: "anim.keyframe_insert_by_name", text: "Scale", icon: "", args: "('anim.keyframe_insert_by_name', text='Scale')" },
                LayoutNode { kind: "set:type", receiver: "prop", target: "type", text: "", icon: "", args: "'Scaling'" },
                LayoutNode { kind: "operator", receiver: "pie", target: "anim.keyframe_insert_by_name", text: "Available", icon: "", args: "('anim.keyframe_insert_by_name', text='Available')" },
                LayoutNode { kind: "set:type", receiver: "prop", target: "type", text: "", icon: "", args: "'Available'" },
                LayoutNode { kind: "operator", receiver: "pie", target: "anim.keyframe_insert_by_name", text: "Rotation", icon: "", args: "('anim.keyframe_insert_by_name', text='Rotation')" },
                LayoutNode { kind: "set:type", receiver: "prop", target: "type", text: "", icon: "", args: "'Rotation'" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("pie", "layout.menu_pie()"), ("prop", "pie.operator('anim.keyframe_insert_by_name', text='Location')"), ("prop.type", "'Location'"), ("prop", "pie.operator('anim.keyframe_insert_by_name', text='Scale')"), ("prop.type", "'Scaling'"), ("prop", "pie.operator('anim.keyframe_insert_by_name', text='Available')"), ("prop.type", "'Available'"), ("prop", "pie.operator('anim.keyframe_insert_by_name', text='Rotation')"), ("prop.type", "'Rotation'")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "ANIM_MT_rotation_mode_convert", bases: &["Menu"], decorators: &[],
        keywords: &[],
        bl_idname: "ANIM_MT_rotation_mode_convert", bl_label: "", bl_description: "On all selected, change the rotation mode and convert any existing animation into the selected mode",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "'ANIM_MT_rotation_mode_convert'"), ("bl_label", "''"), ("bl_description", "'On all selected, change the rotation mode and convert any existing animation into the selected mode'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.label", "layout.operator_enum"],
            layout: &[
                LayoutNode { kind: "label", receiver: "layout", target: "", text: "Convert Rotation Mode", icon: "", args: "(text='Convert Rotation Mode')" },
                LayoutNode { kind: "operator_enum", receiver: "layout", target: "anim.rotation_mode_convert", text: "", icon: "", args: "('anim.rotation_mode_convert', 'mode')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "draw_action_and_slot_selector_for_id", args: &["layout", "animated_id"], decorators: &[],
        calls: &["layout.template_action", "layout.context_pointer_set", "layout.template_search"],
        layout: &[
            LayoutNode { kind: "template_action", receiver: "layout", target: "", text: "", icon: "", args: "(animated_id, new='action.new', unlink='action.unlink')" },
            LayoutNode { kind: "context_pointer_set", receiver: "layout", target: "animated_id", text: "", icon: "", args: "('animated_id', animated_id)" },
            LayoutNode { kind: "template_search", receiver: "layout", target: "", text: "", icon: "", args: "(adt, 'action_slot', adt, 'action_suitable_slots', new='anim.slot_new_for_id', unlink='anim.slot_unassign_from_id')" },
        ],
        checks: &[("if", "not adt or not adt.action")], assignments: &[("adt", "animated_id.animation_data")],
        returns: &[""], raises: &[], control_flow: &["if"],
        nested_functions: &[],
        nested_methods: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["ANIM_MT_keyframe_insert_pie", "ANIM_MT_rotation_mode_convert"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(ANIM_MT_keyframe_insert_pie, ANIM_MT_rotation_mode_convert)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "from bpy.types import Menu"), ("function", "draw_action_and_slot_selector_for_id"), ("class", "ANIM_MT_keyframe_insert_pie"), ("class", "ANIM_MT_rotation_mode_convert"), ("assign", "classes"), ("if", "__name__ == '__main__'"), ("if:import", "from bpy.utils import register_class"), ("if:for", "cls in classes"), ("if:for:expr", "register_class(cls)")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 2); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 1); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "ANIM_MT_keyframe_insert_pie"); assert!(class_by_name("ANIM_MT_keyframe_insert_pie").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "ANIM_MT_rotation_mode_convert"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 14); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 0); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 2); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/anim.py"); assert_eq!(ORIGINAL_LINES, 73); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
