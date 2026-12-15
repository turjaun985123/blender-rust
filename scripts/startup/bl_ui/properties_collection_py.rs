//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_collection.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_collection.py";
pub const ORIGINAL_LINES: u32 = 157;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy.types: Collection, Menu, Panel", "rna_prop_ui: PropertyPanel"];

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
        name: "CollectionButtonsPanel", bases: &[], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "collection", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "'PROPERTIES'"), ("bl_region_type", "'WINDOW'"), ("bl_context", "'collection'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.collection", "NotEq context.scene.collection")], assignments: &[],
            returns: &["context.collection != context.scene.collection"], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "COLLECTION_PT_collection_flags", bases: &["CollectionButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Visibility",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Visibility'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "layout", target: "hide_select", text: "Selectable", icon: "", args: "(collection, 'hide_select', text='Selectable', toggle=False, invert_checkbox=True)" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Show In', align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "hide_render", text: "Renders", icon: "", args: "(collection, 'hide_render', text='Renders', toggle=False, invert_checkbox=True)" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("collection", "context.collection"), ("col", "layout.column(heading='Show In', align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "COLLECTION_PT_viewlayer_flags", bases: &["CollectionButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "View Layer",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "COLLECTION_PT_collection_flags", bl_options: &[],
        attrs: &[("bl_label", "'View Layer'"), ("bl_parent_id", "'COLLECTION_PT_collection_flags'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "exclude", text: "Include", icon: "", args: "(vlc, 'exclude', text='Include', toggle=False, invert_checkbox=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "holdout", text: "", icon: "", args: "(vlc, 'holdout', toggle=False)" },
                LayoutNode { kind: "prop", receiver: "col", target: "indirect_only", text: "", icon: "", args: "(vlc, 'indirect_only', toggle=False)" },
            ],
            checks: &[], assignments: &[("vl", "context.view_layer"), ("vlc", "vl.active_layer_collection"), ("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("col", "layout.column(align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "COLLECTION_PT_importer", bases: &["CollectionButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Importer",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Importer'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.template_collection_importer"],
            layout: &[
                LayoutNode { kind: "template_collection_importer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            ],
            checks: &[], assignments: &[("del context", ""), ("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "COLLECTION_PT_exporters", bases: &["CollectionButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Exporters",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Exporters'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.template_collection_exporters"],
            layout: &[
                LayoutNode { kind: "template_collection_exporters", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "COLLECTION_MT_context_menu_instance_offset", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "Instance Offset",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Instance Offset'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator", "layout.operator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "object.instance_offset_from_cursor", text: "", icon: "", args: "('object.instance_offset_from_cursor')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.instance_offset_from_object", text: "", icon: "", args: "('object.instance_offset_from_object')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.instance_offset_to_cursor", text: "", icon: "", args: "('object.instance_offset_to_cursor')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "COLLECTION_PT_instancing", bases: &["CollectionButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Instancing",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Instancing'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.prop", "row.menu"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "instance_offset", text: "", icon: "", args: "(collection, 'instance_offset')" },
                LayoutNode { kind: "menu", receiver: "row", target: "COLLECTION_MT_context_menu_instance_offset", text: "", icon: "DOWNARROW_HLT", args: "('COLLECTION_MT_context_menu_instance_offset', icon='DOWNARROW_HLT', text='')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("collection", "context.collection"), ("row", "layout.row(align=True)")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "COLLECTION_PT_lineart_collection", bases: &["CollectionButtonsPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "Line Art",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Line Art'"), ("bl_order", "10")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "row.prop", "layout.prop", "layout.column", "col.row", "range", "row.prop", "col.row", "layout.row", "row.prop", "row.row", "subrow.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "row", target: "lineart_usage", text: "", icon: "", args: "(collection, 'lineart_usage')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "lineart_use_intersection_mask", text: "Collection Mask", icon: "", args: "(collection, 'lineart_use_intersection_mask', text='Collection Mask')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "col", target: "collection.lineart_use_intersection_mask", text: "", icon: "", args: "collection.lineart_use_intersection_mask" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True, heading='Masks')" },
                LayoutNode { kind: "prop", receiver: "row", target: "lineart_intersection_mask", text: " ", icon: "", args: "(collection, 'lineart_intersection_mask', index=i, text=' ', toggle=True)" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Intersection Priority')" },
                LayoutNode { kind: "prop", receiver: "row", target: "use_lineart_intersection_priority", text: "", icon: "", args: "(collection, 'use_lineart_intersection_priority', text='')" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "subrow", target: "collection.use_lineart_intersection_priority", text: "", icon: "", args: "collection.use_lineart_intersection_priority" },
                LayoutNode { kind: "prop", receiver: "subrow", target: "lineart_intersection_priority", text: "", icon: "", args: "(collection, 'lineart_intersection_priority', text='')" },
            ],
            checks: &[("i", "Eq 3")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("collection", "context.collection"), ("row", "layout.row()"), ("col", "layout.column(align=True)"), ("col.active", "collection.lineart_use_intersection_mask"), ("row", "col.row(align=True, heading='Masks')"), ("for i", "range(8)"), ("row", "col.row(align=True)"), ("row", "layout.row(heading='Intersection Priority')"), ("subrow", "row.row()"), ("subrow.active", "collection.use_lineart_intersection_priority")],
            returns: &[], control_flow: &["for", "if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "COLLECTION_PT_collection_custom_props", bases: &["CollectionButtonsPanel", "PropertyPanel", "Panel"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("_context_path", "'collection'"), ("_property_type", "Collection")],
        properties: &[],
        methods: &[],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "lineart_make_line_type_entry", args: &["col", "line_type", "text_disp", "expand", "search_from"], decorators: &[],
        calls: &["col.prop", "col.prop_search", "col.prop_search"],
        layout: &[
            LayoutNode { kind: "prop", receiver: "col", target: "use", text: "text_disp", icon: "", args: "(line_type, 'use', text=text_disp)" },
            LayoutNode { kind: "prop_search", receiver: "col", target: "", text: "", icon: "GREASEPENCIL", args: "(line_type, 'layer', search_from, 'layers', icon='GREASEPENCIL')" },
            LayoutNode { kind: "prop_search", receiver: "col", target: "", text: "", icon: "SHADING_TEXTURE", args: "(line_type, 'material', search_from, 'materials', icon='SHADING_TEXTURE')" },
        ],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &["if"], nested_functions: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["COLLECTION_MT_context_menu_instance_offset", "COLLECTION_PT_collection_flags", "COLLECTION_PT_viewlayer_flags", "COLLECTION_PT_instancing", "COLLECTION_PT_lineart_collection", "COLLECTION_PT_collection_custom_props", "COLLECTION_PT_importer", "COLLECTION_PT_exporters"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(COLLECTION_MT_context_menu_instance_offset, COLLECTION_PT_collection_flags, COLLECTION_PT_viewlayer_flags, COLLECTION_PT_instancing, COLLECTION_PT_lineart_collection, COLLECTION_PT_collection_custom_props, COLLECTION_PT_importer, COLLECTION_PT_exporters)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 9); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 1); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "CollectionButtonsPanel"); assert!(class_by_name("CollectionButtonsPanel").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "COLLECTION_PT_collection_custom_props"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 39); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_collection.py"); assert_eq!(ORIGINAL_LINES, 157); }
}
