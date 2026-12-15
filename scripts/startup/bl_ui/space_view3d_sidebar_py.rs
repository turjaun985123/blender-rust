//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/space_view3d_sidebar.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/space_view3d_sidebar.py";
pub const ORIGINAL_LINES: u32 = 198;
pub const STATUS: &str = "written-partial: if logic captured as layout/call/check data, not executable host behaviour; Blender (bpy) host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Context, Panel, UILayout", "bpy.app.translations: contexts"];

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
        name: "GlobalTransformPanelMixin", bases: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "VIEW_3D", bl_region_type: "UI",
        bl_context: "", bl_category: "Animation",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_category", "Animation"), ("bl_region_type", "UI"), ("bl_space_type", "VIEW_3D")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "VIEW3D_PT_copy_world_space_animation", bases: &["GlobalTransformPanelMixin", "Panel"],
        bl_idname: "", bl_label: "World Space Animation",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "World Space Animation")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.operator", "layout.row", "row.operator", "row.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "anim.world_space_copy", text: "Copy Playback Range", icon: "COPYDOWN" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "row", target: "anim.world_space_paste", text: "Paste", icon: "PASTEDOWN" },
                LayoutNode { kind: "operator", receiver: "row", target: "anim.world_space_paste", text: "At Playhead", icon: "PASTEDOWN" }
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.operator()", "PLAYBACK"), ("row", "layout.row()"), ("row.operator()", "START")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "VIEW3D_PT_copy_global_transform", bases: &["GlobalTransformPanelMixin", "Panel"],
        bl_idname: "", bl_label: "World Space Transform",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "World Space Transform")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.operator", "layout.column", "paste_col.row", "paste_row.operator", "paste_row.operator", "paste_col.column", "wants_autokey_col.label", "wants_autokey_col.column", "paste_col.operator", "paste_col.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "object.copy_global_transform", text: "Copy", icon: "COPYDOWN" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "row", receiver: "paste_col", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "paste_row", target: "object.paste_transform", text: "Paste", icon: "PASTEDOWN" },
                LayoutNode { kind: "operator", receiver: "paste_row", target: "object.paste_transform", text: "Mirrored", icon: "PASTEFLIPDOWN" },
                LayoutNode { kind: "column", receiver: "paste_col", target: "", text: "", icon: "" },
                LayoutNode { kind: "label", receiver: "wants_autokey_col", target: "", text: "These require auto-key:", icon: "" },
                LayoutNode { kind: "column", receiver: "wants_autokey_col", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "paste_col", target: "object.paste_transform", text: "Paste to Selected Keys", icon: "PASTEDOWN" },
                LayoutNode { kind: "operator", receiver: "paste_col", target: "object.paste_transform", text: "Paste and Bake", icon: "PASTEDOWN" }
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("scene", "context.scene"), ("paste_col", "layout.column()"), ("paste_row", "paste_col.row()"), ("paste_props", "paste_row.operator()"), ("paste_props.method", "CURRENT"), ("paste_props.use_mirror", "False"), ("paste_props", "paste_row.operator()"), ("paste_props.method", "CURRENT"), ("paste_props.use_mirror", "True"), ("wants_autokey_col", "paste_col.column()"), ("has_autokey", "scene.tool_settings.use_keyframe_insert_auto"), ("wants_autokey_col.enabled", "has_autokey"), ("paste_col", "wants_autokey_col.column()"), ("paste_col.operator()", "EXISTING_KEYS"), ("paste_col.operator()", "BAKE")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "VIEW3D_PT_copy_global_transform_fix_to_camera", bases: &["GlobalTransformPanelMixin", "Panel"],
        bl_idname: "", bl_label: "Fix to Camera",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "VIEW3D_PT_copy_global_transform", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Fix to Camera"), ("bl_options", "DEFAULT_CLOSED"), ("bl_parent_id", "VIEW3D_PT_copy_global_transform")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "props_box.prop", "props_box.prop", "props_box.prop", "AutoKeying.active_keyingset", "props_box.label_multiline", "layout.row", "row.operator", "row.operator"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "props_box", target: "anim_fix_to_cam_use_loc", text: "Location", icon: "" },
                LayoutNode { kind: "prop", receiver: "props_box", target: "anim_fix_to_cam_use_rot", text: "Rotation", icon: "" },
                LayoutNode { kind: "prop", receiver: "props_box", target: "anim_fix_to_cam_use_scale", text: "Scale", icon: "" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "row", target: "object.fix_to_camera", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "row", target: "object.delete_fix_to_camera_keys", text: "", icon: "TRASH" }
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("scene", "context.scene"), ("layout.use_property_split", "True"), ("props_box", "layout.column()"), ("keyingset", "AutoKeying.active_keyingset()"), ("row", "layout.row()"), ("props", "row.operator()"), ("props.use_location", "scene.tool_settings.anim_fix_to_cam_use_loc"), ("props.use_rotation", "scene.tool_settings.anim_fix_to_cam_use_rot"), ("props.use_scale", "scene.tool_settings.anim_fix_to_cam_use_scale")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "VIEW3D_PT_copy_global_transform_mirror", bases: &["GlobalTransformPanelMixin", "Panel"],
        bl_idname: "", bl_label: "Mirror",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "VIEW3D_PT_copy_global_transform", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Mirror"), ("bl_options", "DEFAULT_CLOSED"), ("bl_parent_id", "VIEW3D_PT_copy_global_transform")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "self._bone_search", "self._bone_entry", "self._bone_search"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "col", target: "anim_mirror_object", text: "Object", icon: "" }
            ],
            checks: &[("mirror_ob", "Is "), ("context.object.type", "Eq ARMATURE"), ("mirror_ob.type", "Eq ARMATURE")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("scene", "context.scene"), ("col", "layout.column()"), ("mirror_ob", "scene.tool_settings.anim_mirror_object")],
            returns: &[], control_flow: &["if"] },
        MethodDef { name: "_bone_search", args: &["self", "layout", "scene", "armature_ob"], decorators: &[],
            calls: &["layout.prop_search"],
            layout: &[],
            checks: &[("armature_ob.type", "Eq ARMATURE"), ("armature_ob.mode", "Eq EDIT")], assignments: &[],
            returns: &[], control_flow: &[] },
        MethodDef { name: "_bone_entry", args: &["self", "layout", "scene"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout", target: "anim_mirror_bone", text: "Bone", icon: "" }
            ],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "VIEW3D_PT_copy_global_transform_relative", bases: &["GlobalTransformPanelMixin", "Panel"],
        bl_idname: "", bl_label: "Relative",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "VIEW3D_PT_copy_global_transform", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Relative"), ("bl_options", "DEFAULT_CLOSED"), ("bl_parent_id", "VIEW3D_PT_copy_global_transform")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "bool", "get_relative_ob", "copy_paste_sub.prop", "copy_paste_sub.label", "copy_paste_sub.row", "button_sub.operator", "button_sub.operator"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "" },
                LayoutNode { kind: "prop", receiver: "copy_paste_sub", target: "anim_relative_object", text: "Object", icon: "" },
                LayoutNode { kind: "label", receiver: "copy_paste_sub", target: "", text: "Using Active Scene Camera", icon: "" },
                LayoutNode { kind: "row", receiver: "copy_paste_sub", target: "", text: "", icon: "" },
                LayoutNode { kind: "operator", receiver: "button_sub", target: "object.copy_relative_transform", text: "Copy", icon: "COPYDOWN" },
                LayoutNode { kind: "operator", receiver: "button_sub", target: "object.paste_transform", text: "Paste", icon: "PASTEDOWN" }
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("scene", "context.scene"), ("copy_paste_sub", "layout.column()"), ("has_relative_ob", "bool()"), ("button_sub", "copy_paste_sub.row()"), ("button_sub.enabled", "has_relative_ob"), ("paste_props", "button_sub.operator()"), ("paste_props.method", "CURRENT"), ("paste_props.use_mirror", "False"), ("paste_props.use_relative", "True")],
            returns: &[], control_flow: &["if"] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["VIEW3D_PT_copy_world_space_animation", "VIEW3D_PT_copy_global_transform", "VIEW3D_PT_copy_global_transform_mirror", "VIEW3D_PT_copy_global_transform_relative", "VIEW3D_PT_copy_global_transform_fix_to_camera", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(VIEW3D_PT_copy_world_space_animation, VIEW3D_PT_copy_global_transform, VIEW3D_PT_copy_global_transform_mirror, VIEW3D_PT_copy_global_transform_relative, VIEW3D_PT_copy_global_transform_fix_to_camera)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 6); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "GlobalTransformPanelMixin"); assert!(class_by_name("GlobalTransformPanelMixin").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
}
