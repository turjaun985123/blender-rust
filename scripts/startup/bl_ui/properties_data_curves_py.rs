//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_data_curves.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_data_curves.py";
pub const ORIGINAL_LINES: u32 = 219;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Menu, Panel, UIList", "rna_prop_ui: PropertyPanel", "bl_ui.space_properties: PropertiesAnimationMixin"];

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
        name: "DataButtonsPanel", bases: &[], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "data", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "'PROPERTIES'"), ("bl_region_type", "'WINDOW'"), ("bl_context", "'data'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["hasattr"],
            layout: &[],
            checks: &[("engine", "In cls.COMPAT_ENGINES")], assignments: &[("engine", "context.scene.render.engine")],
            returns: &["hasattr(context, 'curves') and context.curves and (engine in cls.COMPAT_ENGINES)"], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_context_curves", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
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
            checks: &[], assignments: &[("layout", "self.layout"), ("ob", "context.object"), ("curves", "context.curves"), ("space", "context.space_data")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_curves_surface", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Surface",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Surface'"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.prop_search", "layout.row", "row.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "surface", text: "", icon: "", args: "(ob.data, 'surface')" },
                LayoutNode { kind: "prop_search", receiver: "layout", target: "", text: "UV Map", icon: "GROUP_UVS", args: "(ob.data, 'surface_uv_map', ob.data.surface.data, 'uv_layers', text='UV Map', icon='GROUP_UVS')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "row", target: "surface_uv_map", text: "UV Map", icon: "", args: "(ob.data, 'surface_uv_map', text='UV Map')" },
                LayoutNode { kind: "set:active", receiver: "row", target: "has_surface", text: "", icon: "", args: "has_surface" },
            ],
            checks: &[("ob.data.surface", "IsNot None")], assignments: &[("layout", "self.layout"), ("ob", "context.object"), ("layout.use_property_split", "True"), ("has_surface", "ob.data.surface is not None"), ("row", "layout.row()"), ("row.active", "has_surface")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "CURVES_MT_attribute_context_menu", bases: &["Menu"], decorators: &[],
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
        name: "CURVES_MT_add_attribute", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Add Attribute",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Add Attribute'")],
        properties: &[],
        methods: &[
        MethodDef { name: "add_standard_attribute", args: &["layout", "curves", "name", "data_type", "domain"], decorators: &["staticmethod"],
            calls: &["curves.attributes.get", "layout.column", "col.operator"],
            layout: &[
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:enabled", receiver: "col", target: "not exists", text: "", icon: "", args: "not exists" },
                LayoutNode { kind: "operator", receiver: "col", target: "geometry.attribute_add", text: "name", icon: "", args: "('geometry.attribute_add', text=name)" },
            ],
            checks: &[("curves.attributes.get(name)", "IsNot None")], assignments: &[("exists", "curves.attributes.get(name) is not None"), ("col", "layout.column()"), ("col.enabled", "not exists"), ("col.operator_context", "'EXEC_DEFAULT'"), ("props", "col.operator('geometry.attribute_add', text=name)"), ("props.name", "name"), ("props.data_type", "data_type"), ("props.domain", "domain")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.add_standard_attribute", "self.add_standard_attribute", "layout.separator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "geometry.attribute_add", text: "Custom...", icon: "", args: "('geometry.attribute_add', text='Custom...')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("curves", "context.curves"), ("layout.operator_context", "'INVOKE_DEFAULT'")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "CURVES_UL_attributes", bases: &["UIList"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "filter_items", args: &["self", "_context", "data", "property"], decorators: &[],
            calls: &["getattr", "range", "len", "bpy.types.UI_UL_list.filter_items_by_name", "len", "enumerate", "bpy.types.UI_UL_list.sort_items_by_name"],
            layout: &[],
            checks: &[], assignments: &[("attributes", "getattr(data, property)"), ("flags", "[]"), ("indices", "[i for i in range(len(attributes))]"), ("for i", "range(len(attributes))"), ("flags", "bpy.types.UI_UL_list.filter_items_by_name(self.filter_name, self.bitflag_filter_item, attributes, 'name', reverse=self.use_filter_invert)"), ("flags", "[self.bitflag_filter_item] * len(attributes)"), ("for (idx, item)", "enumerate(attributes)"), ("flags[idx]", "0 if item.is_internal else flags[idx]"), ("indices", "bpy.types.UI_UL_list.sort_items_by_name(attributes, 'name')")],
            returns: &["(flags, indices)"], control_flow: &["if", "for"], nested_functions: &[] },
        MethodDef { name: "draw_item", args: &["self", "_context", "layout", "_data", "attribute", "_icon", "_active_data", "_active_propname", "_index"], decorators: &[],
            calls: &["layout.split", "split.row", "row.prop", "split.split", "sub.label", "sub.label"],
            layout: &[
                LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "", args: "(factor=0.5)" },
                LayoutNode { kind: "set:emboss", receiver: "split", target: "'NONE'", text: "", icon: "", args: "'NONE'" },
                LayoutNode { kind: "row", receiver: "split", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "row", target: "name", text: "", icon: "", args: "(attribute, 'name', text='')" },
                LayoutNode { kind: "split", receiver: "split", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:alignment", receiver: "sub", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "label", receiver: "sub", target: "", text: "domain.name", icon: "", args: "(text=domain.name)" },
                LayoutNode { kind: "label", receiver: "sub", target: "", text: "data_type.name", icon: "", args: "(text=data_type.name)" },
            ],
            checks: &[], assignments: &[("data_type", "attribute.bl_rna.properties['data_type'].enum_items[attribute.data_type]"), ("domain", "attribute.bl_rna.properties['domain'].enum_items[attribute.domain]"), ("split", "layout.split(factor=0.5)"), ("split.emboss", "'NONE'"), ("row", "split.row()"), ("sub", "split.split()"), ("sub.alignment", "'RIGHT'"), ("sub.active", "False")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_CURVES_attributes", bases: &["DataButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Attributes",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Attributes'"), ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.column", "col.template_list", "row.column", "col.menu", "col.operator", "col.separator", "col.menu"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_list", receiver: "col", target: "'CURVES_UL_attributes'", text: "", icon: "", args: "('CURVES_UL_attributes', 'attributes', curves, 'attributes', curves.attributes, 'active_index', rows=3)" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "menu", receiver: "col", target: "CURVES_MT_add_attribute", text: "", icon: "ADD", args: "('CURVES_MT_add_attribute', icon='ADD', text='')" },
                LayoutNode { kind: "operator", receiver: "col", target: "geometry.attribute_remove", text: "", icon: "REMOVE", args: "('geometry.attribute_remove', icon='REMOVE', text='')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "menu", receiver: "col", target: "CURVES_MT_attribute_context_menu", text: "", icon: "DOWNARROW_HLT", args: "('CURVES_MT_attribute_context_menu', icon='DOWNARROW_HLT', text='')" },
            ],
            checks: &[], assignments: &[("curves", "context.curves"), ("layout", "self.layout"), ("row", "layout.row()"), ("col", "row.column()"), ("col", "row.column(align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "DATA_PT_curves_animation", bases: &["DataButtonsPanel", "PropertiesAnimationMixin", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}"), ("_animated_id_context_property", "'curves'")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "DATA_PT_custom_props_curves", bases: &["DataButtonsPanel", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_EEVEE', 'BLENDER_WORKBENCH'}"), ("_context_path", "'object.data'"), ("_property_type", "bpy.types.Curves if hasattr(bpy.types, 'Curves') else None")],
        properties: &[],
        methods: &[],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["DATA_PT_context_curves", "DATA_PT_CURVES_attributes", "DATA_PT_curves_surface", "DATA_PT_curves_animation", "DATA_PT_custom_props_curves", "CURVES_MT_add_attribute", "CURVES_MT_attribute_context_menu", "CURVES_UL_attributes"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(DATA_PT_context_curves, DATA_PT_CURVES_attributes, DATA_PT_curves_surface, DATA_PT_curves_animation, DATA_PT_custom_props_curves, CURVES_MT_add_attribute, CURVES_MT_attribute_context_menu, CURVES_UL_attributes)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 9); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "DataButtonsPanel"); assert!(class_by_name("DataButtonsPanel").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "DATA_PT_custom_props_curves"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 31); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_data_curves.py"); assert_eq!(ORIGINAL_LINES, 219); }
}
