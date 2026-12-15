//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_data_bone.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_data_bone.py";
pub const ORIGINAL_LINES: u32 = 626;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Panel", "rna_prop_ui", "bpy.app.translations: contexts as i18n_contexts"];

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
        name: "BoneButtonsPanel", bases: &[], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "bone", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "'PROPERTIES'"), ("bl_region_type", "'WINDOW'"), ("bl_context", "'bone'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.bone or context.edit_bone"], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "BONE_PT_context_bone", bases: &["BoneButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["HIDE_HEADER"],
        attrs: &[("bl_label", "''"), ("bl_options", "{'HIDE_HEADER'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.label", "row.prop"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "BONE_DATA", args: "(text='', icon='BONE_DATA')" },
                LayoutNode { kind: "prop", receiver: "row", target: "name", text: "", icon: "", args: "(bone, 'name', text='')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("bone", "context.bone"), ("bone", "context.edit_bone"), ("row", "layout.row()")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "BONE_PT_transform", bases: &["BoneButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Transform",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Transform'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("ob.mode", "Eq 'POSE'")], assignments: &[("ob", "context.object")],
            returns: &["True", "ob and ob.mode == 'POSE' and context.bone"], control_flow: &["if"], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.row", "row.prop", "row.prop", "layout.column", "col.row", "row.prop", "row.column", "sub.prop", "sub.prop", "layout.column", "col.row", "row.prop", "row.column", "sub.prop", "sub.prop", "layout.column", "col.row", "row.prop", "row.prop", "layout.row", "row.prop", "row.menu", "layout.column", "col.row", "row.prop", "row.prop", "layout.column", "col.prop", "col.prop", "layout.column", "col.prop", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "col", target: "not (bone.parent and bone.use_connect)", text: "", icon: "", args: "not (bone.parent and bone.use_connect)" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "location", text: "", icon: "", args: "(pchan, 'location')" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "row", target: "lock_location", text: "", icon: "DECORATE_UNLOCKED", args: "(pchan, 'lock_location', text='', emboss=False, icon='DECORATE_UNLOCKED')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "rotation_quaternion", text: "Rotation", icon: "", args: "(pchan, 'rotation_quaternion', text='Rotation')" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "sub", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "sub", target: "lock_rotation_w", text: "", icon: "DECORATE_UNLOCKED", args: "(pchan, 'lock_rotation_w', text='', emboss=False, icon='DECORATE_UNLOCKED')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "lock_rotation", text: "", icon: "DECORATE_UNLOCKED", args: "(pchan, 'lock_rotation', text='', emboss=False, icon='DECORATE_UNLOCKED')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "rotation_axis_angle", text: "Rotation", icon: "", args: "(pchan, 'rotation_axis_angle', text='Rotation')" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "sub", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "sub", target: "lock_rotation_w", text: "", icon: "DECORATE_UNLOCKED", args: "(pchan, 'lock_rotation_w', text='', emboss=False, icon='DECORATE_UNLOCKED')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "lock_rotation", text: "", icon: "DECORATE_UNLOCKED", args: "(pchan, 'lock_rotation', text='', emboss=False, icon='DECORATE_UNLOCKED')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "rotation_euler", text: "Rotation", icon: "", args: "(pchan, 'rotation_euler', text='Rotation')" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "row", target: "lock_rotation", text: "", icon: "DECORATE_UNLOCKED", args: "(pchan, 'lock_rotation', text='', emboss=False, icon='DECORATE_UNLOCKED')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "rotation_mode", text: "Mode", icon: "", args: "(pchan, 'rotation_mode', text='Mode')" },
                LayoutNode { kind: "menu", receiver: "row", target: "ANIM_MT_rotation_mode_convert", text: "", icon: "DOWNARROW_HLT", args: "('ANIM_MT_rotation_mode_convert', text='', icon='DOWNARROW_HLT')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "scale", text: "", icon: "", args: "(pchan, 'scale')" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "row", target: "lock_scale", text: "", icon: "DECORATE_UNLOCKED", args: "(pchan, 'lock_scale', text='', emboss=False, icon='DECORATE_UNLOCKED')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "head", text: "", icon: "", args: "(bone, 'head')" },
                LayoutNode { kind: "prop", receiver: "col", target: "tail", text: "", icon: "", args: "(bone, 'tail')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "roll", text: "", icon: "", args: "(bone, 'roll')" },
                LayoutNode { kind: "prop", receiver: "col", target: "length", text: "", icon: "", args: "(bone, 'length')" },
                LayoutNode { kind: "prop", receiver: "col", target: "lock", text: "", icon: "", args: "(bone, 'lock')" },
            ],
            checks: &[("rotation_mode", "Eq 'QUATERNION'"), ("rotation_mode", "Eq 'AXIS_ANGLE'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("bone", "context.bone"), ("col", "layout.column()"), ("pchan", "ob.pose.bones[bone.name]"), ("col.active", "not (bone.parent and bone.use_connect)"), ("row", "col.row(align=True)"), ("row.use_property_decorate", "False"), ("rotation_mode", "pchan.rotation_mode"), ("col", "layout.column()"), ("row", "col.row(align=True)"), ("sub", "row.column(align=True)"), ("sub.use_property_decorate", "False"), ("col", "layout.column()"), ("row", "col.row(align=True)"), ("sub", "row.column(align=True)"), ("sub.use_property_decorate", "False"), ("col", "layout.column()"), ("row", "col.row(align=True)"), ("row.use_property_decorate", "False"), ("row", "layout.row(align=True)"), ("col", "layout.column()"), ("row", "col.row(align=True)"), ("row.use_property_decorate", "False"), ("bone", "context.edit_bone"), ("col", "layout.column()"), ("col", "layout.column()")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "BONE_PT_curved", bases: &["BoneButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Bendy Bones",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Bendy Bones'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.column", "col.prop", "col.prop", "layout.column", "topcol.prop", "topcol.column", "col.prop", "col.prop", "topcol.column", "col.prop", "col.prop", "topcol.column", "col.prop", "col.prop", "col.prop", "topcol.column", "col.prop", "topcol.column", "col.prop", "topcol.column", "col.prop", "col.prop", "col.prop", "topcol.column", "col.prop", "col.column", "col2.prop_search", "col.row", "row.split", "split.label", "split.split", "split2.row", "row2.prop", "row2.prop", "row2.prop", "split2.prop", "row.label", "topcol.column", "col.prop", "col.column", "col2.prop_search", "col.row", "row.split", "split.label", "split.split", "split2.row", "row2.prop", "row2.prop", "row2.prop", "split2.prop", "row.label"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "bbone_segments", text: "Segments", icon: "", args: "(bone, 'bbone_segments', text='Segments')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "bbone_x", text: "Display Size X", icon: "", args: "(bone, 'bbone_x', text='Display Size X')" },
                LayoutNode { kind: "prop", receiver: "col", target: "bbone_z", text: "Z", icon: "", args: "(bone, 'bbone_z', text='Z')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "topcol", target: "bone.bbone_segments > 1", text: "", icon: "", args: "bone.bbone_segments > 1" },
                LayoutNode { kind: "prop", receiver: "topcol", target: "bbone_mapping_mode", text: "Vertex Mapping", icon: "", args: "(bone, 'bbone_mapping_mode', text='Vertex Mapping')" },
                LayoutNode { kind: "column", receiver: "topcol", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "bbone_curveinx", text: "Curve In X", icon: "", args: "(bbone, 'bbone_curveinx', text='Curve In X')" },
                LayoutNode { kind: "prop", receiver: "col", target: "bbone_curveinz", text: "Z", icon: "", args: "(bbone, 'bbone_curveinz', text='Z')" },
                LayoutNode { kind: "column", receiver: "topcol", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "bbone_curveoutx", text: "Curve Out X", icon: "", args: "(bbone, 'bbone_curveoutx', text='Curve Out X')" },
                LayoutNode { kind: "prop", receiver: "col", target: "bbone_curveoutz", text: "Z", icon: "", args: "(bbone, 'bbone_curveoutz', text='Z')" },
                LayoutNode { kind: "column", receiver: "topcol", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "bbone_rollin", text: "Roll In", icon: "", args: "(bbone, 'bbone_rollin', text='Roll In')" },
                LayoutNode { kind: "prop", receiver: "col", target: "bbone_rollout", text: "Out", icon: "", args: "(bbone, 'bbone_rollout', text='Out', text_ctxt=i18n_contexts.id_armature)" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_endroll_as_inroll", text: "", icon: "", args: "(bone, 'use_endroll_as_inroll')" },
                LayoutNode { kind: "column", receiver: "topcol", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "bbone_scalein", text: "Scale In", icon: "", args: "(bbone, 'bbone_scalein', text='Scale In')" },
                LayoutNode { kind: "column", receiver: "topcol", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "bbone_scaleout", text: "Scale Out", icon: "", args: "(bbone, 'bbone_scaleout', text='Scale Out')" },
                LayoutNode { kind: "column", receiver: "topcol", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "bbone_easein", text: "Ease In", icon: "", args: "(bbone, 'bbone_easein', text='Ease In', text_ctxt=i18n_contexts.id_armature)" },
                LayoutNode { kind: "prop", receiver: "col", target: "bbone_easeout", text: "Out", icon: "", args: "(bbone, 'bbone_easeout', text='Out', text_ctxt=i18n_contexts.id_armature)" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_scale_easing", text: "", icon: "", args: "(bone, 'use_scale_easing')" },
                LayoutNode { kind: "column", receiver: "topcol", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "bbone_handle_type_start", text: "Start Handle", icon: "", args: "(bone, 'bbone_handle_type_start', text='Start Handle')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "col2", target: "bone.bbone_handle_type_start != 'AUTO'", text: "", icon: "", args: "bone.bbone_handle_type_start != 'AUTO'" },
                LayoutNode { kind: "prop_search", receiver: "col2", target: "", text: "Custom", icon: "", args: "(bone, 'bbone_custom_handle_start', arm, bone_list, text='Custom')" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:use_property_split", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "split", receiver: "row", target: "", text: "", icon: "", args: "(factor=row.property_split_factor)" },
                LayoutNode { kind: "set:alignment", receiver: "split", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
                LayoutNode { kind: "label", receiver: "split", target: "", text: "Scale", icon: "", args: "(text='Scale')" },
                LayoutNode { kind: "split", receiver: "split", target: "", text: "", icon: "", args: "(factor=0.7)" },
                LayoutNode { kind: "row", receiver: "split2", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row2", target: "bbone_handle_use_scale_start", text: "X", icon: "", args: "(bone, 'bbone_handle_use_scale_start', index=0, text='X', toggle=True)" },
                LayoutNode { kind: "prop", receiver: "row2", target: "bbone_handle_use_scale_start", text: "Y", icon: "", args: "(bone, 'bbone_handle_use_scale_start', index=1, text='Y', toggle=True)" },
                LayoutNode { kind: "prop", receiver: "row2", target: "bbone_handle_use_scale_start", text: "Z", icon: "", args: "(bone, 'bbone_handle_use_scale_start', index=2, text='Z', toggle=True)" },
                LayoutNode { kind: "prop", receiver: "split2", target: "bbone_handle_use_ease_start", text: "Ease", icon: "", args: "(bone, 'bbone_handle_use_ease_start', text='Ease', text_ctxt=i18n_contexts.id_armature, toggle=True)" },
                LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "BLANK1", args: "(icon='BLANK1')" },
                LayoutNode { kind: "column", receiver: "topcol", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "bbone_handle_type_end", text: "End Handle", icon: "", args: "(bone, 'bbone_handle_type_end', text='End Handle')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "col2", target: "bone.bbone_handle_type_end != 'AUTO'", text: "", icon: "", args: "bone.bbone_handle_type_end != 'AUTO'" },
                LayoutNode { kind: "prop_search", receiver: "col2", target: "", text: "Custom", icon: "", args: "(bone, 'bbone_custom_handle_end', arm, bone_list, text='Custom')" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:use_property_split", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "split", receiver: "row", target: "", text: "", icon: "", args: "(factor=row.property_split_factor)" },
                LayoutNode { kind: "set:alignment", receiver: "split", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
                LayoutNode { kind: "label", receiver: "split", target: "", text: "Scale", icon: "", args: "(text='Scale')" },
                LayoutNode { kind: "split", receiver: "split", target: "", text: "", icon: "", args: "(factor=0.7)" },
                LayoutNode { kind: "row", receiver: "split2", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row2", target: "bbone_handle_use_scale_end", text: "X", icon: "", args: "(bone, 'bbone_handle_use_scale_end', index=0, text='X', toggle=True)" },
                LayoutNode { kind: "prop", receiver: "row2", target: "bbone_handle_use_scale_end", text: "Y", icon: "", args: "(bone, 'bbone_handle_use_scale_end', index=1, text='Y', toggle=True)" },
                LayoutNode { kind: "prop", receiver: "row2", target: "bbone_handle_use_scale_end", text: "Z", icon: "", args: "(bone, 'bbone_handle_use_scale_end', index=2, text='Z', toggle=True)" },
                LayoutNode { kind: "prop", receiver: "split2", target: "bbone_handle_use_ease_end", text: "Ease", icon: "", args: "(bone, 'bbone_handle_use_ease_end', text='Ease', text_ctxt=i18n_contexts.id_armature, toggle=True)" },
                LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "BLANK1", args: "(icon='BLANK1')" },
            ],
            checks: &[("bone", "Is None"), ("bone.bbone_segments", "Gt 1"), ("bone.bbone_handle_type_start", "NotEq 'AUTO'"), ("bone.bbone_handle_type_end", "NotEq 'AUTO'")], assignments: &[("ob", "context.object"), ("bone", "context.bone"), ("arm", "context.armature"), ("bone_list", "'bones'"), ("bbone", "ob.pose.bones[bone.name]"), ("bone", "context.edit_bone"), ("bbone", "bone"), ("bone_list", "'edit_bones'"), ("bbone", "bone"), ("layout", "self.layout"), ("layout.use_property_split", "True"), ("col", "layout.column(align=True)"), ("topcol", "layout.column()"), ("topcol.active", "bone.bbone_segments > 1"), ("col", "topcol.column(align=True)"), ("col", "topcol.column(align=True)"), ("col", "topcol.column(align=True)"), ("col", "topcol.column(align=True)"), ("col", "topcol.column(align=True)"), ("col", "topcol.column(align=True)"), ("col", "topcol.column(align=True)"), ("col2", "col.column(align=True)"), ("col2.active", "bone.bbone_handle_type_start != 'AUTO'"), ("row", "col.row(align=True)"), ("row.use_property_split", "False"), ("split", "row.split(factor=row.property_split_factor)"), ("split.alignment", "'RIGHT'"), ("split2", "split.split(factor=0.7)"), ("row2", "split2.row(align=True)"), ("col", "topcol.column(align=True)"), ("col2", "col.column(align=True)"), ("col2.active", "bone.bbone_handle_type_end != 'AUTO'"), ("row", "col.row(align=True)"), ("row.use_property_split", "False"), ("split", "row.split(factor=row.property_split_factor)"), ("split.alignment", "'RIGHT'"), ("split2", "split.split(factor=0.7)"), ("row2", "split2.row(align=True)")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "BONE_PT_relations", bases: &["BoneButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Relations",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_options", "{'DEFAULT_CLOSED'}"), ("bl_label", "'Relations'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop_search", "col.prop", "col.column", "sub.prop", "col.column", "sub.prop", "col.column", "sub.prop", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "parent", text: "", icon: "", args: "(bone, 'parent')" },
                LayoutNode { kind: "prop_search", receiver: "col", target: "", text: "", icon: "", args: "(bone, 'parent', arm, 'edit_bones')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_relative_parent", text: "", icon: "", args: "(bone, 'use_relative_parent')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "bone.parent is not None", text: "", icon: "", args: "bone.parent is not None" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_connect", text: "", icon: "", args: "(bone, 'use_connect')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "not bone.parent or not bone.use_connect", text: "", icon: "", args: "not bone.parent or not bone.use_connect" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_local_location", text: "", icon: "", args: "(bone, 'use_local_location')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "bone.parent is not None", text: "", icon: "", args: "bone.parent is not None" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_inherit_rotation", text: "", icon: "", args: "(bone, 'use_inherit_rotation')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "inherit_scale", text: "", icon: "", args: "(bone, 'inherit_scale')" },
            ],
            checks: &[("bone", "Is None"), ("bone.parent", "IsNot None"), ("bone.parent", "IsNot None")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("bone", "context.bone"), ("arm", "context.armature"), ("pchan", "None"), ("pchan", "ob.pose.bones[bone.name]"), ("bone", "context.edit_bone"), ("col", "layout.column()"), ("sub", "col.column()"), ("sub.active", "bone.parent is not None"), ("sub", "col.column()"), ("sub.active", "not bone.parent or not bone.use_connect"), ("sub", "col.column()"), ("sub.active", "bone.parent is not None")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "BONE_PT_collections", bases: &["BoneButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Bone Collections",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "BONE_PT_relations", bl_options: &[],
        attrs: &[("bl_label", "'Bone Collections'"), ("bl_parent_id", "'BONE_PT_relations'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.bone or context.edit_bone"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "sub.label", "sub.label", "layout.label", "layout.box", "box.column", "sub.row", "bcoll_row.row", "row.label", "row.row", "sub_visible.prop", "row.prop", "bcoll_row.operator"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "label", receiver: "sub", target: "", text: "Cannot figure out which object this bone belongs to.", icon: "", args: "(text='Cannot figure out which object this bone belongs to.')" },
                LayoutNode { kind: "label", receiver: "sub", target: "", text: "Please file a bug report.", icon: "", args: "(text='Please file a bug report.')" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "label", receiver: "layout", target: "", text: "Not assigned to any bone collection.", icon: "", args: "(text='Not assigned to any bone collection.')" },
                LayoutNode { kind: "box", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "box", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:emboss", receiver: "bcoll_row", target: "'NONE'", text: "", icon: "", args: "'NONE'" },
                LayoutNode { kind: "row", receiver: "bcoll_row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "label", receiver: "row", target: "", text: "bcoll.name", icon: "", args: "(text=bcoll.name)" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub_visible", target: "not is_solo_active and bcoll.is_visible_ancestors", text: "", icon: "", args: "not is_solo_active and bcoll.is_visible_ancestors" },
                LayoutNode { kind: "prop", receiver: "sub_visible", target: "is_visible", text: "", icon: "'HIDE_OFF' if bcoll.is_visible else 'HIDE_ON'", args: "(bcoll, 'is_visible', text='', icon='HIDE_OFF' if bcoll.is_visible else 'HIDE_ON')" },
                LayoutNode { kind: "prop", receiver: "row", target: "is_solo", text: "", icon: "'SOLO_ON' if bcoll.is_solo else 'SOLO_OFF'", args: "(bcoll, 'is_solo', text='', icon='SOLO_ON' if bcoll.is_solo else 'SOLO_OFF')" },
                LayoutNode { kind: "operator", receiver: "bcoll_row", target: "armature.collection_unassign_named", text: "", icon: "X", args: "('armature.collection_unassign_named', text='', icon='X')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "False"), ("bone", "context.bone or context.edit_bone"), ("object", "context.pose_object or context.edit_object or context.object"), ("layout.active", "False"), ("sub", "layout.column(align=True)"), ("armature", "object.data"), ("is_solo_active", "armature.collections.is_solo_active"), ("layout.active", "False"), ("box", "layout.box()"), ("sub", "box.column(align=True)"), ("for bcoll", "bone.collections"), ("bcoll_row", "sub.row()"), ("bcoll_row.emboss", "'NONE'"), ("row", "bcoll_row.row(align=True)"), ("sub_visible", "row.row(align=True)"), ("sub_visible.active", "not is_solo_active and bcoll.is_visible_ancestors"), ("props", "bcoll_row.operator('armature.collection_unassign_named', text='', icon='X')"), ("props.name", "bcoll.name"), ("props.bone_name", "bone.name")],
            returns: &["", ""], control_flow: &["if", "for"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "BONE_PT_display", bases: &["BoneButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Viewport Display",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Viewport Display'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.bone or context.edit_bone"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.draw_edit_bone", "self.draw_bone"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
            ],
            checks: &[("context.bone", "Is None")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        MethodDef { name: "draw_bone", args: &["self", "context", "layout"], decorators: &[],
            calls: &["layout.column", "col.column", "col.prop", "hide_select_sub.prop", "col.prop", "layout.row", "row.prop", "row.operator", "self.draw_bone_color_ui", "layout.row", "row.prop", "row.operator", "self.draw_bone_color_ui"],
            layout: &[
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "hide", text: "Hide", icon: "", args: "(pose_bone, 'hide', text='Hide', toggle=False)" },
                LayoutNode { kind: "set:active", receiver: "hide_select_sub", target: "not pose_bone.hide", text: "", icon: "", args: "not pose_bone.hide" },
                LayoutNode { kind: "prop", receiver: "hide_select_sub", target: "hide_select", text: "", icon: "", args: "(bone, 'hide_select', invert_checkbox=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "display_type", text: "Display As", icon: "", args: "(bone, 'display_type', text='Display As')" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "palette", text: "Bone Color", icon: "", args: "(bone.color, 'palette', text='Bone Color')" },
                LayoutNode { kind: "operator", receiver: "row", target: "armature.copy_bone_color_to_selected", text: "", icon: "UV_SYNC_SELECT", args: "('armature.copy_bone_color_to_selected', text='', icon='UV_SYNC_SELECT')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "palette", text: "Pose Bone Color", icon: "", args: "(pose_bone.color, 'palette', text='Pose Bone Color')" },
                LayoutNode { kind: "operator", receiver: "row", target: "armature.copy_bone_color_to_selected", text: "", icon: "UV_SYNC_SELECT", args: "('armature.copy_bone_color_to_selected', text='', icon='UV_SYNC_SELECT')" },
            ],
            checks: &[], assignments: &[("bone", "context.bone"), ("col", "layout.column()"), ("ob", "context.object"), ("pose_bone", "ob and ob.pose.bones[bone.name]"), ("hide_select_sub", "col.column()"), ("hide_select_sub.active", "not pose_bone.hide"), ("layout.use_property_decorate", "False"), ("row", "layout.row(align=True)"), ("props", "row.operator('armature.copy_bone_color_to_selected', text='', icon='UV_SYNC_SELECT')"), ("props.bone_type", "'EDIT'"), ("row", "layout.row(align=True)"), ("props", "row.operator('armature.copy_bone_color_to_selected', text='', icon='UV_SYNC_SELECT')"), ("props.bone_type", "'POSE'")],
            returns: &[""], control_flow: &["if"], nested_functions: &[] },
        MethodDef { name: "draw_edit_bone", args: &["self", "context", "layout"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.column", "hide_select_sub.prop", "col.prop", "layout.prop", "self.draw_bone_color_ui"],
            layout: &[
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "hide", text: "Hide", icon: "", args: "(bone, 'hide', text='Hide', toggle=False)" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "hide_select_sub", target: "not bone.hide", text: "", icon: "", args: "not bone.hide" },
                LayoutNode { kind: "prop", receiver: "hide_select_sub", target: "hide_select", text: "", icon: "", args: "(bone, 'hide_select', invert_checkbox=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "display_type", text: "Display As", icon: "", args: "(bone, 'display_type', text='Display As')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "palette", text: "Bone Color", icon: "", args: "(bone.color, 'palette', text='Bone Color')" },
            ],
            checks: &[("bone", "Is None")], assignments: &[("bone", "context.edit_bone"), ("col", "layout.column()"), ("hide_select_sub", "col.column()"), ("hide_select_sub.active", "not bone.hide")],
            returns: &[""], control_flow: &["if"], nested_functions: &[] },
        MethodDef { name: "draw_bone_color_ui", args: &["self", "layout", "bone_color"], decorators: &[],
            calls: &["layout.split", "split.column", "col.row", "row.label", "split.column", "col.row", "row.prop", "row.prop", "row.prop"],
            layout: &[
                LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "", args: "(factor=layout.property_split_factor)" },
                LayoutNode { kind: "column", receiver: "split", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:alignment", receiver: "row", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
                LayoutNode { kind: "label", receiver: "row", target: "", text: "Custom Colors", icon: "", args: "(text='Custom Colors')" },
                LayoutNode { kind: "column", receiver: "split", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:use_property_split", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "row", target: "normal", text: "", icon: "", args: "(bone_color.custom, 'normal', text='')" },
                LayoutNode { kind: "prop", receiver: "row", target: "select", text: "", icon: "", args: "(bone_color.custom, 'select', text='')" },
                LayoutNode { kind: "prop", receiver: "row", target: "active", text: "", icon: "", args: "(bone_color.custom, 'active', text='')" },
            ],
            checks: &[], assignments: &[("split", "layout.split(factor=layout.property_split_factor)"), ("col", "split.column()"), ("row", "col.row()"), ("row.alignment", "'RIGHT'"), ("col", "split.column(align=True)"), ("row", "col.row(align=True)"), ("row.use_property_split", "False")],
            returns: &[""], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "BONE_PT_display_custom_shape", bases: &["BoneButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Custom Shape",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "BONE_PT_display", bl_options: &[],
        attrs: &[("bl_label", "'Custom Shape'"), ("bl_parent_id", "'BONE_PT_display'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.bone"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.column", "bool", "sub.separator", "sub.prop", "sub.prop", "sub.prop", "sub.prop_search", "sub.column", "bool", "subsub.prop", "subsub.column", "subsubsub.prop", "sub.prop", "sub.separator", "sub.prop", "sub.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "custom_shape", text: "", icon: "", args: "(pchan, 'custom_shape')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "bool(pchan and pchan.custom_shape)", text: "", icon: "", args: "bool(pchan and pchan.custom_shape)" },
                LayoutNode { kind: "separator", receiver: "sub", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "sub", target: "custom_shape_translation", text: "Translation", icon: "", args: "(pchan, 'custom_shape_translation', text='Translation')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "custom_shape_rotation_euler", text: "Rotation", icon: "", args: "(pchan, 'custom_shape_rotation_euler', text='Rotation')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "custom_shape_scale_xyz", text: "Scale", icon: "", args: "(pchan, 'custom_shape_scale_xyz', text='Scale')" },
                LayoutNode { kind: "prop_search", receiver: "sub", target: "", text: "Override Transform", icon: "", args: "(pchan, 'custom_shape_transform', ob.pose, 'bones', text='Override Transform')" },
                LayoutNode { kind: "column", receiver: "sub", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "subsub", target: "bool(pchan and pchan.custom_shape and pchan.custom_shape_transform)", text: "", icon: "", args: "bool(pchan and pchan.custom_shape and pchan.custom_shape_transform)" },
                LayoutNode { kind: "prop", receiver: "subsub", target: "use_transform_at_custom_shape", text: "", icon: "", args: "(pchan, 'use_transform_at_custom_shape')" },
                LayoutNode { kind: "column", receiver: "subsub", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "subsubsub", target: "subsub.active and pchan.use_transform_at_custom_shape", text: "", icon: "", args: "subsub.active and pchan.use_transform_at_custom_shape" },
                LayoutNode { kind: "prop", receiver: "subsubsub", target: "use_transform_around_custom_shape", text: "", icon: "", args: "(pchan, 'use_transform_around_custom_shape')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_custom_shape_bone_size", text: "", icon: "", args: "(pchan, 'use_custom_shape_bone_size')" },
                LayoutNode { kind: "separator", receiver: "sub", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "sub", target: "show_wire", text: "Wireframe", icon: "", args: "(bone, 'show_wire', text='Wireframe')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "custom_shape_wire_width", text: "", icon: "", args: "(pchan, 'custom_shape_wire_width')" },
            ],
            checks: &[("bone", "Is None")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("bone", "context.bone"), ("pchan", "None"), ("pchan", "ob.pose.bones[bone.name]"), ("bone", "context.edit_bone"), ("col", "layout.column()"), ("sub", "col.column()"), ("sub.active", "bool(pchan and pchan.custom_shape)"), ("subsub", "sub.column()"), ("subsub.active", "bool(pchan and pchan.custom_shape and pchan.custom_shape_transform)"), ("subsubsub", "subsub.column()"), ("subsubsub.active", "subsub.active and pchan.use_transform_at_custom_shape")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "BONE_PT_inverse_kinematics", bases: &["BoneButtonsPanel", "Panel"], decorators: &[],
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
            checks: &[("ob.mode", "Eq 'POSE'")], assignments: &[("ob", "context.object")],
            returns: &["ob and ob.mode == 'POSE' and context.bone"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "layout.separator", "layout.column", "col.prop", "col.prop", "col.prop", "layout.column", "col.column", "sub.prop", "col.column", "sub.prop", "col.column", "sub.prop", "layout.column", "col.column", "sub.prop", "col.column", "sub.prop", "sub.prop", "col.separator", "col.column", "sub.prop", "col.column", "sub.prop", "sub.prop", "col.separator", "col.column", "sub.prop", "col.column", "sub.prop", "sub.prop", "col.separator", "layout.column", "col.prop", "layout.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "ik_stretch", text: "", icon: "", args: "(pchan, 'ik_stretch', slider=True)" },
                LayoutNode { kind: "set:active", receiver: "col", target: "active", text: "", icon: "", args: "active" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "lock_ik_x", text: "Lock IK X", icon: "", args: "(pchan, 'lock_ik_x', text='Lock IK X')" },
                LayoutNode { kind: "prop", receiver: "col", target: "lock_ik_y", text: "Y", icon: "", args: "(pchan, 'lock_ik_y', text='Y')" },
                LayoutNode { kind: "prop", receiver: "col", target: "lock_ik_z", text: "Z", icon: "", args: "(pchan, 'lock_ik_z', text='Z')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "pchan.lock_ik_x is False and active", text: "", icon: "", args: "pchan.lock_ik_x is False and active" },
                LayoutNode { kind: "prop", receiver: "sub", target: "ik_stiffness_x", text: "Stiffness X", icon: "", args: "(pchan, 'ik_stiffness_x', text='Stiffness X', slider=True)" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "pchan.lock_ik_y is False and active", text: "", icon: "", args: "pchan.lock_ik_y is False and active" },
                LayoutNode { kind: "prop", receiver: "sub", target: "ik_stiffness_y", text: "Y", icon: "", args: "(pchan, 'ik_stiffness_y', text='Y', slider=True)" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "pchan.lock_ik_z is False and active", text: "", icon: "", args: "pchan.lock_ik_z is False and active" },
                LayoutNode { kind: "prop", receiver: "sub", target: "ik_stiffness_z", text: "Z", icon: "", args: "(pchan, 'ik_stiffness_z', text='Z', slider=True)" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "pchan.lock_ik_x is False and active", text: "", icon: "", args: "pchan.lock_ik_x is False and active" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_ik_limit_x", text: "Limit X", icon: "", args: "(pchan, 'use_ik_limit_x', text='Limit X')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "pchan.lock_ik_x is False and pchan.use_ik_limit_x and active", text: "", icon: "", args: "pchan.lock_ik_x is False and pchan.use_ik_limit_x and active" },
                LayoutNode { kind: "prop", receiver: "sub", target: "ik_min_x", text: "Min", icon: "", args: "(pchan, 'ik_min_x', text='Min')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "ik_max_x", text: "Max", icon: "", args: "(pchan, 'ik_max_x', text='Max')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "pchan.lock_ik_y is False and active", text: "", icon: "", args: "pchan.lock_ik_y is False and active" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_ik_limit_y", text: "Limit Y", icon: "", args: "(pchan, 'use_ik_limit_y', text='Limit Y')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "pchan.lock_ik_y is False and pchan.use_ik_limit_y and active", text: "", icon: "", args: "pchan.lock_ik_y is False and pchan.use_ik_limit_y and active" },
                LayoutNode { kind: "prop", receiver: "sub", target: "ik_min_y", text: "Min", icon: "", args: "(pchan, 'ik_min_y', text='Min')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "ik_max_y", text: "Max", icon: "", args: "(pchan, 'ik_max_y', text='Max')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "pchan.lock_ik_z is False and active", text: "", icon: "", args: "pchan.lock_ik_z is False and active" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_ik_limit_z", text: "Limit Z", icon: "", args: "(pchan, 'use_ik_limit_z', text='Limit Z')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "pchan.lock_ik_z is False and pchan.use_ik_limit_z and active", text: "", icon: "", args: "pchan.lock_ik_z is False and pchan.use_ik_limit_z and active" },
                LayoutNode { kind: "prop", receiver: "sub", target: "ik_min_z", text: "Min", icon: "", args: "(pchan, 'ik_min_z', text='Min')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "ik_max_z", text: "Max", icon: "", args: "(pchan, 'ik_max_z', text='Max')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_ik_rotation_control", text: "Control Rotation", icon: "", args: "(pchan, 'use_ik_rotation_control', text='Control Rotation')" },
                LayoutNode { kind: "set:active", receiver: "col", target: "active", text: "", icon: "", args: "active" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "ik_rotation_weight", text: "IK Rotation Weight", icon: "", args: "(pchan, 'ik_rotation_weight', text='IK Rotation Weight', slider=True)" },
                LayoutNode { kind: "set:active", receiver: "col", target: "active", text: "", icon: "", args: "active" },
            ],
            checks: &[("pchan.lock_ik_x", "Is False"), ("pchan.lock_ik_y", "Is False"), ("pchan.lock_ik_z", "Is False"), ("pchan.lock_ik_x", "Is False"), ("pchan.lock_ik_x", "Is False"), ("pchan.lock_ik_y", "Is False"), ("pchan.lock_ik_y", "Is False"), ("pchan.lock_ik_z", "Is False"), ("pchan.lock_ik_z", "Is False"), ("ob.pose.ik_solver", "Eq 'ITASC'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ob", "context.object"), ("bone", "context.bone"), ("pchan", "ob.pose.bones[bone.name]"), ("active", "pchan.is_in_ik_chain or ob.pose.use_auto_ik"), ("col", "layout.column()"), ("col.active", "active"), ("col", "layout.column(align=True)"), ("col", "layout.column(align=True)"), ("sub", "col.column(align=True)"), ("sub.active", "pchan.lock_ik_x is False and active"), ("sub", "col.column(align=True)"), ("sub.active", "pchan.lock_ik_y is False and active"), ("sub", "col.column(align=True)"), ("sub.active", "pchan.lock_ik_z is False and active"), ("col", "layout.column(align=True)"), ("sub", "col.column()"), ("sub.active", "pchan.lock_ik_x is False and active"), ("sub", "col.column(align=True)"), ("sub.active", "pchan.lock_ik_x is False and pchan.use_ik_limit_x and active"), ("sub", "col.column()"), ("sub.active", "pchan.lock_ik_y is False and active"), ("sub", "col.column(align=True)"), ("sub.active", "pchan.lock_ik_y is False and pchan.use_ik_limit_y and active"), ("sub", "col.column()"), ("sub.active", "pchan.lock_ik_z is False and active"), ("sub", "col.column(align=True)"), ("sub.active", "pchan.lock_ik_z is False and pchan.use_ik_limit_z and active"), ("col", "layout.column()"), ("col.active", "active"), ("col", "layout.column()"), ("col.active", "active")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "BONE_PT_deform", bases: &["BoneButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Deform",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Deform'"), ("bl_options", "{'DEFAULT_CLOSED'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_deform", text: "", icon: "", args: "(bone, 'use_deform', text='')" },
            ],
            checks: &[], assignments: &[("bone", "context.bone"), ("bone", "context.edit_bone")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop", "col.separator", "layout.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "bone.use_deform", text: "", icon: "", args: "bone.use_deform" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "envelope_distance", text: "Envelope Distance", icon: "", args: "(bone, 'envelope_distance', text='Envelope Distance')" },
                LayoutNode { kind: "prop", receiver: "col", target: "envelope_weight", text: "Envelope Weight", icon: "", args: "(bone, 'envelope_weight', text='Envelope Weight')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_envelope_multiply", text: "Envelope Multiply", icon: "", args: "(bone, 'use_envelope_multiply', text='Envelope Multiply')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "head_radius", text: "Radius Head", icon: "", args: "(bone, 'head_radius', text='Radius Head')" },
                LayoutNode { kind: "prop", receiver: "col", target: "tail_radius", text: "Tail", icon: "", args: "(bone, 'tail_radius', text='Tail')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("bone", "context.bone"), ("bone", "context.edit_bone"), ("layout.active", "bone.use_deform"), ("col", "layout.column()"), ("col", "layout.column(align=True)")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "BONE_PT_custom_props", bases: &["BoneButtonsPanel", "rna_prop_ui.PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("_property_type", "(bpy.types.Bone, bpy.types.EditBone, bpy.types.PoseBone)")],
        properties: &[],
        methods: &[
        MethodDef { name: "_poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["cls._get_context_path", "rna_prop_ui.rna_idprop_context_value", "bool"],
            layout: &[],
            checks: &[], assignments: &[("context_path", "cls._get_context_path(context)"), ("(rna_item, _context_member)", "rna_prop_ui.rna_idprop_context_value(context, context_path, cls._property_type)")],
            returns: &["bool(rna_item)"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self._get_context_path", "rna_prop_ui.draw"],
            layout: &[],
            checks: &[], assignments: &[("context_path", "self._get_context_path(context)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "_get_context_path", args: &["self", "context"], decorators: &["classmethod"],
            calls: &["obj.pose.bones[context.bone.name].path_from_id"],
            layout: &[],
            checks: &[("context.mode", "Eq 'EDIT_ARMATURE'"), ("obj.mode", "NotEq 'POSE'"), ("context.active_pose_bone", "IsNot None"), ("context.bone", "Is None")], assignments: &[("obj", "context.object"), ("bone_path", "obj.pose.bones[context.bone.name].path_from_id()")],
            returns: &["'edit_bone'", "'bone'", "'active_bone'", "'active_pose_bone'", "'active_pose_bone'", "'object.' + bone_path"], control_flow: &["if"], nested_functions: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["BONE_PT_context_bone", "BONE_PT_transform", "BONE_PT_curved", "BONE_PT_relations", "BONE_PT_collections", "BONE_PT_inverse_kinematics", "BONE_PT_deform", "BONE_PT_display", "BONE_PT_display_custom_shape", "BONE_PT_custom_props"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(BONE_PT_context_bone, BONE_PT_transform, BONE_PT_curved, BONE_PT_relations, BONE_PT_collections, BONE_PT_inverse_kinematics, BONE_PT_deform, BONE_PT_display, BONE_PT_display_custom_shape, BONE_PT_custom_props)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 11); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "BoneButtonsPanel"); assert!(class_by_name("BoneButtonsPanel").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "BONE_PT_custom_props"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 250); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_data_bone.py"); assert_eq!(ORIGINAL_LINES, 626); }
}
