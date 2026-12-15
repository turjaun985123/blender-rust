//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_object.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_object.py";
pub const ORIGINAL_LINES: u32 = 674;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy object datablocks not modelled";
pub const IMPORTS: &[&str] = &["bl_ui.properties_animviz: MotionPathButtonsPanel, MotionPathButtonsPanel_display", "bpy", "bpy.types: Panel, Menu", "rna_prop_ui: PropertyPanel", "bl_ui.space_properties: PropertiesAnimationMixin"];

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
        name: "ObjectButtonsPanel", bases: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "object", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "PROPERTIES"), ("bl_region_type", "WINDOW"), ("bl_context", "object")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "OBJECT_PT_context_object", bases: &["ObjectButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["HIDE_HEADER"],
        attrs: &[("bl_label", ""), ("bl_options", "HIDE_HEADER")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.template_ID", "layout.row", "row.template_ID"],
            layout: &[
                LayoutNode { kind: "template_ID", receiver: "layout", target: "space", text: "", icon: "", args: "(space, 'pin_id')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_ID", receiver: "row", target: "context.view_layer.objects", text: "", icon: "", args: "(context.view_layer.objects, 'active', filter='AVAILABLE')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("space", "context.space_data"), ("row", "layout.row()")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "OBJECT_PT_transform", bases: &["ObjectButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Transform",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Transform")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.row", "row.prop", "row.prop", "layout.column", "col.row", "row.prop", "row.column", "sub.prop", "sub.prop", "layout.column", "col.row", "row.prop", "row.column", "sub.prop", "sub.prop", "layout.column", "col.row", "row.prop", "row.prop", "layout.row", "row.prop", "row.menu", "layout.column", "col.row", "row.prop", "row.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "location", text: "", icon: "", args: "(ob, 'location')" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "row", target: "lock_location", text: "", icon: "DECORATE_UNLOCKED", args: "(ob, 'lock_location', text='', emboss=False, icon='DECORATE_UNLOCKED')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "rotation_quaternion", text: "Rotation", icon: "", args: "(ob, 'rotation_quaternion', text='Rotation')" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "sub", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "sub", target: "lock_rotation_w", text: "", icon: "DECORATE_UNLOCKED", args: "(ob, 'lock_rotation_w', text='', emboss=False, icon='DECORATE_UNLOCKED')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "lock_rotation", text: "", icon: "DECORATE_UNLOCKED", args: "(ob, 'lock_rotation', text='', emboss=False, icon='DECORATE_UNLOCKED')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "rotation_axis_angle", text: "Rotation", icon: "", args: "(ob, 'rotation_axis_angle', text='Rotation')" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "sub", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "sub", target: "lock_rotation_w", text: "", icon: "DECORATE_UNLOCKED", args: "(ob, 'lock_rotation_w', text='', emboss=False, icon='DECORATE_UNLOCKED')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "lock_rotation", text: "", icon: "DECORATE_UNLOCKED", args: "(ob, 'lock_rotation', text='', emboss=False, icon='DECORATE_UNLOCKED')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "rotation_euler", text: "Rotation", icon: "", args: "(ob, 'rotation_euler', text='Rotation')" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "row", target: "lock_rotation", text: "", icon: "DECORATE_UNLOCKED", args: "(ob, 'lock_rotation', text='', emboss=False, icon='DECORATE_UNLOCKED')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "rotation_mode", text: "Mode", icon: "", args: "(ob, 'rotation_mode', text='Mode')" },
                LayoutNode { kind: "menu", receiver: "row", target: "ANIM_MT_rotation_mode_convert", text: "", icon: "DOWNARROW_HLT", args: "('ANIM_MT_rotation_mode_convert', text='', icon='DOWNARROW_HLT')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "scale", text: "", icon: "", args: "(ob, 'scale')" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "row", target: "lock_scale", text: "", icon: "DECORATE_UNLOCKED", args: "(ob, 'lock_scale', text='', emboss=False, icon='DECORATE_UNLOCKED')" },
            ],
            checks: &[("rotation_mode", "Eq 'QUATERNION'"), ("rotation_mode", "Eq 'AXIS_ANGLE'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("col", "layout.column()"), ("row", "col.row(align=True)"), ("row.use_property_decorate", "False"), ("rotation_mode", "ob.rotation_mode"), ("col", "layout.column()"), ("row", "col.row(align=True)"), ("sub", "row.column(align=True)"), ("sub.use_property_decorate", "False"), ("col", "layout.column()"), ("row", "col.row(align=True)"), ("sub", "row.column(align=True)"), ("sub.use_property_decorate", "False"), ("col", "layout.column()"), ("row", "col.row(align=True)"), ("row.use_property_decorate", "False"), ("row", "layout.row(align=True)"), ("col", "layout.column()"), ("row", "col.row(align=True)"), ("row.use_property_decorate", "False")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "OBJECT_PT_delta_transform", bases: &["ObjectButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Delta Transform",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "OBJECT_PT_transform", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Delta Transform"), ("bl_parent_id", "OBJECT_PT_transform"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "delta_location", text: "Location", icon: "", args: "(ob, 'delta_location', text='Location')" },
                LayoutNode { kind: "prop", receiver: "col", target: "delta_rotation_quaternion", text: "Rotation", icon: "", args: "(ob, 'delta_rotation_quaternion', text='Rotation')" },
                LayoutNode { kind: "prop", receiver: "col", target: "delta_rotation_euler", text: "Rotation", icon: "", args: "(ob, 'delta_rotation_euler', text='Rotation')" },
                LayoutNode { kind: "prop", receiver: "col", target: "delta_scale", text: "Scale", icon: "", args: "(ob, 'delta_scale', text='Scale')" },
            ],
            checks: &[("rotation_mode", "Eq 'QUATERNION'"), ("rotation_mode", "Eq 'AXIS_ANGLE'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("col", "layout.column()"), ("rotation_mode", "ob.rotation_mode")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "OBJECT_PT_parent_inverse_transform", bases: &["ObjectButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Parent Inverse Transform",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "OBJECT_PT_transform", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Parent Inverse Transform"), ("bl_parent_id", "OBJECT_PT_transform"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("ob", "context.object")],
            returns: &["ob and ob.parent"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.template_matrix", "layout.operator"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.parent_clear", text: "Clear Parent Inverse Transform", icon: "", args: "('object.parent_clear', text='Clear Parent Inverse Transform')" },
                LayoutNode { kind: "set:type", receiver: "props", target: "'CLEAR_INVERSE'", text: "", icon: "", args: "'CLEAR_INVERSE'" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("props", "layout.operator('object.parent_clear', text='Clear Parent Inverse Transform')"), ("props.type", "'CLEAR_INVERSE'")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "OBJECT_PT_relations", bases: &["ObjectButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Relations",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Relations"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.grid_flow", "flow.column", "col.prop", "col.column", "sub.prop", "sub.prop_search", "sub.prop", "col.prop", "sub.prop", "col.prop", "sub.prop", "sub.prop", "col.separator", "flow.column", "col.prop", "col.prop", "col.separator", "flow.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=True, columns=0, even_columns=True, even_rows=False, align=False)" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "parent", text: "", icon: "", args: "(ob, 'parent')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "sub", target: "parent_type", text: "", icon: "", args: "(ob, 'parent_type')" },
                LayoutNode { kind: "prop_search", receiver: "sub", target: "parent_bone", text: "", icon: "", args: "(ob, 'parent_bone', parent.data, 'bones')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "parent_bone_head_tail_factor", text: "Head/Tail", icon: "", args: "(ob, 'parent_bone_head_tail_factor', text='Head/Tail')" },
                LayoutNode { kind: "prop", receiver: "col", target: "parent_vertices", text: "Parent Vertex", icon: "", args: "(ob, 'parent_vertices', text='Parent Vertex', index=0)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_parent_final_indices", text: "", icon: "", args: "(ob, 'use_parent_final_indices')" },
                LayoutNode { kind: "prop", receiver: "col", target: "parent_vertices", text: "Parent Vertices", icon: "", args: "(ob, 'parent_vertices', text='Parent Vertices')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_parent_final_indices", text: "", icon: "", args: "(ob, 'use_parent_final_indices')" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "parent is not None", text: "", icon: "", args: "parent is not None" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_camera_lock_parent", text: "", icon: "", args: "(ob, 'use_camera_lock_parent')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "track_axis", text: "Tracking Axis", icon: "", args: "(ob, 'track_axis', text='Tracking Axis')" },
                LayoutNode { kind: "prop", receiver: "col", target: "up_axis", text: "Up Axis", icon: "", args: "(ob, 'up_axis', text='Up Axis')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "pass_index", text: "", icon: "", args: "(ob, 'pass_index')" },
            ],
            checks: &[("ob.parent_type", "Eq 'BONE'"), ("parent.type", "Eq 'ARMATURE'"), ("ob.parent_type", "Eq 'VERTEX'"), ("ob.parent_type", "Eq 'VERTEX_3'"), ("parent", "IsNot None")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("flow", "layout.grid_flow(row_major=True, columns=0, even_columns=True, even_rows=False, align=False)"), ("ob", "context.object"), ("col", "flow.column()"), ("sub", "col.column()"), ("parent", "ob.parent"), ("sub.active", "parent is not None"), ("col", "flow.column()"), ("col", "flow.column()")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "COLLECTION_MT_context_menu", bases: &["Menu"],
        bl_idname: "", bl_label: "Collection Specials",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Collection Specials")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator", "layout.operator", "layout.separator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "object.collection_objects_select", text: "", icon: "", args: "('object.collection_objects_select')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.instance_offset_from_cursor", text: "", icon: "", args: "('object.instance_offset_from_cursor')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.collection_unlink", text: "", icon: "X", args: "('object.collection_unlink', icon='X')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "OBJECT_PT_collections", bases: &["ObjectButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Collections",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Collections"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.operator", "row.operator", "row.operator", "layout.column", "col.context_pointer_set", "col.box()().row", "col.box", "row.prop", "row.operator", "row.menu", "col.box()().row", "col.box", "row.prop"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "row", target: "object.collection_link", text: "Add to Collection", icon: "", args: "('object.collection_link', text='Add to Collection')" },
                LayoutNode { kind: "operator", receiver: "row", target: "object.collection_add", text: "Add to Collection", icon: "", args: "('object.collection_add', text='Add to Collection')" },
                LayoutNode { kind: "operator", receiver: "row", target: "object.collection_add", text: "", icon: "ADD", args: "('object.collection_add', text='', icon='ADD')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "context_pointer_set", receiver: "col", target: "collection", text: "", icon: "", args: "('collection', collection)" },
                LayoutNode { kind: "row", receiver: "col.box()", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "box", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "row", target: "name", text: "", icon: "icon", args: "(collection, 'name', text='', icon=icon)" },
                LayoutNode { kind: "operator", receiver: "row", target: "object.collection_remove", text: "", icon: "X", args: "('object.collection_remove', text='', icon='X', emboss=False)" },
                LayoutNode { kind: "menu", receiver: "row", target: "COLLECTION_MT_context_menu", text: "", icon: "DOWNARROW_HLT", args: "('COLLECTION_MT_context_menu', icon='DOWNARROW_HLT', text='')" },
                LayoutNode { kind: "row", receiver: "col.box()", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "box", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "row", target: "instance_offset", text: "", icon: "", args: "(collection, 'instance_offset', text='')" },
            ],
            checks: &[("collection.color_tag", "NotEq 'NONE'")], assignments: &[("layout", "self.layout"), ("obj", "context.object"), ("row", "layout.row(align=True)"), ("col", "layout.column(align=True)"), ("row", "col.box().row()"), ("icon", "'OUTLINER_COLLECTION'"), ("icon", "'COLLECTION_' + collection.color_tag"), ("row", "col.box().row()")],
            returns: &[], control_flow: &["for", "if"] },
        ],
    },
    ClassDef {
        name: "OBJECT_PT_display", bases: &["ObjectButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Viewport Display",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Viewport Display"), ("bl_options", "DEFAULT_CLOSED"), ("bl_order", "10")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "layout.column", "sub.prop", "col.prop", "layout.column", "col.row", "row.row", "sub.prop", "sub.row", "sub.prop", "row.prop_decorator"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Show')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_name", text: "Name", icon: "", args: "(obj, 'show_name', text='Name')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_axis", text: "Axes", icon: "", args: "(obj, 'show_axis', text='Axes')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_wire", text: "Wireframe", icon: "", args: "(obj, 'show_wire', text='Wireframe')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_all_edges", text: "All Edges", icon: "", args: "(obj, 'show_all_edges', text='All Edges')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_texture_space", text: "Texture Space", icon: "", args: "(obj, 'show_texture_space', text='Texture Space')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_shadows", text: "Shadow", icon: "", args: "(obj.display, 'show_shadows', text='Shadow')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_in_front", text: "In Front", icon: "", args: "(obj, 'show_in_front', text='In Front')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "obj_type != 'CAMERA'", text: "", icon: "", args: "obj_type != 'CAMERA'" },
                LayoutNode { kind: "prop", receiver: "sub", target: "display_type", text: "Display As", icon: "", args: "(obj, 'display_type', text='Display As')" },
                LayoutNode { kind: "prop", receiver: "col", target: "color", text: "", icon: "", args: "(obj, 'color')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=False, heading='Bounds')" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "col", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "show_bounds", text: "", icon: "", args: "(obj, 'show_bounds', text='')" },
                LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "obj.show_bounds or obj.display_type == 'BOUNDS'", text: "", icon: "", args: "obj.show_bounds or obj.display_type == 'BOUNDS'" },
                LayoutNode { kind: "prop", receiver: "sub", target: "display_bounds_type", text: "", icon: "", args: "(obj, 'display_bounds_type', text='')" },
                LayoutNode { kind: "prop_decorator", receiver: "row", target: "", text: "", icon: "", args: "(obj, 'display_bounds_type')" },
            ],
            checks: &[("obj_type", "In {'EMPTY', 'MESH', 'CURVE', 'SURFACE', 'META', 'FONT', 'VOLUME', 'CURVES', 'POINTCLOUD'}"), ("obj_type", "In {'LATTICE', 'ARMATURE', 'LIGHT_PROBE'}"), ("obj_type", "Eq 'EMPTY'"), ("obj.empty_display_type", "Eq 'IMAGE'"), ("obj.instance_type", "NotEq 'NONE'"), ("obj_type", "Eq 'GREASEPENCIL'"), ("obj_type", "Eq 'MESH'"), ("obj_type", "NotEq 'CAMERA'"), ("obj.display_type", "Eq 'BOUNDS'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("obj", "context.object"), ("obj_type", "obj.type"), ("is_geometry", "obj_type in {'EMPTY', 'MESH', 'CURVE', 'SURFACE', 'META', 'FONT', 'VOLUME', 'CURVES', 'POINTCLOUD'}"), ("has_bounds", "is_geometry or obj_type in {'LATTICE', 'ARMATURE', 'LIGHT_PROBE'}"), ("is_empty_image", "obj_type == 'EMPTY' and obj.empty_display_type == 'IMAGE'"), ("is_dupli", "obj.instance_type != 'NONE'"), ("is_gpencil", "obj_type == 'GREASEPENCIL'"), ("col", "layout.column(heading='Show')"), ("sub", "layout.column()"), ("sub.active", "obj_type != 'CAMERA'"), ("col", "layout.column(align=False, heading='Bounds')"), ("col.use_property_decorate", "False"), ("row", "col.row(align=True)"), ("sub", "row.row(align=True)"), ("sub", "sub.row(align=True)"), ("sub.active", "obj.show_bounds or obj.display_type == 'BOUNDS'")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "OBJECT_PT_instancing", bases: &["ObjectButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Instancing",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Instancing"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("ob.type", "In {'MESH', 'EMPTY', 'FONT'}")], assignments: &[("ob", "context.object")],
            returns: &["ob.type in {'MESH', 'EMPTY', 'FONT'}"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.prop", "layout.prop", "layout.column", "col.prop", "layout.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "row", target: "instance_type", text: "", icon: "", args: "(ob, 'instance_type', expand=True)" },
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "use_instance_vertices_rotation", text: "Align to Vertex Normal", icon: "", args: "(ob, 'use_instance_vertices_rotation', text='Align to Vertex Normal')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "instance_collection", text: "Collection", icon: "", args: "(ob, 'instance_collection', text='Collection')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Show Instancer', align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_instancer_for_viewport", text: "Viewport", icon: "", args: "(ob, 'show_instancer_for_viewport', text='Viewport')" },
                LayoutNode { kind: "prop", receiver: "col", target: "show_instancer_for_render", text: "Render", icon: "", args: "(ob, 'show_instancer_for_render', text='Render')" },
            ],
            checks: &[("ob.instance_type", "Eq 'VERTS'"), ("ob.instance_type", "Eq 'COLLECTION'"), ("ob.instance_type", "NotEq 'NONE'")], assignments: &[("layout", "self.layout"), ("ob", "context.object"), ("row", "layout.row()"), ("layout.use_property_split", "True"), ("col", "layout.column()"), ("col", "layout.column(heading='Show Instancer', align=True)")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "OBJECT_PT_instancing_size", bases: &["ObjectButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Scale by Face Size",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "OBJECT_PT_instancing", bl_options: &[],
        attrs: &[("bl_label", "Scale by Face Size"), ("bl_parent_id", "OBJECT_PT_instancing")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("ob", "IsNot None"), ("ob.instance_type", "Eq 'FACES'")], assignments: &[("ob", "context.object")],
            returns: &["ob is not None and ob.instance_type == 'FACES'"], control_flow: &[] },
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_instance_faces_scale", text: "", icon: "", args: "(ob, 'use_instance_faces_scale', text='')" },
            ],
            checks: &[], assignments: &[("ob", "context.object")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "ob.use_instance_faces_scale", text: "", icon: "", args: "ob.use_instance_faces_scale" },
                LayoutNode { kind: "prop", receiver: "layout", target: "instance_faces_scale", text: "Factor", icon: "", args: "(ob, 'instance_faces_scale', text='Factor')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("ob", "context.object"), ("layout.use_property_split", "True"), ("layout.active", "ob.use_instance_faces_scale")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "OBJECT_PT_lineart", bases: &["ObjectButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Line Art",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Line Art"), ("bl_options", "DEFAULT_CLOSED"), ("bl_order", "10")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("ob.type", "In {'MESH', 'FONT', 'CURVE', 'SURFACE', 'CURVES'}")], assignments: &[("ob", "context.object")],
            returns: &["ob.type in {'MESH', 'FONT', 'CURVE', 'SURFACE', 'CURVES'}"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.row", "row.prop", "row.row", "subrow.prop", "layout.row", "row.prop", "row.row", "subrow.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "usage", text: "", icon: "", args: "(lineart, 'usage')" },
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Override Crease')" },
                LayoutNode { kind: "prop", receiver: "row", target: "use_crease_override", text: "", icon: "", args: "(lineart, 'use_crease_override', text='')" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "subrow", target: "lineart.use_crease_override", text: "", icon: "", args: "lineart.use_crease_override" },
                LayoutNode { kind: "prop", receiver: "subrow", target: "crease_threshold", text: "", icon: "", args: "(lineart, 'crease_threshold', slider=True, text='')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Intersection Priority')" },
                LayoutNode { kind: "prop", receiver: "row", target: "use_intersection_priority_override", text: "", icon: "", args: "(lineart, 'use_intersection_priority_override', text='')" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "subrow", target: "lineart.use_intersection_priority_override", text: "", icon: "", args: "lineart.use_intersection_priority_override" },
                LayoutNode { kind: "prop", receiver: "subrow", target: "intersection_priority", text: "", icon: "", args: "(lineart, 'intersection_priority', text='')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("ob", "context.object"), ("lineart", "ob.lineart"), ("layout.use_property_split", "True"), ("layout.use_property_split", "True"), ("row", "layout.row(heading='Override Crease')"), ("subrow", "row.row()"), ("subrow.active", "lineart.use_crease_override"), ("row", "layout.row(heading='Intersection Priority')"), ("subrow", "row.row()"), ("subrow.active", "lineart.use_intersection_priority_override")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "OBJECT_PT_motion_paths", bases: &["MotionPathButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "object", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_context", "object"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.object"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.draw_settings"],
            layout: &[],
            checks: &[], assignments: &[("ob", "context.object"), ("avs", "ob.animation_visualization"), ("mpath", "ob.motion_path")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "OBJECT_PT_motion_paths_display", bases: &["MotionPathButtonsPanel_display", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "object", bl_category: "",
        bl_parent_id: "OBJECT_PT_motion_paths", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_context", "object"), ("bl_parent_id", "OBJECT_PT_motion_paths"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.object"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.draw_settings"],
            layout: &[],
            checks: &[], assignments: &[("ob", "context.object"), ("avs", "ob.animation_visualization"), ("mpath", "ob.motion_path")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "OBJECT_PT_visibility", bases: &["ObjectButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Visibility",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Visibility"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[],
            returns: &["context.object and context.engine in cls.COMPAT_ENGINES"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "layout.separator", "layout.column", "col.prop", "col.prop", "layout.separator", "layout.column", "col.prop", "col.prop", "col.prop", "layout.separator", "layout.column", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "layout.separator", "layout.column", "col.prop", "col.prop", "col.prop", "layout.column", "col.prop", "layout.separator", "layout.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "hide_select", text: "Selectable", icon: "", args: "(ob, 'hide_select', text='Selectable', toggle=False, invert_checkbox=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "hide_surface_pick", text: "Surface Picking", icon: "", args: "(ob, 'hide_surface_pick', text='Surface Picking', toggle=False, invert_checkbox=True)" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Show In')" },
                LayoutNode { kind: "prop", receiver: "col", target: "hide_viewport", text: "Viewports", icon: "", args: "(ob, 'hide_viewport', text='Viewports', toggle=False, invert_checkbox=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "hide_render", text: "Renders", icon: "", args: "(ob, 'hide_render', text='Renders', toggle=False, invert_checkbox=True)" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Ray Visibility')" },
                LayoutNode { kind: "prop", receiver: "col", target: "visible_camera", text: "Camera", icon: "", args: "(ob, 'visible_camera', text='Camera', toggle=False)" },
                LayoutNode { kind: "prop", receiver: "col", target: "visible_shadow", text: "Shadow", icon: "", args: "(ob, 'visible_shadow', text='Shadow', toggle=False)" },
                LayoutNode { kind: "prop", receiver: "col", target: "visible_raycast", text: "Raycast", icon: "", args: "(ob, 'visible_raycast', text='Raycast', toggle=False)" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Ray Visibility')" },
                LayoutNode { kind: "prop", receiver: "col", target: "visible_camera", text: "Camera", icon: "", args: "(ob, 'visible_camera', text='Camera', toggle=False)" },
                LayoutNode { kind: "prop", receiver: "col", target: "visible_diffuse", text: "Diffuse", icon: "", args: "(ob, 'visible_diffuse', text='Diffuse', toggle=False)" },
                LayoutNode { kind: "prop", receiver: "col", target: "visible_glossy", text: "Glossy", icon: "", args: "(ob, 'visible_glossy', text='Glossy', toggle=False)" },
                LayoutNode { kind: "prop", receiver: "col", target: "visible_transmission", text: "Transmission", icon: "", args: "(ob, 'visible_transmission', text='Transmission', toggle=False)" },
                LayoutNode { kind: "prop", receiver: "col", target: "visible_volume_scatter", text: "Volume Scatter", icon: "", args: "(ob, 'visible_volume_scatter', text='Volume Scatter', toggle=False)" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Light Probes')" },
                LayoutNode { kind: "prop", receiver: "col", target: "hide_probe_volume", text: "Volume", icon: "", args: "(ob, 'hide_probe_volume', text='Volume', toggle=False, invert_checkbox=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "hide_probe_sphere", text: "Sphere", icon: "", args: "(ob, 'hide_probe_sphere', text='Sphere', toggle=False, invert_checkbox=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "hide_probe_plane", text: "Plane", icon: "", args: "(ob, 'hide_probe_plane', text='Plane', toggle=False, invert_checkbox=True)" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Grease Pencil')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_grease_pencil_lights", text: "", icon: "", args: "(ob, 'use_grease_pencil_lights', toggle=False)" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Mask')" },
                LayoutNode { kind: "prop", receiver: "col", target: "is_holdout", text: "", icon: "", args: "(ob, 'is_holdout', toggle=False)" },
            ],
            checks: &[("context.engine", "Eq 'BLENDER_EEVEE'"), ("ob.type", "In {'MESH', 'CURVE', 'SURFACE', 'META', 'FONT', 'CURVES', 'POINTCLOUD', 'VOLUME'}"), ("ob.type", "In {'LIGHT'}"), ("ob.type", "In {'MESH', 'CURVE', 'SURFACE', 'META', 'FONT', 'CURVES', 'POINTCLOUD', 'VOLUME'}"), ("ob.type", "Eq 'GREASEPENCIL'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout", "self.layout"), ("ob", "context.object"), ("col", "layout.column()"), ("col", "layout.column(heading='Show In')"), ("col", "layout.column(heading='Ray Visibility')"), ("col", "layout.column(heading='Ray Visibility')"), ("col", "layout.column(heading='Light Probes')"), ("col", "layout.column(heading='Grease Pencil')"), ("col", "layout.column(heading='Mask')")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "OBJECT_PT_shading", bases: &["ObjectButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Shading",
        bl_space_type: "", bl_region_type: "",
        bl_context: "object", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Shading"), ("bl_context", "object"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["has_geometry_visibility"],
            layout: &[],
            checks: &[("context.engine", "NotIn cls.COMPAT_ENGINES")], assignments: &[],
            returns: &["False", "has_geometry_visibility(context.object)"], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "OBJECT_MT_light_linking_context_menu", bases: &["Menu"],
        bl_idname: "", bl_label: "Light Linking Specials",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Light Linking Specials")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "object.light_linking_receivers_select", text: "", icon: "", args: "('object.light_linking_receivers_select')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "OBJECT_PT_light_linking", bases: &["ObjectButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Light Linking",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "OBJECT_PT_shading", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Light Linking"), ("bl_parent_id", "OBJECT_PT_shading"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.template_ID", "layout.row", "row.column", "col.template_light_linking_collection", "row.column", "col.column", "sub.operator", "sub.operator", "col.column", "sub.menu"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_ID", receiver: "col", target: "light_linking", text: "", icon: "", args: "(light_linking, 'receiver_collection', new='object.light_linking_receiver_collection_new')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_light_linking_collection", receiver: "col", target: "row", text: "", icon: "", args: "(row, light_linking, 'receiver_collection')" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "sub", target: "object.light_linking_receivers_link", text: "", icon: "ADD", args: "('object.light_linking_receivers_link', icon='ADD', text='')" },
                LayoutNode { kind: "set:link_state", receiver: "prop", target: "'INCLUDE'", text: "", icon: "", args: "'INCLUDE'" },
                LayoutNode { kind: "operator", receiver: "sub", target: "object.light_linking_unlink_from_collection", text: "", icon: "REMOVE", args: "('object.light_linking_unlink_from_collection', icon='REMOVE', text='')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "menu", receiver: "sub", target: "OBJECT_MT_light_linking_context_menu", text: "", icon: "DOWNARROW_HLT", args: "('OBJECT_MT_light_linking_context_menu', icon='DOWNARROW_HLT', text='')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("object", "context.object"), ("light_linking", "object.light_linking"), ("col", "layout.column()"), ("row", "layout.row()"), ("col", "row.column()"), ("col", "row.column()"), ("sub", "col.column(align=True)"), ("prop", "sub.operator('object.light_linking_receivers_link', icon='ADD', text='')"), ("prop.link_state", "'INCLUDE'"), ("sub", "col.column()")],
            returns: &[""], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "OBJECT_MT_shadow_linking_context_menu", bases: &["Menu"],
        bl_idname: "", bl_label: "Shadow Linking Specials",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Shadow Linking Specials")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "object.light_linking_blockers_select", text: "", icon: "", args: "('object.light_linking_blockers_select')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "OBJECT_PT_shadow_linking", bases: &["ObjectButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Shadow Linking",
        bl_space_type: "", bl_region_type: "",
        bl_context: "object", bl_category: "",
        bl_parent_id: "OBJECT_PT_shading", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Shadow Linking"), ("bl_parent_id", "OBJECT_PT_shading"), ("bl_context", "object"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.template_ID", "layout.row", "row.column", "col.template_light_linking_collection", "row.column", "col.column", "sub.operator", "sub.operator", "col.column", "sub.menu"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_ID", receiver: "col", target: "light_linking", text: "", icon: "", args: "(light_linking, 'blocker_collection', new='object.light_linking_blocker_collection_new')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_light_linking_collection", receiver: "col", target: "row", text: "", icon: "", args: "(row, light_linking, 'blocker_collection')" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "sub", target: "object.light_linking_blockers_link", text: "", icon: "ADD", args: "('object.light_linking_blockers_link', icon='ADD', text='')" },
                LayoutNode { kind: "set:link_state", receiver: "prop", target: "'INCLUDE'", text: "", icon: "", args: "'INCLUDE'" },
                LayoutNode { kind: "operator", receiver: "sub", target: "object.light_linking_unlink_from_collection", text: "", icon: "REMOVE", args: "('object.light_linking_unlink_from_collection', icon='REMOVE', text='')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "menu", receiver: "sub", target: "OBJECT_MT_shadow_linking_context_menu", text: "", icon: "DOWNARROW_HLT", args: "('OBJECT_MT_shadow_linking_context_menu', icon='DOWNARROW_HLT', text='')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("object", "context.object"), ("light_linking", "object.light_linking"), ("col", "layout.column()"), ("row", "layout.row()"), ("col", "row.column()"), ("col", "row.column()"), ("sub", "col.column(align=True)"), ("prop", "sub.operator('object.light_linking_blockers_link', icon='ADD', text='')"), ("prop.link_state", "'INCLUDE'"), ("sub", "col.column()")],
            returns: &[""], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "OBJECT_PT_shadow_terminator", bases: &["ObjectButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Shadow Terminator",
        bl_space_type: "", bl_region_type: "",
        bl_context: "object", bl_category: "",
        bl_parent_id: "OBJECT_PT_shading", bl_options: &[],
        attrs: &[("bl_label", "Shadow Terminator"), ("bl_parent_id", "OBJECT_PT_shading"), ("bl_context", "object"), ("COMPAT_ENGINES", "BLENDER_EEVEE, CYCLES")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.engine", "In cls.COMPAT_ENGINES"), ("context.object.type", "NotEq 'LIGHT'")], assignments: &[],
            returns: &["context.object and context.engine in cls.COMPAT_ENGINES and (context.object.type != 'LIGHT')"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.grid_flow", "flow.prop", "flow.prop", "flow.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)" },
                LayoutNode { kind: "prop", receiver: "flow", target: "shadow_terminator_normal_offset", text: "Normal Offset", icon: "", args: "(ob, 'shadow_terminator_normal_offset', text='Normal Offset')" },
                LayoutNode { kind: "prop", receiver: "flow", target: "shadow_terminator_geometry_offset", text: "Geometry Offset", icon: "", args: "(ob, 'shadow_terminator_geometry_offset', text='Geometry Offset')" },
                LayoutNode { kind: "prop", receiver: "flow", target: "shadow_terminator_shading_offset", text: "Shading Offset", icon: "", args: "(ob, 'shadow_terminator_shading_offset', text='Shading Offset')" },
            ],
            checks: &[("context.engine", "Eq 'BLENDER_EEVEE'"), ("context.engine", "NotEq 'BLENDER_EEVEE'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("flow", "layout.grid_flow(row_major=False, columns=0, even_columns=True, even_rows=False, align=True)"), ("ob", "context.object")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "OBJECT_PT_animation", bases: &["ObjectButtonsPanel", "PropertiesAnimationMixin", "PropertyPanel", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("_animated_id_context_property", "object")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "OBJECT_PT_custom_props", bases: &["ObjectButtonsPanel", "PropertyPanel", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_WORKBENCH"), ("_context_path", "object"), ("_property_type", "bpy.types.Object")],
        properties: &[],
        methods: &[],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "has_geometry_visibility", args: &["ob"], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[("ob.type", "In {'MESH', 'CURVE', 'SURFACE', 'FONT', 'META', 'LIGHT', 'VOLUME', 'POINTCLOUD', 'CURVES'}"), ("ob.instance_type", "Eq 'COLLECTION'")], assignments: &[],
        returns: &["ob and (ob.type in {'MESH', 'CURVE', 'SURFACE', 'FONT', 'META', 'LIGHT', 'VOLUME', 'POINTCLOUD', 'CURVES'} or (ob.instance_type == 'COLLECTION' and ob.instance_collection))"], control_flow: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["OBJECT_PT_context_object", "OBJECT_PT_transform", "OBJECT_PT_delta_transform", "OBJECT_PT_parent_inverse_transform", "OBJECT_PT_relations", "COLLECTION_MT_context_menu", "OBJECT_PT_collections", "OBJECT_PT_instancing", "OBJECT_PT_instancing_size", "OBJECT_PT_motion_paths", "OBJECT_PT_motion_paths_display", "OBJECT_PT_display", "OBJECT_PT_shading", "OBJECT_MT_light_linking_context_menu", "OBJECT_PT_light_linking", "OBJECT_MT_shadow_linking_context_menu", "OBJECT_PT_shadow_linking", "OBJECT_PT_shadow_terminator", "OBJECT_PT_visibility", "OBJECT_PT_lineart", "OBJECT_PT_animation", "OBJECT_PT_custom_props", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(OBJECT_PT_context_object, OBJECT_PT_transform, OBJECT_PT_delta_transform, OBJECT_PT_parent_inverse_transform, OBJECT_PT_relations, COLLECTION_MT_context_menu, OBJECT_PT_collections, OBJECT_PT_instancing, OBJECT_PT_instancing_size, OBJECT_PT_motion_paths, OBJECT_PT_motion_paths_display, OBJECT_PT_display, OBJECT_PT_shading, OBJECT_MT_light_linking_context_menu, OBJECT_PT_light_linking, OBJECT_MT_shadow_linking_context_menu, OBJECT_PT_shadow_linking, OBJECT_PT_shadow_terminator, OBJECT_PT_visibility, OBJECT_PT_lineart, OBJECT_PT_animation, OBJECT_PT_custom_props)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 23); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 1); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "ObjectButtonsPanel"); assert!(class_by_name("ObjectButtonsPanel").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_object.py"); assert_eq!(ORIGINAL_LINES, 674); }
}
