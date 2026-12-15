//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/space_node.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), comparisons and call sequences are preserved as data
//! over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/space_node.py";
pub const ORIGINAL_LINES: u32 = 1300;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy node-tree/node objects and dynamic class cloning not modelled as host behaviour";

/// One node of a draw/layout tree, in source order. `args` keeps the full
/// argument list of the layout call as written in the source expression;
/// `set:<attr>` nodes record assignments to layout state (active, enabled,
/// operator_context, scale, ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutNode {
    pub kind: &'static str,
    pub receiver: &'static str,
    pub target: &'static str,
    pub text: &'static str,
    pub icon: &'static str,
    pub args: &'static str,
}

/// A declared RNA-style property with its declaration expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub args: &'static str,
}

/// A function or method: signature, ordered call sequence, layout tree,
/// comparisons, assignments, returns, control-flow constructs, nested
/// function names, local imports and every distinct string literal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodDef {
    pub owner: &'static str,
    pub name: &'static str,
    pub args: &'static [&'static str],
    pub decorators: &'static [&'static str],
    pub doc: &'static str,
    pub imports: &'static [&'static str],
    pub calls: &'static [&'static str],
    pub layout: &'static [LayoutNode],
    pub checks: &'static [(&'static str, &'static str)],
    pub assignments: &'static [(&'static str, &'static str)],
    pub returns: &'static [&'static str],
    pub control_flow: &'static [&'static str],
    pub nested: &'static [&'static str],
    pub strings: &'static [&'static str],
}

/// Registration record for one declared class. The `bl_*` fields are the
/// effective values after in-file base classes are taken into account;
/// `attrs` keeps the class's own assignments as expressions.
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
    pub bl_description: &'static str,
    pub bl_translation_context: &'static str,
    pub bl_options: &'static [&'static str],
    pub attrs: &'static [(&'static str, &'static str)],
    pub properties: &'static [PropertyDef],
    pub nested_classes: &'static [&'static str],
    pub methods: &'static [MethodDef],
}

pub fn class_by_name(name: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| c.name == name)
}

/// Panels and menus are usually addressed by class name, which doubles as
/// the idname when no explicit `bl_idname` is declared.
pub fn class_by_idname(idname: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| {
        c.name == idname || (!c.bl_idname.is_empty() && c.bl_idname == idname)
    })
}

pub fn classes_in_space(space_type: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_space_type == space_type).collect()
}

pub fn classes_with_base(base: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bases.contains(&base)).collect()
}

pub fn child_panels(parent_id: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_parent_id == parent_id).collect()
}

pub fn method_of<'a>(class: &'a ClassDef, name: &str) -> Option<&'a MethodDef> {
    class.methods.iter().find(|m| m.name == name)
}

pub fn function_by_name(name: &str) -> Option<&'static MethodDef> {
    FUNCTIONS.iter().find(|m| m.name == name)
}

/// Every operator idname referenced from any layout tree, in source order.
pub fn layout_operator_targets() -> Vec<&'static str> {
    let mut out = Vec::new();
    for method in CLASSES.iter().flat_map(|c| c.methods.iter()).chain(FUNCTIONS.iter()) {
        for node in method.layout {
            if node.kind.starts_with("operator") && !node.target.is_empty() {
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

pub fn is_registered(name: &str) -> bool {
    REGISTERED_CLASSES.contains(&name)
}


/// Space type every panel cloned by `node_panel` is moved into.
pub const NODE_PANEL_SPACE_TYPE: &str = "NODE_EDITOR";
/// Region type every panel cloned by `node_panel` is moved into.
pub const NODE_PANEL_REGION_TYPE: &str = "UI";
/// Category every panel cloned by `node_panel` is moved into.
pub const NODE_PANEL_CATEGORY: &str = "Options";

/// Class name of a panel cloned into the node editor by `node_panel`.
pub fn node_panel_name(class_name: &str) -> String {
    format!("NODE_{class_name}")
}

/// Parent id of a cloned panel: prefixed like the class name, when present.
pub fn node_panel_parent_id(parent_id: Option<&str>) -> Option<String> {
    parent_id.map(|p| format!("NODE_{p}"))
}

/// Active-node panels poll only with an active node.
pub fn active_node_panel_poll(has_active_node: bool) -> bool {
    has_active_node
}

pub const IMPORTS: &[&str] = &[
    "bpy", "rna_prop_ui", "bpy.types: Header, Menu, Panel",
    "bpy.app.translations: pgettext_iface as iface_, contexts as i18n_contexts", "bl_ui: anim, node_add_menu",
    "bl_ui.utils: PresetPanel", "bl_ui.properties_grease_pencil_common: AnnotationDataPanel",
    "bl_ui.space_toolsystem_common: ToolActivePanelHelper",
    "bl_ui.properties_material: EEVEE_MATERIAL_PT_settings, EEVEE_MATERIAL_PT_settings_surface, EEVEE_MATERIAL_PT_settings_volume, MATERIAL_PT_viewport",
    "bl_ui.properties_world: WORLD_PT_viewport_display",
    "bl_ui.properties_data_light: DATA_PT_light, DATA_PT_EEVEE_light",
    "bl_operators.geometry_nodes: geometry_modifier_poll",
];

pub const MODULE_ATTRS: &[(&str, &str)] = &[
    ("__name__ == '__main__'", "from bpy.utils import register_class; for cls in classes:\n    register_class(cls)"),
];

pub const REGISTERED_CLASSES: &[&str] = &[
    "NODE_HT_header", "NODE_MT_editor_menus", "NODE_MT_add", "NODE_MT_swap", "NODE_MT_select", "NODE_MT_node",
    "NODE_MT_node_color_context_menu", "NODE_MT_context_menu_show_hide_menu",
    "NODE_MT_context_menu_select_menu", "NODE_MT_context_menu", "NODE_MT_view", "NODE_MT_view_pie",
    "NODE_PT_material_slots", "NODE_PT_geometry_node_tool_object_types", "NODE_PT_geometry_node_tool_mode",
    "NODE_PT_geometry_node_tool_options", "NODE_PT_node_color_presets", "NODE_PT_node_tree_properties",
    "NODE_MT_node_tree_interface_new_item", "NODE_MT_node_tree_interface_context_menu",
    "NODE_PT_node_tree_animation", "NODE_PT_active_node_generic", "NODE_PT_texture_mapping",
    "NODE_PT_active_tool", "NODE_PT_backdrop", "NODE_PT_quality", "NODE_PT_annotation", "NODE_PT_overlay",
    "NODE_PT_active_node_properties", "NODE_PT_active_node_custom_properties", "NODE_PT_gizmo_display",
    "NODE_AST_compositor", "node_panel(EEVEE_MATERIAL_PT_settings)",
    "node_panel(EEVEE_MATERIAL_PT_settings_surface)", "node_panel(EEVEE_MATERIAL_PT_settings_volume)",
    "node_panel(MATERIAL_PT_viewport)", "node_panel(WORLD_PT_viewport_display)", "node_panel(DATA_PT_light)",
    "node_panel(DATA_PT_EEVEE_light)",
];

pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "NODE_HT_header", bases: &[
            "Header",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "NODE_EDITOR",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'NODE_EDITOR'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_HT_header", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.template_header", "layout.prop", "NODE_MT_editor_menus.draw_collapsible",
                    "layout.separator_spacer", "layout.row", "row.popover", "layout.row", "row.template_ID",
                    "row.template_ID", "NODE_MT_editor_menus.draw_collapsible", "layout.row", "row.operator",
                    "layout.separator_spacer", "layout.row", "row.template_ID",
                    "NODE_MT_editor_menus.draw_collapsible", "layout.row", "row.prop",
                    "layout.separator_spacer", "layout.row", "row.template_ID", "layout.prop",
                    "NODE_MT_editor_menus.draw_collapsible", "layout.prop", "layout.separator_spacer",
                    "layout.template_ID", "layout.template_ID", "layout.prop",
                    "NODE_MT_editor_menus.draw_collapsible", "layout.separator_spacer", "layout.row",
                    "row.template_ID", "row.template_ID", "row.template_ID", "row.template_ID", "layout.row",
                    "row.template_ID", "row.template_ID", "row.template_ID", "row.template_ID", "layout.prop",
                    "NODE_MT_editor_menus.draw_collapsible", "layout.separator_spacer", "layout.row",
                    "row.template_ID", "geometry_modifier_poll", "row.template_ID", "row.template_ID",
                    "row.template_ID", "layout.template_ID", "layout.popover", "layout.popover",
                    "layout.popover", "NODE_MT_editor_menus.draw_collapsible", "layout.separator_spacer",
                    "layout.template_ID", "layout.prop", "layout.separator_spacer", "len", "layout.operator",
                    "len", "layout.row", "row.prop", "row.row", "sub.prop", "layout.row", "row.prop",
                    "row.row", "sub.popover", "layout.row", "row.prop", "layout.row", "row.prop", "row.row",
                    "sub.popover",
                ],
                layout: &[
                    LayoutNode { kind: "template_header", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- snode", target: "shader_type", text: "", icon: "", args: "(snode, 'shader_type', text='')" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:enabled", receiver: "row", target: "has_material_slots", text: "", icon: "", args: "has_material_slots" },
                    LayoutNode { kind: "set:ui_units_x", receiver: "row", target: "4", text: "", icon: "", args: "4" },
                    LayoutNode { kind: "popover", receiver: "row", target: "NODE_PT_material_slots", text: "", icon: "", args: "(panel='NODE_PT_material_slots')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:enabled", receiver: "row", target: "has_material_slots", text: "", icon: "", args: "has_material_slots" },
                    LayoutNode { kind: "template_ID", receiver: "row", target: "ob", text: "", icon: "", args: "(ob, 'active_material', new='material.new')" },
                    LayoutNode { kind: "template_ID", receiver: "row", target: "id_from", text: "", icon: "", args: "(id_from, 'active_material', new='material.new')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "row", target: "world.convert_volume_to_mesh", text: "Convert Volume", icon: "WORLD", args: "('world.convert_volume_to_mesh', emboss=False, icon='WORLD', text='Convert Volume')" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:enabled", receiver: "row", target: "not snode.pin", text: "", icon: "", args: "not snode.pin" },
                    LayoutNode { kind: "template_ID", receiver: "row", target: "scene", text: "", icon: "", args: "(scene, 'world', new='world.new')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "row <- snode_id", target: "use_nodes", text: "", icon: "", args: "(snode_id, 'use_nodes')" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:enabled", receiver: "row", target: "not snode.pin", text: "", icon: "", args: "not snode.pin" },
                    LayoutNode { kind: "template_ID", receiver: "row", target: "lineset", text: "", icon: "", args: "(lineset, 'linestyle', new='scene.freestyle_linestyle_new')" },
                    LayoutNode { kind: "prop", receiver: "layout <- snode", target: "texture_type", text: "", icon: "", args: "(snode, 'texture_type', text='')" },
                    LayoutNode { kind: "prop", receiver: "layout <- snode_id", target: "use_nodes", text: "", icon: "", args: "(snode_id, 'use_nodes')" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_ID", receiver: "layout", target: "id_from", text: "", icon: "", args: "(id_from, 'texture', new='texture.new')" },
                    LayoutNode { kind: "template_ID", receiver: "layout", target: "id_from", text: "", icon: "", args: "(id_from, 'active_texture', new='texture.new')" },
                    LayoutNode { kind: "prop", receiver: "layout <- snode", target: "node_tree_sub_type", text: "", icon: "", args: "(snode, 'node_tree_sub_type', text='')" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:enabled", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "template_ID", receiver: "row", target: "snode", text: "", icon: "", args: "(snode, 'node_tree', new='scene.new_compositor_effect_node_group')" },
                    LayoutNode { kind: "template_ID", receiver: "row", target: "active_effect", text: "", icon: "", args: "(active_effect, 'node_group', new='scene.duplicate_compositor_effect_node_group')" },
                    LayoutNode { kind: "template_ID", receiver: "row", target: "active_effect", text: "", icon: "", args: "(active_effect, 'node_group', new='scene.new_compositor_effect_node_group')" },
                    LayoutNode { kind: "template_ID", receiver: "row", target: "snode", text: "", icon: "", args: "(snode, 'node_tree', new='scene.new_compositor_effect_node_group')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_ID", receiver: "row", target: "active_strip", text: "", icon: "", args: "(active_strip, 'node_group', new='node.new_compositor_sequencer_node_group')" },
                    LayoutNode { kind: "template_ID", receiver: "row", target: "active_modifier", text: "", icon: "", args: "(active_modifier, 'node_group', new='node.duplicate_compositing_modifier_node_group')" },
                    LayoutNode { kind: "template_ID", receiver: "row", target: "active_modifier", text: "", icon: "", args: "(active_modifier, 'node_group', new='node.new_compositor_sequencer_node_group')" },
                    LayoutNode { kind: "template_ID", receiver: "row", target: "snode", text: "", icon: "", args: "(snode, 'node_tree', new='node.new_compositor_sequencer_node_group')" },
                    LayoutNode { kind: "prop", receiver: "layout <- snode", target: "node_tree_sub_type", text: "", icon: "", args: "(snode, 'node_tree_sub_type', text='')" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:enabled", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "template_ID", receiver: "row", target: "snode", text: "", icon: "", args: "(snode, 'node_tree', new='node.new_geometry_node_group_assign')" },
                    LayoutNode { kind: "set:enabled", receiver: "row", target: "geometry_modifier_poll(context)", text: "", icon: "", args: "geometry_modifier_poll(context)" },
                    LayoutNode { kind: "template_ID", receiver: "row", target: "active_modifier", text: "", icon: "", args: "(active_modifier, 'node_group', new='object.geometry_node_tree_copy_assign')" },
                    LayoutNode { kind: "template_ID", receiver: "row", target: "active_modifier", text: "", icon: "", args: "(active_modifier, 'node_group', new='node.new_geometry_node_group_assign')" },
                    LayoutNode { kind: "template_ID", receiver: "row", target: "snode", text: "", icon: "", args: "(snode, 'node_tree', new='node.new_geometry_nodes_modifier')" },
                    LayoutNode { kind: "template_ID", receiver: "layout", target: "snode", text: "", icon: "", args: "(snode, 'selected_node_group', new='node.new_geometry_node_group_tool')" },
                    LayoutNode { kind: "popover", receiver: "layout", target: "NODE_PT_geometry_node_tool_object_types", text: "Types", icon: "", args: "(panel='NODE_PT_geometry_node_tool_object_types', text='Types')" },
                    LayoutNode { kind: "popover", receiver: "layout", target: "NODE_PT_geometry_node_tool_mode", text: "Modes", icon: "", args: "(panel='NODE_PT_geometry_node_tool_mode', text='Modes')" },
                    LayoutNode { kind: "popover", receiver: "layout", target: "NODE_PT_geometry_node_tool_options", text: "Options", icon: "", args: "(panel='NODE_PT_geometry_node_tool_options', text='Options')" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_ID", receiver: "layout", target: "snode", text: "", icon: "", args: "(snode, 'node_tree', new='node.new_node_tree')" },
                    LayoutNode { kind: "prop", receiver: "layout <- snode", target: "pin", text: "", icon: "", args: "(snode, 'pin', text='', emboss=False)" },
                    LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.tree_path_parent", text: "", icon: "FILE_PARENT", args: "('node.tree_path_parent', text='', icon='FILE_PARENT')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- snode", target: "show_backdrop", text: "", icon: "", args: "(snode, 'show_backdrop', toggle=True)" },
                    LayoutNode { kind: "set:active", receiver: "row", target: "snode.node_tree is not None", text: "", icon: "", args: "snode.node_tree is not None" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "snode.show_backdrop", text: "", icon: "", args: "snode.show_backdrop" },
                    LayoutNode { kind: "prop", receiver: "sub <- snode", target: "backdrop_channels", text: "", icon: "", args: "(snode, 'backdrop_channels', icon_only=True, text='')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- snode", target: "show_gizmo", text: "", icon: "GIZMO", args: "(snode, 'show_gizmo', icon='GIZMO', text='')" },
                    LayoutNode { kind: "set:active", receiver: "row", target: "snode.node_tree is not None", text: "", icon: "", args: "snode.node_tree is not None" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "snode.show_gizmo and row.active", text: "", icon: "", args: "snode.show_gizmo and row.active" },
                    LayoutNode { kind: "popover", receiver: "sub", target: "NODE_PT_gizmo_display", text: "", icon: "", args: "(panel='NODE_PT_gizmo_display', text='')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- tool_settings", target: "use_snap_node", text: "", icon: "", args: "(tool_settings, 'use_snap_node', text='')" },
                    LayoutNode { kind: "set:active", receiver: "row", target: "snode.node_tree is not None", text: "", icon: "", args: "snode.node_tree is not None" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- overlay", target: "show_overlays", text: "", icon: "OVERLAY", args: "(overlay, 'show_overlays', icon='OVERLAY', text='')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "row", target: "snode.node_tree is not None", text: "", icon: "", args: "snode.node_tree is not None" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "overlay.show_overlays and row.active", text: "", icon: "", args: "overlay.show_overlays and row.active" },
                    LayoutNode { kind: "popover", receiver: "sub", target: "NODE_PT_overlay", text: "", icon: "", args: "(panel='NODE_PT_overlay', text='')" },
                ],
                checks: &[
                    ("snode.tree_type", "Eq 'CompositorNodeTree'"), ("snode.tree_type", "Eq 'ShaderNodeTree'"),
                    ("snode.shader_type", "Eq 'OBJECT'"), ("ob_type", "In types_that_support_material"),
                    ("ob_type", "NotEq 'LIGHT'"), ("ob_type", "In types_that_support_material"),
                    ("ob_type", "NotEq 'LIGHT'"), ("snode.shader_type", "Eq 'WORLD'"),
                    ("snode.shader_type", "Eq 'LINESTYLE'"), ("lineset", "IsNot None"),
                    ("snode.tree_type", "Eq 'TextureNodeTree'"), ("snode.texture_type", "Eq 'BRUSH'"),
                    ("snode.tree_type", "Eq 'CompositorNodeTree'"), ("snode.node_tree_sub_type", "Eq 'SCENE'"),
                    ("snode.node_tree_sub_type", "Eq 'SEQUENCER'"),
                    ("active_modifier.type", "Eq 'COMPOSITOR'"), ("active_strip.type", "Eq 'COMPOSITOR'"),
                    ("active_strip.type", "NotEq 'SOUND'"), ("snode.tree_type", "Eq 'GeometryNodeTree'"),
                    ("snode.node_tree_sub_type", "Eq 'MODIFIER'"), ("active_modifier.type", "Eq 'NODES'"),
                    ("len(snode.path)", "Gt 1"), ("snode.node_tree_sub_type", "Eq 'SCENE'"),
                    ("snode.node_tree", "IsNot None"), ("snode.node_tree", "IsNot None"),
                    ("snode.node_tree", "IsNot None"), ("snode.node_tree", "IsNot None"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("scene", "context.scene"), ("snode", "context.space_data"),
                    ("overlay", "snode.overlay"), ("snode_id", "snode.id"), ("id_from", "snode.id_from"),
                    ("tool_settings", "context.tool_settings"),
                    ("is_compositor", "snode.tree_type == 'CompositorNodeTree'"), ("display_pin", "True"),
                    ("ob", "context.object"), ("ob_type", "ob.type"),
                    ("types_that_support_material", "{'MESH', 'CURVE', 'SURFACE', 'FONT', 'META', 'GPENCIL', 'VOLUME', 'CURVES', 'POINTCLOUD'}"),
                    ("has_material_slots", "not snode.pin and ob_type in types_that_support_material"),
                    ("row", "layout.row()"), ("row.enabled", "has_material_slots"), ("row.ui_units_x", "4"),
                    ("row", "layout.row()"), ("row.enabled", "has_material_slots"), ("world", "scene.world"),
                    ("row", "layout.row()"), ("row", "layout.row()"), ("row.enabled", "not snode.pin"),
                    ("view_layer", "context.view_layer"),
                    ("lineset", "view_layer.freestyle_settings.linesets.active"), ("row", "layout.row()"),
                    ("row", "layout.row()"), ("row.enabled", "not snode.pin"), ("row", "layout.row()"),
                    ("active_effect", "scene.compositor_effects.active"), ("row.enabled", "False"),
                    ("row", "layout.row()"), ("sequencer_scene", "context.workspace.sequencer_scene"),
                    ("sequencer_editor", "sequencer_scene.sequence_editor if sequencer_scene else None"),
                    ("active_strip", "sequencer_editor.active_strip if sequencer_editor else None"),
                    ("active_modifier", "active_strip.modifiers.active"),
                    ("is_compositor_modifier_active", "active_modifier and active_modifier.type == 'COMPOSITOR'"),
                    ("is_compositor_effect_active", "active_strip.type == 'COMPOSITOR'"),
                    ("ob", "context.object"), ("row", "layout.row()"), ("row.enabled", "False"),
                    ("row.enabled", "geometry_modifier_poll(context)"),
                    ("active_modifier", "ob.modifiers.active"), ("display_pin", "False"),
                    ("op", "layout.operator('node.tree_path_parent', text='', icon='FILE_PARENT')"),
                    ("op.parent_tree_index", "len(snode.path) - 2"), ("row", "layout.row(align=True)"),
                    ("row.active", "snode.node_tree is not None"), ("sub", "row.row(align=True)"),
                    ("sub.active", "snode.show_backdrop"), ("row", "layout.row(align=True)"),
                    ("row.active", "snode.node_tree is not None"), ("sub", "row.row(align=True)"),
                    ("sub.active", "snode.show_gizmo and row.active"), ("row", "layout.row(align=True)"),
                    ("row.active", "snode.node_tree is not None"), ("row", "layout.row(align=True)"),
                    ("sub", "row.row(align=True)"), ("row.active", "snode.node_tree is not None"),
                    ("sub.active", "overlay.show_overlays and row.active"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp", "IfExp",
                ],
                nested: &[],
                strings: &[
                    "CompositorNodeTree", "ShaderNodeTree", "shader_type", "", "OBJECT", "MESH", "CURVE",
                    "SURFACE", "FONT", "META", "GPENCIL", "VOLUME", "CURVES", "POINTCLOUD", "LIGHT",
                    "NODE_PT_material_slots", "active_material", "material.new", "WORLD",
                    "world.convert_volume_to_mesh", "Convert Volume", "world", "world.new", "LINESTYLE",
                    "use_nodes", "linestyle", "scene.freestyle_linestyle_new", "TextureNodeTree",
                    "texture_type", "BRUSH", "texture", "texture.new", "active_texture", "node_tree_sub_type",
                    "SCENE", "node_tree", "scene.new_compositor_effect_node_group", "node_group",
                    "scene.duplicate_compositor_effect_node_group", "SEQUENCER", "COMPOSITOR",
                    "node.new_compositor_sequencer_node_group",
                    "node.duplicate_compositing_modifier_node_group", "SOUND", "GeometryNodeTree", "MODIFIER",
                    "node.new_geometry_node_group_assign", "NODES", "object.geometry_node_tree_copy_assign",
                    "node.new_geometry_nodes_modifier", "selected_node_group",
                    "node.new_geometry_node_group_tool", "NODE_PT_geometry_node_tool_object_types", "Types",
                    "NODE_PT_geometry_node_tool_mode", "Modes", "NODE_PT_geometry_node_tool_options",
                    "Options", "node.new_node_tree", "pin", "node.tree_path_parent", "FILE_PARENT",
                    "show_backdrop", "backdrop_channels", "show_gizmo", "GIZMO", "NODE_PT_gizmo_display",
                    "use_snap_node", "show_overlays", "OVERLAY", "NODE_PT_overlay",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_PT_gizmo_display", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Gizmos",
        bl_space_type: "NODE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'NODE_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Gizmos'"),
            ("bl_ui_units_x", "8"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_PT_gizmo_display", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.label", "col.separator", "col.column", "colsub.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "col", target: "", text: "Viewport Gizmos", icon: "", args: "(text='Viewport Gizmos')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "col", target: "snode.show_gizmo", text: "", icon: "", args: "snode.show_gizmo" },
                    LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "colsub", target: "snode.node_tree is not None and col.active", text: "", icon: "", args: "snode.node_tree is not None and col.active" },
                    LayoutNode { kind: "prop", receiver: "colsub <- snode", target: "show_gizmo_active_node", text: "Active Node", icon: "", args: "(snode, 'show_gizmo_active_node', text='Active Node')" },
                ],
                checks: &[
                    ("snode.tree_type", "Eq 'CompositorNodeTree'"), ("snode.node_tree", "IsNot None"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("snode", "context.space_data"),
                    ("is_compositor", "snode.tree_type == 'CompositorNodeTree'"), ("col", "layout.column()"),
                    ("col.active", "snode.show_gizmo"), ("colsub", "col.column()"),
                    ("colsub.active", "snode.node_tree is not None and col.active"),
                ],
                returns: &[
                    "",
                ],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "CompositorNodeTree", "Viewport Gizmos", "show_gizmo_active_node", "Active Node",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_MT_editor_menus", bases: &[
            "Menu",
        ],
        bl_idname: "NODE_MT_editor_menus",
        bl_label: "",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_idname", "'NODE_MT_editor_menus'"), ("bl_label", "''"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_MT_editor_menus", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu", "layout.menu", "layout.menu", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "menu", receiver: "layout", target: "NODE_MT_view", text: "", icon: "", args: "('NODE_MT_view')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "NODE_MT_select", text: "", icon: "", args: "('NODE_MT_select')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "NODE_MT_add", text: "", icon: "", args: "('NODE_MT_add')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "NODE_MT_node", text: "", icon: "", args: "('NODE_MT_node')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "NODE_MT_view", "NODE_MT_select", "NODE_MT_add", "NODE_MT_node",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_MT_add", bases: &[
            "node_add_menu.AddNodeMenu",
        ],
        bl_idname: "",
        bl_label: "Add",
        bl_space_type: "NODE_EDITOR",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "i18n_contexts.operator_default",
        bl_options: &[
            "SEARCH_ON_KEY_PRESS",
        ],
        attrs: &[
            ("bl_space_type", "'NODE_EDITOR'"), ("bl_label", "'Add'"),
            ("bl_translation_context", "i18n_contexts.operator_default"),
            ("bl_options", "{'SEARCH_ON_KEY_PRESS'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_MT_add", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[
                    "nodeitems_utils",
                ],
                calls: &[
                    "layout.operator", "layout.separator", "layout.menu_contents", "layout.menu_contents",
                    "layout.menu_contents", "layout.menu_contents", "nodeitems_utils.has_node_categories",
                    "nodeitems_utils.draw_node_categories_menu",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "WM_OT_search_single_menu", text: "Search...", icon: "VIEWZOOM", args: "('WM_OT_search_single_menu', text='Search...', icon='VIEWZOOM')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "menu_contents", receiver: "layout", target: "NODE_MT_geometry_node_add_all", text: "", icon: "", args: "('NODE_MT_geometry_node_add_all')" },
                    LayoutNode { kind: "menu_contents", receiver: "layout", target: "NODE_MT_compositor_node_add_all", text: "", icon: "", args: "('NODE_MT_compositor_node_add_all')" },
                    LayoutNode { kind: "menu_contents", receiver: "layout", target: "NODE_MT_shader_node_add_all", text: "", icon: "", args: "('NODE_MT_shader_node_add_all')" },
                    LayoutNode { kind: "menu_contents", receiver: "layout", target: "NODE_MT_texture_node_add_all", text: "", icon: "", args: "('NODE_MT_texture_node_add_all')" },
                ],
                checks: &[
                    ("layout.operator_context", "Eq 'EXEC_REGION_WIN'"),
                    ("snode.tree_type", "Eq 'GeometryNodeTree'"),
                    ("snode.tree_type", "Eq 'CompositorNodeTree'"), ("snode.tree_type", "Eq 'ShaderNodeTree'"),
                    ("snode.tree_type", "Eq 'TextureNodeTree'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                    ("layout.operator('WM_OT_search_single_menu', text='Search...', icon='VIEWZOOM').menu_idname", "'NODE_MT_add'"),
                    ("layout.operator_context", "'INVOKE_REGION_WIN'"), ("snode", "context.space_data"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "EXEC_REGION_WIN", "INVOKE_REGION_WIN", "WM_OT_search_single_menu", "Search...",
                    "VIEWZOOM", "NODE_MT_add", "GeometryNodeTree", "NODE_MT_geometry_node_add_all",
                    "CompositorNodeTree", "NODE_MT_compositor_node_add_all", "ShaderNodeTree",
                    "NODE_MT_shader_node_add_all", "TextureNodeTree", "NODE_MT_texture_node_add_all",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_MT_swap", bases: &[
            "node_add_menu.SwapNodeMenu",
        ],
        bl_idname: "",
        bl_label: "Swap",
        bl_space_type: "NODE_EDITOR",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "i18n_contexts.operator_default",
        bl_options: &[
            "SEARCH_ON_KEY_PRESS",
        ],
        attrs: &[
            ("bl_space_type", "'NODE_EDITOR'"), ("bl_label", "'Swap'"),
            ("bl_translation_context", "i18n_contexts.operator_default"),
            ("bl_options", "{'SEARCH_ON_KEY_PRESS'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_MT_swap", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.separator", "layout.menu_contents", "layout.menu_contents",
                    "layout.menu_contents", "layout.menu_contents",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "WM_OT_search_single_menu", text: "Search...", icon: "VIEWZOOM", args: "('WM_OT_search_single_menu', text='Search...', icon='VIEWZOOM')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "menu_contents", receiver: "layout", target: "NODE_MT_geometry_node_swap_all", text: "", icon: "", args: "('NODE_MT_geometry_node_swap_all')" },
                    LayoutNode { kind: "menu_contents", receiver: "layout", target: "NODE_MT_compositor_node_swap_all", text: "", icon: "", args: "('NODE_MT_compositor_node_swap_all')" },
                    LayoutNode { kind: "menu_contents", receiver: "layout", target: "NODE_MT_shader_node_swap_all", text: "", icon: "", args: "('NODE_MT_shader_node_swap_all')" },
                    LayoutNode { kind: "menu_contents", receiver: "layout", target: "NODE_MT_texture_node_swap_all", text: "", icon: "", args: "('NODE_MT_texture_node_swap_all')" },
                ],
                checks: &[
                    ("layout.operator_context", "Eq 'EXEC_REGION_WIN'"),
                    ("snode.tree_type", "Eq 'GeometryNodeTree'"),
                    ("snode.tree_type", "Eq 'CompositorNodeTree'"), ("snode.tree_type", "Eq 'ShaderNodeTree'"),
                    ("snode.tree_type", "Eq 'TextureNodeTree'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                    ("layout.operator('WM_OT_search_single_menu', text='Search...', icon='VIEWZOOM').menu_idname", "'NODE_MT_swap'"),
                    ("layout.operator_context", "'INVOKE_REGION_WIN'"), ("snode", "context.space_data"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "EXEC_REGION_WIN", "INVOKE_REGION_WIN", "WM_OT_search_single_menu", "Search...",
                    "VIEWZOOM", "NODE_MT_swap", "GeometryNodeTree", "NODE_MT_geometry_node_swap_all",
                    "CompositorNodeTree", "NODE_MT_compositor_node_swap_all", "ShaderNodeTree",
                    "NODE_MT_shader_node_swap_all", "TextureNodeTree", "NODE_MT_texture_node_swap_all",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_MT_view", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "View",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'View'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_MT_view", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop", "layout.prop", "layout.prop", "layout.separator", "layout.column",
                    "sub.operator", "sub.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- snode", target: "show_region_toolbar", text: "", icon: "", args: "(snode, 'show_region_toolbar')" },
                    LayoutNode { kind: "prop", receiver: "layout <- snode", target: "show_region_ui", text: "", icon: "", args: "(snode, 'show_region_ui')" },
                    LayoutNode { kind: "prop", receiver: "layout <- snode", target: "show_region_asset_shelf", text: "", icon: "", args: "(snode, 'show_region_asset_shelf')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "sub", target: "'EXEC_REGION_WIN'", text: "", icon: "", args: "'EXEC_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "sub", target: "view2d.zoom_in", text: "", icon: "", args: "('view2d.zoom_in')" },
                    LayoutNode { kind: "operator", receiver: "sub", target: "view2d.zoom_out", text: "", icon: "", args: "('view2d.zoom_out')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.view_selected", text: "", icon: "", args: "('node.view_selected')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.view_all", text: "", icon: "", args: "('node.view_all')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.backimage_move", text: "Backdrop Move", icon: "", args: "('node.backimage_move', text='Backdrop Move')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.backimage_zoom", text: "Backdrop Zoom In", icon: "", args: "('node.backimage_zoom', text='Backdrop Zoom In')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.backimage_zoom", text: "Backdrop Zoom Out", icon: "", args: "('node.backimage_zoom', text='Backdrop Zoom Out')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.backimage_fit", text: "Fit Backdrop to Available Space", icon: "", args: "('node.backimage_fit', text='Fit Backdrop to Available Space')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "INFO_MT_area", text: "", icon: "", args: "('INFO_MT_area')" },
                ],
                checks: &[
                    ("snode.tree_type", "Eq 'CompositorNodeTree'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("snode", "context.space_data"),
                    ("is_compositor", "snode.tree_type == 'CompositorNodeTree'"), ("sub", "layout.column()"),
                    ("sub.operator_context", "'EXEC_REGION_WIN'"),
                    ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                    ("layout.operator('node.backimage_zoom', text='Backdrop Zoom In').factor", "1.2"),
                    ("layout.operator('node.backimage_zoom', text='Backdrop Zoom Out').factor", "1.0 / 1.2"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "CompositorNodeTree", "show_region_toolbar", "show_region_ui", "show_region_asset_shelf",
                    "EXEC_REGION_WIN", "view2d.zoom_in", "view2d.zoom_out", "INVOKE_REGION_WIN",
                    "node.view_selected", "node.view_all", "node.backimage_move", "Backdrop Move",
                    "node.backimage_zoom", "Backdrop Zoom In", "Backdrop Zoom Out", "node.backimage_fit",
                    "Fit Backdrop to Available Space", "INFO_MT_area",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_MT_select", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Select",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Select'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_MT_select", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator_menu_enum", "layout.separator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator_menu_enum",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.select_all", text: "All", icon: "", args: "('node.select_all', text='All')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.select_all", text: "None", icon: "", args: "('node.select_all', text='None')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.select_all", text: "Invert", icon: "", args: "('node.select_all', text='Invert')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.select_box", text: "", icon: "", args: "('node.select_box')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.select_circle", text: "", icon: "", args: "('node.select_circle')" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "node.select_lasso", text: "", icon: "", args: "('node.select_lasso', 'mode')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.select_linked_from", text: "Linked from", icon: "", args: "('node.select_linked_from', text='Linked from')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.select_linked_to", text: "Linked to", icon: "", args: "('node.select_linked_to', text='Linked to')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "node.select_grouped", text: "Select Grouped", icon: "", args: "('node.select_grouped', 'type', text='Select Grouped')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.select_same_type_step", text: "Activate Same Type Previous", icon: "", args: "('node.select_same_type_step', text='Activate Same Type Previous')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.select_same_type_step", text: "Activate Same Type Next", icon: "", args: "('node.select_same_type_step', text='Activate Same Type Next')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.find_node", text: "Find Node...", icon: "VIEWZOOM", args: "('node.find_node', text='Find Node...', icon='VIEWZOOM')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('node.select_all', text='All').action", "'SELECT'"),
                    ("layout.operator('node.select_all', text='None').action", "'DESELECT'"),
                    ("layout.operator('node.select_all', text='Invert').action", "'INVERT'"),
                    ("layout.operator('node.select_box').tweak", "False"),
                    ("layout.operator('node.select_same_type_step', text='Activate Same Type Previous').prev", "True"),
                    ("layout.operator('node.select_same_type_step', text='Activate Same Type Next').prev", "False"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "node.select_all", "All", "SELECT", "None", "DESELECT", "Invert", "INVERT",
                    "node.select_box", "node.select_circle", "node.select_lasso", "mode",
                    "node.select_linked_from", "Linked from", "node.select_linked_to", "Linked to",
                    "node.select_grouped", "type", "Select Grouped", "node.select_same_type_step",
                    "Activate Same Type Previous", "Activate Same Type Next", "node.find_node", "Find Node...",
                    "VIEWZOOM",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_MT_node", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Node",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Node'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_MT_node", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.menu", "layout.menu", "layout.separator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.translate", text: "", icon: "", args: "('transform.translate')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.rotate", text: "", icon: "", args: "('transform.rotate')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "transform.resize", text: "", icon: "", args: "('transform.resize')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_REGION_WIN'", text: "", icon: "", args: "'INVOKE_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.duplicate_move", text: "", icon: "DUPLICATE", args: "('node.duplicate_move', icon='DUPLICATE')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.duplicate_move_linked", text: "", icon: "", args: "('node.duplicate_move_linked')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.delete_copy_reconnect", text: "Cut", icon: "", args: "('node.delete_copy_reconnect', text='Cut')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'EXEC_DEFAULT'", text: "", icon: "", args: "'EXEC_DEFAULT'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.clipboard_copy", text: "Copy", icon: "COPYDOWN", args: "('node.clipboard_copy', text='Copy', icon='COPYDOWN')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'EXEC_DEFAULT'", text: "", icon: "", args: "'EXEC_DEFAULT'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.clipboard_paste", text: "Paste", icon: "PASTEDOWN", args: "('node.clipboard_paste', text='Paste', icon='PASTEDOWN')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.join", text: "Join in New Frame", icon: "", args: "('node.join', text='Join in New Frame')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.detach", text: "Remove from Frame", icon: "", args: "('node.detach', text='Remove from Frame')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.join_nodes", text: "Join Group Inputs", icon: "", args: "('node.join_nodes', text='Join Group Inputs')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.join_named", text: "", icon: "", args: "('node.join_named')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.call_panel", text: "Rename Active Node...", icon: "", args: "('wm.call_panel', text='Rename Active Node...')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.link_make", text: "", icon: "", args: "('node.link_make')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.link_make", text: "Make and Replace Links", icon: "", args: "('node.link_make', text='Make and Replace Links')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.links_cut", text: "", icon: "", args: "('node.links_cut')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.links_detach", text: "", icon: "", args: "('node.links_detach')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.links_mute", text: "", icon: "", args: "('node.links_mute')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.group_make", text: "", icon: "NODETREE", args: "('node.group_make', icon='NODETREE')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.group_insert", text: "Insert Into Group", icon: "", args: "('node.group_insert', text='Insert Into Group')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.group_edit", text: "", icon: "", args: "('node.group_edit')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.group_ungroup", text: "", icon: "", args: "('node.group_ungroup')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "NODE_MT_swap", text: "", icon: "", args: "('NODE_MT_swap')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "NODE_MT_context_menu_show_hide_menu", text: "", icon: "", args: "('NODE_MT_context_menu_show_hide_menu')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.read_viewlayers", text: "", icon: "RENDERLAYERS", args: "('node.read_viewlayers', icon='RENDERLAYERS')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.delete_reconnect", text: "", icon: "", args: "('node.delete_reconnect')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.delete", text: "", icon: "X", args: "('node.delete', icon='X')" },
                ],
                checks: &[
                    ("snode.tree_type", "Eq 'CompositorNodeTree'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("snode", "context.space_data"), ("group", "snode.edit_tree"),
                    ("is_compositor", "snode.tree_type == 'CompositorNodeTree'"),
                    ("layout.operator('transform.translate').view2d_edge_pan", "True"),
                    ("layout.operator_context", "'INVOKE_REGION_WIN'"),
                    ("props", "layout.operator('node.duplicate_move', icon='DUPLICATE')"),
                    ("props.NODE_OT_translate_attach.TRANSFORM_OT_translate.view2d_edge_pan", "True"),
                    ("props", "layout.operator('node.duplicate_move_linked')"),
                    ("props.NODE_OT_translate_attach.TRANSFORM_OT_translate.view2d_edge_pan", "True"),
                    ("layout.operator_context", "'EXEC_DEFAULT'"),
                    ("layout.operator_context", "'EXEC_DEFAULT'"),
                    ("props", "layout.operator('wm.call_panel', text='Rename Active Node...')"),
                    ("props.name", "'TOPBAR_PT_name'"), ("props.keep_open", "False"),
                    ("layout.operator('node.link_make').replace", "False"),
                    ("layout.operator('node.link_make', text='Make and Replace Links').replace", "True"),
                    ("layout.operator('node.group_edit').exit", "False"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "CompositorNodeTree", "transform.translate", "transform.rotate", "transform.resize",
                    "INVOKE_REGION_WIN", "node.duplicate_move", "DUPLICATE", "node.duplicate_move_linked",
                    "node.delete_copy_reconnect", "Cut", "EXEC_DEFAULT", "node.clipboard_copy", "Copy",
                    "COPYDOWN", "node.clipboard_paste", "Paste", "PASTEDOWN", "node.join", "Join in New Frame",
                    "node.detach", "Remove from Frame", "node.join_nodes", "Join Group Inputs",
                    "node.join_named", "wm.call_panel", "Rename Active Node...", "TOPBAR_PT_name",
                    "node.link_make", "Make and Replace Links", "node.links_cut", "node.links_detach",
                    "node.links_mute", "node.group_make", "NODETREE", "node.group_insert", "Insert Into Group",
                    "node.group_edit", "node.group_ungroup", "NODE_MT_swap",
                    "NODE_MT_context_menu_show_hide_menu", "node.read_viewlayers", "RENDERLAYERS",
                    "node.delete_reconnect", "node.delete", "X",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_MT_view_pie", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "View",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'View'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_MT_view_pie", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.menu_pie", "pie.operator", "pie.operator",
                ],
                layout: &[
                    LayoutNode { kind: "menu_pie", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "node.view_all", text: "", icon: "", args: "('node.view_all')" },
                    LayoutNode { kind: "operator", receiver: "pie", target: "node.view_selected", text: "", icon: "ZOOM_SELECTED", args: "('node.view_selected', icon='ZOOM_SELECTED')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("pie", "layout.menu_pie()"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "node.view_all", "node.view_selected", "ZOOM_SELECTED",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_PT_active_tool", bases: &[
            "ToolActivePanelHelper", "Panel",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "NODE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Tool",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'NODE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Tool'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "NODE_PT_material_slots", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Slot",
        bl_space_type: "NODE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'NODE_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Slot'"),
            ("bl_ui_units_x", "12"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_PT_material_slots", name: "draw_header",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "iface_().format", "iface_", "iface_",
                ],
                layout: &[],
                checks: &[],
                assignments: &[
                    ("ob", "context.object"),
                    ("self.bl_label", "iface_('Slot {:d}').format(ob.active_material_index + 1) if ob.material_slots else iface_('Slot')"),
                ],
                returns: &[],
                control_flow: &[
                    "IfExp",
                ],
                nested: &[],
                strings: &[
                    "Slot {:d}", "Slot",
                ],
            },
            MethodDef {
                owner: "NODE_PT_material_slots", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.row", "row.column", "col.template_list", "row.column", "col.operator",
                    "col.operator", "col.separator", "col.menu", "len", "col.separator", "col.operator",
                    "col.operator", "layout.row", "row.operator", "row.operator", "row.operator",
                ],
                layout: &[
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "template_list", receiver: "col", target: "MATERIAL_UL_matslots", text: "", icon: "", args: "('MATERIAL_UL_matslots', '', ob, 'material_slots', ob, 'active_material_index')" },
                    LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "operator", receiver: "col", target: "object.material_slot_add", text: "", icon: "ADD", args: "('object.material_slot_add', icon='ADD', text='')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "object.material_slot_remove", text: "", icon: "REMOVE", args: "('object.material_slot_remove', icon='REMOVE', text='')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "col", target: "MATERIAL_MT_context_menu", text: "", icon: "DOWNARROW_HLT", args: "('MATERIAL_MT_context_menu', icon='DOWNARROW_HLT', text='')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "object.material_slot_move", text: "", icon: "TRIA_UP", args: "('object.material_slot_move', icon='TRIA_UP', text='')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "object.material_slot_move", text: "", icon: "TRIA_DOWN", args: "('object.material_slot_move', icon='TRIA_DOWN', text='')" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "operator", receiver: "row", target: "object.material_slot_assign", text: "Assign", icon: "", args: "('object.material_slot_assign', text='Assign')" },
                    LayoutNode { kind: "operator", receiver: "row", target: "object.material_slot_select", text: "Select", icon: "", args: "('object.material_slot_select', text='Select')" },
                    LayoutNode { kind: "operator", receiver: "row", target: "object.material_slot_deselect", text: "Deselect", icon: "", args: "('object.material_slot_deselect', text='Deselect')" },
                ],
                checks: &[
                    ("len(ob.material_slots)", "Gt 1"), ("ob.mode", "Eq 'EDIT'"), ("ob.type", "NotEq 'FONT'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("row", "layout.row()"), ("col", "row.column()"),
                    ("ob", "context.object"), ("col", "row.column(align=True)"),
                    ("col.operator('object.material_slot_move', icon='TRIA_UP', text='').direction", "'UP'"),
                    ("col.operator('object.material_slot_move', icon='TRIA_DOWN', text='').direction", "'DOWN'"),
                    ("row", "layout.row(align=True)"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "MATERIAL_UL_matslots", "", "material_slots", "active_material_index",
                    "object.material_slot_add", "ADD", "object.material_slot_remove", "REMOVE",
                    "MATERIAL_MT_context_menu", "DOWNARROW_HLT", "object.material_slot_move", "TRIA_UP", "UP",
                    "TRIA_DOWN", "DOWN", "EDIT", "object.material_slot_assign", "Assign", "FONT",
                    "object.material_slot_select", "Select", "object.material_slot_deselect", "Deselect",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_PT_geometry_node_tool_object_types", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Object Types",
        bl_space_type: "NODE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'NODE_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Object Types'"),
            ("bl_ui_units_x", "8"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_PT_geometry_node_tool_object_types", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.row", "row.label", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "col", target: "group.is_tool", text: "", icon: "", args: "group.is_tool" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "name", icon: "icon", args: "(text=name, icon=icon)" },
                    LayoutNode { kind: "prop", receiver: "row <- group", target: "prop", text: "", icon: "", args: "(group, prop, text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("snode", "context.space_data"), ("group", "snode.node_tree"),
                    ("types", "[('is_type_mesh', 'Mesh', 'MESH_DATA'), ('is_type_curve', 'Hair Curves', 'CURVES_DATA'), ('is_type_grease_pencil', 'Grease Pencil', 'OUTLINER_OB_GREASEPENCIL'), ('is_type_pointcloud', 'Point Cloud', 'POINTCLOUD_DATA')]"),
                    ("col", "layout.column()"), ("col.active", "group.is_tool"),
                    ("for (prop, name, icon)", "types"), ("row", "col.row(align=True)"),
                ],
                returns: &[],
                control_flow: &[
                    "For",
                ],
                nested: &[],
                strings: &[
                    "is_type_mesh", "Mesh", "MESH_DATA", "is_type_curve", "Hair Curves", "CURVES_DATA",
                    "is_type_grease_pencil", "Grease Pencil", "OUTLINER_OB_GREASEPENCIL", "is_type_pointcloud",
                    "Point Cloud", "POINTCLOUD_DATA", "",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_PT_geometry_node_tool_mode", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Modes",
        bl_space_type: "NODE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'NODE_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Modes'"),
            ("bl_ui_units_x", "8"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_PT_geometry_node_tool_mode", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.row", "row.label", "row.prop", "col.row", "row.label", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "col", target: "group.is_tool", text: "", icon: "", args: "group.is_tool" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "name", icon: "icon", args: "(text=name, icon=icon)" },
                    LayoutNode { kind: "prop", receiver: "row <- group", target: "prop", text: "", icon: "", args: "(group, prop, text='')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "label", receiver: "row", target: "", text: "Draw Mode", icon: "GREASEPENCIL", args: "(text='Draw Mode', icon='GREASEPENCIL')" },
                    LayoutNode { kind: "prop", receiver: "row <- group", target: "is_mode_paint", text: "", icon: "", args: "(group, 'is_mode_paint', text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("snode", "context.space_data"), ("group", "snode.node_tree"),
                    ("modes", "(('is_mode_object', 'Object Mode', 'OBJECT_DATAMODE'), ('is_mode_edit', 'Edit Mode', 'EDITMODE_HLT'), ('is_mode_sculpt', 'Sculpt Mode', 'SCULPTMODE_HLT'))"),
                    ("col", "layout.column()"), ("col.active", "group.is_tool"),
                    ("for (prop, name, icon)", "modes"), ("row", "col.row(align=True)"),
                    ("row", "col.row(align=True)"),
                ],
                returns: &[],
                control_flow: &[
                    "For", "If",
                ],
                nested: &[],
                strings: &[
                    "is_mode_object", "Object Mode", "OBJECT_DATAMODE", "is_mode_edit", "Edit Mode",
                    "EDITMODE_HLT", "is_mode_sculpt", "Sculpt Mode", "SCULPTMODE_HLT", "", "Draw Mode",
                    "GREASEPENCIL", "is_mode_paint",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_PT_geometry_node_tool_options", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Options",
        bl_space_type: "NODE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'NODE_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Options'"),
            ("bl_ui_units_x", "12"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_PT_geometry_node_tool_options", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop", "layout.prop", "layout.template_node_operator_registration_errors", "len",
                    "layout.label",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "prop", receiver: "layout <- group", target: "use_wait_for_click", text: "", icon: "", args: "(group, 'use_wait_for_click')" },
                    LayoutNode { kind: "prop", receiver: "layout <- group", target: "node_tool_idname", text: "Identifier", icon: "", args: "(group, 'node_tool_idname', text='Identifier')" },
                    LayoutNode { kind: "template_node_operator_registration_errors", receiver: "layout", target: "", text: "", icon: "", args: "(idname=group.node_tool_idname)" },
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "Missing operator identifier", icon: "STATUS_ERROR", args: "(icon='STATUS_ERROR', text='Missing operator identifier')" },
                ],
                checks: &[
                    ("len(group.node_tool_idname)", "Eq 0"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"), ("snode", "context.space_data"),
                    ("group", "snode.node_tree"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "use_wait_for_click", "node_tool_idname", "Identifier", "STATUS_ERROR",
                    "Missing operator identifier",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_PT_node_color_presets", bases: &[
            "PresetPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "Color Presets",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("__doc__", "Predefined node color"), ("bl_label", "'Color Presets'"),
            ("preset_subdir", "'node_color'"), ("preset_operator", "'script.execute_preset'"),
            ("preset_add_operator", "'node.node_color_preset_add'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "NODE_MT_node_color_context_menu", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Node Color Specials",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Node Color Specials'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_MT_node_color_context_menu", name: "draw",
                args: &[
                    "self", "_context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.node_copy_color", text: "Copy to Selected", icon: "", args: "('node.node_copy_color', text='Copy to Selected')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "node.node_copy_color", "Copy to Selected",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_MT_context_menu_show_hide_menu", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Show/Hide",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Show/Hide'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_MT_context_menu_show_hide_menu", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.operator", "layout.operator", "layout.separator",
                    "layout.operator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.mute_toggle", text: "Mute", icon: "", args: "('node.mute_toggle', text='Mute')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.preview_toggle", text: "Node Preview", icon: "", args: "('node.preview_toggle', text='Node Preview')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.options_toggle", text: "Node Options", icon: "", args: "('node.options_toggle', text='Node Options')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.hide_socket_toggle", text: "Unconnected Sockets", icon: "", args: "('node.hide_socket_toggle', text='Unconnected Sockets')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.hide_toggle", text: "Collapse", icon: "", args: "('node.hide_toggle', text='Collapse')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.collapse_hide_unused_toggle", text: "", icon: "", args: "('node.collapse_hide_unused_toggle')" },
                ],
                checks: &[
                    ("snode.tree_type", "Eq 'CompositorNodeTree'"),
                ],
                assignments: &[
                    ("snode", "context.space_data"),
                    ("is_compositor", "snode.tree_type == 'CompositorNodeTree'"), ("layout", "self.layout"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "CompositorNodeTree", "node.mute_toggle", "Mute", "node.preview_toggle", "Node Preview",
                    "node.options_toggle", "Node Options", "node.hide_socket_toggle", "Unconnected Sockets",
                    "node.hide_toggle", "Collapse", "node.collapse_hide_unused_toggle",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_MT_context_menu_select_menu", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Select",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Select'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_MT_context_menu_select_menu", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.select_grouped", text: "Select Grouped...", icon: "", args: "('node.select_grouped', text='Select Grouped...')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.select_linked_from", text: "", icon: "", args: "('node.select_linked_from')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.select_linked_to", text: "", icon: "", args: "('node.select_linked_to')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.select_same_type_step", text: "Activate Same Type Previous", icon: "", args: "('node.select_same_type_step', text='Activate Same Type Previous')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.select_same_type_step", text: "Activate Same Type Next", icon: "", args: "('node.select_same_type_step', text='Activate Same Type Next')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.operator('node.select_grouped', text='Select Grouped...').extend", "False"),
                    ("layout.operator('node.select_same_type_step', text='Activate Same Type Previous').prev", "True"),
                    ("layout.operator('node.select_same_type_step', text='Activate Same Type Next').prev", "False"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "node.select_grouped", "Select Grouped...", "node.select_linked_from",
                    "node.select_linked_to", "node.select_same_type_step", "Activate Same Type Previous",
                    "Activate Same Type Next",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_MT_context_menu", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Node",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Node'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_MT_context_menu", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "len", "len", "len", "layout.menu", "layout.operator", "layout.separator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.operator", "layout.separator",
                    "layout.separator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.separator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.menu", "layout.menu", "layout.separator",
                    "layout.operator", "layout.operator", "layout.separator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_DEFAULT'", text: "", icon: "", args: "'INVOKE_DEFAULT'" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "NODE_MT_add", text: "", icon: "ADD", args: "('NODE_MT_add', icon='ADD')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.clipboard_paste", text: "Paste", icon: "PASTEDOWN", args: "('node.clipboard_paste', text='Paste', icon='PASTEDOWN')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.find_node", text: "Find...", icon: "VIEWZOOM", args: "('node.find_node', text='Find...', icon='VIEWZOOM')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_DEFAULT'", text: "", icon: "", args: "'INVOKE_DEFAULT'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.select", text: "Clear Viewer", icon: "HIDE_ON", args: "('node.select', text='Clear Viewer', icon='HIDE_ON')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.links_cut", text: "", icon: "", args: "('node.links_cut')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.links_mute", text: "", icon: "", args: "('node.links_mute')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.tree_path_parent", text: "Exit Group", icon: "FILE_PARENT", args: "('node.tree_path_parent', text='Exit Group', icon='FILE_PARENT')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_DEFAULT'", text: "", icon: "", args: "'INVOKE_DEFAULT'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.link_viewer", text: "Link to Viewer", icon: "HIDE_OFF", args: "('node.link_viewer', text='Link to Viewer', icon='HIDE_OFF')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.delete_copy_reconnect", text: "Cut", icon: "", args: "('node.delete_copy_reconnect', text='Cut')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.clipboard_copy", text: "Copy", icon: "COPYDOWN", args: "('node.clipboard_copy', text='Copy', icon='COPYDOWN')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.clipboard_paste", text: "Paste", icon: "PASTEDOWN", args: "('node.clipboard_paste', text='Paste', icon='PASTEDOWN')" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'INVOKE_DEFAULT'", text: "", icon: "", args: "'INVOKE_DEFAULT'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.duplicate_move", text: "", icon: "DUPLICATE", args: "('node.duplicate_move', icon='DUPLICATE')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.call_panel", text: "Rename Active Node...", icon: "", args: "('wm.call_panel', text='Rename Active Node...')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.link_make", text: "", icon: "", args: "('node.link_make')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.link_make", text: "Make and Replace Links", icon: "", args: "('node.link_make', text='Make and Replace Links')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.links_detach", text: "", icon: "", args: "('node.links_detach')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.group_make", text: "Make Group", icon: "NODETREE", args: "('node.group_make', text='Make Group', icon='NODETREE')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.group_insert", text: "Insert Into Group", icon: "", args: "('node.group_insert', text='Insert Into Group')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.group_edit", text: "", icon: "", args: "('node.group_edit')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.group_ungroup", text: "Ungroup", icon: "", args: "('node.group_ungroup', text='Ungroup')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.tree_path_parent", text: "Exit Group", icon: "FILE_PARENT", args: "('node.tree_path_parent', text='Exit Group', icon='FILE_PARENT')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.join", text: "Join in New Frame", icon: "", args: "('node.join', text='Join in New Frame')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.detach", text: "Remove from Frame", icon: "", args: "('node.detach', text='Remove from Frame')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "NODE_MT_context_menu_select_menu", text: "", icon: "", args: "('NODE_MT_context_menu_select_menu')" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "NODE_MT_context_menu_show_hide_menu", text: "", icon: "", args: "('NODE_MT_context_menu_show_hide_menu')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:operator_context", receiver: "layout", target: "'EXEC_REGION_WIN'", text: "", icon: "", args: "'EXEC_REGION_WIN'" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.delete_reconnect", text: "Dissolve", icon: "", args: "('node.delete_reconnect', text='Dissolve')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.delete", text: "", icon: "X", args: "('node.delete', icon='X')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "wm.doc_view_manual", text: "Online Manual", icon: "URL", args: "('wm.doc_view_manual', text='Online Manual', icon='URL')" },
                ],
                checks: &[
                    ("len(snode.path)", "Gt 1"), ("snode.tree_type", "Eq 'GeometryNodeTree'"),
                    ("selected_nodes_len", "Eq 0"), ("selected_nodes_len", "Gt 1"),
                    ("active_node.type", "Eq 'GROUP'"),
                ],
                assignments: &[
                    ("snode", "context.space_data"), ("is_nested", "len(snode.path) > 1"),
                    ("parent_tree_index", "len(snode.path) - 2"),
                    ("is_geometrynodes", "snode.tree_type == 'GeometryNodeTree'"),
                    ("group", "snode.edit_tree"), ("selected_nodes_len", "len(context.selected_nodes)"),
                    ("active_node", "context.active_node"), ("layout", "self.layout"),
                    ("layout.operator_context", "'INVOKE_DEFAULT'"),
                    ("layout.operator_context", "'INVOKE_DEFAULT'"),
                    ("layout.operator('node.select', text='Clear Viewer', icon='HIDE_ON').clear_viewer", "True"),
                    ("layout.operator('node.tree_path_parent', text='Exit Group', icon='FILE_PARENT').parent_tree_index", "parent_tree_index"),
                    ("layout.operator_context", "'INVOKE_DEFAULT'"),
                    ("layout.operator_context", "'INVOKE_DEFAULT'"),
                    ("props", "layout.operator('wm.call_panel', text='Rename Active Node...')"),
                    ("props.name", "'TOPBAR_PT_name'"), ("props.keep_open", "False"),
                    ("layout.operator('node.link_make').replace", "False"),
                    ("layout.operator('node.link_make', text='Make and Replace Links').replace", "True"),
                    ("layout.operator('node.group_edit').exit", "False"),
                    ("layout.operator('node.tree_path_parent', text='Exit Group', icon='FILE_PARENT').parent_tree_index", "parent_tree_index"),
                    ("layout.operator_context", "'EXEC_REGION_WIN'"),
                    ("props", "layout.operator('wm.doc_view_manual', text='Online Manual', icon='URL')"),
                    ("props.doc_id", "active_node.bl_idname"),
                ],
                returns: &[
                    "",
                ],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "GeometryNodeTree", "INVOKE_DEFAULT", "NODE_MT_add", "ADD", "node.clipboard_paste",
                    "Paste", "PASTEDOWN", "node.find_node", "Find...", "VIEWZOOM", "node.select",
                    "Clear Viewer", "HIDE_ON", "node.links_cut", "node.links_mute", "node.tree_path_parent",
                    "Exit Group", "FILE_PARENT", "node.link_viewer", "Link to Viewer", "HIDE_OFF",
                    "node.delete_copy_reconnect", "Cut", "node.clipboard_copy", "Copy", "COPYDOWN",
                    "node.duplicate_move", "DUPLICATE", "wm.call_panel", "Rename Active Node...",
                    "TOPBAR_PT_name", "node.link_make", "Make and Replace Links", "node.links_detach",
                    "node.group_make", "Make Group", "NODETREE", "node.group_insert", "Insert Into Group",
                    "GROUP", "node.group_edit", "node.group_ungroup", "Ungroup", "node.join",
                    "Join in New Frame", "node.detach", "Remove from Frame",
                    "NODE_MT_context_menu_select_menu", "NODE_MT_context_menu_show_hide_menu",
                    "EXEC_REGION_WIN", "node.delete_reconnect", "Dissolve", "node.delete", "X",
                    "wm.doc_view_manual", "Online Manual", "URL",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_PT_active_node_generic", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Node",
        bl_space_type: "NODE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Node",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'NODE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Node'"),
            ("bl_label", "'Node'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_PT_active_node_generic", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[],
                layout: &[],
                checks: &[
                    ("context.active_node", "IsNot None"),
                ],
                assignments: &[],
                returns: &[
                    "context.active_node is not None",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "NODE_PT_active_node_generic", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "col.prop", "col.column", "col.row", "row.prop", "row.row",
                    "sub.prop", "sub.menu", "sub.popover", "layout.column", "col.prop", "col.prop",
                    "layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- node", target: "name", text: "", icon: "", args: "(node, 'name', placeholder='Name')" },
                    LayoutNode { kind: "prop", receiver: "col <- node", target: "label", text: "", icon: "", args: "(node, 'label', placeholder='Custom Label')" },
                    LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(heading='Color')" },
                    LayoutNode { kind: "set:active", receiver: "col", target: "node.bl_idname != 'NodeReroute'", text: "", icon: "", args: "node.bl_idname != 'NodeReroute'" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "row <- node", target: "use_custom_color", text: "", icon: "", args: "(node, 'use_custom_color', text='')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "node.use_custom_color", text: "", icon: "", args: "node.use_custom_color" },
                    LayoutNode { kind: "prop", receiver: "sub <- node", target: "color", text: "", icon: "", args: "(node, 'color', text='')" },
                    LayoutNode { kind: "menu", receiver: "sub", target: "NODE_MT_node_color_context_menu", text: "", icon: "DOWNARROW_HLT", args: "('NODE_MT_node_color_context_menu', text='', icon='DOWNARROW_HLT')" },
                    LayoutNode { kind: "popover", receiver: "sub", target: "NODE_PT_node_color_presets", text: "", icon: "PRESET", args: "(panel='NODE_PT_node_color_presets', icon='PRESET', text='')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- node", target: "show_options", text: "", icon: "", args: "(node, 'show_options')" },
                    LayoutNode { kind: "prop", receiver: "col <- node", target: "mute", text: "", icon: "", args: "(node, 'mute')" },
                    LayoutNode { kind: "prop", receiver: "layout <- node", target: "warning_propagation", text: "Propagate", icon: "", args: "(node, 'warning_propagation', text='Propagate')" },
                ],
                checks: &[
                    ("node.bl_idname", "NotEq 'NodeReroute'"),
                    ("tree.type", "In ('GEOMETRY', 'COMPOSITING', 'SHADER')"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("node", "context.active_node"), ("tree", "node.id_data"),
                    ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"),
                    ("col", "layout.column()"), ("col", "col.column(heading='Color')"),
                    ("col.active", "node.bl_idname != 'NodeReroute'"), ("row", "col.row()"),
                    ("sub", "row.row(align=True)"), ("sub.active", "node.use_custom_color"),
                    ("col", "layout.column()"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "name", "Name", "label", "Custom Label", "Color", "NodeReroute", "use_custom_color", "",
                    "color", "NODE_MT_node_color_context_menu", "DOWNARROW_HLT", "NODE_PT_node_color_presets",
                    "PRESET", "show_options", "mute", "GEOMETRY", "COMPOSITING", "SHADER",
                    "warning_propagation", "Propagate",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_PT_active_node_properties", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Properties",
        bl_space_type: "NODE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Node",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'NODE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Node'"),
            ("bl_label", "'Properties'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_PT_active_node_properties", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[],
                layout: &[],
                checks: &[
                    ("context.active_node", "IsNot None"),
                ],
                assignments: &[],
                returns: &[
                    "context.active_node is not None",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "NODE_PT_active_node_properties", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.template_node_inputs",
                ],
                layout: &[
                    LayoutNode { kind: "template_node_inputs", receiver: "layout", target: "node", text: "", icon: "", args: "(node)" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("node", "context.active_node"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "NODE_PT_active_node_custom_properties", bases: &[
            "rna_prop_ui.PropertyPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "NODE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Node",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'NODE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Node'"),
            ("_context_path", "'active_node'"), ("_property_type", "bpy.types.Node"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "NODE_PT_texture_mapping", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Texture Mapping",
        bl_space_type: "NODE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Node",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_space_type", "'NODE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Node'"),
            ("bl_label", "'Texture Mapping'"), ("bl_options", "{'DEFAULT_CLOSED'}"),
            ("COMPAT_ENGINES", "{'BLENDER_RENDER', 'BLENDER_WORKBENCH'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_PT_texture_mapping", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[
                    "hasattr",
                ],
                layout: &[],
                checks: &[
                    ("context.engine", "In cls.COMPAT_ENGINES"),
                ],
                assignments: &[
                    ("node", "context.active_node"),
                ],
                returns: &[
                    "node and hasattr(node, 'texture_mapping') and (context.engine in cls.COMPAT_ENGINES)",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "texture_mapping",
                ],
            },
            MethodDef {
                owner: "NODE_PT_texture_mapping", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.prop", "layout.separator", "layout.column", "col.prop", "col.prop", "col.prop",
                    "layout.separator", "layout.prop", "layout.prop", "layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "prop", receiver: "layout <- mapping", target: "vector_type", text: "", icon: "", args: "(mapping, 'vector_type')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "col <- mapping", target: "mapping_x", text: "Projection X", icon: "", args: "(mapping, 'mapping_x', text='Projection X')" },
                    LayoutNode { kind: "prop", receiver: "col <- mapping", target: "mapping_y", text: "Y", icon: "", args: "(mapping, 'mapping_y', text='Y')" },
                    LayoutNode { kind: "prop", receiver: "col <- mapping", target: "mapping_z", text: "Z", icon: "", args: "(mapping, 'mapping_z', text='Z')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- mapping", target: "translation", text: "", icon: "", args: "(mapping, 'translation')" },
                    LayoutNode { kind: "prop", receiver: "layout <- mapping", target: "rotation", text: "", icon: "", args: "(mapping, 'rotation')" },
                    LayoutNode { kind: "prop", receiver: "layout <- mapping", target: "scale", text: "", icon: "", args: "(mapping, 'scale')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"), ("node", "context.active_node"),
                    ("mapping", "node.texture_mapping"), ("col", "layout.column(align=True)"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "vector_type", "mapping_x", "Projection X", "mapping_y", "Y", "mapping_z", "Z",
                    "translation", "rotation", "scale",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_PT_backdrop", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Backdrop",
        bl_space_type: "NODE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "View",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'NODE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'View'"),
            ("bl_label", "'Backdrop'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_PT_backdrop", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[],
                layout: &[],
                checks: &[
                    ("snode.tree_type", "Eq 'CompositorNodeTree'"),
                ],
                assignments: &[
                    ("snode", "context.space_data"),
                ],
                returns: &[
                    "snode.tree_type == 'CompositorNodeTree'",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "CompositorNodeTree",
                ],
            },
            MethodDef {
                owner: "NODE_PT_backdrop", name: "draw_header",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "self.layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- snode", target: "show_backdrop", text: "", icon: "", args: "(snode, 'show_backdrop', text='')" },
                ],
                checks: &[],
                assignments: &[
                    ("snode", "context.space_data"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "show_backdrop", "",
                ],
            },
            MethodDef {
                owner: "NODE_PT_backdrop", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "col.prop", "col.prop", "col.separator", "col.operator",
                    "col.operator",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "set:active", receiver: "layout", target: "snode.show_backdrop", text: "", icon: "", args: "snode.show_backdrop" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- snode", target: "backdrop_channels", text: "Channels", icon: "", args: "(snode, 'backdrop_channels', text='Channels')" },
                    LayoutNode { kind: "prop", receiver: "col <- snode", target: "backdrop_zoom", text: "Zoom", icon: "", args: "(snode, 'backdrop_zoom', text='Zoom')" },
                    LayoutNode { kind: "prop", receiver: "col <- snode", target: "backdrop_offset", text: "Offset", icon: "", args: "(snode, 'backdrop_offset', text='Offset')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "col", target: "node.backimage_move", text: "Move", icon: "", args: "('node.backimage_move', text='Move')" },
                    LayoutNode { kind: "operator", receiver: "col", target: "node.backimage_fit", text: "Fit", icon: "", args: "('node.backimage_fit', text='Fit')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"), ("snode", "context.space_data"),
                    ("layout.active", "snode.show_backdrop"), ("col", "layout.column()"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "backdrop_channels", "Channels", "backdrop_zoom", "Zoom", "backdrop_offset", "Offset",
                    "node.backimage_move", "Move", "node.backimage_fit", "Fit",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_PT_quality", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Performance",
        bl_space_type: "NODE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Options",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'NODE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Options'"),
            ("bl_label", "'Performance'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_PT_quality", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[],
                layout: &[],
                checks: &[
                    ("snode.tree_type", "Eq 'CompositorNodeTree'"), ("snode.node_tree", "IsNot None"),
                ],
                assignments: &[
                    ("snode", "context.space_data"),
                ],
                returns: &[
                    "snode.tree_type == 'CompositorNodeTree' and snode.node_tree is not None",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "CompositorNodeTree",
                ],
            },
            MethodDef {
                owner: "NODE_PT_quality", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "col.prop", "layout.column", "col.prop", "layout.column",
                    "heading.row", "row.prop", "row.row", "sub.prop", "heading.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- rd", target: "compositor_device", text: "Device", icon: "", args: "(rd, 'compositor_device', text='Device')" },
                    LayoutNode { kind: "prop", receiver: "col <- rd", target: "compositor_precision", text: "Precision", icon: "", args: "(rd, 'compositor_precision', text='Precision')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Cache', align=True)" },
                    LayoutNode { kind: "prop", receiver: "col <- rd", target: "use_compositor_frames_cache", text: "Frames", icon: "", args: "(rd, 'use_compositor_frames_cache', text='Frames')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Proxy', align=True)" },
                    LayoutNode { kind: "row", receiver: "heading", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- rd", target: "compositor_proxy_use_preview_scale", text: "", icon: "", args: "(rd, 'compositor_proxy_use_preview_scale', text='')" },
                    LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "sub", target: "rd.compositor_proxy_use_preview_scale", text: "", icon: "", args: "rd.compositor_proxy_use_preview_scale" },
                    LayoutNode { kind: "prop", receiver: "sub <- rd", target: "compositor_proxy_preview_scale", text: "", icon: "", args: "(rd, 'compositor_proxy_preview_scale', text='')" },
                    LayoutNode { kind: "prop", receiver: "heading <- rd", target: "compositor_proxy_adapt_to_render_scale", text: "Adapt To Render Scale", icon: "", args: "(rd, 'compositor_proxy_adapt_to_render_scale', text='Adapt To Render Scale')" },
                ],
                checks: &[
                    ("rd.compositor_device", "Eq 'GPU'"), ("snode.node_tree_sub_type", "Eq 'SCENE'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"), ("scene", "context.scene"),
                    ("rd", "scene.render"), ("snode", "context.space_data"), ("col", "layout.column()"),
                    ("col", "layout.column(heading='Cache', align=True)"),
                    ("heading", "layout.column(heading='Proxy', align=True)"),
                    ("row", "heading.row(align=True)"), ("sub", "row.row()"),
                    ("sub.active", "rd.compositor_proxy_use_preview_scale"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "compositor_device", "Device", "GPU", "compositor_precision", "Precision", "SCENE",
                    "Cache", "use_compositor_frames_cache", "Frames", "Proxy",
                    "compositor_proxy_use_preview_scale", "", "compositor_proxy_preview_scale",
                    "compositor_proxy_adapt_to_render_scale", "Adapt To Render Scale",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_PT_overlay", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Overlays",
        bl_space_type: "NODE_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'NODE_EDITOR'"), ("bl_region_type", "'HEADER'"), ("bl_label", "'Overlays'"),
            ("bl_ui_units_x", "14"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_PT_overlay", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.label", "layout.column", "col.prop", "col.prop", "col.separator", "col.prop",
                    "col.prop", "col.separator", "col.prop", "col.row", "row.prop", "col.separator",
                    "col.prop", "col.prop", "col.prop", "col.column", "col.column", "subcol.prop",
                    "subcol.row", "row.prop", "row.prop",
                ],
                layout: &[
                    LayoutNode { kind: "label", receiver: "layout", target: "", text: "Node Editor Overlays", icon: "", args: "(text='Node Editor Overlays')" },
                    LayoutNode { kind: "set:active", receiver: "layout", target: "overlay.show_overlays", text: "", icon: "", args: "overlay.show_overlays" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- overlay", target: "show_wire_color", text: "Wire Colors", icon: "", args: "(overlay, 'show_wire_color', text='Wire Colors')" },
                    LayoutNode { kind: "prop", receiver: "col <- overlay", target: "show_reroute_auto_labels", text: "Reroute Auto Labels", icon: "", args: "(overlay, 'show_reroute_auto_labels', text='Reroute Auto Labels')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- overlay", target: "show_context_path", text: "Context Path", icon: "", args: "(overlay, 'show_context_path', text='Context Path')" },
                    LayoutNode { kind: "prop", receiver: "col <- snode", target: "show_annotation", text: "Annotations", icon: "", args: "(snode, 'show_annotation', text='Annotations')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- overlay", target: "show_previews", text: "Previews", icon: "", args: "(overlay, 'show_previews', text='Previews')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "row <- overlay", target: "preview_shape", text: "", icon: "", args: "(overlay, 'preview_shape', expand=True)" },
                    LayoutNode { kind: "set:active", receiver: "row", target: "overlay.show_previews", text: "", icon: "", args: "overlay.show_previews" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- overlay", target: "show_timing", text: "Timings", icon: "", args: "(overlay, 'show_timing', text='Timings')" },
                    LayoutNode { kind: "prop", receiver: "col <- overlay", target: "show_named_attributes", text: "Named Attributes", icon: "", args: "(overlay, 'show_named_attributes', text='Named Attributes')" },
                    LayoutNode { kind: "prop", receiver: "col <- overlay", target: "show_timing", text: "Timings", icon: "", args: "(overlay, 'show_timing', text='Timings')" },
                    LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "set:active", receiver: "subcol", target: "overlay.show_render_size and snode.show_backdrop", text: "", icon: "", args: "overlay.show_render_size and snode.show_backdrop" },
                    LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "subcol <- overlay", target: "show_text_info", text: "", icon: "", args: "(overlay, 'show_text_info')" },
                    LayoutNode { kind: "set:active", receiver: "subcol", target: "snode.show_backdrop", text: "", icon: "", args: "snode.show_backdrop" },
                    LayoutNode { kind: "row", receiver: "subcol", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- overlay", target: "show_render_size", text: "Render Region", icon: "", args: "(overlay, 'show_render_size', text='Render Region')" },
                    LayoutNode { kind: "prop", receiver: "row <- overlay", target: "passepartout_alpha", text: "Passepartout", icon: "", args: "(overlay, 'passepartout_alpha', text='Passepartout')" },
                ],
                checks: &[
                    ("snode.tree_type", "Eq 'ShaderNodeTree'"), ("snode.tree_type", "Eq 'GeometryNodeTree'"),
                    ("snode.tree_type", "Eq 'CompositorNodeTree'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("snode", "context.space_data"), ("overlay", "snode.overlay"),
                    ("layout.active", "overlay.show_overlays"), ("col", "layout.column()"),
                    ("row", "col.row()"), ("row.active", "overlay.show_previews"),
                    ("subcol", "col.column(align=True)"),
                    ("subcol.active", "overlay.show_render_size and snode.show_backdrop"),
                    ("subcol", "col.column()"), ("subcol.active", "snode.show_backdrop"),
                    ("row", "subcol.row(align=True)"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "Node Editor Overlays", "show_wire_color", "Wire Colors", "show_reroute_auto_labels",
                    "Reroute Auto Labels", "show_context_path", "Context Path", "show_annotation",
                    "Annotations", "show_previews", "Previews", "ShaderNodeTree", "preview_shape",
                    "GeometryNodeTree", "show_timing", "Timings", "show_named_attributes", "Named Attributes",
                    "CompositorNodeTree", "show_text_info", "show_render_size", "Render Region",
                    "passepartout_alpha", "Passepartout",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_MT_node_tree_interface_context_menu", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "Node Tree Interface Specials",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Node Tree Interface Specials'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_MT_node_tree_interface_context_menu", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator", "layout.separator", "layout.operator", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.interface_item_duplicate", text: "", icon: "DUPLICATE", args: "('node.interface_item_duplicate', icon='DUPLICATE')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.interface_item_make_panel_toggle", text: "", icon: "", args: "('node.interface_item_make_panel_toggle')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.interface_item_unlink_panel_toggle", text: "", icon: "", args: "('node.interface_item_unlink_panel_toggle')" },
                ],
                checks: &[
                    ("active_item.item_type", "Eq 'SOCKET'"), ("active_item.item_type", "Eq 'PANEL'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("snode", "context.space_data"), ("tree", "snode.edit_tree"),
                    ("active_item", "tree.interface.active"),
                ],
                returns: &[],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[
                    "node.interface_item_duplicate", "DUPLICATE", "SOCKET",
                    "node.interface_item_make_panel_toggle", "PANEL",
                    "node.interface_item_unlink_panel_toggle",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_MT_node_tree_interface_new_item", bases: &[
            "Menu",
        ],
        bl_idname: "",
        bl_label: "New Item",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'New Item'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_MT_node_tree_interface_new_item", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.operator_enum", "layout.operator",
                ],
                layout: &[
                    LayoutNode { kind: "operator_enum", receiver: "layout", target: "node.interface_item_new", text: "", icon: "", args: "('node.interface_item_new', 'item_type')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "node.interface_item_new_panel_toggle", text: "Panel Toggle", icon: "", args: "('node.interface_item_new_panel_toggle', text='Panel Toggle')" },
                ],
                checks: &[
                    ("active_item.item_type", "Eq 'PANEL'"),
                ],
                assignments: &[
                    ("layout", "self.layout"),
                    ("active_item", "context.space_data.edit_tree.interface.active"),
                ],
                returns: &[],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "node.interface_item_new", "item_type", "PANEL", "node.interface_item_new_panel_toggle",
                    "Panel Toggle",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_PT_node_tree_properties", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Group",
        bl_space_type: "NODE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Group",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'NODE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Group'"),
            ("bl_label", "'Group'"), ("bl_order", "0"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_PT_node_tree_properties", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[],
                layout: &[],
                checks: &[
                    ("snode", "Is None"), ("group", "Is None"),
                ],
                assignments: &[
                    ("snode", "context.space_data"), ("group", "snode.edit_tree"),
                ],
                returns: &[
                    "False", "False", "False", "True",
                ],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "NODE_PT_node_tree_properties", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "col.prop", "col.textbox", "col.prop", "col.row", "row.prop",
                    "row.operator", "col.row", "row.prop", "col.panel", "header.label", "body.column",
                    "col.prop", "col.prop", "col.panel", "header.label", "body.column", "col.prop", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- group", target: "name", text: "Name", icon: "", args: "(group, 'name', text='Name', placeholder='Name')" },
                    LayoutNode { kind: "textbox", receiver: "col", target: "", text: "", icon: "", args: "(data, 'description', placeholder='Description')" },
                    LayoutNode { kind: "prop", receiver: "col <- group", target: "color_tag", text: "", icon: "", args: "(group, 'color_tag')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "row <- group", target: "default_group_node_width", text: "Node Width", icon: "", args: "(group, 'default_group_node_width', text='Node Width')" },
                    LayoutNode { kind: "operator", receiver: "row", target: "node.default_group_width_set", text: "", icon: "NODE", args: "('node.default_group_width_set', text='', icon='NODE')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "set:active", receiver: "row", target: "group.is_modifier", text: "", icon: "", args: "group.is_modifier" },
                    LayoutNode { kind: "prop", receiver: "row <- group", target: "show_modifier_manage_panel", text: "", icon: "", args: "(group, 'show_modifier_manage_panel')" },
                    LayoutNode { kind: "panel", receiver: "col", target: "group_usage", text: "", icon: "", args: "('group_usage')" },
                    LayoutNode { kind: "label", receiver: "header", target: "", text: "Usage", icon: "", args: "(text='Usage')" },
                    LayoutNode { kind: "column", receiver: "body", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "col <- group", target: "is_modifier", text: "", icon: "", args: "(group, 'is_modifier')" },
                    LayoutNode { kind: "prop", receiver: "col <- group", target: "is_tool", text: "", icon: "", args: "(group, 'is_tool')" },
                    LayoutNode { kind: "panel", receiver: "col", target: "group_usage", text: "", icon: "", args: "('group_usage')" },
                    LayoutNode { kind: "label", receiver: "header", target: "", text: "Usage", icon: "", args: "(text='Usage')" },
                    LayoutNode { kind: "column", receiver: "body", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop", receiver: "col <- group", target: "is_strip_modifier", text: "", icon: "", args: "(group, 'is_strip_modifier')" },
                    LayoutNode { kind: "prop", receiver: "col <- group", target: "allow_usage_in_scene_compositor_effect", text: "", icon: "", args: "(group, 'allow_usage_in_scene_compositor_effect')" },
                ],
                checks: &[
                    ("group.bl_idname", "Eq 'GeometryNodeTree'"),
                    ("group.bl_idname", "Eq 'CompositorNodeTree'"),
                ],
                assignments: &[
                    ("layout", "self.layout"), ("snode", "context.space_data"), ("group", "snode.edit_tree"),
                    ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"),
                    ("col", "layout.column()"), ("data", "group.asset_data if group.asset_data else group"),
                    ("row", "col.row(align=True)"), ("row", "col.row()"), ("row.active", "group.is_modifier"),
                    ("(header, body)", "col.panel('group_usage')"), ("col", "body.column(align=True)"),
                    ("(header, body)", "col.panel('group_usage')"), ("col", "body.column(align=True)"),
                ],
                returns: &[
                    "",
                ],
                control_flow: &[
                    "IfExp", "If",
                ],
                nested: &[],
                strings: &[
                    "name", "Name", "description", "Description", "color_tag", "default_group_node_width",
                    "Node Width", "node.default_group_width_set", "", "NODE", "GeometryNodeTree",
                    "show_modifier_manage_panel", "group_usage", "Usage", "is_modifier", "is_tool",
                    "CompositorNodeTree", "is_strip_modifier", "allow_usage_in_scene_compositor_effect",
                ],
            },
        ],
    },
    ClassDef {
        name: "NODE_PT_node_tree_animation", bases: &[
            "Panel",
        ],
        bl_idname: "",
        bl_label: "Animation",
        bl_space_type: "NODE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "Group",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_space_type", "'NODE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'Group'"),
            ("bl_label", "'Animation'"), ("bl_options", "{'DEFAULT_CLOSED'}"), ("bl_order", "20"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_PT_node_tree_animation", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[],
                layout: &[],
                checks: &[
                    ("snode", "Is None"), ("group", "Is None"),
                ],
                assignments: &[
                    ("snode", "context.space_data"), ("group", "snode.edit_tree"),
                ],
                returns: &[
                    "False", "False", "False", "True",
                ],
                control_flow: &[
                    "If",
                ],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "NODE_PT_node_tree_animation", name: "draw",
                args: &[
                    "self", "context",
                ],
                decorators: &[],
                doc: "",
                imports: &[],
                calls: &[
                    "layout.column", "anim.draw_action_and_slot_selector_for_id",
                ],
                layout: &[
                    LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                    LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"), ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"), ("snode", "context.space_data"),
                    ("group", "snode.edit_tree"), ("col", "layout.column(align=True)"),
                ],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "NODE_PT_annotation", bases: &[
            "AnnotationDataPanel", "Panel",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "NODE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "View",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_CLOSED",
        ],
        attrs: &[
            ("bl_space_type", "'NODE_EDITOR'"), ("bl_region_type", "'UI'"), ("bl_category", "'View'"),
            ("bl_options", "{'DEFAULT_CLOSED'}"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_PT_annotation", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[],
                layout: &[],
                checks: &[
                    ("snode", "IsNot None"), ("snode.node_tree", "IsNot None"),
                ],
                assignments: &[
                    ("snode", "context.space_data"),
                ],
                returns: &[
                    "snode is not None and snode.node_tree is not None",
                ],
                control_flow: &[
                    "BoolOp",
                ],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "NODE_AST_compositor", bases: &[
            "bpy.types.AssetShelf",
        ],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "NODE_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[
            "DEFAULT_VISIBLE", "STORE_ENABLED_CATALOGS_IN_PREFERENCES",
        ],
        attrs: &[
            ("bl_space_type", "'NODE_EDITOR'"), ("bl_region_type", "'UI'"),
            ("bl_options", "{'DEFAULT_VISIBLE', 'STORE_ENABLED_CATALOGS_IN_PREFERENCES'}"),
            ("filter_node_tree", "True"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "NODE_AST_compositor", name: "poll",
                args: &[
                    "cls", "context",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[],
                calls: &[],
                layout: &[],
                checks: &[
                    ("context.space_data.tree_type", "Eq 'CompositorNodeTree'"),
                ],
                assignments: &[],
                returns: &[
                    "context.space_data.tree_type == 'CompositorNodeTree'",
                ],
                control_flow: &[],
                nested: &[],
                strings: &[
                    "CompositorNodeTree",
                ],
            },
            MethodDef {
                owner: "NODE_AST_compositor", name: "asset_poll",
                args: &[
                    "cls", "asset",
                ],
                decorators: &[
                    "classmethod",
                ],
                doc: "",
                imports: &[
                    "os", "pathlib: Path",
                ],
                calls: &[
                    "asset.metadata.get", "Path", "os.path.join", "bpy.utils.system_resource", "Path",
                ],
                layout: &[],
                checks: &[
                    ("asset.id_type", "NotEq 'NODETREE'"),
                    ("asset.metadata.get('type')", "NotEq compositing_type.value"),
                    ("Path(asset.full_library_path)", "Eq compositor_essentials_path"),
                    ("asset.name", "In ignored_essentials"),
                ],
                assignments: &[
                    ("compositing_type", "bpy.types.NodeTree.bl_rna.properties['type'].enum_items['COMPOSITING']"),
                    ("ignored_essentials", "{'Combine Cylindrical', 'Combine Spherical', 'Separate Cylindrical', 'Separate Spherical', '3D to Screen Space', 'Screen to 3D Space', 'Project with Depth', 'Transform and Project'}"),
                    ("compositor_essentials_path", "Path(os.path.join(bpy.utils.system_resource('DATAFILES'), 'assets', 'nodes', 'compositing_nodes_essentials.blend'))"),
                ],
                returns: &[
                    "False", "False", "True",
                ],
                control_flow: &[
                    "If", "BoolOp",
                ],
                nested: &[],
                strings: &[
                    "type", "COMPOSITING", "NODETREE", "Combine Cylindrical", "Combine Spherical",
                    "Separate Cylindrical", "Separate Spherical", "3D to Screen Space", "Screen to 3D Space",
                    "Project with Depth", "Transform and Project", "DATAFILES", "assets", "nodes",
                    "compositing_nodes_essentials.blend",
                ],
            },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef {
        owner: "", name: "node_panel",
        args: &[
            "cls",
        ],
        decorators: &[],
        doc: "",
        imports: &[],
        calls: &[
            "cls.__dict__.copy", "node_cls_dict.pop", "type", "hasattr",
        ],
        layout: &[],
        checks: &[],
        assignments: &[
            ("node_cls_dict", "cls.__dict__.copy()"),
            ("node_cls", "type('NODE_' + cls.__name__, cls.__bases__, node_cls_dict)"),
            ("node_cls.bl_space_type", "'NODE_EDITOR'"), ("node_cls.bl_region_type", "'UI'"),
            ("node_cls.bl_category", "'Options'"),
            ("node_cls.bl_parent_id", "'NODE_' + node_cls.bl_parent_id"),
        ],
        returns: &[
            "node_cls",
        ],
        control_flow: &[
            "If",
        ],
        nested: &[],
        strings: &[
            "bl_rna", "NODE_", "NODE_EDITOR", "UI", "Options", "bl_parent_id",
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_shape() {
        assert_eq!(CLASSES.len(), 32);
        assert_eq!(REGISTERED_CLASSES.len(), 39);
        assert_eq!(FUNCTIONS.len(), 1);
        assert_eq!(CLASSES[0].name, "NODE_HT_header");
        assert!(is_registered("NODE_HT_header"));
        assert_eq!(layout_node_count(), 390);
        assert!(layout_operator_targets().contains(&"world.convert_volume_to_mesh"));
    }

    #[test]
    fn effective_class_fields() {
        let class = class_by_name("NODE_HT_header").unwrap();
        assert_eq!(class.bl_space_type, "NODE_EDITOR");
        assert_eq!(class.bl_region_type, "");
        assert_eq!(class.bl_label, "");
        assert!(class_by_idname("NODE_HT_header").is_some());
        assert!(!classes_in_space("NODE_EDITOR").is_empty());
    }

    #[test]
    fn node_panel_clone_logic() {
        assert_eq!(node_panel_name("MATERIAL_PT_viewport"),
                   "NODE_MATERIAL_PT_viewport");
        assert_eq!(node_panel_parent_id(Some("MATERIAL_PT_context")),
                   Some("NODE_MATERIAL_PT_context".to_string()));
        assert_eq!(node_panel_parent_id(None), None);
        assert_eq!(NODE_PANEL_SPACE_TYPE, "NODE_EDITOR");
        assert!(active_node_panel_poll(true));
        assert!(!active_node_panel_poll(false));
    }
}
