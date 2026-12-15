//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_data_modifier.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_data_modifier.py";
pub const ORIGINAL_LINES: u32 = 324;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Panel, Menu, Operator", "bpy.app.translations: pgettext_n as n_"];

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
        name: "ModifierButtonsPanel", bases: &[], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "modifier", bl_category: "",
        bl_parent_id: "", bl_options: &["HIDE_HEADER"],
        attrs: &[("bl_space_type", "'PROPERTIES'"), ("bl_region_type", "'WINDOW'"), ("bl_context", "'modifier'"), ("bl_options", "{'HIDE_HEADER'}")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "ModifierAddMenu", bases: &[], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("MODIFIER_TYPES_TO_LABELS", "{enum_it.identifier: enum_it.name for enum_it in bpy.types.Modifier.bl_rna.properties['type'].enum_items_static}"), ("MODIFIER_TYPES_TO_ICONS", "{enum_it.identifier: enum_it.icon for enum_it in bpy.types.Modifier.bl_rna.properties['type'].enum_items_static}"), ("MODIFIER_TYPES_I18N_CONTEXT", "bpy.types.Modifier.bl_rna.properties['type'].translation_context")],
        properties: &[],
        methods: &[
        MethodDef { name: "operator_modifier_add", args: &["cls", "layout", "mod_type", "text=None", "no_icon=False"], decorators: &["classmethod"],
            calls: &["layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "object.modifier_add", text: "label", icon: "'NONE' if no_icon else cls.MODIFIER_TYPES_TO_ICONS[mod_type]", args: "('object.modifier_add', text=label, text_ctxt=cls.MODIFIER_TYPES_I18N_CONTEXT, icon='NONE' if no_icon else cls.MODIFIER_TYPES_TO_ICONS[mod_type])" },
            ],
            checks: &[], assignments: &[("label", "text if text else cls.MODIFIER_TYPES_TO_LABELS[mod_type]"), ("layout.operator('object.modifier_add', text=label, text_ctxt=cls.MODIFIER_TYPES_I18N_CONTEXT, icon='NONE' if no_icon else cls.MODIFIER_TYPES_TO_ICONS[mod_type]).type", "mod_type")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "operator_modifier_add_asset", args: &["cls", "layout", "name", "icon='NONE'"], decorators: &["classmethod"],
            calls: &["layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "object.modifier_add_node_group", text: "name", icon: "icon", args: "('object.modifier_add_node_group', text=name, text_ctxt=cls.MODIFIER_TYPES_I18N_CONTEXT, icon=icon)" },
            ],
            checks: &[], assignments: &[("props", "layout.operator('object.modifier_add_node_group', text=name, text_ctxt=cls.MODIFIER_TYPES_I18N_CONTEXT, icon=icon)"), ("props.asset_library_type", "'ESSENTIALS'"), ("props.asset_library_identifier", "''"), ("props.relative_asset_identifier", "'nodes/geometry_nodes_essentials.blend/NodeTree/' + name")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_modifiers", bases: &["ModifierButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Modifiers",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Modifiers'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("ob", "context.object")],
            returns: &["ob"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator", "layout.template_modifiers"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "wm.call_menu", text: "Add Modifier", icon: "ADD", args: "('wm.call_menu', text='Add Modifier', icon='ADD')" },
                LayoutNode { kind: "template_modifiers", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.operator('wm.call_menu', text='Add Modifier', icon='ADD').name", "'OBJECT_MT_modifier_add'")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "OBJECT_MT_modifier_add", bases: &["ModifierAddMenu", "Menu"], decorators: &[],
        bl_idname: "", bl_label: "Add Modifier",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["SEARCH_ON_KEY_PRESS"],
        attrs: &[("bl_label", "'Add Modifier'"), ("bl_options", "{'SEARCH_ON_KEY_PRESS'}"), ("bl_description", "'Add a procedural operation/effect to the active object'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.operator", "layout.separator", "layout.menu", "layout.menu", "layout.menu", "layout.menu", "layout.menu", "layout.menu", "layout.menu_contents", "layout.separator", "self.operator_modifier_add"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "WM_OT_search_single_menu", text: "Search...", icon: "VIEWZOOM", args: "('WM_OT_search_single_menu', text='Search...', icon='VIEWZOOM')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "menu", receiver: "layout", target: "OBJECT_MT_modifier_add_edit", text: "", icon: "", args: "('OBJECT_MT_modifier_add_edit')" },
                LayoutNode { kind: "menu", receiver: "layout", target: "OBJECT_MT_modifier_add_generate", text: "", icon: "", args: "('OBJECT_MT_modifier_add_generate')" },
                LayoutNode { kind: "menu", receiver: "layout", target: "OBJECT_MT_modifier_add_deform", text: "", icon: "", args: "('OBJECT_MT_modifier_add_deform')" },
                LayoutNode { kind: "menu", receiver: "layout", target: "OBJECT_MT_modifier_add_normals", text: "", icon: "", args: "('OBJECT_MT_modifier_add_normals')" },
                LayoutNode { kind: "menu", receiver: "layout", target: "OBJECT_MT_modifier_add_physics", text: "", icon: "", args: "('OBJECT_MT_modifier_add_physics')" },
                LayoutNode { kind: "menu", receiver: "layout", target: "OBJECT_MT_modifier_add_color", text: "", icon: "", args: "('OBJECT_MT_modifier_add_color')" },
                LayoutNode { kind: "menu_contents", receiver: "layout", target: "OBJECT_MT_modifier_add_root_catalogs", text: "", icon: "", args: "('OBJECT_MT_modifier_add_root_catalogs')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'NODES')" },
            ],
            checks: &[("ob_type", "In {'EMPTY', 'MESH', 'CURVE', 'CURVES', 'FONT', 'VOLUME', 'POINTCLOUD', 'GREASEPENCIL'}"), ("layout.operator_context", "Eq 'EXEC_REGION_WIN'"), ("ob_type", "In {'MESH', 'CURVE', 'CURVES', 'FONT', 'SURFACE', 'LATTICE', 'GREASEPENCIL', 'POINTCLOUD'}"), ("ob_type", "In {'MESH', 'CURVE', 'FONT', 'SURFACE', 'VOLUME', 'GREASEPENCIL'}"), ("ob_type", "In {'MESH', 'CURVE', 'FONT', 'SURFACE', 'LATTICE', 'VOLUME', 'GREASEPENCIL'}"), ("ob_type", "In {'MESH'}"), ("ob_type", "In {'MESH', 'CURVE', 'FONT', 'SURFACE', 'LATTICE'}"), ("ob_type", "In {'GREASEPENCIL'}")], assignments: &[("layout", "self.layout"), ("ob", "context.object"), ("ob_type", "ob.type"), ("geometry_nodes_supported", "ob_type in {'EMPTY', 'MESH', 'CURVE', 'CURVES', 'FONT', 'VOLUME', 'POINTCLOUD', 'GREASEPENCIL'}"), ("layout.operator_context", "'INVOKE_REGION_WIN'"), ("layout.operator('WM_OT_search_single_menu', text='Search...', icon='VIEWZOOM').menu_idname", "'OBJECT_MT_modifier_add'"), ("layout.operator_context", "'INVOKE_REGION_WIN'")],
            returns: &[""], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "OBJECT_MT_modifier_add_edit", bases: &["ModifierAddMenu", "Menu"], decorators: &[],
        bl_idname: "", bl_label: "Edit",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["SEARCH_ON_KEY_PRESS"],
        attrs: &[("bl_label", "'Edit'"), ("bl_options", "{'SEARCH_ON_KEY_PRESS'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "layout.template_modifier_asset_menu_items"],
            layout: &[
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'DATA_TRANSFER')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'MESH_CACHE')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'MESH_SEQUENCE_CACHE')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'UV_PROJECT')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'UV_WARP')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'VERTEX_WEIGHT_EDIT')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'VERTEX_WEIGHT_MIX')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'VERTEX_WEIGHT_PROXIMITY')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_TEXTURE')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_TIME')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_VERTEX_WEIGHT_PROXIMITY')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_VERTEX_WEIGHT_ANGLE')" },
                LayoutNode { kind: "template_modifier_asset_menu_items", receiver: "layout", target: "", text: "", icon: "", args: "(catalog_path=self.bl_label)" },
            ],
            checks: &[("ob_type", "Eq 'MESH'"), ("ob_type", "In {'MESH', 'CURVE', 'FONT', 'SURFACE', 'LATTICE'}"), ("ob_type", "In {'MESH', 'CURVE', 'CURVES', 'FONT', 'POINTCLOUD'}"), ("ob_type", "Eq 'MESH'"), ("ob_type", "Eq 'GREASEPENCIL'")], assignments: &[("layout", "self.layout"), ("ob_type", "context.object.type")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "OBJECT_MT_modifier_add_generate", bases: &["ModifierAddMenu", "Menu"], decorators: &[],
        bl_idname: "", bl_label: "Generate",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["SEARCH_ON_KEY_PRESS"],
        attrs: &[("bl_label", "'Generate'"), ("bl_options", "{'SEARCH_ON_KEY_PRESS'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.operator_modifier_add_asset", "self.operator_modifier_add", "n_", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add_asset", "n_", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add_asset", "n_", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "layout.template_modifier_asset_menu_items"],
            layout: &[
                LayoutNode { kind: "operator_modifier_add_asset", receiver: "self", target: "", text: "", icon: "MOD_ARRAY", args: "(layout, 'Array', icon='MOD_ARRAY')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "n_('Array (Legacy)')", icon: "", args: "(layout, 'ARRAY', text=n_('Array (Legacy)'), no_icon=True)" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'BEVEL')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'BOOLEAN')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'BUILD')" },
                LayoutNode { kind: "operator_modifier_add_asset", receiver: "self", target: "", text: "", icon: "MOD_CURVE_TO_TUBE", args: "(layout, n_('Curve to Tube'), icon='MOD_CURVE_TO_TUBE')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'DECIMATE')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'EDGE_SPLIT')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'MASK')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'MIRROR')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'MESH_TO_VOLUME')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'MULTIRES')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'REMESH')" },
                LayoutNode { kind: "operator_modifier_add_asset", receiver: "self", target: "", text: "", icon: "MOD_SCATTER_ON_SURFACE", args: "(layout, n_('Scatter on Surface'), icon='MOD_SCATTER_ON_SURFACE')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'SCREW')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'SKIN')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'SOLIDIFY')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'SUBSURF')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'TRIANGULATE')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'VOLUME_TO_MESH')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'WELD')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'WIREFRAME')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_ARRAY')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_BUILD')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_DASH')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_ENVELOPE')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_LENGTH')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'LINEART')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_MIRROR')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_MULTIPLY')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_OUTLINE')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_SIMPLIFY')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_SUBDIV')" },
                LayoutNode { kind: "template_modifier_asset_menu_items", receiver: "layout", target: "", text: "", icon: "", args: "(catalog_path=self.bl_label, skip_essentials=True)" },
            ],
            checks: &[("ob_type", "In {'MESH', 'CURVE', 'FONT', 'SURFACE'}"), ("ob_type", "Eq 'MESH'"), ("ob_type", "In {'MESH', 'CURVE', 'FONT', 'SURFACE'}"), ("ob_type", "Eq 'MESH'"), ("ob_type", "In {'MESH', 'CURVE', 'FONT', 'SURFACE'}"), ("ob_type", "Eq 'VOLUME'"), ("ob_type", "Eq 'MESH'"), ("ob_type", "In {'MESH', 'CURVE', 'FONT', 'SURFACE'}"), ("ob_type", "Eq 'MESH'"), ("ob_type", "In {'MESH', 'CURVE', 'FONT', 'SURFACE'}"), ("ob_type", "Eq 'MESH'"), ("ob_type", "In {'MESH', 'CURVE', 'FONT', 'SURFACE'}"), ("ob_type", "Eq 'MESH'"), ("ob_type", "Eq 'GREASEPENCIL'")], assignments: &[("layout", "self.layout"), ("ob_type", "context.object.type")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "OBJECT_MT_modifier_add_deform", bases: &["ModifierAddMenu", "Menu"], decorators: &[],
        bl_idname: "", bl_label: "Deform",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["SEARCH_ON_KEY_PRESS"],
        attrs: &[("bl_label", "'Deform'"), ("bl_options", "{'SEARCH_ON_KEY_PRESS'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "layout.template_modifier_asset_menu_items"],
            layout: &[
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'ARMATURE')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CAST')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CURVE')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'DISPLACE')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'HOOK')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'LAPLACIANDEFORM')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'LATTICE')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'MESH_DEFORM')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'SHRINKWRAP')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'SIMPLE_DEFORM')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'SMOOTH')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CORRECTIVE_SMOOTH')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'LAPLACIANSMOOTH')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'SURFACE_DEFORM')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'WARP')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'WAVE')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'VOLUME_DISPLACE')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_ARMATURE')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_HOOK')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_LATTICE')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_NOISE')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_OFFSET')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_SHRINKWRAP')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_SMOOTH')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_THICKNESS')" },
                LayoutNode { kind: "template_modifier_asset_menu_items", receiver: "layout", target: "", text: "", icon: "", args: "(catalog_path=self.bl_label)" },
            ],
            checks: &[("ob_type", "In {'MESH', 'CURVE', 'FONT', 'SURFACE', 'LATTICE'}"), ("ob_type", "Eq 'MESH'"), ("ob_type", "In {'MESH', 'CURVE', 'FONT', 'SURFACE', 'LATTICE'}"), ("ob_type", "Eq 'MESH'"), ("ob_type", "In {'MESH', 'CURVE', 'FONT', 'SURFACE', 'LATTICE'}"), ("ob_type", "In {'MESH', 'CURVE', 'FONT', 'SURFACE'}"), ("ob_type", "Eq 'MESH'"), ("ob_type", "In {'MESH', 'CURVE', 'FONT', 'SURFACE', 'LATTICE'}"), ("ob_type", "Eq 'VOLUME'"), ("ob_type", "Eq 'GREASEPENCIL'")], assignments: &[("layout", "self.layout"), ("ob_type", "context.object.type")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "OBJECT_MT_modifier_add_normals", bases: &["ModifierAddMenu", "Menu"], decorators: &[],
        bl_idname: "", bl_label: "Normals",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["SEARCH_ON_KEY_PRESS"],
        attrs: &[("bl_label", "'Normals'"), ("bl_options", "{'SEARCH_ON_KEY_PRESS'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.operator_modifier_add", "self.operator_modifier_add", "layout.template_modifier_asset_menu_items"],
            layout: &[
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'NORMAL_EDIT')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'WEIGHTED_NORMAL')" },
                LayoutNode { kind: "template_modifier_asset_menu_items", receiver: "layout", target: "", text: "", icon: "", args: "(catalog_path=self.bl_label)" },
            ],
            checks: &[("ob_type", "Eq 'MESH'")], assignments: &[("layout", "self.layout"), ("ob_type", "context.object.type")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "OBJECT_MT_modifier_add_physics", bases: &["ModifierAddMenu", "Menu"], decorators: &[],
        bl_idname: "", bl_label: "Physics",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["SEARCH_ON_KEY_PRESS"],
        attrs: &[("bl_label", "'Physics'"), ("bl_options", "{'SEARCH_ON_KEY_PRESS'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "layout.template_modifier_asset_menu_items"],
            layout: &[
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'CLOTH')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'COLLISION')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'DYNAMIC_PAINT')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'EXPLODE')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'FLUID')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'OCEAN')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'PARTICLE_INSTANCE')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'PARTICLE_SYSTEM')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'SOFT_BODY')" },
                LayoutNode { kind: "template_modifier_asset_menu_items", receiver: "layout", target: "", text: "", icon: "", args: "(catalog_path=self.bl_label)" },
            ],
            checks: &[("ob_type", "Eq 'MESH'"), ("ob_type", "In {'MESH', 'CURVE', 'FONT', 'SURFACE', 'LATTICE'}")], assignments: &[("layout", "self.layout"), ("ob_type", "context.object.type")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "OBJECT_MT_modifier_add_color", bases: &["ModifierAddMenu", "Menu"], decorators: &[],
        bl_idname: "", bl_label: "Color",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["SEARCH_ON_KEY_PRESS"],
        attrs: &[("bl_label", "'Color'"), ("bl_options", "{'SEARCH_ON_KEY_PRESS'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.operator_modifier_add", "self.operator_modifier_add", "self.operator_modifier_add", "layout.template_modifier_asset_menu_items"],
            layout: &[
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_COLOR')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_OPACITY')" },
                LayoutNode { kind: "operator_modifier_add", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'GREASE_PENCIL_TINT')" },
                LayoutNode { kind: "template_modifier_asset_menu_items", receiver: "layout", target: "", text: "", icon: "", args: "(catalog_path=self.bl_label)" },
            ],
            checks: &[("ob_type", "Eq 'GREASEPENCIL'")], assignments: &[("layout", "self.layout"), ("ob_type", "context.object.type")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "AddModifierMenu", bases: &["Operator"], decorators: &[],
        bl_idname: "object.add_modifier_menu", bl_label: "Add Modifier",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "'object.add_modifier_menu'"), ("bl_label", "'Add Modifier'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("space.type", "Eq 'PROPERTIES'"), ("space.context", "Eq 'MODIFIER'")], assignments: &[("space", "context.space_data")],
            returns: &["space and space.type == 'PROPERTIES' and (space.context == 'MODIFIER')"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "invoke", args: &["self", "_context", "_event"], decorators: &[],
            calls: &["bpy.ops.wm.call_menu"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["bpy.ops.wm.call_menu(name='OBJECT_MT_modifier_add')"], control_flow: &[], nested_functions: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["DATA_PT_modifiers", "OBJECT_MT_modifier_add", "OBJECT_MT_modifier_add_edit", "OBJECT_MT_modifier_add_generate", "OBJECT_MT_modifier_add_deform", "OBJECT_MT_modifier_add_normals", "OBJECT_MT_modifier_add_physics", "OBJECT_MT_modifier_add_color", "AddModifierMenu"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(DATA_PT_modifiers, OBJECT_MT_modifier_add, OBJECT_MT_modifier_add_edit, OBJECT_MT_modifier_add_generate, OBJECT_MT_modifier_add_deform, OBJECT_MT_modifier_add_normals, OBJECT_MT_modifier_add_physics, OBJECT_MT_modifier_add_color, AddModifierMenu)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 11); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "ModifierButtonsPanel"); assert!(class_by_name("ModifierButtonsPanel").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "AddModifierMenu"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 105); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_data_modifier.py"); assert_eq!(ORIGINAL_LINES, 324); }
}
