//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_data_mesh.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_data_mesh.py";
pub const ORIGINAL_LINES: u32 = 751;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Menu, Panel, UIList", "rna_prop_ui: PropertyPanel", "bl_ui.space_properties: PropertiesAnimationMixin", "bpy.app.translations: pgettext_iface as iface_, pgettext_tip as rpt_"];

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
        name: "MESH_MT_vertex_group_context_menu", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Vertex Group Specials",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Vertex Group Specials'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.operator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "object.vertex_group_sort", text: "Sort by Name", icon: "SORTALPHA", args: "('object.vertex_group_sort', icon='SORTALPHA', text='Sort by Name')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.vertex_group_sort", text: "Sort by Bone Hierarchy", icon: "BONE_DATA", args: "('object.vertex_group_sort', icon='BONE_DATA', text='Sort by Bone Hierarchy')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.vertex_group_copy", text: "", icon: "DUPLICATE", args: "('object.vertex_group_copy', icon='DUPLICATE')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.vertex_group_copy_to_selected", text: "", icon: "", args: "('object.vertex_group_copy_to_selected')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.vertex_group_mirror", text: "", icon: "ARROW_LEFTRIGHT", args: "('object.vertex_group_mirror', icon='ARROW_LEFTRIGHT')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.vertex_group_mirror", text: "Mirror Vertex Group (Topology)", icon: "", args: "('object.vertex_group_mirror', text='Mirror Vertex Group (Topology)')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.vertex_group_lock", text: "Lock All", icon: "LOCKED", args: "('object.vertex_group_lock', icon='LOCKED', text='Lock All')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.vertex_group_lock", text: "Unlock All", icon: "UNLOCKED", args: "('object.vertex_group_lock', icon='UNLOCKED', text='Unlock All')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.vertex_group_lock", text: "Lock Invert All", icon: "", args: "('object.vertex_group_lock', text='Lock Invert All')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.vertex_group_remove_from", text: "Remove from All Groups", icon: "", args: "('object.vertex_group_remove_from', text='Remove from All Groups')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.vertex_group_remove_from", text: "Clear Active Group", icon: "", args: "('object.vertex_group_remove_from', text='Clear Active Group')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.vertex_group_remove", text: "Delete All Unlocked Groups", icon: "", args: "('object.vertex_group_remove', text='Delete All Unlocked Groups')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.vertex_group_remove", text: "Delete All Groups", icon: "X", args: "('object.vertex_group_remove', text='Delete All Groups', icon='X')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.operator('object.vertex_group_sort', icon='SORTALPHA', text='Sort by Name').sort_type", "'NAME'"), ("layout.operator('object.vertex_group_sort', icon='BONE_DATA', text='Sort by Bone Hierarchy').sort_type", "'BONE_HIERARCHY'"), ("layout.operator('object.vertex_group_mirror', icon='ARROW_LEFTRIGHT').use_topology", "False"), ("layout.operator('object.vertex_group_mirror', text='Mirror Vertex Group (Topology)').use_topology", "True"), ("props", "layout.operator('object.vertex_group_lock', icon='LOCKED', text='Lock All')"), ("(props.action, props.mask)", "('LOCK', 'ALL')"), ("props", "layout.operator('object.vertex_group_lock', icon='UNLOCKED', text='Unlock All')"), ("(props.action, props.mask)", "('UNLOCK', 'ALL')"), ("props", "layout.operator('object.vertex_group_lock', text='Lock Invert All')"), ("(props.action, props.mask)", "('INVERT', 'ALL')"), ("layout.operator('object.vertex_group_remove_from', text='Remove from All Groups').use_all_groups", "True"), ("layout.operator('object.vertex_group_remove_from', text='Clear Active Group').use_all_verts", "True"), ("layout.operator('object.vertex_group_remove', text='Delete All Unlocked Groups').all_unlocked", "True"), ("layout.operator('object.vertex_group_remove', text='Delete All Groups', icon='X').all", "True")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "MESH_MT_shape_key_context_menu", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Shape Key Specials",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Shape Key Specials'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "object.shape_key_add", text: "New Combined", icon: "ADD", args: "('object.shape_key_add', icon='ADD', text='New Combined')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.shape_key_copy", text: "Duplicate", icon: "DUPLICATE", args: "('object.shape_key_copy', icon='DUPLICATE', text='Duplicate')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.shape_key_transfer", text: "Copy from Objects", icon: "", args: "('object.shape_key_transfer', text='Copy from Objects')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.join_shapes", text: "New from Objects", icon: "", args: "('object.join_shapes', text='New from Objects')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.join_shapes", text: "New from Objects Flipped", icon: "", args: "('object.join_shapes', text='New from Objects Flipped')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.update_shapes", text: "", icon: "FILE_REFRESH", args: "('object.update_shapes', icon='FILE_REFRESH')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.update_shapes", text: "Update from Objects Flipped", icon: "", args: "('object.update_shapes', text='Update from Objects Flipped')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.shape_key_mirror", text: "Flip", icon: "ARROW_LEFTRIGHT", args: "('object.shape_key_mirror', icon='ARROW_LEFTRIGHT', text='Flip')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.shape_key_mirror", text: "Flip (Topology)", icon: "", args: "('object.shape_key_mirror', text='Flip (Topology)')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.shape_key_lock", text: "Lock All", icon: "LOCKED", args: "('object.shape_key_lock', icon='LOCKED', text='Lock All')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.shape_key_lock", text: "Unlock All", icon: "UNLOCKED", args: "('object.shape_key_lock', icon='UNLOCKED', text='Unlock All')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.shape_key_make_basis", text: "Make Basis", icon: "", args: "('object.shape_key_make_basis', text='Make Basis')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.shape_key_apply_to_basis", text: "Apply to Basis", icon: "", args: "('object.shape_key_apply_to_basis', text='Apply to Basis')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.shape_key_remove", text: "Apply All", icon: "", args: "('object.shape_key_remove', text='Apply All')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.shape_key_remove", text: "Delete All", icon: "X", args: "('object.shape_key_remove', icon='X', text='Delete All')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.operator('object.shape_key_add', icon='ADD', text='New Combined').from_mix", "True"), ("layout.operator('object.join_shapes', text='New from Objects Flipped').use_mirror", "True"), ("layout.operator('object.update_shapes', text='Update from Objects Flipped').use_mirror", "True"), ("layout.operator('object.shape_key_mirror', icon='ARROW_LEFTRIGHT', text='Flip').use_topology", "False"), ("layout.operator('object.shape_key_mirror', text='Flip (Topology)').use_topology", "True"), ("layout.operator('object.shape_key_lock', icon='LOCKED', text='Lock All').action", "'LOCK'"), ("layout.operator('object.shape_key_lock', icon='UNLOCKED', text='Unlock All').action", "'UNLOCK'"), ("props", "layout.operator('object.shape_key_remove', text='Apply All')"), ("props.all", "True"), ("props.apply_mix", "True"), ("props", "layout.operator('object.shape_key_remove', icon='X', text='Delete All')"), ("props.all", "True"), ("props.apply_mix", "False")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "MESH_MT_shape_key_tree_context_menu", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Shape Key context menu",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Shape Key context menu'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "object.shape_key_make_basis", text: "Make Basis", icon: "", args: "('object.shape_key_make_basis', text='Make Basis')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.shape_key_apply_to_basis", text: "Apply to Basis", icon: "", args: "('object.shape_key_apply_to_basis', text='Apply to Basis')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.shape_key_copy", text: "Duplicate", icon: "DUPLICATE", args: "('object.shape_key_copy', icon='DUPLICATE', text='Duplicate')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.shape_key_move", text: "Move After Basis", icon: "TRIA_UP_BAR", args: "('object.shape_key_move', icon='TRIA_UP_BAR', text='Move After Basis')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.shape_key_move", text: "Move to Last", icon: "TRIA_DOWN_BAR", args: "('object.shape_key_move', icon='TRIA_DOWN_BAR', text='Move to Last')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.operator('object.shape_key_move', icon='TRIA_UP_BAR', text='Move After Basis').type", "'TOP'"), ("layout.operator('object.shape_key_move', icon='TRIA_DOWN_BAR', text='Move to Last').type", "'BOTTOM'")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "MESH_MT_color_attribute_context_menu", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Color Attribute Specials",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Color Attribute Specials'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "geometry.color_attribute_duplicate", text: "", icon: "DUPLICATE", args: "('geometry.color_attribute_duplicate', icon='DUPLICATE')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "geometry.color_attribute_convert", text: "", icon: "", args: "('geometry.color_attribute_convert')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "MESH_MT_attribute_context_menu", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Attribute Specials",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Attribute Specials'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "geometry.attribute_convert", text: "", icon: "", args: "('geometry.attribute_convert')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "MESH_UL_vgroups", bases: &["UIList"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_item", args: &["self", "_context", "layout", "_data", "item", "icon", "_active_data_", "_active_propname", "_index"], decorators: &[],
            calls: &["layout.prop", "layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout", target: "name", text: "", icon: "", args: "(vgroup, 'name', text='', emboss=False, icon_value=icon)" },
                LayoutNode { kind: "prop", receiver: "layout", target: "lock_weight", text: "", icon: "icon", args: "(vgroup, 'lock_weight', text='', icon=icon, emboss=False)" },
            ],
            checks: &[], assignments: &[("vgroup", "item"), ("icon", "'LOCKED' if vgroup.lock_weight else 'UNLOCKED'")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "MESH_UL_uvmaps", bases: &["UIList"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_item", args: &["self", "_context", "layout", "_data", "item", "icon", "_active_data", "_active_propname", "_index"], decorators: &[],
            calls: &["layout.prop", "layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout", target: "name", text: "", icon: "GROUP_UVS", args: "(item, 'name', text='', emboss=False, icon='GROUP_UVS')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "active_render", text: "", icon: "icon", args: "(item, 'active_render', text='', icon=icon, emboss=False)" },
            ],
            checks: &[], assignments: &[("icon", "'RESTRICT_RENDER_OFF' if item.active_render else 'RESTRICT_RENDER_ON'")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "MeshButtonsPanel", bases: &[], decorators: &[],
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
            checks: &[("engine", "In cls.COMPAT_ENGINES")], assignments: &[("engine", "context.engine")],
            returns: &["context.mesh and engine in cls.COMPAT_ENGINES"], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_context_mesh", bases: &["MeshButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["HIDE_HEADER"],
        attrs: &[("bl_label", "''"), ("bl_options", "{'HIDE_HEADER'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.template_ID", "layout.template_ID"],
            layout: &[
                LayoutNode { kind: "template_ID", receiver: "layout", target: "", text: "", icon: "", args: "(ob, 'data')" },
                LayoutNode { kind: "template_ID", receiver: "layout", target: "", text: "", icon: "", args: "(space, 'pin_id')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("ob", "context.object"), ("mesh", "context.mesh"), ("space", "context.space_data")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_texture_space", bases: &["MeshButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Texture Space",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Texture Space'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.separator", "layout.prop", "layout.prop", "layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "texture_mesh", text: "", icon: "", args: "(mesh, 'texture_mesh')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "layout", target: "use_auto_texspace", text: "", icon: "", args: "(mesh, 'use_auto_texspace')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "texspace_location", text: "Location", icon: "", args: "(mesh, 'texspace_location', text='Location')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "texspace_size", text: "Size", icon: "", args: "(mesh, 'texspace_size', text='Size')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("mesh", "context.mesh")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_vertex_groups", bases: &["MeshButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Vertex Groups",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Vertex Groups'"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("obj.type", "In {'MESH', 'LATTICE', 'GREASEPENCIL'}"), ("engine", "In cls.COMPAT_ENGINES")], assignments: &[("engine", "context.engine"), ("obj", "context.object")],
            returns: &["obj and obj.type in {'MESH', 'LATTICE', 'GREASEPENCIL'} and (engine in cls.COMPAT_ENGINES)"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.template_list", "row.column", "col.operator", "col.operator", "col.separator", "col.menu", "col.separator", "col.operator", "col.operator", "layout.row", "row.row", "sub.operator", "sub.operator", "row.row", "sub.operator", "sub.operator", "layout.column", "col.separator", "col.prop", "col.prop", "draw_attribute_warnings"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_list", receiver: "row", target: "'MESH_UL_vgroups'", text: "", icon: "", args: "('MESH_UL_vgroups', '', ob, 'vertex_groups', ob.vertex_groups, 'active_index', rows=rows)" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "col", target: "object.vertex_group_add", text: "", icon: "ADD", args: "('object.vertex_group_add', icon='ADD', text='')" },
                LayoutNode { kind: "operator", receiver: "col", target: "object.vertex_group_remove", text: "", icon: "REMOVE", args: "('object.vertex_group_remove', icon='REMOVE', text='')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "menu", receiver: "col", target: "MESH_MT_vertex_group_context_menu", text: "", icon: "DOWNARROW_HLT", args: "('MESH_MT_vertex_group_context_menu', icon='DOWNARROW_HLT', text='')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:direction", receiver: "col.operator('object.vertex_group_move', icon='TRIA_UP', text='')", target: "'UP'", text: "", icon: "", args: "'UP'" },
                LayoutNode { kind: "operator", receiver: "col", target: "object.vertex_group_move", text: "", icon: "TRIA_UP", args: "('object.vertex_group_move', icon='TRIA_UP', text='')" },
                LayoutNode { kind: "set:direction", receiver: "col.operator('object.vertex_group_move', icon='TRIA_DOWN', text='')", target: "'DOWN'", text: "", icon: "", args: "'DOWN'" },
                LayoutNode { kind: "operator", receiver: "col", target: "object.vertex_group_move", text: "", icon: "TRIA_DOWN", args: "('object.vertex_group_move', icon='TRIA_DOWN', text='')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "sub", target: "object.vertex_group_assign", text: "Assign", icon: "", args: "('object.vertex_group_assign', text='Assign')" },
                LayoutNode { kind: "operator", receiver: "sub", target: "object.vertex_group_remove_from", text: "Remove", icon: "", args: "('object.vertex_group_remove_from', text='Remove')" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "sub", target: "object.vertex_group_select", text: "Select", icon: "", args: "('object.vertex_group_select', text='Select')" },
                LayoutNode { kind: "operator", receiver: "sub", target: "object.vertex_group_deselect", text: "Deselect", icon: "", args: "('object.vertex_group_deselect', text='Deselect')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:use_property_split", receiver: "col", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "col", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "col", target: "vertex_group_weight", text: "Weight", icon: "", args: "(context.tool_settings, 'vertex_group_weight', text='Weight')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_auto_normalize", text: "Auto Normalize", icon: "", args: "(context.tool_settings, 'use_auto_normalize', text='Auto Normalize')" },
            ],
            checks: &[("ob.mode", "Eq 'EDIT'"), ("ob.mode", "Eq 'WEIGHT_PAINT'"), ("ob.type", "Eq 'MESH'")], assignments: &[("layout", "self.layout"), ("ob", "context.object"), ("group", "ob.vertex_groups.active"), ("rows", "3"), ("rows", "5"), ("row", "layout.row()"), ("col", "row.column(align=True)"), ("props", "col.operator('object.vertex_group_remove', icon='REMOVE', text='')"), ("props.all_unlocked", "False"), ("props.all", "False"), ("col.operator('object.vertex_group_move', icon='TRIA_UP', text='').direction", "'UP'"), ("col.operator('object.vertex_group_move', icon='TRIA_DOWN', text='').direction", "'DOWN'"), ("row", "layout.row()"), ("sub", "row.row(align=True)"), ("sub", "row.row(align=True)"), ("col", "layout.column(align=True)"), ("col.use_property_split", "True"), ("col.use_property_decorate", "False")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_shape_keys", bases: &["MeshButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Shape Keys",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Shape Keys'"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("obj.type", "In {'MESH', 'LATTICE', 'CURVE', 'SURFACE'}"), ("engine", "In cls.COMPAT_ENGINES")], assignments: &[("engine", "context.engine"), ("obj", "context.object")],
            returns: &["obj and obj.type in {'MESH', 'LATTICE', 'CURVE', 'SURFACE'} and (engine in cls.COMPAT_ENGINES)"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.template_shape_key_tree", "row.column", "col.operator", "col.operator", "col.separator", "col.menu", "layout.row", "row.prop", "col.separator", "col.column", "sub.operator", "sub.operator", "layout.split", "split.row", "row.prop", "split.row", "row.row", "sub.label", "sub.row", "subsub.prop", "sub.prop", "row.row", "sub.operator", "sub.operator", "draw_shape_key_properties"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_shape_key_tree", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "col", target: "object.shape_key_add", text: "", icon: "ADD", args: "('object.shape_key_add', icon='ADD', text='')" },
                LayoutNode { kind: "operator", receiver: "col", target: "object.shape_key_remove", text: "", icon: "REMOVE", args: "('object.shape_key_remove', icon='REMOVE', text='')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "menu", receiver: "col", target: "MESH_MT_shape_key_context_menu", text: "", icon: "DOWNARROW_HLT", args: "('MESH_MT_shape_key_context_menu', icon='DOWNARROW_HLT', text='')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:use_property_split", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "set:alignment", receiver: "row", target: "'LEFT'", text: "", icon: "", args: "'LEFT'" },
                LayoutNode { kind: "prop", receiver: "row", target: "add_rest_position_attribute", text: "", icon: "", args: "(ob, 'add_rest_position_attribute')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "sub", target: "object.shape_key_move", text: "", icon: "TRIA_UP", args: "('object.shape_key_move', icon='TRIA_UP', text='')" },
                LayoutNode { kind: "operator", receiver: "sub", target: "object.shape_key_move", text: "", icon: "TRIA_DOWN", args: "('object.shape_key_move', icon='TRIA_DOWN', text='')" },
                LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "", args: "(factor=layout.property_split_factor)" },
                LayoutNode { kind: "row", receiver: "split", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:enabled", receiver: "row", target: "enable_edit", text: "", icon: "", args: "enable_edit" },
                LayoutNode { kind: "prop", receiver: "row", target: "use_relative", text: "", icon: "", args: "(key, 'use_relative')" },
                LayoutNode { kind: "row", receiver: "split", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:alignment", receiver: "row", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "label", receiver: "sub", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "sub", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "subsub", target: "enable_pin", text: "", icon: "", args: "enable_pin" },
                LayoutNode { kind: "prop", receiver: "subsub", target: "show_only_shape_key", text: "", icon: "", args: "(ob, 'show_only_shape_key', text='')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_shape_key_edit_mode", text: "", icon: "", args: "(ob, 'use_shape_key_edit_mode', text='')" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "sub", target: "object.shape_key_clear", text: "", icon: "X", args: "('object.shape_key_clear', icon='X', text='')" },
                LayoutNode { kind: "operator", receiver: "sub", target: "object.shape_key_retime", text: "", icon: "RECOVER_LAST", args: "('object.shape_key_retime', icon='RECOVER_LAST', text='')" },
            ],
            checks: &[("ob.mode", "NotEq 'EDIT'"), ("ob.type", "Eq 'MESH'"), ("ob.type", "Eq 'MESH'"), ("ob.type", "Eq 'MESH'")], assignments: &[("layout", "self.layout"), ("ob", "context.object"), ("key", "ob.data.shape_keys"), ("kb", "ob.active_shape_key"), ("enable_edit", "ob.mode != 'EDIT'"), ("enable_pin", "False"), ("enable_pin", "True"), ("row", "layout.row()"), ("col", "row.column(align=True)"), ("col.operator('object.shape_key_add', icon='ADD', text='').from_mix", "False"), ("col.operator('object.shape_key_remove', icon='REMOVE', text='').all", "False"), ("row", "layout.row(align=True)"), ("row.use_property_split", "False"), ("row.alignment", "'LEFT'"), ("sub", "col.column(align=True)"), ("sub.operator('object.shape_key_move', icon='TRIA_UP', text='').type", "'UP'"), ("sub.operator('object.shape_key_move', icon='TRIA_DOWN', text='').type", "'DOWN'"), ("split", "layout.split(factor=layout.property_split_factor)"), ("row", "split.row()"), ("row.enabled", "enable_edit"), ("row", "split.row()"), ("row.alignment", "'RIGHT'"), ("sub", "row.row(align=True)"), ("subsub", "sub.row(align=True)"), ("subsub.active", "enable_pin"), ("sub", "row.row()")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_uv_texture", bases: &["MeshButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "UV Maps",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'UV Maps'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.column", "col.template_list", "row.column", "col.operator", "col.operator", "draw_attribute_warnings"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_list", receiver: "col", target: "'MESH_UL_uvmaps'", text: "", icon: "", args: "('MESH_UL_uvmaps', 'uvmaps', me, 'uv_layers', me.uv_layers, 'active_index', rows=2)" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "col", target: "mesh.uv_texture_add", text: "", icon: "ADD", args: "('mesh.uv_texture_add', icon='ADD', text='')" },
                LayoutNode { kind: "operator", receiver: "col", target: "mesh.uv_texture_remove", text: "", icon: "REMOVE", args: "('mesh.uv_texture_remove', icon='REMOVE', text='')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("me", "context.mesh"), ("row", "layout.row()"), ("col", "row.column()"), ("col", "row.column(align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_remesh", bases: &["MeshButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Remesh",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Remesh'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.prop", "layout.column", "col.prop", "col.prop", "col.prop", "layout.column", "col.prop", "col.prop", "col.operator", "col.operator"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "row", target: "remesh_mode", text: "Mode", icon: "", args: "(mesh, 'remesh_mode', text='Mode', expand=True)" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "remesh_voxel_size", text: "", icon: "", args: "(mesh, 'remesh_voxel_size')" },
                LayoutNode { kind: "prop", receiver: "col", target: "remesh_voxel_adaptivity", text: "", icon: "", args: "(mesh, 'remesh_voxel_adaptivity')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_remesh_fix_poles", text: "", icon: "", args: "(mesh, 'use_remesh_fix_poles')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Preserve')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_remesh_preserve_volume", text: "Volume", icon: "", args: "(mesh, 'use_remesh_preserve_volume', text='Volume')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_remesh_preserve_attributes", text: "Attributes", icon: "", args: "(mesh, 'use_remesh_preserve_attributes', text='Attributes')" },
                LayoutNode { kind: "operator", receiver: "col", target: "object.voxel_remesh", text: "Voxel Remesh", icon: "", args: "('object.voxel_remesh', text='Voxel Remesh')" },
                LayoutNode { kind: "operator", receiver: "col", target: "object.quadriflow_remesh", text: "QuadriFlow Remesh", icon: "", args: "('object.quadriflow_remesh', text='QuadriFlow Remesh')" },
            ],
            checks: &[("mesh.remesh_mode", "Eq 'VOXEL'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("row", "layout.row()"), ("mesh", "context.mesh"), ("col", "layout.column()"), ("col", "layout.column(heading='Preserve')")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_customdata", bases: &["MeshButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Geometry Data",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Geometry Data'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.operator", "col.operator", "col.operator", "col.operator", "col.operator", "col.operator"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "col", target: "mesh.customdata_mask_clear", text: "", icon: "X", args: "('mesh.customdata_mask_clear', icon='X')" },
                LayoutNode { kind: "operator", receiver: "col", target: "mesh.customdata_face_sets_clear", text: "", icon: "X", args: "('mesh.customdata_face_sets_clear', icon='X')" },
                LayoutNode { kind: "operator", receiver: "col", target: "mesh.customdata_skin_clear", text: "", icon: "X", args: "('mesh.customdata_skin_clear', icon='X')" },
                LayoutNode { kind: "operator", receiver: "col", target: "mesh.reorder_vertices_spatial", text: "", icon: "", args: "('mesh.reorder_vertices_spatial')" },
                LayoutNode { kind: "operator", receiver: "col", target: "mesh.customdata_custom_splitnormals_clear", text: "", icon: "X", args: "('mesh.customdata_custom_splitnormals_clear', icon='X')" },
                LayoutNode { kind: "operator", receiver: "col", target: "mesh.customdata_custom_splitnormals_add", text: "", icon: "ADD", args: "('mesh.customdata_custom_splitnormals_add', icon='ADD')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("me", "context.mesh"), ("col", "layout.column()")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_mesh_animation", bases: &["MeshButtonsPanel", "PropertiesAnimationMixin", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.label", "self.draw_action_and_slot_selector", "layout.column", "col.label", "self.draw_action_and_slot_selector"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Mesh", icon: "", args: "(text='Mesh')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Shape Keys", icon: "", args: "(text='Shape Keys')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("mesh", "context.mesh"), ("col", "layout.column(align=True)"), ("shape_keys", "mesh.shape_keys"), ("col", "layout.column(align=True)")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_custom_props_mesh", bases: &["MeshButtonsPanel", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}"), ("_context_path", "'object.data'"), ("_property_type", "bpy.types.Mesh")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "MESH_UL_attributes", bases: &["UIList"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("display_domain_names", "{'POINT': 'Vertex', 'EDGE': 'Edge', 'FACE': 'Face', 'CORNER': 'Face Corner'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "filter_items", args: &["self", "_context", "data", "property"], decorators: &[],
            calls: &["getattr", "range", "len", "bpy.types.UI_UL_list.filter_items_by_name", "len", "enumerate", "bpy.types.UI_UL_list.sort_items_by_name"],
            layout: &[],
            checks: &[], assignments: &[("attributes", "getattr(data, property)"), ("flags", "[]"), ("indices", "[i for i in range(len(attributes))]"), ("for i", "range(len(attributes))"), ("flags", "bpy.types.UI_UL_list.filter_items_by_name(self.filter_name, self.bitflag_filter_item, attributes, 'name', reverse=self.use_filter_invert)"), ("flags", "[self.bitflag_filter_item] * len(attributes)"), ("for (idx, item)", "enumerate(attributes)"), ("flags[idx]", "self.bitflag_item_never_show if item.is_internal else flags[idx]"), ("indices", "bpy.types.UI_UL_list.sort_items_by_name(attributes, 'name')")],
            returns: &["(flags, indices)"], control_flow: &["if", "for"], nested_functions: &[] },
        MethodDef { name: "draw_item", args: &["self", "_context", "layout", "_data", "attribute", "_icon", "_active_data", "_active_propname", "_index"], decorators: &[],
            calls: &["self.display_domain_names.get", "layout.split", "split.prop", "split.row", "sub.label", "'{:s} - {:s}'.format", "iface_", "iface_"],
            layout: &[
                LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "", args: "(factor=0.5)" },
                LayoutNode { kind: "set:emboss", receiver: "split", target: "'NONE'", text: "", icon: "", args: "'NONE'" },
                LayoutNode { kind: "prop", receiver: "split", target: "name", text: "", icon: "", args: "(attribute, 'name', text='')" },
                LayoutNode { kind: "row", receiver: "split", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:alignment", receiver: "sub", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "label", receiver: "sub", target: "", text: "'{:s} - {:s}'.format(iface_(domain_name), iface_(data_type.name))", icon: "", args: "(text='{:s} - {:s}'.format(iface_(domain_name), iface_(data_type.name)), translate=False)" },
            ],
            checks: &[], assignments: &[("data_type", "attribute.bl_rna.properties['data_type'].enum_items[attribute.data_type]"), ("domain_name", "self.display_domain_names.get(attribute.domain, '')"), ("split", "layout.split(factor=0.5)"), ("split.emboss", "'NONE'"), ("sub", "split.row()"), ("sub.alignment", "'RIGHT'"), ("sub.active", "False")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_mesh_attributes", bases: &["MeshButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Attributes",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Attributes'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.column", "col.template_list", "row.column", "col.operator", "col.operator", "col.separator", "col.menu", "draw_attribute_warnings"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_list", receiver: "col", target: "'MESH_UL_attributes'", text: "", icon: "", args: "('MESH_UL_attributes', 'attributes', mesh, 'attributes', mesh.attributes, 'active_index', rows=3)" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "col", target: "geometry.attribute_add", text: "", icon: "ADD", args: "('geometry.attribute_add', icon='ADD', text='')" },
                LayoutNode { kind: "operator", receiver: "col", target: "geometry.attribute_remove", text: "", icon: "REMOVE", args: "('geometry.attribute_remove', icon='REMOVE', text='')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "menu", receiver: "col", target: "MESH_MT_attribute_context_menu", text: "", icon: "DOWNARROW_HLT", args: "('MESH_MT_attribute_context_menu', icon='DOWNARROW_HLT', text='')" },
            ],
            checks: &[], assignments: &[("mesh", "context.mesh"), ("layout", "self.layout"), ("row", "layout.row()"), ("col", "row.column()"), ("col", "row.column(align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "ColorAttributesListBase", bases: &[], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("display_domain_names", "{'POINT': 'Vertex', 'EDGE': 'Edge', 'FACE': 'Face', 'CORNER': 'Face Corner'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "filter_items", args: &["self", "_context", "data", "property"], decorators: &[],
            calls: &["getattr", "range", "len", "bpy.types.UI_UL_list.filter_items_by_name", "len", "enumerate", "bpy.types.UI_UL_list.sort_items_by_name"],
            layout: &[],
            checks: &[("item.domain", "NotIn {'POINT', 'CORNER'}"), ("item.data_type", "NotIn {'FLOAT_COLOR', 'BYTE_COLOR'}")], assignments: &[("attributes", "getattr(data, property)"), ("flags", "[]"), ("indices", "[i for i in range(len(attributes))]"), ("for i", "range(len(attributes))"), ("flags", "bpy.types.UI_UL_list.filter_items_by_name(self.filter_name, self.bitflag_filter_item, attributes, 'name', reverse=self.use_filter_invert)"), ("flags", "[self.bitflag_filter_item] * len(attributes)"), ("for (idx, item)", "enumerate(attributes)"), ("skip", "item.domain not in {'POINT', 'CORNER'} or item.data_type not in {'FLOAT_COLOR', 'BYTE_COLOR'} or item.is_internal"), ("flags[idx]", "0 if skip else flags[idx]"), ("indices", "bpy.types.UI_UL_list.sort_items_by_name(attributes, 'name')")],
            returns: &["(flags, indices)"], control_flow: &["if", "for"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "MESH_UL_color_attributes", bases: &["UIList", "ColorAttributesListBase"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_item", args: &["self", "_context", "layout", "data", "attribute", "_icon", "_active_data", "_active_propname", "_index"], decorators: &[],
            calls: &["self.display_domain_names.get", "layout.split", "split.prop", "split.row", "sub.label", "'{:s} - {:s}'.format", "iface_", "iface_", "layout.row", "row.operator"],
            layout: &[
                LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "", args: "(factor=0.5)" },
                LayoutNode { kind: "set:emboss", receiver: "split", target: "'NONE'", text: "", icon: "", args: "'NONE'" },
                LayoutNode { kind: "prop", receiver: "split", target: "name", text: "", icon: "GROUP_VCOL", args: "(attribute, 'name', text='', icon='GROUP_VCOL')" },
                LayoutNode { kind: "row", receiver: "split", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:alignment", receiver: "sub", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "label", receiver: "sub", target: "", text: "'{:s} - {:s}'.format(iface_(domain_name), iface_(data_type.name))", icon: "", args: "(text='{:s} - {:s}'.format(iface_(domain_name), iface_(data_type.name)), translate=False)" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:emboss", receiver: "row", target: "'NONE'", text: "", icon: "", args: "'NONE'" },
                LayoutNode { kind: "operator", receiver: "row", target: "geometry.color_attribute_render_set", text: "", icon: "'RESTRICT_RENDER_OFF' if active_render else 'RESTRICT_RENDER_ON'", args: "('geometry.color_attribute_render_set', text='', icon='RESTRICT_RENDER_OFF' if active_render else 'RESTRICT_RENDER_ON')" },
            ],
            checks: &[("_index", "Eq data.color_attributes.render_color_index")], assignments: &[("data_type", "attribute.bl_rna.properties['data_type'].enum_items[attribute.data_type]"), ("domain_name", "self.display_domain_names.get(attribute.domain, '')"), ("split", "layout.split(factor=0.5)"), ("split.emboss", "'NONE'"), ("sub", "split.row()"), ("sub.alignment", "'RIGHT'"), ("sub.active", "False"), ("active_render", "_index == data.color_attributes.render_color_index"), ("row", "layout.row()"), ("row.emboss", "'NONE'"), ("props", "row.operator('geometry.color_attribute_render_set', text='', icon='RESTRICT_RENDER_OFF' if active_render else 'RESTRICT_RENDER_ON')"), ("props.name", "attribute.name")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "MESH_UL_color_attributes_selector", bases: &["UIList", "ColorAttributesListBase"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_item", args: &["self", "_context", "layout", "_data", "attribute", "_icon", "_active_data", "_active_propname", "_index"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "set:emboss", receiver: "layout", target: "'NONE'", text: "", icon: "", args: "'NONE'" },
                LayoutNode { kind: "prop", receiver: "layout", target: "name", text: "", icon: "GROUP_VCOL", args: "(attribute, 'name', text='', icon='GROUP_VCOL')" },
            ],
            checks: &[], assignments: &[("layout.emboss", "'NONE'")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_vertex_colors", bases: &["MeshButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Color Attributes",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "'Color Attributes'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.column", "col.template_list", "row.column", "col.operator", "col.operator", "col.separator", "col.menu", "draw_attribute_warnings"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_list", receiver: "col", target: "'MESH_UL_color_attributes'", text: "", icon: "", args: "('MESH_UL_color_attributes', 'color_attributes', mesh, 'color_attributes', mesh.color_attributes, 'active_color_index', rows=3)" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "col", target: "geometry.color_attribute_add", text: "", icon: "ADD", args: "('geometry.color_attribute_add', icon='ADD', text='')" },
                LayoutNode { kind: "operator", receiver: "col", target: "geometry.color_attribute_remove", text: "", icon: "REMOVE", args: "('geometry.color_attribute_remove', icon='REMOVE', text='')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "menu", receiver: "col", target: "MESH_MT_color_attribute_context_menu", text: "", icon: "DOWNARROW_HLT", args: "('MESH_MT_color_attribute_context_menu', icon='DOWNARROW_HLT', text='')" },
            ],
            checks: &[], assignments: &[("mesh", "context.mesh"), ("layout", "self.layout"), ("row", "layout.row()"), ("col", "row.column()"), ("col", "row.column(align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "draw_shape_key_properties", args: &["context", "layout"], decorators: &[],
        calls: &["layout.row", "row.prop", "layout.column", "col.column", "sub.prop", "sub.prop", "col.prop_search", "col.prop_search", "layout.prop", "layout.column", "row.prop"],
        layout: &[
            LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
            LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
            LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "set:active", receiver: "row", target: "enable_edit_value", text: "", icon: "", args: "enable_edit_value" },
            LayoutNode { kind: "prop", receiver: "row", target: "value", text: "", icon: "", args: "(kb, 'value')" },
            LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "set:active", receiver: "sub", target: "enable_edit_value", text: "", icon: "", args: "enable_edit_value" },
            LayoutNode { kind: "prop", receiver: "sub", target: "slider_min", text: "Range Min", icon: "", args: "(kb, 'slider_min', text='Range Min')" },
            LayoutNode { kind: "prop", receiver: "sub", target: "slider_max", text: "Max", icon: "", args: "(kb, 'slider_max', text='Max')" },
            LayoutNode { kind: "prop_search", receiver: "col", target: "", text: "Vertex Group", icon: "", args: "(kb, 'vertex_group', ob, 'vertex_groups', text='Vertex Group')" },
            LayoutNode { kind: "prop_search", receiver: "col", target: "", text: "Relative To", icon: "", args: "(kb, 'relative_key', key, 'key_blocks', text='Relative To')" },
            LayoutNode { kind: "prop", receiver: "layout", target: "interpolation", text: "", icon: "", args: "(kb, 'interpolation')" },
            LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "set:active", receiver: "row", target: "enable_edit_value", text: "", icon: "", args: "enable_edit_value" },
            LayoutNode { kind: "prop", receiver: "row", target: "eval_time", text: "", icon: "", args: "(key, 'eval_time')" },
        ],
        checks: &[("ob.mode", "NotEq 'EDIT'"), ("ob.type", "Eq 'MESH'"), ("ob.show_only_shape_key", "Is False"), ("ob.active_shape_key_index", "NotEq 0")], assignments: &[("layout.use_property_split", "True"), ("ob", "context.object"), ("key", "ob.data.shape_keys"), ("kb", "ob.active_shape_key"), ("enable_edit", "ob.mode != 'EDIT'"), ("enable_edit_value", "False"), ("enable_edit_value", "True"), ("layout.use_property_split", "True"), ("row", "layout.row()"), ("row.active", "enable_edit_value"), ("col", "layout.column()"), ("sub", "col.column(align=True)"), ("sub.active", "enable_edit_value"), ("row", "layout.column()"), ("row.active", "enable_edit_value")],
        returns: &[], control_flow: &["if"], nested_functions: &[] },
    MethodDef { name: "draw_attribute_warnings", args: &["context", "layout", "attributes"], decorators: &[],
        calls: &["set", "colliding_names.append", "collection.keys", "len", "unique_names.add", "len", "attributes.get", "colliding_names.append", "layout.label_multiline", "rpt_", "', '.join", "set"],
        layout: &[],
        checks: &[("ob", "Is None"), ("collection", "Is None"), ("len(unique_names)", "Eq unique_names_len")], assignments: &[("ob", "context.object"), ("mesh", "context.mesh"), ("unique_names", "set()"), ("colliding_names", "[]"), ("for collection", "(mesh.attributes, None if ob is None else ob.vertex_groups)"), ("for name", "collection.keys()"), ("unique_names_len", "len(unique_names)")],
        returns: &["", ""], control_flow: &["if", "for"], nested_functions: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["MESH_MT_vertex_group_context_menu", "MESH_MT_shape_key_context_menu", "MESH_MT_shape_key_tree_context_menu", "MESH_MT_color_attribute_context_menu", "MESH_MT_attribute_context_menu", "MESH_UL_vgroups", "MESH_UL_uvmaps", "MESH_UL_attributes", "DATA_PT_context_mesh", "DATA_PT_vertex_groups", "DATA_PT_shape_keys", "DATA_PT_uv_texture", "DATA_PT_vertex_colors", "DATA_PT_mesh_attributes", "DATA_PT_texture_space", "DATA_PT_remesh", "DATA_PT_customdata", "DATA_PT_mesh_animation", "DATA_PT_custom_props_mesh", "MESH_UL_color_attributes", "MESH_UL_color_attributes_selector"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(MESH_MT_vertex_group_context_menu, MESH_MT_shape_key_context_menu, MESH_MT_shape_key_tree_context_menu, MESH_MT_color_attribute_context_menu, MESH_MT_attribute_context_menu, MESH_UL_vgroups, MESH_UL_uvmaps, MESH_UL_attributes, DATA_PT_context_mesh, DATA_PT_vertex_groups, DATA_PT_shape_keys, DATA_PT_uv_texture, DATA_PT_vertex_colors, DATA_PT_mesh_attributes, DATA_PT_texture_space, DATA_PT_remesh, DATA_PT_customdata, DATA_PT_mesh_animation, DATA_PT_custom_props_mesh, MESH_UL_color_attributes, MESH_UL_color_attributes_selector)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 23); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 2); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "MESH_MT_vertex_group_context_menu"); assert!(class_by_name("MESH_MT_vertex_group_context_menu").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "DATA_PT_vertex_colors"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 198); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_data_mesh.py"); assert_eq!(ORIGINAL_LINES, 751); }
}
