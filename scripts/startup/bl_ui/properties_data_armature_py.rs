//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_data_armature.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_data_armature.py";
pub const ORIGINAL_LINES: u32 = 440;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Panel, Menu, UIList", "rna_prop_ui: PropertyPanel", "bl_ui.space_properties: PropertiesAnimationMixin", "bl_ui.properties_animviz: MotionPathButtonsPanel, MotionPathButtonsPanel_display"];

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
        name: "ArmatureButtonsPanel", bases: &[], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "data", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "'PROPERTIES'"), ("bl_region_type", "'WINDOW'"), ("bl_context", "'data'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.armature"], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_context_arm", bases: &["ArmatureButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["HIDE_HEADER"],
        attrs: &[("bl_label", "''"), ("bl_options", "{'HIDE_HEADER'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.template_ID", "layout.template_ID"],
            layout: &[
                LayoutNode { kind: "template_ID", receiver: "layout", target: "", text: "", icon: "", args: "(ob, 'data')" },
                LayoutNode { kind: "template_ID", receiver: "layout", target: "", text: "", icon: "", args: "(space, 'pin_id')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("ob", "context.object"), ("arm", "context.armature"), ("space", "context.space_data")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_pose", bases: &["ArmatureButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Pose",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Pose'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row().prop", "layout.row"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout.row()", target: "pose_position", text: "", icon: "", args: "(arm, 'pose_position', expand=True)" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("arm", "context.armature")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_display", bases: &["ArmatureButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Viewport Display",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Viewport Display'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.column", "col.prop", "col.prop", "col.prop", "col.prop", "layout.column", "col.row", "row.prop", "row.row", "sub.prop", "col.row", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "display_type", text: "Display As", icon: "", args: "(arm, 'display_type', text='Display As')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Show')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_names", text: "Names", icon: "", args: "(arm, 'show_names', text='Names')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_bone_custom_shapes", text: "Shapes", icon: "", args: "(arm, 'show_bone_custom_shapes', text='Shapes')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_bone_colors", text: "Bone Colors", icon: "", args: "(arm, 'show_bone_colors', text='Bone Colors')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_in_front", text: "In Front", icon: "", args: "(ob, 'show_in_front', text='In Front')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=False, heading='Axes')" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "show_axes", text: "", icon: "", args: "(arm, 'show_axes', text='')" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "arm.show_axes", text: "", icon: "", args: "arm.show_axes" },
                LayoutNode { kind: "prop", receiver: "sub", target: "axes_position", text: "Position", icon: "", args: "(arm, 'axes_position', text='Position')" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "relation_line_position", text: "Relations", icon: "", args: "(arm, 'relation_line_position', text='Relations', expand=True)" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("arm", "context.armature"), ("col", "layout.column(heading='Show')"), ("col", "layout.column(align=False, heading='Axes')"), ("row", "col.row(align=True)"), ("sub", "row.row(align=True)"), ("sub.active", "arm.show_axes"), ("sub", "col.row(align=True)")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_UL_bone_collections", bases: &["UIList"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_item", args: &["self", "_context", "layout", "armature", "bcoll", "_icon", "_active_data", "_active_propname", "_index"], decorators: &[],
            calls: &["layout.prop", "layout.prop", "layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout", target: "name", text: "", icon: "'DOT' if has_active_bone else 'BLANK1'", args: "(bcoll, 'name', text='', emboss=False, icon='DOT' if has_active_bone else 'BLANK1')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "is_local_override", text: "", icon: "icon", args: "(bcoll, 'is_local_override', text='', emboss=False, icon=icon)" },
                LayoutNode { kind: "prop", receiver: "layout", target: "is_visible", text: "", icon: "'HIDE_OFF' if bcoll.is_visible else 'HIDE_ON'", args: "(bcoll, 'is_visible', text='', emboss=False, icon='HIDE_OFF' if bcoll.is_visible else 'HIDE_ON')" },
            ],
            checks: &[("bcoll.name", "In active_bone.collections")], assignments: &[("active_bone", "armature.edit_bones.active or armature.bones.active"), ("has_active_bone", "active_bone and bcoll.name in active_bone.collections"), ("icon", "'LIBRARY_DATA_OVERRIDE' if bcoll.is_local_override else 'BLANK1'")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_bone_collections", bases: &["ArmatureButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Bone Collections",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Bone Collections'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.template_bone_collection_tree", "row.column", "col.operator", "col.operator", "col.separator", "col.menu", "col.separator", "col.operator", "col.operator", "layout.row", "row.row", "sub.operator", "sub.operator", "row.row", "sub.operator", "sub.operator"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_bone_collection_tree", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "col", target: "armature.collection_add", text: "", icon: "ADD", args: "('armature.collection_add', icon='ADD', text='')" },
                LayoutNode { kind: "operator", receiver: "col", target: "armature.collection_remove", text: "", icon: "REMOVE", args: "('armature.collection_remove', icon='REMOVE', text='')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "menu", receiver: "col", target: "ARMATURE_MT_collection_context_menu", text: "", icon: "DOWNARROW_HLT", args: "('ARMATURE_MT_collection_context_menu', icon='DOWNARROW_HLT', text='')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:direction", receiver: "col.operator('armature.collection_move', icon='TRIA_UP', text='')", target: "'UP'", text: "", icon: "", args: "'UP'" },
                LayoutNode { kind: "operator", receiver: "col", target: "armature.collection_move", text: "", icon: "TRIA_UP", args: "('armature.collection_move', icon='TRIA_UP', text='')" },
                LayoutNode { kind: "set:direction", receiver: "col.operator('armature.collection_move', icon='TRIA_DOWN', text='')", target: "'DOWN'", text: "", icon: "", args: "'DOWN'" },
                LayoutNode { kind: "operator", receiver: "col", target: "armature.collection_move", text: "", icon: "TRIA_DOWN", args: "('armature.collection_move', icon='TRIA_DOWN', text='')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "sub", target: "armature.collection_assign", text: "Assign", icon: "", args: "('armature.collection_assign', text='Assign')" },
                LayoutNode { kind: "operator", receiver: "sub", target: "armature.collection_unassign", text: "Remove", icon: "", args: "('armature.collection_unassign', text='Remove')" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "sub", target: "armature.collection_select", text: "Select", icon: "", args: "('armature.collection_select', text='Select')" },
                LayoutNode { kind: "operator", receiver: "sub", target: "armature.collection_deselect", text: "Deselect", icon: "", args: "('armature.collection_deselect', text='Deselect')" },
            ],
            checks: &[("context.mode", "In {'POSE', 'EDIT_ARMATURE', 'PAINT_WEIGHT'}")], assignments: &[("layout", "self.layout"), ("arm", "context.armature"), ("active_bcoll", "arm.collections.active"), ("row", "layout.row()"), ("col", "row.column(align=True)"), ("col.operator('armature.collection_move', icon='TRIA_UP', text='').direction", "'UP'"), ("col.operator('armature.collection_move', icon='TRIA_DOWN', text='').direction", "'DOWN'"), ("row", "layout.row()"), ("sub", "row.row(align=True)"), ("sub", "row.row(align=True)")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "ARMATURE_MT_collection_context_menu", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Bone Collection Specials",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Bone Collection Specials'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.operator", "layout.operator", "layout.separator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "armature.collection_show_all", text: "", icon: "", args: "('armature.collection_show_all')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "armature.collection_unsolo_all", text: "", icon: "", args: "('armature.collection_unsolo_all')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "armature.collection_remove_unused", text: "Remove Unused", icon: "", args: "('armature.collection_remove_unused', text='Remove Unused')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "ARMATURE_MT_collection_tree_context_menu", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Bone Collections",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Bone Collections'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "sub.operator", "sub.operator", "sub.operator", "layout.separator", "layout.operator", "layout.operator", "layout.separator", "layout.column", "sub.operator", "sub.operator", "layout.separator", "layout.operator", "layout.operator", "layout.separator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:enabled", receiver: "sub", target: "not active_bcoll_is_locked", text: "", icon: "", args: "not active_bcoll_is_locked" },
                LayoutNode { kind: "operator", receiver: "sub", target: "armature.collection_add", text: "Add Bone Collection", icon: "", args: "('armature.collection_add', text='Add Bone Collection')" },
                LayoutNode { kind: "operator", receiver: "sub", target: "armature.collection_remove", text: "", icon: "", args: "('armature.collection_remove')" },
                LayoutNode { kind: "operator", receiver: "sub", target: "armature.collection_remove_unused", text: "Remove Unused Collections", icon: "", args: "('armature.collection_remove_unused', text='Remove Unused Collections')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "armature.collection_show_all", text: "", icon: "", args: "('armature.collection_show_all')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "armature.collection_unsolo_all", text: "", icon: "", args: "('armature.collection_unsolo_all')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:enabled", receiver: "sub", target: "not active_bcoll_is_locked", text: "", icon: "", args: "not active_bcoll_is_locked" },
                LayoutNode { kind: "operator", receiver: "sub", target: "armature.collection_assign", text: "Assign Selected Bones", icon: "", args: "('armature.collection_assign', text='Assign Selected Bones')" },
                LayoutNode { kind: "operator", receiver: "sub", target: "armature.collection_unassign", text: "Remove Selected Bones", icon: "", args: "('armature.collection_unassign', text='Remove Selected Bones')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "armature.collection_select", text: "Select Bones", icon: "", args: "('armature.collection_select', text='Select Bones')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "armature.collection_deselect", text: "Deselect Bones", icon: "", args: "('armature.collection_deselect', text='Deselect Bones')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "UI_OT_view_item_rename", text: "Rename", icon: "", args: "('UI_OT_view_item_rename', text='Rename')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("arm", "context.armature"), ("active_bcoll_is_locked", "arm.collections.active and (not arm.collections.active.is_editable)"), ("sub", "layout.column()"), ("sub.enabled", "not active_bcoll_is_locked"), ("sub", "layout.column()"), ("sub.enabled", "not active_bcoll_is_locked")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_iksolver_itasc", bases: &["ArmatureButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Inverse Kinematics",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Inverse Kinematics'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("ob", "context.object")],
            returns: &["ob and ob.pose"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.prop", "layout.prop", "layout.prop", "layout.column", "col.prop", "col.prop", "col.prop", "layout.column", "sub.prop", "sub.prop", "sub.prop", "col.prop", "col.prop", "col.prop", "col.separator", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "ik_solver", text: "", icon: "", args: "(ob.pose, 'ik_solver')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "mode", text: "", icon: "", args: "(itasc, 'mode')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "translate_root_bones", text: "", icon: "", args: "(itasc, 'translate_root_bones')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "reiteration_method", text: "", icon: "", args: "(itasc, 'reiteration_method', expand=False)" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "col", target: "not simulation or itasc.reiteration_method != 'NEVER'", text: "", icon: "", args: "not simulation or itasc.reiteration_method != 'NEVER'" },
                LayoutNode { kind: "prop", receiver: "col", target: "precision", text: "", icon: "", args: "(itasc, 'precision')" },
                LayoutNode { kind: "prop", receiver: "col", target: "iterations", text: "", icon: "", args: "(itasc, 'iterations')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_auto_step", text: "", icon: "", args: "(itasc, 'use_auto_step')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "step_min", text: "Steps Min", icon: "", args: "(itasc, 'step_min', text='Steps Min')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "step_max", text: "Max", icon: "", args: "(itasc, 'step_max', text='Max')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "step_count", text: "Steps", icon: "", args: "(itasc, 'step_count', text='Steps')" },
                LayoutNode { kind: "prop", receiver: "col", target: "solver", text: "", icon: "", args: "(itasc, 'solver')" },
                LayoutNode { kind: "prop", receiver: "col", target: "feedback", text: "", icon: "", args: "(itasc, 'feedback')" },
                LayoutNode { kind: "prop", receiver: "col", target: "velocity_max", text: "", icon: "", args: "(itasc, 'velocity_max')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "damping_max", text: "Damping Max", icon: "", args: "(itasc, 'damping_max', text='Damping Max', slider=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "damping_epsilon", text: "Damping Epsilon", icon: "", args: "(itasc, 'damping_epsilon', text='Damping Epsilon', slider=True)" },
            ],
            checks: &[("itasc.mode", "Eq 'SIMULATION'"), ("itasc.reiteration_method", "NotEq 'NEVER'"), ("itasc.solver", "Eq 'DLS'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("itasc", "ob.pose.ik_param"), ("simulation", "itasc.mode == 'SIMULATION'"), ("col", "layout.column()"), ("col.active", "not simulation or itasc.reiteration_method != 'NEVER'"), ("sub", "layout.column(align=True)")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_motion_paths", bases: &["MotionPathButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "data", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_options", "{'DEFAULT_CLOSED'}"), ("bl_context", "'data'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.object and context.armature"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.draw_settings"],
            layout: &[],
            checks: &[], assignments: &[("ob", "context.object"), ("avs", "ob.pose.animation_visualization"), ("pchan", "context.active_pose_bone"), ("mpath", "pchan.motion_path if pchan else None")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_motion_paths_display", bases: &["MotionPathButtonsPanel_display", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "data", bl_category: "",
        bl_parent_id: "DATA_PT_motion_paths", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_context", "'data'"), ("bl_parent_id", "'DATA_PT_motion_paths'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.object and context.armature"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.draw_settings"],
            layout: &[],
            checks: &[], assignments: &[("ob", "context.object"), ("avs", "ob.pose.animation_visualization"), ("pchan", "context.active_pose_bone"), ("mpath", "pchan.motion_path if pchan else None")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_armature_animation", bases: &["ArmatureButtonsPanel", "PropertiesAnimationMixin", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("_animated_id_context_property", "'armature'")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "DATA_PT_custom_props_arm", bases: &["ArmatureButtonsPanel", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("_context_path", "'object.data'"), ("_property_type", "bpy.types.Armature")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "DATA_PT_custom_props_bcoll", bases: &["ArmatureButtonsPanel", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "DATA_PT_bone_collections", bl_options: &[],
        attrs: &[("_context_path", "'armature.collections.active'"), ("_property_type", "bpy.types.BoneCollection"), ("bl_parent_id", "'DATA_PT_bone_collections'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("arm", "context.armature"), ("is_lib_override", "arm.id_data.override_library and arm.id_data.override_library.reference")],
            returns: &["False", "False", "arm.collections.active"], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "POSE_MT_selection_sets_context_menu", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Selection Sets Specials",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Selection Sets Specials'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "pose.selection_set_copy", text: "", icon: "COPYDOWN", args: "('pose.selection_set_copy', icon='COPYDOWN')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "pose.selection_set_paste", text: "", icon: "PASTEDOWN", args: "('pose.selection_set_paste', icon='PASTEDOWN')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "pose.selection_set_remove_bones", text: "", icon: "", args: "('pose.selection_set_remove_bones')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "pose.selection_set_delete_all", text: "", icon: "X", args: "('pose.selection_set_delete_all', icon='X')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "POSE_PT_selection_sets", bases: &["Panel"], decorators: &[],
        bl_idname: "", bl_label: "Selection Sets",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "data", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Selection Sets'"), ("bl_space_type", "'PROPERTIES'"), ("bl_region_type", "'WINDOW'"), ("bl_context", "'data'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("ob", "IsNot None"), ("ob.type", "Eq 'ARMATURE'"), ("ob.pose", "IsNot None")], assignments: &[("ob", "context.object")],
            returns: &["ob is not None and ob.type == 'ARMATURE' and (ob.pose is not None)"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "len", "row.template_list", "row.column", "col.operator", "col.operator", "col.menu", "len", "col.separator", "col.operator", "col.operator", "layout.row", "row.row", "sub.operator", "sub.operator", "row.row", "sub.operator", "sub.operator"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:enabled", receiver: "row", target: "context.mode == 'POSE'", text: "", icon: "", args: "context.mode == 'POSE'" },
                LayoutNode { kind: "template_list", receiver: "row", target: "'POSE_UL_selection_set'", text: "", icon: "", args: "('POSE_UL_selection_set', '', arm, 'selection_sets', arm, 'active_selection_set', rows=rows)" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "col", target: "pose.selection_set_add", text: "", icon: "ADD", args: "('pose.selection_set_add', icon='ADD', text='')" },
                LayoutNode { kind: "operator", receiver: "col", target: "pose.selection_set_remove", text: "", icon: "REMOVE", args: "('pose.selection_set_remove', icon='REMOVE', text='')" },
                LayoutNode { kind: "menu", receiver: "col", target: "POSE_MT_selection_sets_context_menu", text: "", icon: "DOWNARROW_HLT", args: "('POSE_MT_selection_sets_context_menu', icon='DOWNARROW_HLT', text='')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:direction", receiver: "col.operator('pose.selection_set_move', icon='TRIA_UP', text='')", target: "'UP'", text: "", icon: "", args: "'UP'" },
                LayoutNode { kind: "operator", receiver: "col", target: "pose.selection_set_move", text: "", icon: "TRIA_UP", args: "('pose.selection_set_move', icon='TRIA_UP', text='')" },
                LayoutNode { kind: "set:direction", receiver: "col.operator('pose.selection_set_move', icon='TRIA_DOWN', text='')", target: "'DOWN'", text: "", icon: "", args: "'DOWN'" },
                LayoutNode { kind: "operator", receiver: "col", target: "pose.selection_set_move", text: "", icon: "TRIA_DOWN", args: "('pose.selection_set_move', icon='TRIA_DOWN', text='')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "sub", target: "pose.selection_set_assign", text: "Assign", icon: "", args: "('pose.selection_set_assign', text='Assign')" },
                LayoutNode { kind: "operator", receiver: "sub", target: "pose.selection_set_unassign", text: "Remove", icon: "", args: "('pose.selection_set_unassign', text='Remove')" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "sub", target: "pose.selection_set_select", text: "Select", icon: "", args: "('pose.selection_set_select', text='Select')" },
                LayoutNode { kind: "operator", receiver: "sub", target: "pose.selection_set_deselect", text: "Deselect", icon: "", args: "('pose.selection_set_deselect', text='Deselect')" },
            ],
            checks: &[("context.mode", "Eq 'POSE'"), ("len(arm.selection_sets)", "Gt 0"), ("len(arm.selection_sets)", "Gt 0")], assignments: &[("layout", "self.layout"), ("arm", "context.object"), ("row", "layout.row()"), ("row.enabled", "context.mode == 'POSE'"), ("rows", "4 if len(arm.selection_sets) > 0 else 1"), ("col", "row.column(align=True)"), ("col.operator('pose.selection_set_move', icon='TRIA_UP', text='').direction", "'UP'"), ("col.operator('pose.selection_set_move', icon='TRIA_DOWN', text='').direction", "'DOWN'"), ("row", "layout.row()"), ("sub", "row.row(align=True)"), ("sub", "row.row(align=True)"), ("sub.operator('pose.selection_set_select', text='Select').selection_set_index", "-1")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "POSE_UL_selection_set", bases: &["UIList"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_item", args: &["self", "_context", "layout", "_data", "item", "icon", "_active_data", "_active_propname", "_index"], decorators: &[],
            calls: &["layout.row", "row.prop", "row.prop"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "row", target: "name", text: "", icon: "", args: "(item, 'name', text='', emboss=False)" },
                LayoutNode { kind: "prop", receiver: "row", target: "is_selected", text: "", icon: "", args: "(item, 'is_selected', text='')" },
            ],
            checks: &[], assignments: &[("row", "layout.row()")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "POSE_MT_selection_set_create", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Choose Selection Set",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Choose Selection Set'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "pose.selection_set_add_and_assign", text: "New Selection Set", icon: "", args: "('pose.selection_set_add_and_assign', text='New Selection Set')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "POSE_MT_selection_sets_select", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Select Selection Set",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Select Selection Set'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["bpy.types.POSE_OT_selection_set_select.poll"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["bpy.types.POSE_OT_selection_set_select.poll(context)"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["enumerate", "layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "pose.selection_set_select", text: "sel_set.name", icon: "", args: "('pose.selection_set_select', text=sel_set.name)" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.operator_context", "'EXEC_DEFAULT'"), ("for (idx, sel_set)", "enumerate(context.object.selection_sets)"), ("props", "layout.operator('pose.selection_set_select', text=sel_set.name)"), ("props.selection_set_index", "idx")],
            returns: &[], control_flow: &["for"], nested_functions: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["DATA_PT_context_arm", "DATA_PT_pose", "DATA_PT_bone_collections", "DATA_UL_bone_collections", "ARMATURE_MT_collection_context_menu", "ARMATURE_MT_collection_tree_context_menu", "DATA_PT_motion_paths", "DATA_PT_motion_paths_display", "DATA_PT_display", "DATA_PT_iksolver_itasc", "DATA_PT_armature_animation", "DATA_PT_custom_props_arm", "DATA_PT_custom_props_bcoll", "POSE_MT_selection_set_create", "POSE_MT_selection_sets_context_menu", "POSE_MT_selection_sets_select", "POSE_PT_selection_sets", "POSE_UL_selection_set"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(DATA_PT_context_arm, DATA_PT_pose, DATA_PT_bone_collections, DATA_UL_bone_collections, ARMATURE_MT_collection_context_menu, ARMATURE_MT_collection_tree_context_menu, DATA_PT_motion_paths, DATA_PT_motion_paths_display, DATA_PT_display, DATA_PT_iksolver_itasc, DATA_PT_armature_animation, DATA_PT_custom_props_arm, DATA_PT_custom_props_bcoll, POSE_MT_selection_set_create, POSE_MT_selection_sets_context_menu, POSE_MT_selection_sets_select, POSE_PT_selection_sets, POSE_UL_selection_set)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 19); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "ArmatureButtonsPanel"); assert!(class_by_name("ArmatureButtonsPanel").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "POSE_MT_selection_sets_select"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 112); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_data_armature.py"); assert_eq!(ORIGINAL_LINES, 440); }
}
