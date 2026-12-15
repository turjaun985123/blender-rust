//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_material_gpencil.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_material_gpencil.py";
pub const ORIGINAL_LINES: u32 = 357;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy grease-pencil material objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Menu, Panel, UIList", "rna_prop_ui: PropertyPanel", "bl_ui.utils: PresetPanel", "bl_ui.space_properties: PropertiesAnimationMixin", "bl_ui.properties_grease_pencil_common: GreasePencilMaterialsPanel"];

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
        name: "GREASE_PENCIL_MT_material_context_menu", bases: &["Menu"],
        bl_idname: "", bl_label: "Material Specials",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Material Specials")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.operator", "layout.operator", "layout.separator", "layout.operator", "layout.operator", "layout.operator", "layout.operator"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.material_reveal", text: "Show All", icon: "RESTRICT_VIEW_OFF", args: "('grease_pencil.material_reveal', icon='RESTRICT_VIEW_OFF', text='Show All')" },
                LayoutNode { kind: "set:invert", receiver: "layout.operator('grease_pencil.material_hide', icon='RESTRICT_VIEW_ON', text='Hide Others')", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.material_hide", text: "Hide Others", icon: "RESTRICT_VIEW_ON", args: "('grease_pencil.material_hide', icon='RESTRICT_VIEW_ON', text='Hide Others')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.material_lock_all", text: "Lock All", icon: "LOCKED", args: "('grease_pencil.material_lock_all', icon='LOCKED', text='Lock All')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.material_unlock_all", text: "Unlock All", icon: "UNLOCKED", args: "('grease_pencil.material_unlock_all', icon='UNLOCKED', text='Unlock All')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.material_lock_unselected", text: "Lock Unselected", icon: "", args: "('grease_pencil.material_lock_unselected', text='Lock Unselected')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.material_lock_unused", text: "Lock Unused", icon: "", args: "('grease_pencil.material_lock_unused', text='Lock Unused')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:only_active", receiver: "layout.operator('grease_pencil.material_copy_to_object', text='Copy Material to Selected')", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.material_copy_to_object", text: "Copy Material to Selected", icon: "", args: "('grease_pencil.material_copy_to_object', text='Copy Material to Selected')" },
                LayoutNode { kind: "set:only_active", receiver: "layout.operator('grease_pencil.material_copy_to_object', text='Copy All Materials to Selected')", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "operator", receiver: "layout", target: "grease_pencil.material_copy_to_object", text: "Copy All Materials to Selected", icon: "", args: "('grease_pencil.material_copy_to_object', text='Copy All Materials to Selected')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.material_slot_remove_unused", text: "", icon: "", args: "('object.material_slot_remove_unused')" },
                LayoutNode { kind: "operator", receiver: "layout", target: "object.material_slot_remove_all", text: "", icon: "", args: "('object.material_slot_remove_all')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.operator('grease_pencil.material_hide', icon='RESTRICT_VIEW_ON', text='Hide Others').invert", "True"), ("layout.operator('grease_pencil.material_copy_to_object', text='Copy Material to Selected').only_active", "True"), ("layout.operator('grease_pencil.material_copy_to_object', text='Copy All Materials to Selected').only_active", "False")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "GPENCIL_UL_matslots", bases: &["UIList"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_item", args: &["self", "_context", "layout", "_data", "item", "icon", "_active_data", "_active_propname", "_index"], decorators: &[],
            calls: &["layout.row", "row.label", "layout.row", "row.prop", "layout.row", "row.prop", "row.prop", "row.prop"],
            layout: &[
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "label", receiver: "row", target: "", text: "", icon: "", args: "(text='', icon_value=icon)" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:enabled", receiver: "row", target: "not gpcolor.lock", text: "", icon: "", args: "not gpcolor.lock" },
                LayoutNode { kind: "prop", receiver: "row", target: "name", text: "", icon: "NONE", args: "(ma, 'name', text='', emboss=False, icon='NONE')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "row", target: "ghost", text: "", icon: "icon", args: "(gpcolor, 'ghost', text='', icon=icon, emboss=False)" },
                LayoutNode { kind: "prop", receiver: "row", target: "hide", text: "", icon: "", args: "(gpcolor, 'hide', text='', emboss=False)" },
                LayoutNode { kind: "prop", receiver: "row", target: "lock", text: "", icon: "", args: "(gpcolor, 'lock', text='', emboss=False)" },
            ],
            checks: &[("ma", "Is None"), ("(gpcolor := ma.grease_pencil)", "Is None"), ("gpcolor.ghost", "Is True")], assignments: &[("slot", "item"), ("ma", "slot.material"), ("row", "layout.row(align=True)"), ("row", "layout.row(align=True)"), ("row.enabled", "not gpcolor.lock"), ("row", "layout.row(align=True)"), ("icon", "'ONIONSKIN_OFF'"), ("icon", "'ONIONSKIN_ON'")],
            returns: &["", ""], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "GPMaterialButtonsPanel", bases: &[],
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
            checks: &[], assignments: &[("ma", "context.material")],
            returns: &["ma and ma.grease_pencil"], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MATERIAL_PT_gpencil_slots", bases: &["GreasePencilMaterialsPanel", "Panel"],
        bl_idname: "", bl_label: "Grease Pencil Material Slots",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "material", bl_category: "",
        bl_parent_id: "", bl_options: &["HIDE_HEADER"],
        attrs: &[("bl_label", "Grease Pencil Material Slots"), ("bl_space_type", "PROPERTIES"), ("bl_region_type", "WINDOW"), ("bl_context", "material"), ("bl_options", "HIDE_HEADER")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.object.type", "Eq 'GREASEPENCIL'")], assignments: &[("ma", "context.material"), ("found_material", "ma and ma.grease_pencil"), ("found_object", "context.object and context.object.type == 'GREASEPENCIL'")],
            returns: &["found_material or found_object"], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MATERIAL_PT_gpencil_surface", bases: &["GPMaterialButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Surface",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Surface")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header_preset", args: &["self", "_context"], decorators: &[],
            calls: &["MATERIAL_PT_gpencil_material_presets.draw_panel_header"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &[],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MATERIAL_PT_gpencil_strokecolor", bases: &["GPMaterialButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Stroke",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "MATERIAL_PT_gpencil_surface", bl_options: &[],
        attrs: &[("bl_label", "Stroke"), ("bl_parent_id", "MATERIAL_PT_gpencil_surface")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &[],
            layout: &[
                LayoutNode { kind: "set:enabled", receiver: "self.layout", target: "not gpcolor.lock", text: "", icon: "", args: "not gpcolor.lock" },
            ],
            checks: &[("ma", "IsNot None"), ("ma.grease_pencil", "IsNot None")], assignments: &[("ma", "context.material"), ("gpcolor", "ma.grease_pencil"), ("self.layout.enabled", "not gpcolor.lock")],
            returns: &[], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop", "col.prop", "col.separator", "col.prop", "col.separator", "col.prop", "col.separator", "col.prop", "col.prop", "col.row", "row.column", "draw_image_settings", "col.separator", "col.row", "row.prop", "col.prop", "col.prop", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "mode", text: "", icon: "", args: "(gpcolor, 'mode')" },
                LayoutNode { kind: "prop", receiver: "col", target: "stroke_style", text: "Style", icon: "", args: "(gpcolor, 'stroke_style', text='Style')" },
                LayoutNode { kind: "prop", receiver: "col", target: "placement_mode", text: "", icon: "", args: "(gpcolor, 'placement_mode')" },
                LayoutNode { kind: "prop", receiver: "col", target: "placement_count", text: "", icon: "", args: "(gpcolor, 'placement_count')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "placement_density", text: "", icon: "", args: "(gpcolor, 'placement_density')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "placement_radius_spacing", text: "", icon: "", args: "(gpcolor, 'placement_radius_spacing')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "color", text: "Base Color", icon: "", args: "(gpcolor, 'color', text='Base Color')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_stroke_holdout", text: "", icon: "", args: "(gpcolor, 'use_stroke_holdout')" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "row", target: "mix_stroke_factor", text: "Blend", icon: "", args: "(gpcolor, 'mix_stroke_factor', text='Blend', slider=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "pixel_size", text: "UV Factor", icon: "", args: "(gpcolor, 'pixel_size', text='UV Factor')" },
                LayoutNode { kind: "prop", receiver: "col", target: "alignment_mode", text: "", icon: "", args: "(gpcolor, 'alignment_mode')" },
                LayoutNode { kind: "prop", receiver: "col", target: "alignment_rotation", text: "", icon: "", args: "(gpcolor, 'alignment_rotation')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_overlap_strokes", text: "", icon: "", args: "(gpcolor, 'use_overlap_strokes')" },
            ],
            checks: &[("ma", "IsNot None"), ("ma.grease_pencil", "IsNot None"), ("gpcolor.mode", "In {'DOTS', 'BOX'}"), ("gpcolor.placement_mode", "Eq 'COUNT'"), ("gpcolor.placement_mode", "Eq 'DENSITY'"), ("gpcolor.placement_mode", "Eq 'RADIUS'"), ("gpcolor.stroke_style", "Eq 'TEXTURE'"), ("gpcolor.stroke_style", "Eq 'TEXTURE'"), ("gpcolor.mode", "Eq 'LINE'"), ("gpcolor.mode", "In {'DOTS', 'BOX'}"), ("gpcolor.mode", "Eq 'LINE'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ma", "context.material"), ("gpcolor", "ma.grease_pencil"), ("col", "layout.column()"), ("row", "col.row()"), ("col", "row.column(align=True)"), ("row", "col.row()")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "MATERIAL_PT_gpencil_random", bases: &["GPMaterialButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Randomize",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "MATERIAL_PT_gpencil_strokecolor", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Randomize"), ("bl_parent_id", "MATERIAL_PT_gpencil_strokecolor"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("ma", "IsNot None"), ("gpcolor", "IsNot None"), ("gpcolor.mode", "In {'DOTS', 'BOX'}")], assignments: &[("ma", "context.material"), ("gpcolor", "ma.grease_pencil")],
            returns: &["gpcolor.mode in {'DOTS', 'BOX'}", "False"], control_flow: &["if"] },
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "layout", target: "use_randomization", text: "self.bl_label if self.is_popover else ''", icon: "", args: "(gpcolor, 'use_randomization', text=self.bl_label if self.is_popover else '')" },
            ],
            checks: &[("ma", "IsNot None"), ("gpcolor", "IsNot None")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ma", "context.material"), ("gpcolor", "ma.grease_pencil"), ("layout.use_property_split", "False")],
            returns: &[], control_flow: &["if", "ifexp"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop", "col.separator", "col.prop", "col.prop", "col.prop", "col.separator", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:enabled", receiver: "col", target: "gpcolor.use_randomization", text: "", icon: "", args: "gpcolor.use_randomization" },
                LayoutNode { kind: "prop", receiver: "col", target: "random_size_factor", text: "", icon: "", args: "(gpcolor, 'random_size_factor', slider=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "random_strength_factor", text: "", icon: "", args: "(gpcolor, 'random_strength_factor', slider=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "random_rotation_factor", text: "", icon: "", args: "(gpcolor, 'random_rotation_factor', slider=True)" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "random_hue_factor", text: "", icon: "", args: "(gpcolor, 'random_hue_factor', slider=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "random_saturation_factor", text: "", icon: "", args: "(gpcolor, 'random_saturation_factor', slider=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "random_value_factor", text: "", icon: "", args: "(gpcolor, 'random_value_factor', slider=True)" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "random_noise_scale", text: "", icon: "", args: "(gpcolor, 'random_noise_scale', slider=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "random_noise_seed", text: "", icon: "", args: "(gpcolor, 'random_noise_seed')" },
            ],
            checks: &[("ma", "IsNot None"), ("gpcolor", "IsNot None")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ma", "context.material"), ("gpcolor", "ma.grease_pencil"), ("col", "layout.column()"), ("col.enabled", "gpcolor.use_randomization")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "MATERIAL_PT_gpencil_fillcolor", bases: &["GPMaterialButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Fill",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "MATERIAL_PT_gpencil_surface", bl_options: &[],
        attrs: &[("bl_label", "Fill"), ("bl_parent_id", "MATERIAL_PT_gpencil_surface")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &[],
            layout: &[
                LayoutNode { kind: "set:enabled", receiver: "self.layout", target: "not gpcolor.lock", text: "", icon: "", args: "not gpcolor.lock" },
            ],
            checks: &[], assignments: &[("ma", "context.material"), ("gpcolor", "ma.grease_pencil"), ("self.layout.enabled", "not gpcolor.lock")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.template_color_ramp", "col.separator", "col.prop", "col.prop", "col.prop", "col.row", "row.prop", "col.prop", "col.prop", "col.prop", "draw_image_settings", "col.separator", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "fill_style", text: "Style", icon: "", args: "(gpcolor, 'fill_style', text='Style')" },
                LayoutNode { kind: "prop", receiver: "col", target: "fill_color", text: "Base Color", icon: "", args: "(gpcolor, 'fill_color', text='Base Color')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_fill_holdout", text: "", icon: "", args: "(gpcolor, 'use_fill_holdout')" },
                LayoutNode { kind: "prop", receiver: "col", target: "fill_color", text: "Base Color", icon: "", args: "(gpcolor, 'fill_color', text='Base Color')" },
                LayoutNode { kind: "prop", receiver: "col", target: "gradient_type", text: "", icon: "", args: "(gpcolor, 'gradient_type')" },
                LayoutNode { kind: "template_color_ramp", receiver: "col", target: "gpcolor", text: "", icon: "", args: "(gpcolor, 'gradient', expand=True)" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_fill_holdout", text: "", icon: "", args: "(gpcolor, 'use_fill_holdout')" },
                LayoutNode { kind: "prop", receiver: "col", target: "mix_factor", text: "Blend", icon: "", args: "(gpcolor, 'mix_factor', text='Blend', slider=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "texture_offset", text: "Location", icon: "", args: "(gpcolor, 'texture_offset', text='Location')" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:enabled", receiver: "row", target: "gpcolor.gradient_type == 'LINEAR'", text: "", icon: "", args: "gpcolor.gradient_type == 'LINEAR'" },
                LayoutNode { kind: "prop", receiver: "row", target: "texture_angle", text: "Rotation", icon: "", args: "(gpcolor, 'texture_angle', text='Rotation')" },
                LayoutNode { kind: "prop", receiver: "col", target: "texture_scale", text: "Scale", icon: "", args: "(gpcolor, 'texture_scale', text='Scale')" },
                LayoutNode { kind: "prop", receiver: "col", target: "fill_color", text: "Base Color", icon: "", args: "(gpcolor, 'fill_color', text='Base Color')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_fill_holdout", text: "", icon: "", args: "(gpcolor, 'use_fill_holdout')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "mix_factor", text: "Blend", icon: "", args: "(gpcolor, 'mix_factor', text='Blend', slider=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "texture_offset", text: "Location", icon: "", args: "(gpcolor, 'texture_offset', text='Location')" },
                LayoutNode { kind: "prop", receiver: "col", target: "texture_angle", text: "Rotation", icon: "", args: "(gpcolor, 'texture_angle', text='Rotation')" },
                LayoutNode { kind: "prop", receiver: "col", target: "texture_scale", text: "Scale", icon: "", args: "(gpcolor, 'texture_scale', text='Scale')" },
                LayoutNode { kind: "prop", receiver: "col", target: "texture_clamp", text: "Clip Image", icon: "", args: "(gpcolor, 'texture_clamp', text='Clip Image')" },
            ],
            checks: &[("gpcolor.fill_style", "Eq 'SOLID'"), ("gpcolor.fill_style", "Eq 'GRADIENT'"), ("gpcolor.gradient_type", "Eq 'LINEAR'"), ("gpcolor.fill_style", "Eq 'TEXTURE'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ma", "context.material"), ("gpcolor", "ma.grease_pencil"), ("col", "layout.column()"), ("row", "col.row()"), ("row.enabled", "gpcolor.gradient_type == 'LINEAR'")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "MATERIAL_PT_gpencil_animation", bases: &["GPMaterialButtonsPanel", "PropertiesAnimationMixin", "PropertyPanel", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("_animated_id_context_property", "material")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "MATERIAL_PT_gpencil_preview", bases: &["GPMaterialButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Preview",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Preview"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.template_preview"],
            layout: &[
                LayoutNode { kind: "template_preview", receiver: "self.layout", target: "ma", text: "", icon: "", args: "(ma)" },
            ],
            checks: &[], assignments: &[("ma", "context.material")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MATERIAL_PT_gpencil_custom_props", bases: &["GPMaterialButtonsPanel", "PropertyPanel", "Panel"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("COMPAT_ENGINES", "BLENDER_WORKBENCH"), ("_context_path", "object.active_material"), ("_property_type", "bpy.types.Material")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "MATERIAL_PT_gpencil_settings", bases: &["GPMaterialButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Settings",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Settings"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "prop", receiver: "layout", target: "pass_index", text: "", icon: "", args: "(gpcolor, 'pass_index')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("ma", "context.material"), ("gpcolor", "ma.grease_pencil")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "MATERIAL_PT_gpencil_material_presets", bases: &["PresetPanel", "Panel"],
        bl_idname: "", bl_label: "Material Presets",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Material Presets"), ("preset_subdir", "gpencil_material"), ("preset_operator", "script.execute_preset"), ("preset_add_operator", "scene.gpencil_material_preset_add")],
        properties: &[],
        methods: &[],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "draw_image_settings", args: &["layout", "gpcolor", "image", "image_name", "image_user"], decorators: &[],
        calls: &["layout.template_ID", "layout.prop", "layout.column", "col.row", "row.prop", "row.operator", "col.prop", "col.prop", "col.prop", "col.prop", "layout.template_colorspace_settings", "layout.prop"],
        layout: &[
            LayoutNode { kind: "template_ID", receiver: "layout", target: "gpcolor", text: "", icon: "", args: "(gpcolor, image_name, open='image.open')" },
            LayoutNode { kind: "prop", receiver: "layout", target: "source", text: "", icon: "", args: "(image, 'source')" },
            LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "prop", receiver: "row", target: "frame_duration", text: "", icon: "", args: "(image_user, 'frame_duration')" },
            LayoutNode { kind: "operator", receiver: "row", target: "IMAGE_OT_match_movie_length", text: "", icon: "FILE_REFRESH", args: "('IMAGE_OT_match_movie_length', icon='FILE_REFRESH', text='')" },
            LayoutNode { kind: "prop", receiver: "col", target: "frame_start", text: "", icon: "", args: "(image_user, 'frame_start')" },
            LayoutNode { kind: "prop", receiver: "col", target: "frame_offset", text: "", icon: "", args: "(image_user, 'frame_offset')" },
            LayoutNode { kind: "prop", receiver: "col", target: "use_cyclic", text: "", icon: "", args: "(image_user, 'use_cyclic')" },
            LayoutNode { kind: "prop", receiver: "col", target: "use_auto_refresh", text: "", icon: "", args: "(image_user, 'use_auto_refresh')" },
            LayoutNode { kind: "template_colorspace_settings", receiver: "layout", target: "image", text: "", icon: "", args: "(image, 'colorspace_settings')" },
            LayoutNode { kind: "prop", receiver: "layout", target: "alpha_mode", text: "", icon: "", args: "(image, 'alpha_mode')" },
        ],
        checks: &[("image.source", "In ['SEQUENCE', 'MOVIE']")], assignments: &[("col", "layout.column(align=True)"), ("row", "col.row()")],
        returns: &[], control_flow: &["if"] },
];
pub const REGISTERED_CLASSES: &[&str] = &["GPENCIL_UL_matslots", "GREASE_PENCIL_MT_material_context_menu", "MATERIAL_PT_gpencil_slots", "MATERIAL_PT_gpencil_preview", "MATERIAL_PT_gpencil_material_presets", "MATERIAL_PT_gpencil_surface", "MATERIAL_PT_gpencil_strokecolor", "MATERIAL_PT_gpencil_random", "MATERIAL_PT_gpencil_fillcolor", "MATERIAL_PT_gpencil_settings", "MATERIAL_PT_gpencil_animation", "MATERIAL_PT_gpencil_custom_props", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(GPENCIL_UL_matslots, GREASE_PENCIL_MT_material_context_menu, MATERIAL_PT_gpencil_slots, MATERIAL_PT_gpencil_preview, MATERIAL_PT_gpencil_material_presets, MATERIAL_PT_gpencil_surface, MATERIAL_PT_gpencil_strokecolor, MATERIAL_PT_gpencil_random, MATERIAL_PT_gpencil_fillcolor, MATERIAL_PT_gpencil_settings, MATERIAL_PT_gpencil_animation, MATERIAL_PT_gpencil_custom_props)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 13); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 1); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "GREASE_PENCIL_MT_material_context_menu"); assert!(class_by_name("GREASE_PENCIL_MT_material_context_menu").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_material_gpencil.py"); assert_eq!(ORIGINAL_LINES, 357); }
}
