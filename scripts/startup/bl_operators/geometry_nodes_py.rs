//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/geometry_nodes.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/geometry_nodes.py";
pub const ORIGINAL_LINES: u32 = 384;
pub const STATUS: &str = "written-partial: bpy runtime/host objects, RNA registration and operator execution not modelled; registration/property/layout/call/check/assignment tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Operator", "bpy.props: BoolProperty", "bpy.app.translations: pgettext_data as data_", "geometry_node_group_empty_tool_new: re"];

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
    pub doc: &'static str,
    pub return_annotation: &'static str,
    pub calls: &'static [&'static str],
    pub layout: &'static [LayoutNode],
    pub checks: &'static [(&'static str, &'static str)],
    pub assignments: &'static [(&'static str, &'static str)],
    pub returns: &'static [&'static str],
    pub raises: &'static [&'static str],
    pub control_flow: &'static [&'static str],
    pub other_statements: &'static [&'static str],
    pub nested_functions: &'static [&'static str],
    pub nested_methods: &'static [MethodDef],
}

/// Registration record for one declared class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassDef {
    pub name: &'static str,
    pub bases: &'static [&'static str],
    pub decorators: &'static [&'static str],
    pub keywords: &'static [(&'static str, &'static str)],
    pub doc: &'static str,
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
    pub bl_description: &'static str,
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

pub fn classes_with_option(option: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_options.contains(&option)).collect()
}

/// Every non-empty operator/panel/menu idname declared by a class.
pub fn operator_idnames() -> Vec<&'static str> {
    CLASSES.iter().map(|c| c.bl_idname).filter(|s| !s.is_empty()).collect()
}

pub fn property_by_name<'a>(class: &'a ClassDef, name: &str) -> Option<&'a PropertyDef> {
    class.properties.iter().find(|p| p.name == name)
}

/// All methods (class methods and free functions, incl. nested) with `name`.
pub fn methods_named(name: &str) -> Vec<&'static MethodDef> {
    fn walk<'a>(m: &'a MethodDef, name: &str, out: &mut Vec<&'a MethodDef>) {
        if m.name == name { out.push(m); }
        for n in m.nested_methods { walk(n, name, out); }
    }
    let mut out = Vec::new();
    for class in CLASSES { for m in class.methods { walk(m, name, &mut out); } }
    for m in FUNCTIONS { walk(m, name, &mut out); }
    out
}

/// Full call expressions containing `needle`, across every method/function.
pub fn calls_containing(needle: &str) -> Vec<&'static str> {
    fn walk(m: &MethodDef, needle: &str, out: &mut Vec<&'static str>) {
        for c in m.calls { if c.contains(needle) { out.push(c); } }
        for n in m.nested_methods { walk(n, needle, out); }
    }
    let mut out = Vec::new();
    for class in CLASSES { for m in class.methods { walk(m, needle, &mut out); } }
    for m in FUNCTIONS { walk(m, needle, &mut out); }
    out
}

fn method_layout_count(m: &MethodDef) -> usize {
    m.layout.len() + m.nested_methods.iter().map(method_layout_count).sum::<usize>()
}

fn collect_layout_operators(m: &MethodDef, out: &mut Vec<&'static str>) {
    for node in m.layout {
        if node.kind == "operator" && !node.target.is_empty() {
            out.push(node.target);
        }
    }
    for n in m.nested_methods {
        collect_layout_operators(n, out);
    }
}

/// Every operator idname referenced from any layout tree, in order.
pub fn layout_operator_targets() -> Vec<&'static str> {
    let mut out = Vec::new();
    for class in CLASSES {
        for method in class.methods {
            collect_layout_operators(method, &mut out);
        }
    }
    for method in FUNCTIONS {
        collect_layout_operators(method, &mut out);
    }
    out
}

pub fn layout_node_count() -> usize {
    CLASSES.iter().flat_map(|c| c.methods.iter()).map(method_layout_count).sum::<usize>()
        + FUNCTIONS.iter().map(method_layout_count).sum::<usize>()
}

pub fn property_count() -> usize {
    CLASSES.iter().map(|c| c.properties.len()).sum()
}

pub fn method_count() -> usize {
    CLASSES.iter().map(|c| c.methods.len()).sum::<usize>() + FUNCTIONS.len()
}


pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "MoveModifierToNodes", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Move inputs and outputs from in the modifier to a new node group",
        bl_idname: "object.geometry_nodes_move_to_nodes", bl_label: "Move to Nodes", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Move inputs and outputs from in the modifier to a new node group"), ("bl_idname", "'object.geometry_nodes_move_to_nodes'"), ("bl_label", "'Move to Nodes'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("use_selected_objects: BoolProperty(name='Selected Objects', description='Affect all selected objects instead of just the active object')", "")],
        properties: &[
            PropertyDef { name: "use_selected_objects", kind: "BoolProperty", args: &[("name", "'Selected Objects'"), ("description", "'Affect all selected objects instead of just the active object'")] },
        ],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &["edit_geometry_nodes_modifier_poll(context)"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["edit_geometry_nodes_modifier_poll(context)"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "event"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self.execute(context)"],
            layout: &[],
            checks: &[("if", "event.alt")], assignments: &[("self.use_selected_objects", "True")],
            returns: &["self.execute(context)"], raises: &[], control_flow: &["if event.alt"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["get_context_modifier(context)", "create_wrapper_group(self, modifier, old_group)"],
            layout: &[],
            checks: &[("if", "not active_modifier"), ("if", "self.use_selected_objects"), ("if", "not modifier"), ("if", "not old_group"), ("if", "new_group")], assignments: &[("active_modifier", "get_context_modifier(context)"), ("modifier_name", "active_modifier.name"), ("objects", "[]"), ("objects", "context.selected_editable_objects"), ("objects", "[context.object]"), ("for ob", "objects"), ("modifier", "ob.modifiers[modifier_name]"), ("old_group", "modifier.node_group"), ("new_group", "create_wrapper_group(self, modifier, old_group)"), ("modifier.node_group", "new_group")],
            returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if not active_modifier", "if self.use_selected_objects", "for ob in objects", "if not modifier", "continue", "if not old_group", "continue", "if new_group"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NewGeometryNodesModifier", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Create a new modifier with a new geometry node group",
        bl_idname: "node.new_geometry_nodes_modifier", bl_label: "New Geometry Node Modifier", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Create a new modifier with a new geometry node group"), ("bl_idname", "'node.new_geometry_nodes_modifier'"), ("bl_label", "'New Geometry Node Modifier'"), ("bl_options", "{'REGISTER', 'UNDO'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &["geometry_modifier_poll(context)"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["geometry_modifier_poll(context)"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["ob.modifiers.new(data_('GeometryNodes'), 'NODES')", "data_('GeometryNodes')", "geometry_node_group_empty_modifier_new(data_('Geometry Nodes'), add_geometry_input)", "data_('Geometry Nodes')"],
            layout: &[],
            checks: &[("if", "not modifier")], assignments: &[("ob", "context.object"), ("modifier", "ob.modifiers.new(data_('GeometryNodes'), 'NODES')"), ("is_first_modifier", "ob.modifiers[0] == modifier"), ("add_geometry_input", "not (ob.type == 'EMPTY' and ob.instance_collection is None and is_first_modifier)"), ("group", "geometry_node_group_empty_modifier_new(data_('Geometry Nodes'), add_geometry_input)"), ("modifier.node_group", "group")],
            returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if not modifier"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NewGeometryNodeTreeAssign", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Create a new geometry node group and assign it to the active modifier",
        bl_idname: "node.new_geometry_node_group_assign", bl_label: "Assign New Geometry Node Group", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Create a new geometry node group and assign it to the active modifier"), ("bl_idname", "'node.new_geometry_node_group_assign'"), ("bl_label", "'Assign New Geometry Node Group'"), ("bl_options", "{'REGISTER', 'UNDO'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &["geometry_modifier_poll(context)"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["geometry_modifier_poll(context)"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["get_context_modifier(context)", "geometry_node_group_empty_modifier_new(data_('Geometry Nodes'), add_geometry_input)", "data_('Geometry Nodes')"],
            layout: &[],
            checks: &[("if", "not modifier")], assignments: &[("modifier", "get_context_modifier(context)"), ("ob", "context.object"), ("is_first_modifier", "ob.modifiers[0] == modifier"), ("add_geometry_input", "not (ob.type == 'EMPTY' and ob.instance_collection is None and is_first_modifier)"), ("group", "geometry_node_group_empty_modifier_new(data_('Geometry Nodes'), add_geometry_input)"), ("modifier.node_group", "group")],
            returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if not modifier"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "NewGeometryNodeGroupTool", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Create a new geometry node group for a tool",
        bl_idname: "node.new_geometry_node_group_tool", bl_label: "New Geometry Node Tool Group", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Create a new geometry node group for a tool"), ("bl_idname", "'node.new_geometry_node_group_tool'"), ("bl_label", "'New Geometry Node Tool Group'"), ("bl_options", "{'REGISTER', 'UNDO'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("space", "context.space_data")],
            returns: &["space and space.type == 'NODE_EDITOR' and (space.node_tree_sub_type == 'TOOL')"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["geometry_node_group_empty_tool_new(context)"],
            layout: &[],
            checks: &[], assignments: &[("group", "geometry_node_group_empty_tool_new(context)"), ("context.space_data.selected_node_group", "group")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "ZoneOperator", bases: &[], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "", bl_label: "", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "get_node", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[("if", "node is None"), ("if", "node.bl_idname == cls.output_node_type"), ("if", "node.bl_idname == cls.input_node_type")], assignments: &[("node", "context.active_node")],
            returns: &["None", "node", "node.paired_output"], raises: &[], control_flow: &["if node is None", "if node.bl_idname == cls.output_node_type", "if node.bl_idname == cls.input_node_type"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &["cls.get_node(context)"],
            layout: &[],
            checks: &[("if", "not space or space.type != 'NODE_EDITOR' or (not space.edit_tree) or (not space.edit_tree.is_editable)"), ("if", "cls.get_node(context) is None")], assignments: &[("space", "context.space_data")],
            returns: &["False", "False", "True"], raises: &[], control_flow: &["if not space or space.type != 'NODE_EDITOR' or (not space.edit_tree) or (not space.edit_tree.is_editable)", "if cls.get_node(context) is None"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "add_empty_geometry_node_group", args: &["name", "add_geometry_input=True"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["bpy.data.node_groups.new(name, 'GeometryNodeTree')", "group.interface.new_socket(data_('Geometry'), in_out='INPUT', socket_type='NodeSocketGeometry')", "data_('Geometry')", "group.nodes.new('NodeGroupInput')", "group.interface.new_socket(data_('Geometry'), in_out='OUTPUT', socket_type='NodeSocketGeometry')", "data_('Geometry')", "group.nodes.new('NodeGroupOutput')"],
        layout: &[],
        checks: &[("if", "add_geometry_input")], assignments: &[("group", "bpy.data.node_groups.new(name, 'GeometryNodeTree')"), ("input_node", "group.nodes.new('NodeGroupInput')"), ("input_node.select", "False"), ("input_node.location.x", "-200 - input_node.width"), ("output_node", "group.nodes.new('NodeGroupOutput')"), ("output_node.is_active_output", "True"), ("output_node.select", "False"), ("output_node.location.x", "200")],
        returns: &["group"], raises: &[], control_flow: &["if add_geometry_input"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "geometry_node_group_empty_new", args: &["name", "add_geometry_input=True"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["add_empty_geometry_node_group(name, add_geometry_input)", "group.links.new(group.nodes[data_('Group Input')].outputs[0], group.nodes[data_('Group Output')].inputs[0])", "data_('Group Input')", "data_('Group Output')"],
        layout: &[],
        checks: &[("if", "add_geometry_input")], assignments: &[("group", "add_empty_geometry_node_group(name, add_geometry_input)")],
        returns: &["group"], raises: &[], control_flow: &["if add_geometry_input"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "geometry_node_group_empty_modifier_new", args: &["name", "add_geometry_input=True"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["geometry_node_group_empty_new(name, add_geometry_input)"],
        layout: &[],
        checks: &[], assignments: &[("group", "geometry_node_group_empty_new(name, add_geometry_input)"), ("group.is_modifier", "True")],
        returns: &["group"], raises: &[], control_flow: &[],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "geometry_node_group_empty_tool_new", args: &["context"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["geometry_node_group_empty_new(data_('Tool'))", "data_('Tool')", "re.sub('[^0-9a-z]+', '_', group.name.strip().lower())", "group.name.strip().lower()", "group.name.strip()"],
        layout: &[],
        checks: &[("ifexp", "ob"), ("if", "ob_type == 'CURVES'"), ("if", "ob_type == 'POINTCLOUD'"), ("if", "ob_type == 'GREASEPENCIL'"), ("ifexp", "ob"), ("if", "mode in {'SCULPT', 'SCULPT_CURVES', 'SCULPT_GREASE_PENCIL'}"), ("if", "mode == 'PAINT_GREASE_PENCIL'"), ("if", "mode == 'EDIT'")], assignments: &[("group", "geometry_node_group_empty_new(data_('Tool'))"), ("group.use_fake_user", "True"), ("group.is_tool", "True"), ("group.node_tool_idname", "'geometry.' + re.sub('[^0-9a-z]+', '_', group.name.strip().lower())"), ("ob", "context.object"), ("ob_type", "ob.type if ob else 'MESH'"), ("group.is_type_curve", "True"), ("group.is_type_pointcloud", "True"), ("group.is_type_grease_pencil", "True"), ("group.is_type_mesh", "True"), ("mode", "ob.mode if ob else 'OBJECT'"), ("group.is_mode_sculpt", "True"), ("group.is_mode_paint", "True"), ("group.is_mode_edit", "True"), ("group.is_mode_object", "True")],
        returns: &["group"], raises: &[], control_flow: &["if ob_type == 'CURVES'", "if ob_type == 'POINTCLOUD'", "if ob_type == 'GREASEPENCIL'", "if mode in {'SCULPT', 'SCULPT_CURVES', 'SCULPT_GREASE_PENCIL'}", "if mode == 'PAINT_GREASE_PENCIL'", "if mode == 'EDIT'"],
        other_statements: &["import re"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "geometry_modifier_poll", args: &["context"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &[],
        layout: &[],
        checks: &[("if", "not ob or ob.type not in {'MESH', 'POINTCLOUD', 'VOLUME', 'CURVE', 'FONT', 'CURVES', 'GREASEPENCIL', 'EMPTY'}")], assignments: &[("ob", "context.object")],
        returns: &["False", "True"], raises: &[], control_flow: &["if not ob or ob.type not in {'MESH', 'POINTCLOUD', 'VOLUME', 'CURVE', 'FONT', 'CURVES', 'GREASEPENCIL', 'EMPTY'}"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "get_context_modifier", args: &["context"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["getattr(context, 'modifier', ...)"],
        layout: &[],
        checks: &[("if", "modifier is ..."), ("if", "ob is None"), ("if", "modifier is None or modifier.type != 'NODES'")], assignments: &[("modifier", "getattr(context, 'modifier', ...)"), ("ob", "context.object"), ("modifier", "ob.modifiers.active")],
        returns: &["None", "None", "modifier"], raises: &[], control_flow: &["if modifier is ...", "if ob is None", "if modifier is None or modifier.type != 'NODES'"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "edit_geometry_nodes_modifier_poll", args: &["context"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["get_context_modifier(context)"],
        layout: &[],
        checks: &[("if", "modifier is None")], assignments: &[("modifier", "get_context_modifier(context)")],
        returns: &["False", "modifier.id_data.is_editable"], raises: &[], control_flow: &["if modifier is None"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "socket_idname_to_attribute_type", args: &["idname"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["idname.startswith('NodeSocketInt')", "idname.startswith('NodeSocketColor')", "idname.startswith('NodeSocketVector')", "idname.startswith('NodeSocketBool')", "idname.startswith('NodeSocketFloat')", "ValueError('Unsupported socket type')"],
        layout: &[],
        checks: &[("if", "idname.startswith('NodeSocketInt')"), ("if", "idname.startswith('NodeSocketColor')"), ("if", "idname.startswith('NodeSocketVector')"), ("if", "idname.startswith('NodeSocketBool')"), ("if", "idname.startswith('NodeSocketFloat')")], assignments: &[],
        returns: &["'INT'", "'FLOAT_COLOR'", "'FLOAT_VECTOR'", "'BOOLEAN'", "'FLOAT'"], raises: &["ValueError('Unsupported socket type')"], control_flow: &["if idname.startswith('NodeSocketInt')", "if idname.startswith('NodeSocketColor')", "if idname.startswith('NodeSocketVector')", "if idname.startswith('NodeSocketBool')", "if idname.startswith('NodeSocketFloat')", "raise ValueError('Unsupported socket type')"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "get_socket_with_identifier", args: &["sockets", "identifier"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &[],
        layout: &[],
        checks: &[("if", "socket.identifier == identifier")], assignments: &[("for socket", "sockets")],
        returns: &["socket", "None"], raises: &[], control_flow: &["for socket in sockets", "if socket.identifier == identifier"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "get_enabled_socket_with_name", args: &["sockets", "name"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &[],
        layout: &[],
        checks: &[("if", "socket.name == name and socket.enabled")], assignments: &[("for socket", "sockets")],
        returns: &["socket", "None"], raises: &[], control_flow: &["for socket in sockets", "if socket.name == name and socket.enabled"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "create_wrapper_group", args: &["operator", "modifier", "old_group"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["bpy.data.node_groups.new(wrapper_name, 'GeometryNodeTree')", "group.interface.new_socket(data_('Geometry'), in_out='OUTPUT', socket_type='NodeSocketGeometry')", "data_('Geometry')", "next((item for item in old_group.interface.items_tree if item.item_type == 'SOCKET' and item.in_out == 'INPUT' and (item.bl_socket_idname == 'NodeSocketGeometry')), None)", "group.interface.new_socket(data_('Geometry'), in_out='INPUT', socket_type='NodeSocketGeometry')", "data_('Geometry')", "group.nodes.new('NodeGroupInput')", "group.nodes.new('NodeGroupOutput')", "group.nodes.new('GeometryNodeGroup')", "group_node.update()", "get_socket_with_identifier(group_node.inputs, identifier)", "getattr(modifier.properties.inputs, identifier)", "hasattr(prop, 'type')", "group.nodes.new('GeometryNodeInputNamedAttribute')", "input_nodes.append(input_node)", "socket_idname_to_attribute_type(input_socket.bl_socket_idname)", "get_enabled_socket_with_name(input_node.outputs, 'Attribute')", "group.links.new(output_socket, group_node_input)", "hasattr(input_socket, 'default_value')", "group.links.new(group_input_node.outputs[0], get_socket_with_identifier(group_node.inputs, first_geometry_input.identifier))", "get_socket_with_identifier(group_node.inputs, first_geometry_input.identifier)", "enumerate(input_nodes)", "get_socket_with_identifier(group_node.outputs, identifier)", "getattr(group_node_output, 'attribute_name', None)", "group.nodes.new('GeometryNodeStoreNamedAttribute')", "store_nodes.append(store_node)", "socket_idname_to_attribute_type(output_socket.bl_socket_idname)", "get_enabled_socket_with_name(store_node.inputs, 'Value')", "group.links.new(group_node_output, input_socket)", "enumerate(store_nodes)", "len(store_nodes)", "group.links.new(first_geometry_output, store_nodes[0].inputs['Geometry'])", "range(len(store_nodes) - 1)", "len(store_nodes)", "group.links.new(store_nodes[i].outputs['Geometry'], store_nodes[i + 1].inputs['Geometry'])", "group.links.new(store_nodes[-1].outputs['Geometry'], group_output_node.inputs[data_('Geometry')])", "data_('Geometry')", "operator.report({'WARNING'}, 'Node group must have a geometry output')", "group.links.new(first_geometry_output, group_output_node.inputs[data_('Geometry')])", "data_('Geometry')"],
        layout: &[],
        checks: &[("comprehension-if", "item.item_type == 'SOCKET' and item.in_out == 'INPUT' and (item.bl_socket_idname == 'NodeSocketGeometry')"), ("if", "first_geometry_input"), ("if", "input_socket.item_type != 'SOCKET' or input_socket.in_out not in {'INPUT', 'BOTH'}"), ("if", "hasattr(prop, 'type') and prop.type == 'ATTRIBUTE'"), ("if", "hasattr(input_socket, 'default_value')"), ("if", "first_geometry_input"), ("if", "input_nodes"), ("if", "output_socket.item_type != 'SOCKET' or output_socket.in_out not in {'OUTPUT', 'BOTH'}"), ("if", "attribute_name"), ("if", "output_socket.bl_socket_idname == 'NodeSocketGeometry'"), ("if", "not first_geometry_output"), ("if", "store_nodes"), ("if", "not first_geometry_output")], assignments: &[("for item", "old_group.interface.items_tree"), ("wrapper_name", "old_group.name + '.wrapper'"), ("group", "bpy.data.node_groups.new(wrapper_name, 'GeometryNodeTree')"), ("group.is_modifier", "True"), ("first_geometry_input", "next((item for item in old_group.interface.items_tree if item.item_type == 'SOCKET' and item.in_out == 'INPUT' and (item.bl_socket_idname == 'NodeSocketGeometry')), None)"), ("group_input_node", "group.nodes.new('NodeGroupInput')"), ("group_input_node.location.x", "-200 - group_input_node.width"), ("group_input_node.select", "False"), ("group_output_node", "group.nodes.new('NodeGroupOutput')"), ("group_output_node.is_active_output", "True"), ("group_output_node.location.x", "200"), ("group_output_node.select", "False"), ("group_node", "group.nodes.new('GeometryNodeGroup')"), ("group_node.node_tree", "old_group"), ("input_nodes", "[]"), ("for input_socket", "old_group.interface.items_tree"), ("identifier", "input_socket.identifier"), ("group_node_input", "get_socket_with_identifier(group_node.inputs, identifier)"), ("prop", "getattr(modifier.properties.inputs, identifier)"), ("input_node", "group.nodes.new('GeometryNodeInputNamedAttribute')"), ("input_node.data_type", "socket_idname_to_attribute_type(input_socket.bl_socket_idname)"), ("attribute_name", "prop.attribute_name"), ("input_node.inputs['Name'].default_value", "attribute_name"), ("output_socket", "get_enabled_socket_with_name(input_node.outputs, 'Attribute')"), ("group_node_input.default_value", "prop.value"), ("for (i, node)", "enumerate(input_nodes)"), ("node.location.x", "-175"), ("node.location.y", "i * -50"), ("group_input_node.location.x", "-350"), ("store_nodes", "[]"), ("first_geometry_output", "None"), ("for output_socket", "old_group.interface.items_tree"), ("identifier", "output_socket.identifier"), ("group_node_output", "get_socket_with_identifier(group_node.outputs, identifier)"), ("attribute_name", "getattr(group_node_output, 'attribute_name', None)"), ("store_node", "group.nodes.new('GeometryNodeStoreNamedAttribute')"), ("store_node.data_type", "socket_idname_to_attribute_type(output_socket.bl_socket_idname)"), ("store_node.domain", "output_socket.attribute_domain"), ("store_node.inputs['Name'].default_value", "attribute_name"), ("input_socket", "get_enabled_socket_with_name(store_node.inputs, 'Value')"), ("first_geometry_output", "group_node_output"), ("for (i, node)", "enumerate(store_nodes)"), ("node.location.x", "(i + 1) * 175"), ("node.location.y", "0"), ("group_output_node.location.x", "(len(store_nodes) + 1) * 175"), ("for i", "range(len(store_nodes) - 1)")],
        returns: &["None", "group"], raises: &[], control_flow: &["if first_geometry_input", "for input_socket in old_group.interface.items_tree", "if input_socket.item_type != 'SOCKET' or input_socket.in_out not in {'INPUT', 'BOTH'}", "continue", "if hasattr(prop, 'type') and prop.type == 'ATTRIBUTE'", "if hasattr(input_socket, 'default_value')", "if first_geometry_input", "if input_nodes", "for (i, node) in enumerate(input_nodes)", "for output_socket in old_group.interface.items_tree", "if output_socket.item_type != 'SOCKET' or output_socket.in_out not in {'OUTPUT', 'BOTH'}", "continue", "if attribute_name", "if output_socket.bl_socket_idname == 'NodeSocketGeometry'", "if not first_geometry_output", "if store_nodes", "for (i, node) in enumerate(store_nodes)", "for i in range(len(store_nodes) - 1)", "if not first_geometry_output"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["NewGeometryNodesModifier", "NewGeometryNodeTreeAssign", "NewGeometryNodeGroupTool", "MoveModifierToNodes"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(NewGeometryNodesModifier, NewGeometryNodeTreeAssign, NewGeometryNodeGroupTool, MoveModifierToNodes)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "import bpy"), ("import", "from bpy.types import Operator"), ("import", "from bpy.props import BoolProperty"), ("import", "from bpy.app.translations import pgettext_data as data_"), ("function", "add_empty_geometry_node_group"), ("function", "geometry_node_group_empty_new"), ("function", "geometry_node_group_empty_modifier_new"), ("function", "geometry_node_group_empty_tool_new"), ("function", "geometry_modifier_poll"), ("function", "get_context_modifier"), ("function", "edit_geometry_nodes_modifier_poll"), ("function", "socket_idname_to_attribute_type"), ("function", "get_socket_with_identifier"), ("function", "get_enabled_socket_with_name"), ("function", "create_wrapper_group"), ("class", "MoveModifierToNodes"), ("class", "NewGeometryNodesModifier"), ("class", "NewGeometryNodeTreeAssign"), ("class", "NewGeometryNodeGroupTool"), ("class", "ZoneOperator"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 5); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 11); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "MoveModifierToNodes"); assert!(class_by_name("MoveModifierToNodes").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "ZoneOperator"); }
    #[test] fn idname_lookup() { assert_eq!(class_by_idname("object.geometry_nodes_move_to_nodes").map(|c| c.name), Some("MoveModifierToNodes")); assert_eq!(operator_idnames().len(), 4); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 1); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 22); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 4); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/geometry_nodes.py"); assert_eq!(ORIGINAL_LINES, 384); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
