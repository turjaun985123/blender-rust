//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/node_add_menu.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/node_add_menu.py";
pub const ORIGINAL_LINES: u32 = 602;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Menu", "bpy.app.translations: pgettext_n as n_, pgettext_iface as iface_, contexts as i18n_contexts"];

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
        name: "NodeMenu", bases: &["Menu"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "A base-class defining the shared methods for AddNodeMenu and SwapNodeMenu."), ("draw_assets", "bool"), ("use_transform", "bool"), ("main_operator_id", "str"), ("zone_operator_id", "str"), ("new_empty_group_operator_id", "str"), ("root_asset_menu", "str"), ("pathing_dict", "dict[str, str]")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.space_data.type", "Eq 'NODE_EDITOR'")], assignments: &[],
            returns: &["context.space_data.type == 'NODE_EDITOR'"], control_flow: &[], nested_functions: &[] },
        MethodDef { name: "node_operator", args: &["cls", "layout", "node_type", "label=None", "poll=None", "search_weight=0.0", "translate=True", "sync_sockets=False"], decorators: &["classmethod"],
            calls: &["bpy.types.Node.bl_rna_get_subclass", "n_", "layout.operator", "hasattr"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "cls.main_operator_id", text: "label", icon: "", args: "(cls.main_operator_id, text=label, text_ctxt=translation_context, translate=translate, search_weight=search_weight)" },
            ],
            checks: &[("poll", "Is True"), ("poll", "Is None")], assignments: &[("bl_rna", "bpy.types.Node.bl_rna_get_subclass(node_type)"), ("label", "bl_rna.name if bl_rna else n_('Unknown')"), ("translate", "True"), ("translation_context", "bl_rna.translation_context if bl_rna else i18n_contexts.default"), ("props", "layout.operator(cls.main_operator_id, text=label, text_ctxt=translation_context, translate=translate, search_weight=search_weight)"), ("props.type", "node_type"), ("props.sync_sockets", "sync_sockets"), ("props.use_transform", "cls.use_transform")],
            returns: &["props", "None"], control_flow: &["if"], nested_functions: &[] },
        MethodDef { name: "node_operator_with_searchable_enum", args: &["cls", "context", "layout", "node_idname", "property_name", "search_weight=0.0", "defaults_callback=None", "ignore_values=set()", "sync_sockets=False"], decorators: &["classmethod"],
            calls: &["operators.append", "cls.node_operator", "getattr", "getattr", "cls.node_operator", "'{:s} ▸ {:s}'.format", "iface_", "iface_", "props.settings.add", "repr", "defaults_callback", "operators.append", "hasattr"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "cls", target: "", text: "", icon: "", args: "(layout, node_idname, search_weight=search_weight, sync_sockets=sync_sockets)" },
                LayoutNode { kind: "node_operator", receiver: "cls", target: "", text: "", icon: "", args: "(layout, node_idname, label='{:s} ▸ {:s}'.format(iface_(node_type.bl_rna.name), iface_(item.name, translation_context)), translate=False, search_weight=search_weight, sync_sockets=sync_sockets)" },
            ],
            checks: &[("item.identifier", "In ignore_values"), ("defaults_callback", "IsNot None")], assignments: &[("operators", "[]"), ("node_type", "getattr(bpy.types, node_idname)"), ("translation_context", "node_type.bl_rna.properties[property_name].translation_context"), ("for item", "node_type.bl_rna.properties[property_name].enum_items_static"), ("props", "cls.node_operator(layout, node_idname, label='{:s} ▸ {:s}'.format(iface_(node_type.bl_rna.name), iface_(item.name, translation_context)), translate=False, search_weight=search_weight, sync_sockets=sync_sockets)"), ("prop", "props.settings.add()"), ("prop.name", "property_name"), ("prop.value", "repr(item.identifier)"), ("for props", "operators"), ("props.use_transform", "cls.use_transform")],
            returns: &["operators"], control_flow: &["if", "for"], nested_functions: &[] },
        MethodDef { name: "node_operator_with_searchable_enum_socket", args: &["cls", "context", "layout", "node_idname", "socket_identifier", "enum_names", "search_weight=0.0"], decorators: &["classmethod"],
            calls: &["operators.append", "cls.node_operator", "getattr", "getattr", "cls.node_operator", "'{:s} ▸ {:s}'.format", "iface_", "iface_", "props.settings.add", "'inputs[\"{:s}\"].default_value'.format", "bpy.utils.escape_identifier", "repr", "operators.append", "hasattr"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "cls", target: "", text: "", icon: "", args: "(layout, node_idname, search_weight=search_weight)" },
                LayoutNode { kind: "node_operator", receiver: "cls", target: "", text: "", icon: "", args: "(layout, node_idname, label='{:s} ▸ {:s}'.format(iface_(node_type.bl_rna.name), iface_(enum_name)), translate=False, search_weight=search_weight)" },
            ],
            checks: &[], assignments: &[("operators", "[]"), ("node_type", "getattr(bpy.types, node_idname)"), ("for enum_name", "enum_names"), ("props", "cls.node_operator(layout, node_idname, label='{:s} ▸ {:s}'.format(iface_(node_type.bl_rna.name), iface_(enum_name)), translate=False, search_weight=search_weight)"), ("prop", "props.settings.add()"), ("prop.name", "'inputs[\"{:s}\"].default_value'.format(bpy.utils.escape_identifier(socket_identifier))"), ("prop.value", "repr(enum_name)"), ("for props", "operators"), ("props.use_transform", "cls.use_transform")],
            returns: &["operators"], control_flow: &["if", "for"], nested_functions: &[] },
        MethodDef { name: "node_operator_with_outputs", args: &["cls", "context", "layout", "node_type", "subnames", "label=None", "poll=None", "search_weight=0.0"], decorators: &["classmethod"],
            calls: &["bpy.types.Node.bl_rna_get_subclass", "operators.append", "cls.node_operator", "getattr", "cls.node_operator", "'{:s} ▸ {:s}'.format", "iface_", "iface_", "operators.append", "hasattr"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "cls", target: "", text: "", icon: "", args: "(layout, node_type, label=label, search_weight=search_weight)" },
                LayoutNode { kind: "node_operator", receiver: "cls", target: "", text: "", icon: "", args: "(layout, node_type, label='{:s} ▸ {:s}'.format(iface_(label), iface_(subname)), search_weight=search_weight, translate=False)" },
            ],
            checks: &[("poll", "IsNot None"), ("poll", "Is False")], assignments: &[("bl_rna", "bpy.types.Node.bl_rna_get_subclass(node_type)"), ("label", "bl_rna.name if bl_rna else 'Unknown'"), ("operators", "[]"), ("for subname", "subnames"), ("item_props", "cls.node_operator(layout, node_type, label='{:s} ▸ {:s}'.format(iface_(label), iface_(subname)), search_weight=search_weight, translate=False)"), ("item_props.visible_output", "subname"), ("for props", "operators"), ("props.use_transform", "cls.use_transform")],
            returns: &["None", "operators"], control_flow: &["if", "for"], nested_functions: &[] },
        MethodDef { name: "color_mix_node", args: &["cls", "context", "layout", "search_weight=0.0"], decorators: &["classmethod"],
            calls: &["iface_", "cls.node_operator", "props.settings.add", "operators.append", "getattr", "cls.node_operator", "'{:s} ▸ {:s}'.format", "iface_", "props.settings.add", "props.settings.add", "repr", "color_mix_node_defaults", "operators.append", "hasattr"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "cls", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeMix', label=label, translate=False, search_weight=search_weight)" },
                LayoutNode { kind: "node_operator", receiver: "cls", target: "", text: "", icon: "", args: "(layout, 'ShaderNodeMix', label='{:s} ▸ {:s}'.format(label, iface_(item.name, translation_context)), translate=False, search_weight=search_weight)" },
            ],
            checks: &[], assignments: &[("label", "iface_('Mix Color')"), ("operators", "[]"), ("props", "cls.node_operator(layout, 'ShaderNodeMix', label=label, translate=False, search_weight=search_weight)"), ("ops", "props.settings.add()"), ("ops.name", "'data_type'"), ("ops.value", "\"'RGBA'\""), ("translation_context", "bpy.types.ShaderNodeMix.bl_rna.properties['blend_type'].translation_context"), ("for item", "bpy.types.ShaderNodeMix.bl_rna.properties['blend_type'].enum_items_static"), ("props", "cls.node_operator(layout, 'ShaderNodeMix', label='{:s} ▸ {:s}'.format(label, iface_(item.name, translation_context)), translate=False, search_weight=search_weight)"), ("prop", "props.settings.add()"), ("prop.name", "'data_type'"), ("prop.value", "\"'RGBA'\""), ("prop", "props.settings.add()"), ("prop.name", "'blend_type'"), ("prop.value", "repr(item.identifier)"), ("for props", "operators"), ("props.use_transform", "cls.use_transform")],
            returns: &["operators"], control_flow: &["if", "for"], nested_functions: &[] },
        MethodDef { name: "evaluate_closure_node", args: &["self", "context", "layout"], decorators: &[],
            calls: &["props.settings.add", "repr", "self.node_operator_with_searchable_enum"],
            layout: &[
                LayoutNode { kind: "node_operator_with_searchable_enum", receiver: "self", target: "", text: "", icon: "", args: "(context, layout, 'NodeEvaluateClosure', 'closure_socket_type', ignore_values={'NONE'}, sync_sockets=True, defaults_callback=set_props)" },
            ],
            checks: &[], assignments: &[("prop", "props.settings.add()"), ("prop.name", "'width'"), ("prop.value", "repr(240)")],
            returns: &[], control_flow: &[], nested_functions: &["set_props(identifier, props)"] },
        MethodDef { name: "typed_bundle", args: &["cls", "layout", "label"], decorators: &["classmethod"],
            calls: &["layout.operator", "hasattr"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "cls.typed_bundle_operator_id", text: "label", icon: "", args: "(cls.typed_bundle_operator_id, text=label, text_ctxt=i18n_contexts.default)" },
            ],
            checks: &[], assignments: &[("props", "layout.operator(cls.typed_bundle_operator_id, text=label, text_ctxt=i18n_contexts.default)"), ("props.use_transform", "cls.use_transform")],
            returns: &["props"], control_flow: &["if"], nested_functions: &[] },
        MethodDef { name: "new_empty_group", args: &["cls", "layout"], decorators: &["classmethod"],
            calls: &["layout.operator", "hasattr"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "cls.new_empty_group_operator_id", text: "New Group", icon: "ADD", args: "(cls.new_empty_group_operator_id, text='New Group', text_ctxt=i18n_contexts.default, icon='ADD')" },
            ],
            checks: &[], assignments: &[("props", "layout.operator(cls.new_empty_group_operator_id, text='New Group', text_ctxt=i18n_contexts.default, icon='ADD')"), ("props.use_transform", "cls.use_transform")],
            returns: &["props"], control_flow: &["if"], nested_functions: &[] },
        MethodDef { name: "draw_group_menu", args: &["cls", "context", "layout"], decorators: &["classmethod"],
            calls: &["cls.new_empty_group", "all_node_groups.values", "layout.separator", "cls.node_operator", "cls.node_operator", "group.contains_tree", "group.name.startswith", "local_groups.append", "layout.separator", "cls.draw_menu", "layout.separator", "cls.draw_group"],
            layout: &[
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "node_operator", receiver: "cls", target: "", text: "", icon: "", args: "(layout, 'NodeGroupInput')" },
                LayoutNode { kind: "node_operator", receiver: "cls", target: "", text: "", icon: "", args: "(layout, 'NodeGroupOutput')" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            ],
            checks: &[("node_tree", "In all_node_groups.values()"), ("group.bl_idname", "NotEq node_tree.bl_idname"), ("group.library", "IsNot None")], assignments: &[("space_node", "context.space_data"), ("node_tree", "space_node.edit_tree"), ("all_node_groups", "context.blend_data.node_groups"), ("prefs", "bpy.context.preferences"), ("show_hidden", "prefs.show_hidden_ids"), ("local_groups", "[]"), ("has_non_local_groups", "False"), ("for group", "context.blend_data.node_groups"), ("has_non_local_groups", "True"), ("for group", "local_groups")],
            returns: &[], control_flow: &["if", "for"], nested_functions: &[] },
        MethodDef { name: "draw_linked_groups", args: &["cls", "context", "layout"], decorators: &["classmethod"],
            calls: &["group.name.startswith", "cls.draw_group"],
            layout: &[],
            checks: &[("group.library", "Is None"), ("group.bl_idname", "NotEq node_tree.bl_idname")], assignments: &[("space_node", "context.space_data"), ("node_tree", "space_node.edit_tree"), ("prefs", "bpy.context.preferences"), ("show_hidden", "prefs.show_hidden_ids"), ("for group", "context.blend_data.node_groups")],
            returns: &[], control_flow: &["for", "if"], nested_functions: &[] },
        MethodDef { name: "draw_group", args: &["cls", "context", "layout", "group"], decorators: &["classmethod"],
            calls: &["cls.node_operator", "props.settings.add", "'bpy.data.node_groups[{!r}]'.format", "props.settings.add", "repr", "props.settings.add", "repr", "hasattr"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "cls", target: "", text: "", icon: "", args: "(layout, node_tree_group_type[group.bl_idname], label=group.name, search_weight=search_weight)" },
            ],
            checks: &[], assignments: &[("search_weight", "-1.0 if group.is_linked_packed else 0.0"), ("props", "cls.node_operator(layout, node_tree_group_type[group.bl_idname], label=group.name, search_weight=search_weight)"), ("ops", "props.settings.add()"), ("ops.name", "'node_tree'"), ("ops.value", "'bpy.data.node_groups[{!r}]'.format(group.name)"), ("ops", "props.settings.add()"), ("ops.name", "'width'"), ("ops.value", "repr(group.default_group_node_width)"), ("ops", "props.settings.add()"), ("ops.name", "'name'"), ("ops.value", "repr(group.name)"), ("props.use_transform", "cls.use_transform")],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        MethodDef { name: "draw_menu", args: &["cls", "layout", "path"], decorators: &["classmethod"],
            calls: &["ValueError", "'`pathing_dict` was not set for {!s}'.format", "layout.menu"],
            layout: &[
                LayoutNode { kind: "menu", receiver: "layout", target: "cls.pathing_dict[path]", text: "", icon: "", args: "(cls.pathing_dict[path])" },
            ],
            checks: &[("cls.pathing_dict", "Is None")], assignments: &[],
            returns: &["raise ValueError('`pathing_dict` was not set for {!s}'.format(cls))"], control_flow: &["if"], nested_functions: &[] },
        MethodDef { name: "simulation_zone", args: &["cls", "layout", "label"], decorators: &["classmethod"],
            calls: &["layout.operator", "iface_", "hasattr"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "cls.zone_operator_id", text: "iface_(label)", icon: "", args: "(cls.zone_operator_id, text=iface_(label), translate=False)" },
            ],
            checks: &[], assignments: &[("props", "layout.operator(cls.zone_operator_id, text=iface_(label), translate=False)"), ("props.input_node_type", "'GeometryNodeSimulationInput'"), ("props.output_node_type", "'GeometryNodeSimulationOutput'"), ("props.add_default_geometry_link", "True"), ("props.use_transform", "cls.use_transform")],
            returns: &["props"], control_flow: &["if"], nested_functions: &[] },
        MethodDef { name: "repeat_zone", args: &["cls", "layout", "label"], decorators: &["classmethod"],
            calls: &["layout.operator", "iface_", "hasattr"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "cls.zone_operator_id", text: "iface_(label)", icon: "", args: "(cls.zone_operator_id, text=iface_(label), translate=False)" },
            ],
            checks: &[], assignments: &[("props", "layout.operator(cls.zone_operator_id, text=iface_(label), translate=False)"), ("props.input_node_type", "'GeometryNodeRepeatInput'"), ("props.output_node_type", "'GeometryNodeRepeatOutput'"), ("props.add_default_geometry_link", "True"), ("props.use_transform", "cls.use_transform")],
            returns: &["props"], control_flow: &["if"], nested_functions: &[] },
        MethodDef { name: "for_each_element_zone", args: &["cls", "layout", "label"], decorators: &["classmethod"],
            calls: &["layout.operator", "iface_", "hasattr"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "cls.zone_operator_id", text: "iface_(label)", icon: "", args: "(cls.zone_operator_id, text=iface_(label), translate=False)" },
            ],
            checks: &[], assignments: &[("props", "layout.operator(cls.zone_operator_id, text=iface_(label), translate=False)"), ("props.input_node_type", "'GeometryNodeForeachGeometryElementInput'"), ("props.output_node_type", "'GeometryNodeForeachGeometryElementOutput'"), ("props.add_default_geometry_link", "False"), ("props.use_transform", "cls.use_transform")],
            returns: &["props"], control_flow: &["if"], nested_functions: &[] },
        MethodDef { name: "closure_zone", args: &["cls", "layout", "label"], decorators: &["classmethod"],
            calls: &["layout.operator", "iface_", "hasattr"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "cls.zone_operator_id", text: "iface_(label)", icon: "", args: "(cls.zone_operator_id, text=iface_(label), translate=False)" },
            ],
            checks: &[], assignments: &[("props", "layout.operator(cls.zone_operator_id, text=iface_(label), translate=False)"), ("props.input_node_type", "'NodeClosureInput'"), ("props.output_node_type", "'NodeClosureOutput'"), ("props.add_default_geometry_link", "False"), ("props.use_transform", "cls.use_transform")],
            returns: &["props"], control_flow: &["if"], nested_functions: &[] },
        MethodDef { name: "draw_root_assets", args: &["cls", "layout"], decorators: &["classmethod"],
            calls: &["layout.menu_contents"],
            layout: &[
                LayoutNode { kind: "menu_contents", receiver: "layout", target: "", text: "", icon: "", args: "(cls.root_asset_menu)" },
            ],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "AddNodeMenu", bases: &["NodeMenu"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("draw_assets", "True"), ("use_transform", "True"), ("main_operator_id", "'node.add_node'"), ("zone_operator_id", "'node.add_zone'"), ("new_empty_group_operator_id", "'node.add_empty_group'"), ("typed_bundle_operator_id", "'node.add_typed_bundle'"), ("root_asset_menu", "'NODE_MT_node_add_root_catalogs'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_assets_for_catalog", args: &["cls", "layout", "catalog_path"], decorators: &["classmethod"],
            calls: &["layout.template_node_asset_menu_items"],
            layout: &[
                LayoutNode { kind: "template_node_asset_menu_items", receiver: "layout", target: "", text: "", icon: "", args: "(catalog_path=catalog_path, operator='ADD')" },
            ],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "SwapNodeMenu", bases: &["NodeMenu"], decorators: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("draw_assets", "True"), ("main_operator_id", "'node.swap_node'"), ("zone_operator_id", "'node.swap_zone'"), ("new_empty_group_operator_id", "'node.swap_empty_group'"), ("typed_bundle_operator_id", "'node.swap_typed_bundle'"), ("root_asset_menu", "'NODE_MT_node_swap_root_catalogs'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_assets_for_catalog", args: &["cls", "layout", "catalog_path"], decorators: &["classmethod"],
            calls: &["layout.template_node_asset_menu_items"],
            layout: &[
                LayoutNode { kind: "template_node_asset_menu_items", receiver: "layout", target: "", text: "", icon: "", args: "(catalog_path=catalog_path, operator='SWAP')" },
            ],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &["if"], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_group_base", bases: &["NodeMenu"], decorators: &[],
        bl_idname: "", bl_label: "Group",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Group'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.draw_group_menu", "self.draw_assets_for_catalog"],
            layout: &[],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_linked_group_base", bases: &["NodeMenu"], decorators: &[],
        bl_idname: "", bl_label: "Linked",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Linked'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.draw_linked_groups"],
            layout: &[],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
    ClassDef {
        name: "NODE_MT_layout_base", bases: &["NodeMenu"], decorators: &[],
        bl_idname: "", bl_label: "Layout",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Layout'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.node_operator", "self.node_operator", "self.node_operator", "self.draw_assets_for_catalog"],
            layout: &[
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'NodeComment')" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'NodeFrame', search_weight=-1)" },
                LayoutNode { kind: "node_operator", receiver: "self", target: "", text: "", icon: "", args: "(layout, 'NodeReroute')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout")],
            returns: &[], control_flow: &[], nested_functions: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "set_socket_default_value", args: &["settings", "socket_identifier", "socket_default_value"], decorators: &[],
        calls: &["settings.add", "'inputs[\"{:s}\"].default_value'.format"],
        layout: &[],
        checks: &[], assignments: &[("prop", "settings.add()"), ("prop.name", "'inputs[\"{:s}\"].default_value'.format(socket_identifier)"), ("prop.value", "socket_default_value")],
        returns: &["prop"], control_flow: &[], nested_functions: &[] },
    MethodDef { name: "color_mix_node_defaults", args: &["enum_identifier", "props"], decorators: &[],
        calls: &["set_socket_default_value"],
        layout: &[],
        checks: &[("enum_identifier", "Eq 'MIX'")], assignments: &[],
        returns: &[], control_flow: &["if"], nested_functions: &[] },
    MethodDef { name: "set_math_node_default_props", args: &["enum_identifier", "props"], decorators: &[],
        calls: &["set_socket_default_value", "set_socket_default_value", "set_socket_default_value", "set_socket_default_value", "set_socket_default_value", "set_socket_default_value", "set_socket_default_value", "set_socket_default_value"],
        layout: &[],
        checks: &[("enum_identifier", "In ('MULTIPLY', 'POWER', 'MODULO', 'FLOORED_MODULO', 'ARCTAN2')"), ("enum_identifier", "Eq 'ADD'"), ("enum_identifier", "Eq 'SUBTRACT'"), ("enum_identifier", "Eq 'MULTIPLY_ADD'")], assignments: &[],
        returns: &[], control_flow: &["if"], nested_functions: &[] },
    MethodDef { name: "set_int_math_node_default_props", args: &["enum_identifier", "props"], decorators: &[],
        calls: &["set_socket_default_value", "set_socket_default_value", "set_socket_default_value", "set_socket_default_value"],
        layout: &[],
        checks: &[("enum_identifier", "In ('MULTIPLY', 'DIVIDE', 'DIVIDE_ROUND', 'DIVIDE_FLOOR', 'DIVIDE_CEIL', 'FLOORED_MODULO', 'MODULO')"), ("enum_identifier", "Eq 'MULTIPLY_ADD'")], assignments: &[],
        returns: &[], control_flow: &["if"], nested_functions: &[] },
    MethodDef { name: "set_vector_math_node_defaults", args: &["enum_identifier", "props"], decorators: &[],
        calls: &["set_socket_default_value", "set_socket_default_value", "set_socket_default_value", "set_socket_default_value", "set_socket_default_value", "set_socket_default_value"],
        layout: &[],
        checks: &[("enum_identifier", "In ('MULTIPLY', 'DIVIDE', 'POWER', 'MODULO')"), ("enum_identifier", "Eq 'SUBTRACT'"), ("enum_identifier", "Eq 'MULTIPLY_ADD'")], assignments: &[],
        returns: &[], control_flow: &["if"], nested_functions: &[] },
    MethodDef { name: "generate_menu", args: &["bl_idname: str", "template: Menu", "layout_base: Menu", "pathing_dict: dict=None"], decorators: &[],
        calls: &["type"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &["type(bl_idname, (template, layout_base), {'bl_idname': bl_idname, 'pathing_dict': pathing_dict})"], control_flow: &[], nested_functions: &[] },
    MethodDef { name: "generate_menus", args: &["menus: dict", "template: Menu", "base_dict: dict"], decorators: &[],
        calls: &["copy.copy", "tuple", "generate_menu", "menus.items", "generate_pathing_dict"],
        layout: &[],
        checks: &[], assignments: &[("pathing_dict", "copy.copy(base_dict)"), ("menus", "tuple((generate_menu(bl_idname, template, layout_base, pathing_dict) for bl_idname, layout_base in menus.items()))"), ("for (bl_idname, layout_base)", "menus.items()")],
        returns: &["menus"], control_flow: &[], nested_functions: &[] },
    MethodDef { name: "generate_pathing_dict", args: &["pathing_dict", "menus"], decorators: &[],
        calls: &["hasattr"],
        layout: &[],
        checks: &[], assignments: &[("for menu", "menus"), ("menu_path", "menu.menu_path"), ("menu_path", "menu.bl_label"), ("pathing_dict[menu_path]", "menu.bl_idname")],
        returns: &[], control_flow: &["for", "if"], nested_functions: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["generate_menu('NODE_MT_group_add', template=AddNodeMenu, layout_base=NODE_MT_group_base, pathing_dict=add_base_pathing_dict)", "generate_menu('NODE_MT_group_swap', template=SwapNodeMenu, layout_base=NODE_MT_group_base, pathing_dict=swap_base_pathing_dict)", "generate_menu('NODE_MT_linked_group_add', template=AddNodeMenu, layout_base=NODE_MT_linked_group_base, pathing_dict=add_base_pathing_dict)", "generate_menu('NODE_MT_linked_group_swap', template=SwapNodeMenu, layout_base=NODE_MT_linked_group_base, pathing_dict=swap_base_pathing_dict)", "generate_menu('NODE_MT_category_layout', template=AddNodeMenu, layout_base=NODE_MT_layout_base, pathing_dict=add_base_pathing_dict)", "generate_menu('NODE_MT_layout_swap', template=SwapNodeMenu, layout_base=NODE_MT_layout_base, pathing_dict=swap_base_pathing_dict)"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("__all__", "('set_math_node_default_props', 'set_int_math_node_default_props', 'set_vector_math_node_defaults')"), ("add_base_pathing_dict", "{'Group': 'NODE_MT_group_add', 'Group/Linked': 'NODE_MT_linked_group_add', 'Layout': 'NODE_MT_category_layout'}"), ("swap_base_pathing_dict", "{'Group': 'NODE_MT_group_swap', 'Group/Linked': 'NODE_MT_linked_group_swap', 'Layout': 'NODE_MT_layout_swap'}"), ("classes", "(generate_menu('NODE_MT_group_add', template=AddNodeMenu, layout_base=NODE_MT_group_base, pathing_dict=add_base_pathing_dict), generate_menu('NODE_MT_group_swap', template=SwapNodeMenu, layout_base=NODE_MT_group_base, pathing_dict=swap_base_pathing_dict), generate_menu('NODE_MT_linked_group_add', template=AddNodeMenu, layout_base=NODE_MT_linked_group_base, pathing_dict=add_base_pathing_dict), generate_menu('NODE_MT_linked_group_swap', template=SwapNodeMenu, layout_base=NODE_MT_linked_group_base, pathing_dict=swap_base_pathing_dict), generate_menu('NODE_MT_category_layout', template=AddNodeMenu, layout_base=NODE_MT_layout_base, pathing_dict=add_base_pathing_dict), generate_menu('NODE_MT_layout_swap', template=SwapNodeMenu, layout_base=NODE_MT_layout_base, pathing_dict=swap_base_pathing_dict))")];
pub const SCRIPT_CALLS: &[&str] = &["register_class(cls)"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 6); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 8); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "NodeMenu"); assert!(class_by_name("NodeMenu").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "NODE_MT_layout_base"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 29); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/node_add_menu.py"); assert_eq!(ORIGINAL_LINES, 602); }
}
