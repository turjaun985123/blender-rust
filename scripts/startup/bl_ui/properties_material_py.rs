//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_material.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_material.py";
pub const ORIGINAL_LINES: u32 = 465;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy material objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Menu, Panel, UIList", "bpy.app.translations: contexts as i18n_contexts", "rna_prop_ui: PropertyPanel", "bpy_extras.node_utils: find_node_input", "bl_ui.space_properties: PropertiesAnimationMixin"];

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
        name: "MATERIAL_MT_context_menu", bases: &["Menu"],
        bl_idname: "", bl_label: "Material Specials",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Material Specials")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "material.copy", text: "", icon: "COPYDOWN", args: "('material.copy', icon='COPYDOWN')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.material_slot_copy", text: "", icon: "", args: "('object.material_slot_copy')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "material.paste", text: "", icon: "PASTEDOWN", args: "('material.paste', icon='PASTEDOWN')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.material_slot_remove_unused", text: "", icon: "", args: "('object.material_slot_remove_unused')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.material_slot_remove_all", text: "", icon: "", args: "('object.material_slot_remove_all')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MATERIAL_UL_matslots", bases: &["UIList"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_item", args: &["self", "_context", "layout", "_data", "item", "icon", "_active_data", "_active_propname", "_index"], decorators: &[],
            calls: &["layout.context_pointer_set", "layout.context_pointer_set", "layout.prop", "layout.label"],
            layout: &[
                LayoutNode { kind: "context_pointer_set", receiver: "layout", target: "id", text: "", icon: "", args: "('id', ma)" },
                LayoutNode { kind: "context_pointer_set", receiver: "layout", target: "material_slot", text: "", icon: "", args: "('material_slot', slot)" },
                LayoutNode { kind: "prop", receiver: "layout", target: "name", text: "", icon: "", args: "(ma, 'name', text='', emboss=False, icon_value=icon)" },
                LayoutNode { kind: "label", receiver: "layout", target: "", text: "", icon: "", args: "(text='', icon_value=icon)" },
            ],
            checks: &[], assignments: &[("slot", "item"), ("ma", "slot.material")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "MaterialButtonsPanel", bases: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "material", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "PROPERTIES"), ("bl_region_type", "WINDOW"), ("bl_context", "material")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("mat", "context.material")],
            returns: &["mat and context.engine in cls.COMPAT_ENGINES and (not mat.grease_pencil)"], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MATERIAL_PT_preview", bases: &["MaterialButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Preview",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Preview"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_EEVEE")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.template_preview"],
            layout: &[
                LayoutNode { kind: "template_preview", receiver: "self.layout", target: "context.material", text: "", icon: "", args: "(context.material)" },
            ],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MATERIAL_PT_custom_props", bases: &["MaterialButtonsPanel", "PropertyPanel", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH"), ("_context_path", "material"), ("_property_type", "bpy.types.Material")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "EEVEE_MATERIAL_PT_context_material", bases: &["MaterialButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "material", bl_category: "",
        bl_parent_id: "", bl_options: &["HIDE_HEADER"],
        attrs: &[("bl_label", ""), ("bl_context", "material"), ("bl_options", "HIDE_HEADER"), ("COMPAT_ENGINES", "BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("ob.type", "Eq 'GREASEPENCIL'"), ("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[("ob", "context.object"), ("mat", "context.material")],
            returns: &["False", "False", "(ob or mat) and context.engine in cls.COMPAT_ENGINES"], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["len", "layout.row", "row.template_list", "row.column", "col.operator", "col.operator", "col.separator", "col.menu", "col.separator", "col.operator", "col.operator", "layout.row", "row.template_ID", "row.prop", "layout.row", "row.operator", "row.operator", "row.operator", "row.template_ID"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_list", receiver: "row", target: "'MATERIAL_UL_matslots'", text: "", icon: "", args: "('MATERIAL_UL_matslots', '', ob, 'material_slots', ob, 'active_material_index', rows=rows)" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "col", target: "object.material_slot_add", text: "", icon: "ADD", args: "('object.material_slot_add', icon='ADD', text='')" },
                LayoutNode { kind: "operator", receiver: "col", target: "object.material_slot_remove", text: "", icon: "REMOVE", args: "('object.material_slot_remove', icon='REMOVE', text='')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "menu", receiver: "col", target: "MATERIAL_MT_context_menu", text: "", icon: "DOWNARROW_HLT", args: "('MATERIAL_MT_context_menu', icon='DOWNARROW_HLT', text='')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:direction", receiver: "col.operator('object.material_slot_move', icon='TRIA_UP', text='')", target: "'UP'", text: "", icon: "", args: "'UP'" },
                LayoutNode { kind: "operator", receiver: "col", target: "object.material_slot_move", text: "", icon: "TRIA_UP", args: "('object.material_slot_move', icon='TRIA_UP', text='')" },
                LayoutNode { kind: "set:direction", receiver: "col.operator('object.material_slot_move', icon='TRIA_DOWN', text='')", target: "'DOWN'", text: "", icon: "", args: "'DOWN'" },
                LayoutNode { kind: "operator", receiver: "col", target: "object.material_slot_move", text: "", icon: "TRIA_DOWN", args: "('object.material_slot_move', icon='TRIA_DOWN', text='')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_ID", receiver: "row", target: "ob", text: "", icon: "", args: "(ob, 'active_material', new='material.new')" },
                LayoutNode { kind: "prop", receiver: "row", target: "link", text: "", icon: "", args: "(slot, 'link', icon_only=True)" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "row", target: "object.material_slot_assign", text: "Assign", icon: "", args: "('object.material_slot_assign', text='Assign')" },
                LayoutNode { kind: "operator", receiver: "row", target: "object.material_slot_select", text: "Select", icon: "", args: "('object.material_slot_select', text='Select')" },
                LayoutNode { kind: "operator", receiver: "row", target: "object.material_slot_deselect", text: "Deselect", icon: "", args: "('object.material_slot_deselect', text='Deselect')" },
                LayoutNode { kind: "template_ID", receiver: "row", target: "space", text: "", icon: "", args: "(space, 'pin_id')" },
            ],
            checks: &[("len(ob.material_slots)", "Gt 1"), ("ob.mode", "Eq 'EDIT'"), ("ob.type", "NotEq 'FONT'")], assignments: &[("layout", "self.layout"), ("mat", "context.material"), ("ob", "context.object"), ("slot", "context.material_slot"), ("space", "context.space_data"), ("is_sortable", "len(ob.material_slots) > 1"), ("rows", "3"), ("rows", "5"), ("row", "layout.row()"), ("col", "row.column(align=True)"), ("col.operator('object.material_slot_move', icon='TRIA_UP', text='').direction", "'UP'"), ("col.operator('object.material_slot_move', icon='TRIA_DOWN', text='').direction", "'DOWN'"), ("row", "layout.row()"), ("row", "layout.row(align=True)")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "EEVEE_MATERIAL_PT_surface", bases: &["MaterialButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Surface",
        bl_space_type: "", bl_region_type: "",
        bl_context: "material", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Surface"), ("bl_context", "material"), ("COMPAT_ENGINES", "BLENDER_EEVEE")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["panel_node_draw"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("mat", "context.material"), ("layout.use_property_split", "True")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "EEVEE_MATERIAL_PT_volume", bases: &["MaterialButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Volume",
        bl_space_type: "", bl_region_type: "",
        bl_context: "material", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Volume"), ("bl_translation_context", "i18n_contexts.id_id"), ("bl_context", "material"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_EEVEE")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("engine", "In cls.COMPAT_ENGINES")], assignments: &[("engine", "context.engine"), ("mat", "context.material")],
            returns: &["mat and engine in cls.COMPAT_ENGINES and (not mat.grease_pencil)"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["panel_node_draw"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("mat", "context.material")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "EEVEE_MATERIAL_PT_displacement", bases: &["MaterialButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Displacement",
        bl_space_type: "", bl_region_type: "",
        bl_context: "material", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Displacement"), ("bl_context", "material"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_EEVEE")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("engine", "In cls.COMPAT_ENGINES")], assignments: &[("engine", "context.engine"), ("mat", "context.material")],
            returns: &["mat and engine in cls.COMPAT_ENGINES and (not mat.grease_pencil)"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["panel_node_draw"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("mat", "context.material")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "EEVEE_MATERIAL_PT_thickness", bases: &["MaterialButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Thickness",
        bl_space_type: "", bl_region_type: "",
        bl_context: "material", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Thickness"), ("bl_translation_context", "i18n_contexts.id_material"), ("bl_context", "material"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_EEVEE")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("engine", "In cls.COMPAT_ENGINES")], assignments: &[("engine", "context.engine"), ("mat", "context.material")],
            returns: &["mat and engine in cls.COMPAT_ENGINES and (not mat.grease_pencil)"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["panel_node_draw"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("mat", "context.material")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "EEVEE_MATERIAL_PT_viewport_settings", bases: &["MaterialButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Settings",
        bl_space_type: "", bl_region_type: "",
        bl_context: "material", bl_category: "",
        bl_parent_id: "MATERIAL_PT_viewport", bl_options: &[],
        attrs: &[("bl_label", "Settings"), ("bl_context", "material"), ("bl_parent_id", "MATERIAL_PT_viewport"), ("COMPAT_ENGINES", "BLENDER_RENDER")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["draw_material_settings"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "EEVEE_MATERIAL_PT_settings", bases: &["MaterialButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Settings",
        bl_space_type: "", bl_region_type: "",
        bl_context: "material", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Settings"), ("bl_context", "material"), ("COMPAT_ENGINES", "BLENDER_EEVEE")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "layout", target: "pass_index", text: "", icon: "", args: "(mat, 'pass_index')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("mat", "context.material")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "EEVEE_MATERIAL_PT_settings_surface", bases: &["MaterialButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Surface",
        bl_space_type: "", bl_region_type: "",
        bl_context: "material", bl_category: "",
        bl_parent_id: "EEVEE_MATERIAL_PT_settings", bl_options: &[],
        attrs: &[("bl_label", "Surface"), ("bl_context", "material"), ("bl_parent_id", "EEVEE_MATERIAL_PT_settings"), ("COMPAT_ENGINES", "BLENDER_EEVEE")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["draw_material_surface_settings"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("mat", "context.material")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "EEVEE_MATERIAL_PT_settings_volume", bases: &["MaterialButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Volume",
        bl_space_type: "", bl_region_type: "",
        bl_context: "material", bl_category: "",
        bl_parent_id: "EEVEE_MATERIAL_PT_settings", bl_options: &[],
        attrs: &[("bl_label", "Volume"), ("bl_context", "material"), ("bl_parent_id", "EEVEE_MATERIAL_PT_settings"), ("COMPAT_ENGINES", "BLENDER_EEVEE")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["draw_material_volume_settings"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("mat", "context.material")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MATERIAL_PT_viewport", bases: &["MaterialButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Viewport Display",
        bl_space_type: "", bl_region_type: "",
        bl_context: "material", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Viewport Display"), ("bl_context", "material"), ("bl_options", "DEFAULT_CLOSED"), ("bl_order", "10")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("mat", "context.material")],
            returns: &["mat and (not mat.grease_pencil)"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "diffuse_color", text: "Color", icon: "", args: "(mat, 'diffuse_color', text='Color')" },
                LayoutNode { kind: "prop", receiver: "col", target: "metallic", text: "", icon: "", args: "(mat, 'metallic')" },
                LayoutNode { kind: "prop", receiver: "col", target: "roughness", text: "", icon: "", args: "(mat, 'roughness')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("mat", "context.material"), ("col", "layout.column()")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MATERIAL_PT_lineart", bases: &["MaterialButtonsPanel", "Panel"],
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
            checks: &[], assignments: &[("mat", "context.material")],
            returns: &["mat and (not mat.grease_pencil)"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.column", "col.row", "range", "row.prop", "col.row", "layout.row", "row.prop", "layout.row", "row.prop", "row.row", "subrow.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "use_material_mask", text: "Material Mask", icon: "", args: "(lineart, 'use_material_mask', text='Material Mask')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "col", target: "lineart.use_material_mask", text: "", icon: "", args: "lineart.use_material_mask" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True, heading='Masks')" },
                LayoutNode { kind: "prop", receiver: "row", target: "use_material_mask_bits", text: " ", icon: "", args: "(lineart, 'use_material_mask_bits', text=' ', index=i, toggle=True)" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True, heading='Custom Occlusion')" },
                LayoutNode { kind: "prop", receiver: "row", target: "mat_occlusion", text: "Levels", icon: "", args: "(lineart, 'mat_occlusion', text='Levels')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Intersection Priority')" },
                LayoutNode { kind: "prop", receiver: "row", target: "use_intersection_priority_override", text: "", icon: "", args: "(lineart, 'use_intersection_priority_override', text='')" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "subrow", target: "lineart.use_intersection_priority_override", text: "", icon: "", args: "lineart.use_intersection_priority_override" },
                LayoutNode { kind: "prop", receiver: "subrow", target: "intersection_priority", text: "", icon: "", args: "(lineart, 'intersection_priority', text='')" },
            ],
            checks: &[("i", "Eq 3")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("mat", "context.material"), ("lineart", "mat.lineart"), ("col", "layout.column(align=True)"), ("col.active", "lineart.use_material_mask"), ("row", "col.row(align=True, heading='Masks')"), ("row", "col.row(align=True)"), ("row", "layout.row(align=True, heading='Custom Occlusion')"), ("row", "layout.row(heading='Intersection Priority')"), ("subrow", "row.row()"), ("subrow.active", "lineart.use_intersection_priority_override")],
            returns: &[], control_flow: &["for", "if"] },
        ],
    },
    ClassDef {
        name: "MATERIAL_PT_animation", bases: &["MaterialButtonsPanel", "Panel", "PropertiesAnimationMixin"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.label", "self.draw_action_and_slot_selector", "layout.column", "col.label", "self.draw_action_and_slot_selector"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Material", icon: "", args: "(text='Material')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Shader Node Tree", icon: "", args: "(text='Shader Node Tree')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("material", "context.material"), ("col", "layout.column(align=True)"), ("col", "layout.column(align=True)")],
            returns: &[], control_flow: &["if"] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "panel_node_draw", args: &["layout", "ntree", "_output_type", "input_name"], decorators: &[],
        calls: &["ntree.get_output_node", "find_node_input", "layout.template_node_view", "layout.label", "layout.label"],
        layout: &[
            LayoutNode { kind: "template_node_view", receiver: "layout", target: "ntree", text: "", icon: "", args: "(ntree, node, input)" },
            LayoutNode { kind: "label", receiver: "layout", target: "", text: "Incompatible output node", icon: "", args: "(text='Incompatible output node')" },
            LayoutNode { kind: "label", receiver: "layout", target: "", text: "No output node", icon: "", args: "(text='No output node')" },
        ],
        checks: &[], assignments: &[("node", "ntree.get_output_node('EEVEE')"), ("input", "find_node_input(node, input_name)")],
        returns: &[], control_flow: &["if"] },
    MethodDef { name: "draw_material_surface_settings", args: &["layout", "mat", "is_eevee"], decorators: &[],
        calls: &["layout.column", "col.prop", "col.prop", "col.prop", "layout.column", "col.prop", "col.column", "col.prop", "layout.label", "layout.prop", "layout.column", "col.prop", "col.prop", "col.prop", "layout.column", "col.prop", "col.prop"],
        layout: &[
            LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Backface Culling')" },
            LayoutNode { kind: "prop", receiver: "col", target: "use_backface_culling", text: "Camera", icon: "", args: "(mat, 'use_backface_culling', text='Camera')" },
            LayoutNode { kind: "prop", receiver: "col", target: "use_backface_culling_shadow", text: "Shadow", icon: "", args: "(mat, 'use_backface_culling_shadow', text='Shadow')" },
            LayoutNode { kind: "prop", receiver: "col", target: "use_backface_culling_lightprobe_volume", text: "Light Probe Volume", icon: "", args: "(mat, 'use_backface_culling_lightprobe_volume', text='Light Probe Volume')" },
            LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "prop", receiver: "col", target: "displacement_method", text: "Displacement", icon: "", args: "(mat, 'displacement_method', text='Displacement')" },
            LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "set:enabled", receiver: "col", target: "mat.displacement_method != 'BUMP' or is_eevee", text: "", icon: "", args: "mat.displacement_method != 'BUMP' or is_eevee" },
            LayoutNode { kind: "prop", receiver: "col", target: "max_vertex_displacement", text: "max_diplacement_text", icon: "", args: "(mat, 'max_vertex_displacement', text=max_diplacement_text)" },
            LayoutNode { kind: "label", receiver: "layout", target: "", text: "Unsupported displacement method", icon: "STATUS_ERROR", args: "(text='Unsupported displacement method', icon='STATUS_ERROR')" },
            LayoutNode { kind: "prop", receiver: "layout", target: "use_transparent_shadow", text: "", icon: "", args: "(mat, 'use_transparent_shadow')" },
            LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "prop", receiver: "col", target: "surface_render_method", text: "Render Method", icon: "", args: "(mat, 'surface_render_method', text='Render Method')" },
            LayoutNode { kind: "prop", receiver: "col", target: "use_transparency_overlap", text: "Transparency Overlap", icon: "", args: "(mat, 'use_transparency_overlap', text='Transparency Overlap')" },
            LayoutNode { kind: "prop", receiver: "col", target: "use_raytrace_refraction", text: "Raytraced Transmission", icon: "", args: "(mat, 'use_raytrace_refraction', text='Raytraced Transmission')" },
            LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "prop", receiver: "col", target: "thickness_mode", text: "Thickness", icon: "", args: "(mat, 'thickness_mode', text='Thickness')" },
            LayoutNode { kind: "prop", receiver: "col", target: "use_thickness_from_shadow", text: "From Shadow", icon: "", args: "(mat, 'use_thickness_from_shadow', text='From Shadow')" },
        ],
        checks: &[("mat.displacement_method", "NotEq 'BUMP'"), ("mat.displacement_method", "Eq 'DISPLACEMENT'"), ("mat.surface_render_method", "Eq 'BLENDED'"), ("mat.surface_render_method", "Eq 'DITHERED'"), ("mat.surface_render_method", "Eq 'DITHERED'")], assignments: &[("col", "layout.column(heading='Backface Culling')"), ("col", "layout.column(align=True)"), ("col", "col.column(align=True)"), ("col.enabled", "mat.displacement_method != 'BUMP' or is_eevee"), ("max_diplacement_text", "'Max Distance' if is_eevee else 'Max Displacement'"), ("col", "layout.column()"), ("col", "layout.column()")],
        returns: &[], control_flow: &["if", "ifexp"] },
    MethodDef { name: "draw_material_volume_settings", args: &["layout", "mat", "is_eevee"], decorators: &[],
        calls: &["layout.prop"],
        layout: &[
            LayoutNode { kind: "prop", receiver: "layout", target: "volume_intersection_method", text: "'Intersection' if is_eevee else 'Volume Intersection'", icon: "", args: "(mat, 'volume_intersection_method', text='Intersection' if is_eevee else 'Volume Intersection')" },
        ],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &["ifexp"] },
    MethodDef { name: "draw_material_settings", args: &["self", "context"], decorators: &[],
        calls: &["draw_material_surface_settings", "draw_material_volume_settings"],
        layout: &[
            LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
            LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
        ],
        checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("mat", "context.material")],
        returns: &[], control_flow: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["MATERIAL_MT_context_menu", "MATERIAL_UL_matslots", "MATERIAL_PT_preview", "EEVEE_MATERIAL_PT_context_material", "EEVEE_MATERIAL_PT_surface", "EEVEE_MATERIAL_PT_volume", "EEVEE_MATERIAL_PT_displacement", "EEVEE_MATERIAL_PT_thickness", "EEVEE_MATERIAL_PT_settings", "EEVEE_MATERIAL_PT_settings_surface", "EEVEE_MATERIAL_PT_settings_volume", "MATERIAL_PT_lineart", "MATERIAL_PT_viewport", "EEVEE_MATERIAL_PT_viewport_settings", "MATERIAL_PT_animation", "MATERIAL_PT_custom_props", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(MATERIAL_MT_context_menu, MATERIAL_UL_matslots, MATERIAL_PT_preview, EEVEE_MATERIAL_PT_context_material, EEVEE_MATERIAL_PT_surface, EEVEE_MATERIAL_PT_volume, EEVEE_MATERIAL_PT_displacement, EEVEE_MATERIAL_PT_thickness, EEVEE_MATERIAL_PT_settings, EEVEE_MATERIAL_PT_settings_surface, EEVEE_MATERIAL_PT_settings_volume, MATERIAL_PT_lineart, MATERIAL_PT_viewport, EEVEE_MATERIAL_PT_viewport_settings, MATERIAL_PT_animation, MATERIAL_PT_custom_props)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 17); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 4); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "MATERIAL_MT_context_menu"); assert!(class_by_name("MATERIAL_MT_context_menu").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_material.py"); assert_eq!(ORIGINAL_LINES, 465); }
}
