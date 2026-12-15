//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/world.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/world.py";
pub const ORIGINAL_LINES: u32 = 168;
pub const STATUS: &str = "written-partial: draw/poll/execute bodies captured as layout/call/check/assignment data, not executable host behaviour; bpy host objects not modelled";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy", "bmesh"];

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
    pub raises: &'static [&'static str],
    pub control_flow: &'static [&'static str],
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
        name: "WORLD_OT_convert_volume_to_mesh", bases: &["bpy.types.Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "world.convert_volume_to_mesh", bl_label: "Convert Volume", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Convert the volume of a world to a mesh. The world's volume used to be rendered by EEVEE Legacy. Conversion is needed for it to render properly"), ("bl_label", "'Convert Volume'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("bl_idname", "'world.convert_volume_to_mesh'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["cls._world_get", "ntree.get_output_node", "bool"],
            layout: &[],
            checks: &[("if", "not world")], assignments: &[("world", "cls._world_get(context)"), ("ntree", "world.node_tree"), ("node", "ntree.get_output_node('EEVEE')")],
            returns: &["False", "bool(node.inputs['Volume'].links)"], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["cls._world_get", "world_tree.get_output_node", "'{:s}_volume'.format", "bpy.data.collections.new", "view_layer.layer_collection.collection.children.link", "bpy.data.meshes.new", "bpy.data.objects.new", "bmesh.new", "bmesh.ops.create_icosphere", "bm.to_mesh", "bm.free", "mesh.attributes.remove", "bpy.data.materials.new", "mesh.materials.append", "volume_tree.nodes.clear", "volume_tree.nodes.new", "volume_tree.get_output_node", "self._sync_rna_properties", "self._sync_node_input", "self._sync_links", "volume_tree.nodes.new", "volume_tree.nodes.new", "volume_tree.links.new", "world_tree.links.remove", "collection.objects.link", "object.select_set"],
            layout: &[
                LayoutNode { kind: "set:active", receiver: "view_layer.objects", target: "active", text: "", icon: "", args: "object" },
            ],
            checks: &[("if", "attribute.is_internal or attribute.is_required"), ("volume_output.target", "Eq 'EEVEE'")], assignments: &[("cls", "self.__class__"), ("world", "cls._world_get(context)"), ("view_layer", "context.view_layer"), ("world_tree", "world.node_tree"), ("world_output", "world_tree.get_output_node('EEVEE')"), ("name", "'{:s}_volume'.format(world.name)"), ("collection", "bpy.data.collections.new(name)"), ("mesh", "bpy.data.meshes.new(name)"), ("object", "bpy.data.objects.new(name, mesh)"), ("object.display.show_shadows", "False"), ("bm", "bmesh.new()"), ("for attribute", "mesh.attributes"), ("material", "bpy.data.materials.new(name)"), ("volume_tree", "material.node_tree"), ("volume_output", "volume_tree.get_output_node('EEVEE')"), ("links_to_add", "[]"), ("all_output", "volume_tree.nodes.new(type='ShaderNodeOutputMaterial')"), ("transparent", "volume_tree.nodes.new(type='ShaderNodeBsdfTransparent')"), ("for link", "world_output.inputs['Volume'].links"), ("view_layer.objects.active", "object"), ("world.use_eevee_finite_volume", "False")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["for", "if", "continue", "if", "for"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "_world_get", args: &["context"], decorators: &["staticmethod"],
            calls: &["getattr"],
            layout: &[],
            checks: &[("if", "(world := getattr(context, 'world', None))")], assignments: &[("world", "getattr(context, 'world', None)")],
            returns: &["world", "context.scene.world"], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "_sync_node_input", args: &["self", "dst_tree", "dst_node", "dst_socket", "src_node", "src_socket", "links_to_add"], decorators: &[],
            calls: &["self._sync_rna_properties", "self._sync_node", "src_node.outputs.find", "dst_tree.links.new"],
            layout: &[],
            checks: &[], assignments: &[("for src_link", "src_socket.links"), ("src_linked_node", "src_link.from_node"), ("dst_linked_node", "self._sync_node(dst_tree, src_linked_node, links_to_add)"), ("from_socket_index", "src_node.outputs.find(src_link.from_socket.name)")],
            returns: &[], raises: &[], control_flow: &["for"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "_sync_node", args: &["self", "dst_tree", "src_node", "links_to_add"], decorators: &[],
            calls: &["dst_tree.nodes.new", "self._sync_rna_properties", "self._sync_node_inputs"],
            layout: &[],
            checks: &[("src_node.name", "In dst_tree.nodes")], assignments: &[("dst_node", "dst_tree.nodes.new(src_node.bl_idname)")],
            returns: &["dst_tree.nodes[src_node.name]", "dst_node"], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "_sync_rna_properties", args: &["self", "dst", "src"], decorators: &[],
            calls: &["setattr", "getattr"],
            layout: &[],
            checks: &[("if", "rna_prop.is_readonly"), ("attr_name", "In {'bl_idname', 'bl_static_type'}")], assignments: &[("for rna_prop", "src.bl_rna.properties"), ("attr_name", "rna_prop.identifier")],
            returns: &[], raises: &[], control_flow: &["for", "if", "continue", "if", "continue"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "_sync_node_inputs", args: &["self", "dst_tree", "dst_node", "src_node", "links_to_add"], decorators: &[],
            calls: &["range", "len", "self._sync_node_input"],
            layout: &[],
            checks: &[], assignments: &[("for index", "range(len(src_node.inputs))"), ("src_socket", "src_node.inputs[index]"), ("dst_socket", "dst_node.inputs[index]")],
            returns: &[], raises: &[], control_flow: &["for"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "_sync_links", args: &["self", "dst_tree", "links_to_add"], decorators: &[],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
];
pub const REGISTERED_CLASSES: &[&str] = &["WORLD_OT_convert_volume_to_mesh"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(WORLD_OT_convert_volume_to_mesh,)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "import bpy"), ("import", "import bmesh"), ("class", "WORLD_OT_convert_volume_to_mesh"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 1); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "WORLD_OT_convert_volume_to_mesh"); assert!(class_by_name("WORLD_OT_convert_volume_to_mesh").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "WORLD_OT_convert_volume_to_mesh"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 1); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 0); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 1); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/world.py"); assert_eq!(ORIGINAL_LINES, 168); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
