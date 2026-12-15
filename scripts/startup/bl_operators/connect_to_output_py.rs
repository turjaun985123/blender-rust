//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/connect_to_output.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/connect_to_output.py";
pub const ORIGINAL_LINES: u32 = 396;
pub const STATUS: &str = "written-partial: bpy runtime/host objects, RNA registration and operator execution not modelled; registration/property/layout/call/check/assignment tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Operator", "bpy.props: BoolProperty", "bpy.app.translations: pgettext_data as data_", ".node_editor.node_functions: NodeEditorBase, node_editor_poll, node_space_type_poll, get_group_output_node, get_output_location, get_internal_socket, is_visible_socket, is_viewer_link, force_update", "NODE_OT_connect_to_output.create_links: bpy_extras.node_utils: connect_sockets", "NODE_OT_connect_to_output.invoke: bpy_extras.node_utils: find_base_socket_type, connect_sockets"];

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
        name: "NODE_OT_connect_to_output", bases: &["Operator", "NodeEditorBase"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "node.connect_to_output", bl_label: "Connect to Output", bl_description: "Connect active node to the active output node of the node tree",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("bl_idname", "'node.connect_to_output'"), ("bl_label", "'Connect to Output'"), ("bl_description", "'Connect active node to the active output node of the node tree'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("run_in_geometry_nodes: BoolProperty(name='Run in Geometry Nodes Editor', default=True)", "")],
        properties: &[
            PropertyDef { name: "run_in_geometry_nodes", kind: "BoolProperty", args: &[("name", "'Run in Geometry Nodes Editor'"), ("default", "True")] },
        ],
        methods: &[
        MethodDef { name: "__init__", args: &["self", "*args", "**kwargs"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["super().__init__(*args, **kwargs)", "super()"],
            layout: &[],
            checks: &[], assignments: &[("self.shader_output_idname", "''")],
            returns: &[], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &["node_editor_poll(cls, context)", "node_space_type_poll(cls, context, {'ShaderNodeTree', 'GeometryNodeTree', 'CompositorNodeTree'})"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["node_editor_poll(cls, context) and node_space_type_poll(cls, context, {'ShaderNodeTree', 'GeometryNodeTree', 'CompositorNodeTree'})"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "get_output_sockets", args: &["node_tree"], decorators: &["staticmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[("comprehension-if", "item.item_type == 'SOCKET' and item.in_out == 'OUTPUT'")], assignments: &[("for item", "node_tree.interface.items_tree")],
            returns: &["[item for item in node_tree.interface.items_tree if item.item_type == 'SOCKET' and item.in_out == 'OUTPUT']"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "init_shader_variables", args: &["self", "space", "shader_type"], decorators: &[],
            doc: "Get correct output node in shader editor", return_annotation: "",
            calls: &["bpy.data.lights.values()"],
            layout: &[],
            checks: &[("if", "shader_type == 'OBJECT'"), ("if", "space.id in bpy.data.lights.values()"), ("if", "shader_type == 'WORLD'")], assignments: &[("self.shader_output_idname", "'ShaderNodeOutputLight'"), ("self.shader_output_idname", "'ShaderNodeOutputMaterial'"), ("self.shader_output_idname", "'ShaderNodeOutputWorld'")],
            returns: &[], raises: &[], control_flow: &["if shader_type == 'OBJECT'", "if space.id in bpy.data.lights.values()", "if shader_type == 'WORLD'"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "ensure_viewer_socket", args: &["self", "node_tree", "socket_type", "connect_socket=None"], decorators: &[],
            doc: "Check if a viewer output already exists in a node group, otherwise create it", return_annotation: "",
            calls: &["self.get_output_sockets(node_tree)", "len(output_sockets)", "enumerate(output_sockets)", "self.has_socket_other_users(socket)", "get_group_output_node(node_tree)", "node_tree.interface.new_socket(data_('(Viewer)'), in_out='OUTPUT', socket_type=socket_type)", "data_('(Viewer)')"],
            layout: &[],
            checks: &[("if", "len(output_sockets)"), ("if", "socket.is_inspect_output"), ("if", "is_used"), ("if", "connect_socket is None"), ("if", "connect_socket not in [link.from_socket for link in links]"), ("if", "viewer_socket is None")], assignments: &[("for link", "links"), ("viewer_socket", "None"), ("output_sockets", "self.get_output_sockets(node_tree)"), ("for (i, socket)", "enumerate(output_sockets)"), ("is_used", "self.has_socket_other_users(socket)"), ("groupout", "get_group_output_node(node_tree)"), ("groupout_input", "groupout.inputs[i]"), ("links", "groupout_input.links"), ("viewer_socket", "socket"), ("viewer_socket", "node_tree.interface.new_socket(data_('(Viewer)'), in_out='OUTPUT', socket_type=socket_type)"), ("viewer_socket.is_inspect_output", "True")],
            returns: &["viewer_socket"], raises: &[], control_flow: &["if len(output_sockets)", "for (i, socket) in enumerate(output_sockets)", "if socket.is_inspect_output", "if is_used", "if connect_socket is None", "continue", "if connect_socket not in [link.from_socket for link in links]", "continue", "break", "if viewer_socket is None"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "ensure_group_output", args: &["node_tree"], decorators: &["staticmethod"],
            doc: "Check if a group output node exists, otherwise create it", return_annotation: "",
            calls: &["get_group_output_node(node_tree)", "node_tree.nodes.new('NodeGroupOutput')", "get_output_location(node_tree)"],
            layout: &[],
            checks: &[("if", "groupout is None")], assignments: &[("groupout", "get_group_output_node(node_tree)"), ("groupout", "node_tree.nodes.new('NodeGroupOutput')"), ("(loc_x, loc_y)", "get_output_location(node_tree)"), ("groupout.location.x", "loc_x"), ("groupout.location.y", "loc_y"), ("groupout.select", "False"), ("groupout.is_active_output", "True")],
            returns: &["groupout"], raises: &[], control_flow: &["if groupout is None"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "search_connected_viewer_sockets", args: &["cls", "output_node", "r_sockets", "index=None"], decorators: &["classmethod"],
            doc: "From an output node, recursively scan node tree for connected viewer sockets", return_annotation: "",
            calls: &["enumerate(output_node.inputs)", "len(input_socket.links)", "hasattr(next_node, 'node_tree')", "enumerate(next_node.node_tree.interface.items_tree)", "r_sockets.append(socket)", "get_group_output_node(next_node.node_tree)", "cls.search_connected_viewer_sockets(groupout, r_sockets, index=socket_index)"],
            layout: &[],
            checks: &[("if", "index and i != index"), ("if", "len(input_socket.links)"), ("if", "hasattr(next_node, 'node_tree')"), ("if", "socket.identifier == external_socket.identifier"), ("if", "socket.is_inspect_output and socket not in r_sockets")], assignments: &[("for (i, input_socket)", "enumerate(output_node.inputs)"), ("link", "input_socket.links[0]"), ("next_node", "link.from_node"), ("external_socket", "link.from_socket"), ("for (socket_index, socket)", "enumerate(next_node.node_tree.interface.items_tree)"), ("groupout", "get_group_output_node(next_node.node_tree)")],
            returns: &[], raises: &[], control_flow: &["for (i, input_socket) in enumerate(output_node.inputs)", "if index and i != index", "continue", "if len(input_socket.links)", "if hasattr(next_node, 'node_tree')", "for (socket_index, socket) in enumerate(next_node.node_tree.interface.items_tree)", "if socket.identifier == external_socket.identifier", "break", "if socket.is_inspect_output and socket not in r_sockets"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "search_viewer_sockets_in_tree", args: &["cls", "tree", "r_sockets"], decorators: &["classmethod"],
            doc: "Recursively get all viewer sockets in a node tree", return_annotation: "",
            calls: &["hasattr(node, 'node_tree')", "cls.get_output_sockets(node.node_tree)", "r_sockets.append(socket)", "cls.search_viewer_sockets_in_tree(node.node_tree, r_sockets)"],
            layout: &[],
            checks: &[("if", "hasattr(node, 'node_tree')"), ("if", "node.node_tree is None"), ("if", "socket.is_inspect_output and socket not in r_sockets")], assignments: &[("for node", "tree.nodes"), ("for socket", "cls.get_output_sockets(node.node_tree)")],
            returns: &[], raises: &[], control_flow: &["for node in tree.nodes", "if hasattr(node, 'node_tree')", "if node.node_tree is None", "continue", "for socket in cls.get_output_sockets(node.node_tree)", "if socket.is_inspect_output and socket not in r_sockets"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "remove_socket", args: &["tree", "socket"], decorators: &["staticmethod"],
            doc: "", return_annotation: "",
            calls: &["interface.remove(socket)", "min(interface.active_index, len(interface.items_tree) - 1)", "len(interface.items_tree)"],
            layout: &[],
            checks: &[], assignments: &[("interface", "tree.interface"), ("interface.active_index", "min(interface.active_index, len(interface.items_tree) - 1)")],
            returns: &[], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "link_leads_to_used_socket", args: &["self", "link"], decorators: &[],
            doc: "Return True if link leads to a socket that is already used in this node", return_annotation: "",
            calls: &["get_internal_socket(link.to_socket)", "self.is_socket_used_active_tree(socket)"],
            layout: &[],
            checks: &[], assignments: &[("socket", "get_internal_socket(link.to_socket)")],
            returns: &["socket and self.is_socket_used_active_tree(socket)"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "is_socket_used_active_tree", args: &["self", "socket"], decorators: &[],
            doc: "Ensure used sockets in active node tree is calculated and check given socket", return_annotation: "",
            calls: &["hasattr(self, 'used_viewer_sockets_active_mat')", "get_group_output_node(node_tree)", "get_group_output_node(node_tree, output_node_idname=self.shader_output_idname)", "self.search_connected_viewer_sockets(output_node, self.used_viewer_sockets_active_mat)"],
            layout: &[],
            checks: &[("if", "not hasattr(self, 'used_viewer_sockets_active_mat')"), ("if", "node_tree.type == 'GEOMETRY' or node_tree.type == 'COMPOSITE'"), ("if", "node_tree.type == 'SHADER'"), ("if", "output_node is not None")], assignments: &[("self.used_viewer_sockets_active_mat", "[]"), ("node_tree", "bpy.context.space_data.node_tree"), ("output_node", "None"), ("output_node", "get_group_output_node(node_tree)"), ("output_node", "get_group_output_node(node_tree, output_node_idname=self.shader_output_idname)")],
            returns: &["socket in self.used_viewer_sockets_active_mat"], raises: &[], control_flow: &["if not hasattr(self, 'used_viewer_sockets_active_mat')", "if node_tree.type == 'GEOMETRY' or node_tree.type == 'COMPOSITE'", "if node_tree.type == 'SHADER'", "if output_node is not None"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "has_socket_other_users", args: &["self", "socket"], decorators: &[],
            doc: "List the other users for this socket", return_annotation: "",
            calls: &["hasattr(self, 'other_viewer_sockets_users')", "get_group_output_node(tree)", "self.search_connected_viewer_sockets(output_node, self.other_viewer_sockets_users)", "get_group_output_node(mod.node_group)", "self.search_connected_viewer_sockets(output_node, self.other_viewer_sockets_users)", "hasattr(mat.node_tree, 'nodes')", "get_group_output_node(mat.node_tree, output_node_idname=self.shader_output_idname)", "self.search_connected_viewer_sockets(output_node, self.other_viewer_sockets_users)"],
            layout: &[],
            checks: &[("if", "not hasattr(self, 'other_viewer_sockets_users')"), ("if", "socket.id_data.type == 'COMPOSITE'"), ("if", "tree == socket.id_data or tree.type != 'COMPOSITE'"), ("if", "output_node is not None"), ("if", "socket.socket_type == 'NodeSocketGeometry'"), ("if", "mod.type != 'NODES' or mod.node_group == bpy.context.space_data.node_tree"), ("if", "output_node is not None"), ("if", "mat.node_tree == bpy.context.space_data.node_tree or not hasattr(mat.node_tree, 'nodes')"), ("if", "output_node is not None")], assignments: &[("self.other_viewer_sockets_users", "[]"), ("for tree", "bpy.data.node_groups"), ("output_node", "get_group_output_node(tree)"), ("for obj", "bpy.data.objects"), ("for mod", "obj.modifiers"), ("output_node", "get_group_output_node(mod.node_group)"), ("for mat", "bpy.data.materials"), ("output_node", "get_group_output_node(mat.node_tree, output_node_idname=self.shader_output_idname)")],
            returns: &["socket in self.other_viewer_sockets_users"], raises: &[], control_flow: &["if not hasattr(self, 'other_viewer_sockets_users')", "if socket.id_data.type == 'COMPOSITE'", "for tree in bpy.data.node_groups", "if tree == socket.id_data or tree.type != 'COMPOSITE'", "continue", "if output_node is not None", "if socket.socket_type == 'NodeSocketGeometry'", "for obj in bpy.data.objects", "for mod in obj.modifiers", "if mod.type != 'NODES' or mod.node_group == bpy.context.space_data.node_tree", "continue", "if output_node is not None", "for mat in bpy.data.materials", "if mat.node_tree == bpy.context.space_data.node_tree or not hasattr(mat.node_tree, 'nodes')", "continue", "if output_node is not None"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "get_output_index", args: &["self", "node", "output_node", "is_base_node_tree", "socket_types", "check_type=False"], decorators: &[],
            doc: "Get the next available output socket in the active node", return_annotation: "",
            calls: &["enumerate(node.outputs)", "is_visible_socket(out)", "valid_outputs.append(i)", "enumerate(valid_outputs)", "is_viewer_link(out_link, output_node)", "self.link_leads_to_used_socket(out_link)", "len(valid_outputs)"],
            layout: &[],
            checks: &[("if", "out.select"), ("if", "is_visible_socket(out) and (not check_type or out.type in socket_types)"), ("if", "valid_outputs"), ("if", "is_viewer_link(out_link, output_node)"), ("if", "is_base_node_tree or self.link_leads_to_used_socket(out_link)"), ("if", "i < len(valid_outputs) - 1")], assignments: &[("out_i", "None"), ("valid_outputs", "[]"), ("for (i, out)", "enumerate(node.outputs)"), ("out_i", "valid_outputs[0]"), ("for (i, valid_i)", "enumerate(valid_outputs)"), ("for out_link", "node.outputs[valid_i].links"), ("out_i", "valid_outputs[i + 1]"), ("out_i", "valid_outputs[0]")],
            returns: &["i", "out_i"], raises: &[], control_flow: &["for (i, out) in enumerate(node.outputs)", "if out.select", "if is_visible_socket(out) and (not check_type or out.type in socket_types)", "if valid_outputs", "for (i, valid_i) in enumerate(valid_outputs)", "for out_link in node.outputs[valid_i].links", "if is_viewer_link(out_link, output_node)", "if is_base_node_tree or self.link_leads_to_used_socket(out_link)", "if i < len(valid_outputs) - 1"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "create_links", args: &["self", "path", "node", "active_node_socket_id", "socket_type"], decorators: &[],
            doc: "Create links at each step in the node group path.", return_annotation: "",
            calls: &["list(reversed(path))", "reversed(path)", "enumerate(path[:-1])", "self.ensure_viewer_socket(tree, socket_type, connect_socket=node.outputs[active_node_socket_id] if path_index == 0 else None)", "self.delete_sockets.remove(viewer_socket)", "self.ensure_group_output(tree)", "connect_sockets(link_start, link_end)", "next((n for n in next_tree.nodes if n.type == 'GROUP' and n.node_tree == tree))"],
            layout: &[],
            checks: &[("comprehension-if", "n.type == 'GROUP' and n.node_tree == tree"), ("ifexp", "path_index == 0"), ("if", "viewer_socket in self.delete_sockets")], assignments: &[("for n", "next_tree.nodes"), ("path", "list(reversed(path))"), ("for (path_index, path_element)", "enumerate(path[:-1])"), ("tree", "path_element.node_tree"), ("viewer_socket", "self.ensure_viewer_socket(tree, socket_type, connect_socket=node.outputs[active_node_socket_id] if path_index == 0 else None)"), ("link_start", "node.outputs[active_node_socket_id]"), ("link_end", "self.ensure_group_output(tree).inputs[viewer_socket.identifier]"), ("next_tree", "path[path_index + 1].node_tree"), ("node", "next((n for n in next_tree.nodes if n.type == 'GROUP' and n.node_tree == tree))"), ("tree", "next_tree"), ("active_node_socket_id", "viewer_socket.identifier")],
            returns: &["node.outputs[active_node_socket_id]"], raises: &[], control_flow: &["for (path_index, path_element) in enumerate(path[:-1])", "if viewer_socket in self.delete_sockets"],
            other_statements: &["from bpy_extras.node_utils import connect_sockets"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "cleanup", args: &["self"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self.has_socket_other_users(socket)", "self.remove_socket(tree, socket)"],
            layout: &[],
            checks: &[("if", "not self.has_socket_other_users(socket)")], assignments: &[("for socket", "self.delete_sockets"), ("tree", "socket.id_data")],
            returns: &[], raises: &[], control_flow: &["for socket in self.delete_sockets", "if not self.has_socket_other_users(socket)"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "event"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["bpy.ops.node.select(location=(mlocx, mlocy), extend=False, socket_select=True)", "any((is_visible_socket(out) for out in active.outputs))", "is_visible_socket(out)", "self.search_viewer_sockets_in_tree(base_node_tree, self.delete_sockets)", "self.cleanup()", "self.ensure_group_output(base_node_tree)", "self.get_output_index(active, output_node, base_node_tree == active_tree, ('GEOMETRY',), check_type=True)", "enumerate(output_node.inputs)", "find_base_socket_type(node_output)", "self.ensure_viewer_socket(base_node_tree, socket_type, connect_socket=None)", "self.ensure_group_output(base_node_tree)", "self.get_output_index(active, output_node, base_node_tree == active_tree, ('RGBA', 'VALUE', 'VECTOR', 'INT', 'BOOLEAN'), check_type=True)", "find_base_socket_type(node_output)", "enumerate(output_node.inputs)", "is_visible_socket(inp)", "self.ensure_viewer_socket(base_node_tree, socket_type, connect_socket=None)", "self.init_shader_variables(space, space.shader_type)", "get_group_output_node(base_node_tree, output_node_idname=self.shader_output_idname)", "base_node_tree.nodes.new(self.shader_output_idname)", "get_output_location(base_node_tree)", "self.get_output_index(active, output_node, base_node_tree == active_tree, ('SHADER',))", "find_base_socket_type(node_output)", "len(path)", "self.create_links(path, active, active_node_socket_index, socket_type)", "connect_sockets(node_output, output_node_input)", "self.cleanup()", "force_update(context)"],
            layout: &[],
            checks: &[("if", "self.run_in_geometry_nodes != (space.tree_type == 'GeometryNodeTree')"), ("if", "'FINISHED' not in select_node"), ("if", "not active and (not any((is_visible_socket(out) for out in active.outputs)))"), ("if", "not active.outputs"), ("if", "space.tree_type == 'GeometryNodeTree'"), ("if", "active_node_socket_index is None"), ("if", "inp.type == 'GEOMETRY'"), ("if", "output_node_socket_index is None"), ("if", "space.tree_type == 'CompositorNodeTree'"), ("if", "active_node_socket_index is None"), ("if", "is_visible_socket(inp)"), ("if", "output_node_socket_index is None"), ("if", "space.tree_type == 'ShaderNodeTree'"), ("if", "not output_node"), ("if", "active_node_socket_index is None"), ("if", "node_output.name == 'Volume'"), ("if", "len(path) > 1")], assignments: &[("for out", "active.outputs"), ("space", "context.space_data"), ("mlocx", "event.mouse_region_x"), ("mlocy", "event.mouse_region_y"), ("select_node", "bpy.ops.node.select(location=(mlocx, mlocy), extend=False, socket_select=True)"), ("base_node_tree", "space.node_tree"), ("active_tree", "context.space_data.edit_tree"), ("path", "context.space_data.path"), ("nodes", "active_tree.nodes"), ("active", "nodes.active"), ("self.delete_sockets", "[]"), ("output_node", "self.ensure_group_output(base_node_tree)"), ("active_node_socket_index", "self.get_output_index(active, output_node, base_node_tree == active_tree, ('GEOMETRY',), check_type=True)"), ("output_node_socket_index", "None"), ("for (i, inp)", "enumerate(output_node.inputs)"), ("output_node_socket_index", "i"), ("node_output", "active.outputs[active_node_socket_index]"), ("socket_type", "find_base_socket_type(node_output)"), ("output_node_socket_index", "self.ensure_viewer_socket(base_node_tree, socket_type, connect_socket=None)"), ("output_node", "self.ensure_group_output(base_node_tree)"), ("active_node_socket_index", "self.get_output_index(active, output_node, base_node_tree == active_tree, ('RGBA', 'VALUE', 'VECTOR', 'INT', 'BOOLEAN'), check_type=True)"), ("node_output", "active.outputs[active_node_socket_index]"), ("socket_type", "find_base_socket_type(node_output)"), ("output_node_socket_index", "None"), ("for (i, inp)", "enumerate(output_node.inputs)"), ("output_node_socket_index", "i"), ("output_node_socket_index", "self.ensure_viewer_socket(base_node_tree, socket_type, connect_socket=None).identifier"), ("output_node", "get_group_output_node(base_node_tree, output_node_idname=self.shader_output_idname)"), ("output_node", "base_node_tree.nodes.new(self.shader_output_idname)"), ("output_node.location", "get_output_location(base_node_tree)"), ("output_node.select", "False"), ("active_node_socket_index", "self.get_output_index(active, output_node, base_node_tree == active_tree, ('SHADER',))"), ("node_output", "active.outputs[active_node_socket_index]"), ("socket_type", "find_base_socket_type(node_output)"), ("output_node_socket_index", "1"), ("output_node_socket_index", "0"), ("node_output", "self.create_links(path, active, active_node_socket_index, socket_type)"), ("output_node_input", "output_node.inputs[output_node_socket_index]"), ("nodes.active", "active"), ("active.select", "True")],
            returns: &["{'PASS_THROUGH'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if self.run_in_geometry_nodes != (space.tree_type == 'GeometryNodeTree')", "if 'FINISHED' not in select_node", "if not active and (not any((is_visible_socket(out) for out in active.outputs)))", "if not active.outputs", "if space.tree_type == 'GeometryNodeTree'", "if active_node_socket_index is None", "for (i, inp) in enumerate(output_node.inputs)", "if inp.type == 'GEOMETRY'", "break", "if output_node_socket_index is None", "if space.tree_type == 'CompositorNodeTree'", "if active_node_socket_index is None", "for (i, inp) in enumerate(output_node.inputs)", "if is_visible_socket(inp)", "break", "if output_node_socket_index is None", "if space.tree_type == 'ShaderNodeTree'", "if not output_node", "if active_node_socket_index is None", "if node_output.name == 'Volume'", "if len(path) > 1"],
            other_statements: &["from bpy_extras.node_utils import find_base_socket_type, connect_sockets"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[];
pub const REGISTERED_CLASSES: &[&str] = &["NODE_OT_connect_to_output"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(NODE_OT_connect_to_output,)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "import bpy"), ("import", "from bpy.types import Operator"), ("import", "from bpy.props import BoolProperty"), ("import", "from bpy.app.translations import pgettext_data as data_"), ("import", "from .node_editor.node_functions import NodeEditorBase, node_editor_poll, node_space_type_poll, get_group_output_node, get_output_location, get_internal_socket, is_visible_socket, is_viewer_link, force_update"), ("class", "NODE_OT_connect_to_output"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 1); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "NODE_OT_connect_to_output"); assert!(class_by_name("NODE_OT_connect_to_output").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "NODE_OT_connect_to_output"); }
    #[test] fn idname_lookup() { assert_eq!(class_by_idname("node.connect_to_output").map(|c| c.name), Some("NODE_OT_connect_to_output")); assert_eq!(operator_idnames().len(), 1); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 1); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 16); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 1); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/connect_to_output.py"); assert_eq!(ORIGINAL_LINES, 396); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
