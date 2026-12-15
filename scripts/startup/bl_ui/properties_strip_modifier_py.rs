//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_strip_modifier.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_strip_modifier.py";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy sequencer strip modifier objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Panel, Operator"];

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
    ClassDef {
        name: "StripModButtonsPanel", bases: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "strip_modifier", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "PROPERTIES"), ("bl_region_type", "WINDOW"), ("bl_context", "strip_modifier")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.active_strip", "IsNot None")], assignments: &[],
            returns: &["context.active_strip is not None"], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "STRIP_PT_modifiers", bases: &["StripModButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Modifiers",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["HIDE_HEADER"],
        attrs: &[("bl_label", "Modifiers"), ("bl_options", "HIDE_HEADER")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.operator", "layout.template_strip_modifiers"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "layout", target: "wm.call_menu", text: "Add Modifier", icon: "ADD" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.operator('wm.call_menu', text='Add Modifier', icon='ADD').name", "SEQUENCER_MT_modifier_add")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "AddStripModifierMenu", bases: &["Operator"],
        bl_idname: "sequencer.add_strip_modifier_menu", bl_label: "Add Modifier",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "sequencer.add_strip_modifier_menu"), ("bl_label", "Add Modifier")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("space.type", "Eq 'PROPERTIES'"), ("space.context", "Eq 'STRIP_MODIFIER'")], assignments: &[("space", "context.space_data")],
            returns: &["space and space.type == 'PROPERTIES' and (space.context == 'STRIP_MODIFIER')"], control_flow: &[] },
        MethodDef { name: "invoke", args: &["self", "_context", "_event"], decorators: &[],
            calls: &["bpy.ops.wm.call_menu"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["bpy.ops.wm.call_menu(name='SEQUENCER_MT_modifier_add')"], control_flow: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["STRIP_PT_modifiers", "AddStripModifierMenu", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(STRIP_PT_modifiers, AddStripModifierMenu)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 3); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "StripModButtonsPanel"); assert!(class_by_name("StripModButtonsPanel").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_strip_modifier.py"); assert_eq!(ORIGINAL_LINES, 57); }
}
