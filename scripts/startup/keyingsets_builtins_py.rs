//! Rust data-model equivalent of upstream Blender script `scripts/startup/keyingsets_builtins.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/keyingsets_builtins.py";
pub const ORIGINAL_LINES: u32 = 686;
pub const STATUS: &str = "written-partial: for/if/try logic captured as layout/call/check data, not executable host behaviour; Blender (bpy) host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "_keyingsets_utils as keyingsets_utils", "bpy.types: KeyingSetInfo"];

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
        name: "BUILTIN_KSI_Location", bases: &["KeyingSetInfo"],
        bl_idname: "Location", bl_label: "Location",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "Location"), ("bl_label", "Location"), ("generate", "keyingsets_utils.RKS_GEN_location"), ("iterator", "keyingsets_utils.RKS_ITER_selected_item"), ("poll", "keyingsets_utils.RKS_POLL_selected_items")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "BUILTIN_KSI_Rotation", bases: &["KeyingSetInfo"],
        bl_idname: "Rotation", bl_label: "Rotation",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "Rotation"), ("bl_label", "Rotation"), ("generate", "keyingsets_utils.RKS_GEN_rotation"), ("iterator", "keyingsets_utils.RKS_ITER_selected_item"), ("poll", "keyingsets_utils.RKS_POLL_selected_items")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "BUILTIN_KSI_Scaling", bases: &["KeyingSetInfo"],
        bl_idname: "Scaling", bl_label: "Scale",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "Scaling"), ("bl_label", "Scale"), ("generate", "keyingsets_utils.RKS_GEN_scaling"), ("iterator", "keyingsets_utils.RKS_ITER_selected_item"), ("poll", "keyingsets_utils.RKS_POLL_selected_items")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "BUILTIN_KSI_LocRot", bases: &["KeyingSetInfo"],
        bl_idname: "", bl_label: "Location & Rotation",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Location & Rotation"), ("iterator", "keyingsets_utils.RKS_ITER_selected_item"), ("poll", "keyingsets_utils.RKS_POLL_selected_items")],
        properties: &[],
        methods: &[
        MethodDef { name: "generate", args: &["self", "context", "ks", "data"], decorators: &[],
            calls: &["keyingsets_utils.RKS_GEN_location", "keyingsets_utils.RKS_GEN_rotation"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "BUILTIN_KSI_LocScale", bases: &["KeyingSetInfo"],
        bl_idname: "", bl_label: "Location & Scale",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Location & Scale"), ("iterator", "keyingsets_utils.RKS_ITER_selected_item"), ("poll", "keyingsets_utils.RKS_POLL_selected_items")],
        properties: &[],
        methods: &[
        MethodDef { name: "generate", args: &["self", "context", "ks", "data"], decorators: &[],
            calls: &["keyingsets_utils.RKS_GEN_location", "keyingsets_utils.RKS_GEN_scaling"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "BUILTIN_KSI_LocRotScale", bases: &["KeyingSetInfo"],
        bl_idname: "LocRotScale", bl_label: "Location, Rotation & Scale",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "LocRotScale"), ("bl_label", "Location, Rotation & Scale"), ("iterator", "keyingsets_utils.RKS_ITER_selected_item"), ("poll", "keyingsets_utils.RKS_POLL_selected_items")],
        properties: &[],
        methods: &[
        MethodDef { name: "generate", args: &["self", "context", "ks", "data"], decorators: &[],
            calls: &["keyingsets_utils.RKS_GEN_location", "keyingsets_utils.RKS_GEN_rotation", "keyingsets_utils.RKS_GEN_scaling"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "BUILTIN_KSI_LocRotScaleCProp", bases: &["KeyingSetInfo"],
        bl_idname: "LocRotScaleCProp", bl_label: "Location, Rotation, Scale & Custom Properties",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "LocRotScaleCProp"), ("bl_label", "Location, Rotation, Scale & Custom Properties"), ("iterator", "keyingsets_utils.RKS_ITER_selected_item"), ("poll", "keyingsets_utils.RKS_POLL_selected_items")],
        properties: &[],
        methods: &[
        MethodDef { name: "generate", args: &["self", "context", "ks", "data"], decorators: &[],
            calls: &["keyingsets_utils.RKS_GEN_location", "keyingsets_utils.RKS_GEN_rotation", "keyingsets_utils.RKS_GEN_scaling", "keyingsets_utils.RKS_GEN_custom_props"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "BUILTIN_KSI_RotScale", bases: &["KeyingSetInfo"],
        bl_idname: "", bl_label: "Rotation & Scale",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Rotation & Scale"), ("iterator", "keyingsets_utils.RKS_ITER_selected_item"), ("poll", "keyingsets_utils.RKS_POLL_selected_items")],
        properties: &[],
        methods: &[
        MethodDef { name: "generate", args: &["self", "context", "ks", "data"], decorators: &[],
            calls: &["keyingsets_utils.RKS_GEN_rotation", "keyingsets_utils.RKS_GEN_scaling"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "BUILTIN_KSI_BendyBones", bases: &["KeyingSetInfo"],
        bl_idname: "", bl_label: "B-Bone Shape",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "B-Bone Shape"), ("generate", "keyingsets_utils.RKS_GEN_bendy_bones"), ("iterator", "keyingsets_utils.RKS_ITER_selected_bones"), ("poll", "keyingsets_utils.RKS_POLL_selected_bones")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "BUILTIN_KSI_VisualLoc", bases: &["KeyingSetInfo"],
        bl_idname: "", bl_label: "Visual Location",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["INSERTKEY_VISUAL"],
        attrs: &[("bl_label", "Visual Location"), ("bl_options", "INSERTKEY_VISUAL"), ("generate", "keyingsets_utils.RKS_GEN_location"), ("iterator", "keyingsets_utils.RKS_ITER_selected_item"), ("poll", "keyingsets_utils.RKS_POLL_selected_bones_or_objects")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "BUILTIN_KSI_VisualRot", bases: &["KeyingSetInfo"],
        bl_idname: "", bl_label: "Visual Rotation",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["INSERTKEY_VISUAL"],
        attrs: &[("bl_label", "Visual Rotation"), ("bl_options", "INSERTKEY_VISUAL"), ("generate", "keyingsets_utils.RKS_GEN_rotation"), ("iterator", "keyingsets_utils.RKS_ITER_selected_item"), ("poll", "keyingsets_utils.RKS_POLL_selected_bones_or_objects")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "BUILTIN_KSI_VisualScaling", bases: &["KeyingSetInfo"],
        bl_idname: "", bl_label: "Visual Scale",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["INSERTKEY_VISUAL"],
        attrs: &[("bl_label", "Visual Scale"), ("bl_options", "INSERTKEY_VISUAL"), ("generate", "keyingsets_utils.RKS_GEN_scaling"), ("iterator", "keyingsets_utils.RKS_ITER_selected_item"), ("poll", "keyingsets_utils.RKS_POLL_selected_bones_or_objects")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "BUILTIN_KSI_VisualLocRot", bases: &["KeyingSetInfo"],
        bl_idname: "", bl_label: "Visual Location & Rotation",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["INSERTKEY_VISUAL"],
        attrs: &[("bl_label", "Visual Location & Rotation"), ("bl_options", "INSERTKEY_VISUAL"), ("iterator", "keyingsets_utils.RKS_ITER_selected_item"), ("poll", "keyingsets_utils.RKS_POLL_selected_bones_or_objects")],
        properties: &[],
        methods: &[
        MethodDef { name: "generate", args: &["self", "context", "ks", "data"], decorators: &[],
            calls: &["keyingsets_utils.RKS_GEN_location", "keyingsets_utils.RKS_GEN_rotation"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "BUILTIN_KSI_VisualLocScale", bases: &["KeyingSetInfo"],
        bl_idname: "", bl_label: "Visual Location & Scale",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["INSERTKEY_VISUAL"],
        attrs: &[("bl_label", "Visual Location & Scale"), ("bl_options", "INSERTKEY_VISUAL"), ("iterator", "keyingsets_utils.RKS_ITER_selected_item"), ("poll", "keyingsets_utils.RKS_POLL_selected_bones_or_objects")],
        properties: &[],
        methods: &[
        MethodDef { name: "generate", args: &["self", "context", "ks", "data"], decorators: &[],
            calls: &["keyingsets_utils.RKS_GEN_location", "keyingsets_utils.RKS_GEN_scaling"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "BUILTIN_KSI_VisualLocRotScale", bases: &["KeyingSetInfo"],
        bl_idname: "", bl_label: "Visual Location, Rotation & Scale",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["INSERTKEY_VISUAL"],
        attrs: &[("bl_label", "Visual Location, Rotation & Scale"), ("bl_options", "INSERTKEY_VISUAL"), ("iterator", "keyingsets_utils.RKS_ITER_selected_item"), ("poll", "keyingsets_utils.RKS_POLL_selected_bones_or_objects")],
        properties: &[],
        methods: &[
        MethodDef { name: "generate", args: &["self", "context", "ks", "data"], decorators: &[],
            calls: &["keyingsets_utils.RKS_GEN_location", "keyingsets_utils.RKS_GEN_rotation", "keyingsets_utils.RKS_GEN_scaling"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "BUILTIN_KSI_VisualRotScale", bases: &["KeyingSetInfo"],
        bl_idname: "", bl_label: "Visual Rotation & Scale",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["INSERTKEY_VISUAL"],
        attrs: &[("bl_label", "Visual Rotation & Scale"), ("bl_options", "INSERTKEY_VISUAL"), ("iterator", "keyingsets_utils.RKS_ITER_selected_item"), ("poll", "keyingsets_utils.RKS_POLL_selected_bones_or_objects")],
        properties: &[],
        methods: &[
        MethodDef { name: "generate", args: &["self", "context", "ks", "data"], decorators: &[],
            calls: &["keyingsets_utils.RKS_GEN_rotation", "keyingsets_utils.RKS_GEN_scaling"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "BUILTIN_KSI_Available", bases: &["KeyingSetInfo"],
        bl_idname: "Available", bl_label: "Available",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "Available"), ("bl_label", "Available"), ("generate", "keyingsets_utils.RKS_GEN_available"), ("iterator", "keyingsets_utils.RKS_ITER_selected_item")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["self", "context"], decorators: &[],
            calls: &["bool"],
            layout: &[],
            checks: &[("context.area.type", "Eq SEQUENCE_EDITOR")], assignments: &[],
            returns: &["bool((context.selected_objects Or (context.area.type Eq 'SEQUENCE_EDITOR' And context.selected_strips)))"], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "WholeCharacterMixin", bases: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("badBonePrefixes", "DEF,GEO,MCH,ORG,COR,VIS")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["self", "context"], decorators: &[],
            calls: &[],
            layout: &[],
            checks: &[("context.active_object.mode", "Eq POSE")], assignments: &[],
            returns: &["(context.active_object And context.active_object.pose And context.active_object.mode Eq 'POSE')"], control_flow: &[] },
        MethodDef { name: "iterator", args: &["self", "context", "ks"], decorators: &[],
            calls: &["bone.name.startswith", "self.generate"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &["for", "if"] },
        MethodDef { name: "generate", args: &["self", "context", "ks", "bone"], decorators: &[],
            calls: &["self.doLoc", "self.doRot4d", "self.doRot3d", "self.doScale", "self.doBBone", "self.doCustomProps"],
            layout: &[],
            checks: &[("bone.rotation_mode", "In QUATERNION,AXIS_ANGLE")], assignments: &[],
            returns: &[], control_flow: &["if"] },
        MethodDef { name: "addProp", args: &["self", "ks", "bone", "prop", "index", "use_groups"], decorators: &[],
            calls: &["bone.path_from_id", "prop.startswith", "keyingsets_utils.path_add_property", "ks.paths.add", "ks.paths.add"],
            layout: &[],
            checks: &[], assignments: &[("id_path", "bone.path_from_id()"), ("id_block", "bone.id_data"), ("path", "(id_path Add prop)"), ("path", "keyingsets_utils.path_add_property()")],
            returns: &[], control_flow: &["if"] },
        MethodDef { name: "doLoc", args: &["self", "ks", "bone"], decorators: &[],
            calls: &["self.addProp", "range", "self.addProp"],
            layout: &[],
            checks: &[("bone.lock_location", "Eq False,False,False")], assignments: &[],
            returns: &[], control_flow: &["if", "for"] },
        MethodDef { name: "doRot4d", args: &["self", "ks", "bone"], decorators: &[],
            calls: &["self.addProp", "self.addProp", "range", "self.addProp", "self.addProp"],
            layout: &[],
            checks: &[("bone.rotation_mode", "Eq QUATERNION"), ("bone.rotation_mode", "Eq AXIS_ANGLE"), ("bone.lock_rotation", "Eq False,False,False"), ("bone.lock_rotation_w", "Is False"), ("bone.lock_rotation_w", "Is False"), ("Constant", "NotIn bone.lock_rotation")], assignments: &[("prop", "rotation_quaternion"), ("prop", "rotation_axis_angle")],
            returns: &[], control_flow: &["if", "for"] },
        MethodDef { name: "doRot3d", args: &["self", "ks", "bone"], decorators: &[],
            calls: &["self.addProp", "range", "self.addProp"],
            layout: &[],
            checks: &[("bone.lock_rotation", "Eq False,False,False")], assignments: &[],
            returns: &[], control_flow: &["if", "for"] },
        MethodDef { name: "doScale", args: &["self", "ks", "bone"], decorators: &[],
            calls: &["self.addProp", "range", "self.addProp"],
            layout: &[],
            checks: &[("bone.lock_scale", "Eq 0,0,0")], assignments: &[],
            returns: &[], control_flow: &["if", "for"] },
        MethodDef { name: "doBBone", args: &["self", "context", "ks", "pchan"], decorators: &[],
            calls: &["keyingsets_utils.RKS_GEN_bendy_bones"],
            layout: &[],
            checks: &[("bone.bbone_segments", "Gt 1")], assignments: &[("bone", "pchan.bone")],
            returns: &[], control_flow: &["if"] },
        MethodDef { name: "doCustomProps", args: &["self", "ks", "bone"], decorators: &[],
            calls: &["bone.keys", "type()", "type", "Constant", "bpy.utils.escape_identifier", "bone.path_resolve", "self.addProp", "self.addProp"],
            layout: &[],
            checks: &[("prop_rna", "Is "), ("rna_property.rna_type", "In prop_type_compat")], assignments: &[("prop_type_compat", "(bpy.types.BoolProperty, bpy.types.IntProperty, bpy.types.FloatProperty, bpy.types.EnumProperty)"), ("prop_rna", "type()()"), ("prop_path", "Constant()"), ("rna_property", "bone.path_resolve()")],
            returns: &[], control_flow: &["for", "if", "try"] },
        ],
    },
    ClassDef {
        name: "BUILTIN_KSI_WholeCharacter", bases: &["WholeCharacterMixin", "KeyingSetInfo"],
        bl_idname: "WholeCharacter", bl_label: "Whole Character",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "WholeCharacter"), ("bl_label", "Whole Character")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "BUILTIN_KSI_WholeCharacterSelected", bases: &["WholeCharacterMixin", "KeyingSetInfo"],
        bl_idname: "WholeCharacterSelected", bl_label: "Whole Character (Selected Bones Only)",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "WholeCharacterSelected"), ("bl_label", "Whole Character (Selected Bones Only)")],
        properties: &[],
        methods: &[
        MethodDef { name: "iterator", args: &["self", "context", "ks"], decorators: &[],
            calls: &["bone.name.startswith", "self.generate"],
            layout: &[],
            checks: &[], assignments: &[("bones", "(context.selected_pose_bones_from_active_object Or context.active_object.pose.bones)")],
            returns: &[], control_flow: &["for", "if"] },
        ],
    },
    ClassDef {
        name: "BUILTIN_KSI_DeltaLocation", bases: &["KeyingSetInfo"],
        bl_idname: "", bl_label: "Delta Location",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Delta Location"), ("iterator", "keyingsets_utils.RKS_ITER_selected_objects"), ("poll", "keyingsets_utils.RKS_POLL_selected_objects")],
        properties: &[],
        methods: &[
        MethodDef { name: "generate", args: &["self", "_context", "ks", "data"], decorators: &[],
            calls: &["keyingsets_utils.get_transform_generators_base_info", "keyingsets_utils.path_add_property", "ks.paths.add", "ks.paths.add"],
            layout: &[],
            checks: &[], assignments: &[("path", "keyingsets_utils.path_add_property()")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "BUILTIN_KSI_DeltaRotation", bases: &["KeyingSetInfo"],
        bl_idname: "", bl_label: "Delta Rotation",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Delta Rotation"), ("iterator", "keyingsets_utils.RKS_ITER_selected_objects"), ("poll", "keyingsets_utils.RKS_POLL_selected_objects")],
        properties: &[],
        methods: &[
        MethodDef { name: "generate", args: &["self", "_context", "ks", "data"], decorators: &[],
            calls: &["keyingsets_utils.get_transform_generators_base_info", "keyingsets_utils.path_add_property", "keyingsets_utils.path_add_property", "ks.paths.add", "ks.paths.add"],
            layout: &[],
            checks: &[("data.rotation_mode", "Eq QUATERNION"), ("data.rotation_mode", "Eq AXIS_ANGLE")], assignments: &[("path", "keyingsets_utils.path_add_property()"), ("path", "keyingsets_utils.path_add_property()")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "BUILTIN_KSI_DeltaScale", bases: &["KeyingSetInfo"],
        bl_idname: "", bl_label: "Delta Scale",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Delta Scale"), ("iterator", "keyingsets_utils.RKS_ITER_selected_objects"), ("poll", "keyingsets_utils.RKS_POLL_selected_objects")],
        properties: &[],
        methods: &[
        MethodDef { name: "generate", args: &["self", "_context", "ks", "data"], decorators: &[],
            calls: &["keyingsets_utils.get_transform_generators_base_info", "keyingsets_utils.path_add_property", "ks.paths.add", "ks.paths.add"],
            layout: &[],
            checks: &[], assignments: &[("path", "keyingsets_utils.path_add_property()")],
            returns: &[], control_flow: &["if"] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "register", args: &[], decorators: &[],
        calls: &["register_class"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &["for"] },
    MethodDef { name: "unregister", args: &[], decorators: &[],
        calls: &["unregister_class"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &["for"] },
];
pub const REGISTERED_CLASSES: &[&str] = &["BUILTIN_KSI_Available", "BUILTIN_KSI_Location", "BUILTIN_KSI_Rotation", "BUILTIN_KSI_Scaling", "BUILTIN_KSI_LocRot", "BUILTIN_KSI_LocRotScale", "BUILTIN_KSI_LocRotScaleCProp", "BUILTIN_KSI_LocScale", "BUILTIN_KSI_RotScale", "BUILTIN_KSI_DeltaLocation", "BUILTIN_KSI_DeltaRotation", "BUILTIN_KSI_DeltaScale", "BUILTIN_KSI_VisualLoc", "BUILTIN_KSI_VisualRot", "BUILTIN_KSI_VisualScaling", "BUILTIN_KSI_VisualLocRot", "BUILTIN_KSI_VisualLocRotScale", "BUILTIN_KSI_VisualLocScale", "BUILTIN_KSI_VisualRotScale", "BUILTIN_KSI_BendyBones", "BUILTIN_KSI_WholeCharacter", "BUILTIN_KSI_WholeCharacterSelected", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("ANIM_KS_LOCATION_ID", "Location"), ("ANIM_KS_ROTATION_ID", "Rotation"), ("ANIM_KS_SCALING_ID", "Scaling"), ("ANIM_KS_LOC_ROT_SCALE_ID", "LocRotScale"), ("ANIM_KS_LOC_ROT_SCALE_CPROP_ID", "LocRotScaleCProp"), ("ANIM_KS_AVAILABLE_ID", "Available"), ("ANIM_KS_WHOLE_CHARACTER_ID", "WholeCharacter"), ("ANIM_KS_WHOLE_CHARACTER_SELECTED_ID", "WholeCharacterSelected"), ("classes", "(BUILTIN_KSI_Available, BUILTIN_KSI_Location, BUILTIN_KSI_Rotation, BUILTIN_KSI_Scaling, BUILTIN_KSI_LocRot, BUILTIN_KSI_LocRotScale, BUILTIN_KSI_LocRotScaleCProp, BUILTIN_KSI_LocScale)")];
pub const SCRIPT_CALLS: &[&str] = &["register"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 23); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 2); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "BUILTIN_KSI_Location"); assert!(class_by_name("BUILTIN_KSI_Location").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
}
