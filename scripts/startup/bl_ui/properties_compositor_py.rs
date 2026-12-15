//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_compositor.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_compositor.py";
pub const ORIGINAL_LINES: u32 = 71;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Panel, Menu, Operator"];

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
    pub control_flow: &'static [&'static str],
    pub nested_functions: &'static [&'static str],
}

/// Registration record for one declared class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassDef {
    pub name: &'static str,
    pub bases: &'static [&'static str],
    pub decorators: &'static [&'static str],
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
    for method in FUNCTIONS {
        for node in method.layout {
            if node.kind == "operator" && !node.target.is_empty() {
                out.push(node.target);
            }
        }
    }
    out
}

pub fn layout_node_count() -> usize {
    CLASSES.iter().flat_map(|c| c.methods.iter()).map(|m| m.layout.len()).sum::<usize>()
        + FUNCTIONS.iter().map(|m| m.layout.len()).sum::<usize>()
}


pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "SCENE_MT_add_compositor_effect", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Add Scene Effect",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["SEARCH_ON_KEY_PRESS"],
        attrs: &[("bl_label", "'Add Scene Effect'"), ("bl_options", "{'SEARCH_ON_KEY_PRESS'}"), ("bl_description", "'Add a compositor effect to the active scene'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.operator", "layout.separator", "layout.menu_contents", "layout.separator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "WM_OT_search_single_menu", text: "Search...", icon: "VIEWZOOM", args: "('WM_OT_search_single_menu', text='Search...', icon='VIEWZOOM')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "menu_contents", receiver: "layout", target: "SCENE_MT_add_compositor_effect_root_catalogs", text: "", icon: "", args: "('SCENE_MT_add_compositor_effect_root_catalogs')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "scene.add_compositor_effect", text: "Scene Effect", icon: "NODE_COMPOSITING", args: "('scene.add_compositor_effect', text='Scene Effect', icon='NODE_COMPOSITING')" },
            ],
            checks: &[("layout.operator_context", "Eq 'EXEC_REGION_WIN'")], assignments: &[("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_WIN'"), ("layout.operator('WM_OT_search_single_menu', text='Search...', icon='VIEWZOOM').menu_idname", "'SCENE_MT_add_compositor_effect'"), ("layout.operator_context", "'INVOKE_REGION_WIN'")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "SCENE_PT_compositor_effects", bases: &["Panel"], decorators: &[],
        bl_idname: "", bl_label: "Scene Effects",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "compositor", bl_category: "",
        bl_parent_id: "", bl_options: &["HIDE_HEADER"],
        attrs: &[("bl_space_type", "'PROPERTIES'"), ("bl_region_type", "'WINDOW'"), ("bl_context", "'compositor'"), ("bl_label", "'Scene Effects'"), ("bl_options", "{'HIDE_HEADER'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.operator", "layout.template_scene_compositor_effects"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "wm.call_menu", text: "Add Scene Effect", icon: "ADD", args: "('wm.call_menu', text='Add Scene Effect', icon='ADD')" },
                LayoutNode { kind: "template_scene_compositor_effects", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.operator('wm.call_menu', text='Add Scene Effect', icon='ADD').name", "'SCENE_MT_add_compositor_effect'")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "SCENE_OT_add_compositor_effect_menu", bases: &["Operator"], decorators: &[],
        bl_idname: "scene.add_compositor_effect_menu", bl_label: "Add Compositor Effect Menu",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "'scene.add_compositor_effect_menu'"), ("bl_label", "'Add Compositor Effect Menu'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("space.type", "Eq 'PROPERTIES'"), ("space.context", "Eq 'COMPOSITOR'")], assignments: &[("space", "context.space_data")],
            returns: &["space and space.type == 'PROPERTIES' and (space.context == 'COMPOSITOR')"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "invoke", args: &["self", "_context", "_event"], decorators: &[],
            calls: &["bpy.ops.wm.call_menu"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["bpy.ops.wm.call_menu(name='SCENE_MT_add_compositor_effect')"], control_flow: &[], nested_functions: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["SCENE_PT_compositor_effects", "SCENE_MT_add_compositor_effect", "SCENE_OT_add_compositor_effect_menu"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(SCENE_PT_compositor_effects, SCENE_MT_add_compositor_effect, SCENE_OT_add_compositor_effect_menu)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 3); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "SCENE_MT_add_compositor_effect"); assert!(class_by_name("SCENE_MT_add_compositor_effect").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "SCENE_OT_add_compositor_effect_menu"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 7); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_compositor.py"); assert_eq!(ORIGINAL_LINES, 71); }
}
