//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_animviz.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_animviz.py";
pub const ORIGINAL_LINES: u32 = 122;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy host objects not modelled";
pub const IMPORTS: &[&str] = &[];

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
        name: "MotionPathButtonsPanel", bases: &[], decorators: &[],
        bl_idname: "", bl_label: "Motion Paths",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "'PROPERTIES'"), ("bl_region_type", "'WINDOW'"), ("bl_label", "'Motion Paths'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_settings", args: &["self", "_context", "avs", "mpath", "bones=False"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.column", "range_group.prop", "layout.column", "col.prop", "col.prop", "col.prop", "layout.column", "col.column", "start_end_group.prop", "start_end_group.prop", "col.prop", "col.row", "row.prop", "layout.column", "col.row", "row.prop", "row.prop", "layout.column", "col.row", "row.operator", "row.operator", "layout.column", "col.label", "col.operator", "col.row", "row.operator", "row.operator"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "type", text: "", icon: "", args: "(mps, 'type')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "range_group", target: "range", text: "Calculation Range", icon: "", args: "(mps, 'range', text='Calculation Range')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "frame_before", text: "Frame Range Before", icon: "", args: "(mps, 'frame_before', text='Frame Range Before')" },
                LayoutNode { kind: "prop", receiver: "col", target: "frame_after", text: "After", icon: "", args: "(mps, 'frame_after', text='After')" },
                LayoutNode { kind: "prop", receiver: "col", target: "frame_step", text: "Step", icon: "", args: "(mps, 'frame_step', text='Step')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "start_end_group", target: "mps.range == 'MANUAL'", text: "", icon: "", args: "mps.range == 'MANUAL'" },
                LayoutNode { kind: "prop", receiver: "start_end_group", target: "frame_start", text: "Frame Range Start", icon: "", args: "(mps, 'frame_start', text='Frame Range Start')" },
                LayoutNode { kind: "prop", receiver: "start_end_group", target: "frame_end", text: "End", icon: "", args: "(mps, 'frame_end', text='End')" },
                LayoutNode { kind: "prop", receiver: "col", target: "frame_step", text: "Step", icon: "", args: "(mps, 'frame_step', text='Step')" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "row", target: "use_camera_space_bake", text: "Bake to Active Camera", icon: "", args: "(mps, 'use_camera_space_bake', text='Bake to Active Camera')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:enabled", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "row", target: "frame_start", text: "Cached Range", icon: "", args: "(mpath, 'frame_start', text='Cached Range')" },
                LayoutNode { kind: "prop", receiver: "row", target: "frame_end", text: "", icon: "", args: "(mpath, 'frame_end', text='')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "row", target: "op_category + '.paths_update'", text: "Update Path", icon: "icon", args: "(op_category + '.paths_update', text='Update Path', icon=icon)" },
                LayoutNode { kind: "operator", receiver: "row", target: "op_category + '.paths_clear'", text: "", icon: "X", args: "(op_category + '.paths_clear', text='', icon='X')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Nothing to show yet...", icon: "STATUS_ERROR", args: "(text='Nothing to show yet...', icon='STATUS_ERROR')" },
                LayoutNode { kind: "operator", receiver: "col", target: "op_category + '.paths_calculate'", text: "Calculate...", icon: "icon", args: "(op_category + '.paths_calculate', text='Calculate...', icon=icon)" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "row", target: "object.paths_update_visible", text: "Update All Paths", icon: "WORLD", args: "('object.paths_update_visible', text='Update All Paths', icon='WORLD')" },
                LayoutNode { kind: "operator", receiver: "row", target: "op_category + '.paths_clear'", text: "", icon: "X", args: "(op_category + '.paths_clear', text='', icon='X')" },
            ],
            checks: &[("mps.type", "Eq 'CURRENT_FRAME'"), ("mps.range", "Eq 'MANUAL'")], assignments: &[("layout", "self.layout"), ("mps", "avs.motion_path"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("col", "layout.column(align=True)"), ("range_group", "col.column(align=True)"), ("col", "layout.column(align=True)"), ("col", "layout.column(align=True)"), ("start_end_group", "col.column(align=True)"), ("start_end_group.active", "mps.range == 'MANUAL'"), ("row", "col.row()"), ("op_category", "'pose'"), ("icon", "'BONE_DATA'"), ("op_category", "'object'"), ("icon", "'OBJECT_DATA'"), ("col", "layout.column(align=True)"), ("row", "col.row(align=True)"), ("row.enabled", "False"), ("col", "layout.column(align=True)"), ("row", "col.row(align=True)"), ("row.operator(op_category + '.paths_clear', text='', icon='X').only_selected", "True"), ("col", "layout.column(align=True)"), ("row", "col.row(align=True)"), ("row.operator(op_category + '.paths_clear', text='', icon='X').only_selected", "False")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "MotionPathButtonsPanel_display", bases: &[], decorators: &[],
        bl_idname: "", bl_label: "Display",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "'PROPERTIES'"), ("bl_region_type", "'WINDOW'"), ("bl_label", "'Display'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_settings", args: &["self", "_context", "avs", "mpath", "bones=False"], decorators: &[],
            calls: &["layout.grid_flow", "flow.prop", "flow.prop", "flow.column", "sub.prop", "sub.prop", "flow.prop", "layout.column", "col.prop", "col.prop", "layout.column", "sub.prop", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=False, columns=0, even_columns=False, even_rows=False, align=True)" },
                LayoutNode { kind: "prop", receiver: "flow", target: "show_frame_numbers", text: "Frame Numbers", icon: "", args: "(mps, 'show_frame_numbers', text='Frame Numbers')" },
                LayoutNode { kind: "prop", receiver: "flow", target: "show_keyframe_highlight", text: "Keyframes", icon: "", args: "(mps, 'show_keyframe_highlight', text='Keyframes')" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:enabled", receiver: "sub", target: "mps.show_keyframe_highlight", text: "", icon: "", args: "mps.show_keyframe_highlight" },
                LayoutNode { kind: "prop", receiver: "sub", target: "show_keyframe_action_all", text: "+ Non-Grouped Keyframes", icon: "", args: "(mps, 'show_keyframe_action_all', text='+ Non-Grouped Keyframes')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "show_keyframe_numbers", text: "Keyframe Numbers", icon: "", args: "(mps, 'show_keyframe_numbers', text='Keyframe Numbers')" },
                LayoutNode { kind: "prop", receiver: "flow", target: "lines", text: "Lines", icon: "", args: "(mpath, 'lines', text='Lines')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "line_thickness", text: "Thickness", icon: "", args: "(mpath, 'line_thickness', text='Thickness')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_custom_color", text: "Custom Color", icon: "", args: "(mpath, 'use_custom_color', text='Custom Color')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:enabled", receiver: "sub", target: "mpath.use_custom_color", text: "", icon: "", args: "mpath.use_custom_color" },
                LayoutNode { kind: "prop", receiver: "sub", target: "color", text: "Before", icon: "", args: "(mpath, 'color', text='Before')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "color_post", text: "After", icon: "", args: "(mpath, 'color_post', text='After')" },
            ],
            checks: &[("mpath", "IsNot None")], assignments: &[("layout", "self.layout"), ("mps", "avs.motion_path"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("flow", "layout.grid_flow(row_major=False, columns=0, even_columns=False, even_rows=False, align=True)"), ("sub", "flow.column()"), ("sub.enabled", "mps.show_keyframe_highlight"), ("col", "layout.column()"), ("sub", "layout.column()"), ("sub.enabled", "mpath.use_custom_color")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &[];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "()")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 2); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "MotionPathButtonsPanel"); assert!(class_by_name("MotionPathButtonsPanel").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "MotionPathButtonsPanel_display"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 50); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_animviz.py"); assert_eq!(ORIGINAL_LINES, 122); }
}
